//! Narrow, explicit publication of mdbook-epub output.
use anyhow::{Context, Result, bail, ensure};
use roxmltree::{Document, Node, ParsingOptions};
use std::{
    collections::HashMap,
    fs::File,
    io::{Cursor, Read, Write},
    ops::Range,
    path::Path,
};
use zip::{CompressionMethod, ZipArchive, ZipWriter};

// Both the archive and the sum of its expanded members are bounded.
const BOOK_LIMIT: u64 = 512 * 1024 * 1024;
const OPF: &str = "http://www.idpf.org/2007/opf";
const DC: &str = "http://purl.org/dc/elements/1.1/";
const XHTML: &str = "http://www.w3.org/1999/xhtml";
const MATH: &str = "http://www.w3.org/1998/Math/MathML";

fn xml(s: &str) -> Result<Document<'_>> {
    Document::parse_with_options(
        s,
        ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )
    .context("malformed XML")
}

fn local_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(['\\', ':', '\0', '?', '#', '%'])
        && !name.starts_with('/')
        && name
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}

// Manifest references may move up within the archive.
fn resolve(base: &str, href: &str) -> Result<String> {
    ensure!(
        !href.is_empty()
            && !href.starts_with('/')
            && !href.contains(['\\', ':', '\0', '?', '#', '%']),
        "unsafe manifest path {href}"
    );
    let mut parts: Vec<&str> = base.split('/').collect();
    parts.pop();
    for part in href.split('/') {
        match part {
            "." => (),
            ".." => {
                parts.pop().context("manifest path escapes archive")?;
            }
            "" => bail!("empty manifest path component"),
            _ => parts.push(part),
        }
    }
    let path = parts.join("/");
    ensure!(local_name(&path), "invalid manifest path");
    Ok(path)
}

// zip 6 indexes names in a map. Compare the central-directory entry count
// with its indexed count to detect duplicate names that would otherwise vanish.
fn entry_count(bytes: &[u8]) -> Result<usize> {
    let start = bytes.len().saturating_sub(65557);
    for i in (start..bytes.len().saturating_sub(21)).rev() {
        if bytes.get(i..i + 4) == Some(b"PK\x05\x06") {
            let word = |at: usize| u16::from_le_bytes([bytes[i + at], bytes[i + at + 1]]);
            if i + 22 + usize::from(word(20)) != bytes.len() {
                continue;
            }
            ensure!(
                word(4) == 0 && word(6) == 0 && word(8) == word(10) && word(10) != u16::MAX,
                "multi-disk and ZIP64 archives are unsupported"
            );
            return Ok(usize::from(word(10)));
        }
    }
    bail!("missing ZIP end record")
}

fn is(node: Node<'_, '_>, ns: &str, name: &str) -> bool {
    node.is_element() && node.tag_name().namespace() == Some(ns) && node.tag_name().name() == name
}

fn opf_edits(opf: &str, opf_path: &str, members: &HashMap<String, Vec<u8>>) -> Result<String> {
    let doc = xml(opf)?;
    ensure!(
        is(doc.root_element(), OPF, "package"),
        "expected OPF package"
    );
    for name in ["metadata", "spine"] {
        ensure!(
            doc.root_element()
                .children()
                .filter(|n| is(*n, OPF, name))
                .count()
                == 1,
            "expected one OPF {name}"
        );
    }
    let mut ids: HashMap<&str, Vec<Node<'_, '_>>> = HashMap::new();
    for node in doc.descendants().filter(Node::is_element) {
        if let Some(id) = node.attribute("id") {
            ensure!(!id.is_empty(), "empty OPF ID");
            ids.entry(id).or_default().push(node);
        }
    }
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();
    for (id, nodes) in &ids {
        if nodes.len() == 1 {
            continue;
        }
        let languages: Vec<_> = nodes.iter().filter(|n| is(**n, DC, "language")).collect();
        let creators: Vec<_> = nodes.iter().filter(|n| is(**n, DC, "creator")).collect();
        let role = doc.descendants().any(|n| {
            is(n, OPF, "meta")
                && n.attribute("refines") == Some("#epub-creator-0")
                && n.attribute("property") == Some("role")
        });
        ensure!(
            *id == "epub-creator-0"
                && nodes.len() == 2
                && languages.len() == 1
                && creators.len() == 1
                && role
                && languages[0]
                    .parent()
                    .is_some_and(|n| is(n, OPF, "metadata"))
                && creators[0].parent().is_some_and(|n| is(n, OPF, "metadata"))
                && !ids.contains_key("epub-language-0"),
            "unrecognized duplicate OPF ID {id}"
        );
        let attr = languages[0]
            .attributes()
            .find(|a| a.name() == "id" && a.namespace().is_none())
            .context("missing language ID")?;
        edits.push((attr.range_value(), "epub-language-0".into()));
    }
    let manifests: Vec<_> = doc
        .root_element()
        .children()
        .filter(|n| is(*n, OPF, "manifest"))
        .collect();
    ensure!(manifests.len() == 1, "expected one OPF manifest");
    let mut count = 0;
    for item in manifests[0].children().filter(|n| is(*n, OPF, "item")) {
        count += 1;
        let href = item
            .attribute("href")
            .context("manifest item missing href")?;
        let media = item
            .attribute("media-type")
            .context("manifest item missing media type")?;
        let path = resolve(opf_path, href)?;
        let bytes = members
            .get(&path)
            .with_context(|| format!("missing manifest member {path}"))?;
        if media != "application/xhtml+xml" && media != "application/x-dtbncx+xml" {
            continue;
        }
        let text = std::str::from_utf8(bytes).context("XML must be UTF-8")?;
        let content = xml(text).with_context(|| format!("invalid XML member {path}"))?;
        if media != "application/xhtml+xml" {
            continue;
        }
        ensure!(
            is(content.root_element(), XHTML, "html"),
            "invalid XHTML root in {path}"
        );
        if !content.descendants().any(|n| is(n, MATH, "math")) {
            continue;
        }
        let properties = item
            .attributes()
            .find(|a| a.name() == "properties" && a.namespace().is_none());
        if let Some(attr) = properties {
            if !attr.value().split_whitespace().any(|v| v == "mathml") {
                // Preserve the original attribute bytes and append within its quotes.
                let end = attr.range_value().end;
                edits.push((end..end, " mathml".into()));
            }
        } else {
            let start = item.range().start;
            // The source name may have a namespace prefix. Attribute values can
            // contain '>', so insert before the first delimiter after the name.
            let name_end = opf.as_bytes()[start + 1..]
                .iter()
                .position(|b| b.is_ascii_whitespace() || *b == b'/' || *b == b'>')
                .context("unterminated manifest item name")?
                + start
                + 1;
            let pos = name_end;
            edits.push((pos..pos, " properties=\"mathml\"".into()));
        }
    }
    ensure!(count > 0, "empty OPF manifest");
    edits.sort_by_key(|(r, _)| r.start);
    let mut out = opf.to_owned();
    for (range, replacement) in edits.into_iter().rev() {
        out.replace_range(range, &replacement);
    }
    xml(&out).context("edited OPF is invalid")?;
    Ok(out)
}

/// Publish an mdbook-epub archive to a new path.
///
/// Repairs the known language/creator ID collision and declares MathML in
/// XHTML manifest items. Other content is preserved. This is not a full EPUB
/// validator. The input is never modified and existing output is never replaced.
///
/// # Errors
/// Returns an error for unsupported or malformed archives, invalid metadata,
/// size limits, missing members, or filesystem failures.
pub fn finalize_epub(input: &Path, output: &Path) -> Result<()> {
    let mut bytes = Vec::new();
    File::open(input)
        .context("open input EPUB")?
        .take(BOOK_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= BOOK_LIMIT,
        "input EPUB exceeds {BOOK_LIMIT} bytes"
    );
    let count = entry_count(&bytes)?;
    let mut archive = ZipArchive::new(Cursor::new(&bytes)).context("open ZIP archive")?;
    ensure!(
        archive.len() == count && count > 0,
        "duplicate ZIP names or empty archive"
    );
    let mut members = HashMap::new();
    let mut total = 0u64;
    let mut opf_index = None;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).context("read ZIP entry")?;
        let name = file.name().to_owned();
        let trimmed = name.strip_suffix('/').unwrap_or(&name);
        ensure!(
            local_name(trimmed) && file.name_raw() == name.as_bytes(),
            "unsafe ZIP member {name}"
        );
        ensure!(!file.encrypted(), "encrypted ZIP member {name}");
        ensure!(
            file.unix_mode().is_none_or(|m| m & 0o170000 != 0o120000),
            "symlink ZIP member {name}"
        );
        ensure!(
            name != "META-INF/encryption.xml",
            "encrypted EPUB unsupported"
        );
        total = total
            .checked_add(file.size())
            .context("ZIP size overflow")?;
        ensure!(
            total <= BOOK_LIMIT,
            "expanded EPUB exceeds {BOOK_LIMIT} bytes"
        );
        if i == 0 {
            ensure!(
                name == "mimetype"
                    && file.compression() == CompressionMethod::Stored
                    && file.extra_data().is_none_or(|d| d.is_empty()),
                "invalid first mimetype entry"
            );
            ensure!(
                bytes.get(0..4) == Some(b"PK\x03\x04")
                    && bytes.get(8..10) == Some(&[0, 0])
                    && bytes.get(26..30) == Some(&[8, 0, 0, 0])
                    && bytes.get(30..38) == Some(b"mimetype"),
                "invalid mimetype local header"
            );
        }
        ensure!(
            matches!(
                file.compression(),
                CompressionMethod::Stored | CompressionMethod::Deflated
            ),
            "unsupported ZIP compression"
        );
        let mut data = Vec::new();
        let limit = file.size().saturating_add(1);
        (&mut file).take(limit).read_to_end(&mut data)?;
        ensure!(data.len() as u64 == file.size(), "invalid size for {name}");
        members.insert(name, data);
    }
    ensure!(
        members
            .get("mimetype")
            .is_some_and(|m| m == b"application/epub+zip"),
        "invalid mimetype"
    );
    let container = members
        .get("META-INF/container.xml")
        .context("missing container.xml")?;
    let container = xml(std::str::from_utf8(container)?)?;
    const CONTAINER: &str = "urn:oasis:names:tc:opendocument:xmlns:container";
    let root = container.root_element();
    ensure!(is(root, CONTAINER, "container"), "expected EPUB container");
    let rootfiles: Vec<_> = root
        .children()
        .filter(|n| is(*n, CONTAINER, "rootfiles"))
        .collect();
    ensure!(rootfiles.len() == 1, "expected one container rootfiles");
    let roots: Vec<_> = rootfiles[0]
        .children()
        .filter(|n| {
            is(*n, CONTAINER, "rootfile")
                && n.attribute("media-type") == Some("application/oebps-package+xml")
        })
        .collect();
    ensure!(roots.len() == 1, "expected exactly one OPF rootfile");
    let opf_path = roots[0]
        .attribute("full-path")
        .context("missing OPF path")?;
    ensure!(local_name(opf_path), "unsafe OPF path");
    let original = std::str::from_utf8(members.get(opf_path).context("missing OPF")?)?;
    let updated = opf_edits(original, opf_path, &members)?;
    let changed = original != updated;
    for i in 0..archive.len() {
        if archive.by_index_raw(i)?.name() == opf_path {
            opf_index = Some(i);
            break;
        }
    }
    let opf_index = opf_index.context("missing OPF index")?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp =
        tempfile::NamedTempFile::new_in(parent).context("create publication temporary file")?;
    if !changed {
        temp.write_all(&bytes)?;
    } else {
        let mut writer = ZipWriter::new(temp.as_file_mut());
        for i in 0..archive.len() {
            if i == opf_index {
                let file = archive.by_index(i)?;
                let opts = file.options();
                writer.start_file(opf_path, opts)?;
                writer.write_all(updated.as_bytes())?;
            } else {
                writer.raw_copy_file(archive.by_index_raw(i)?)?;
            }
        }
        writer.finish().context("finish publication ZIP")?;
    }
    temp.as_file().sync_all()?;
    temp.persist_noclobber(output)
        .map_err(|e| e.error)
        .context("install new publication EPUB")?;
    Ok(())
}
