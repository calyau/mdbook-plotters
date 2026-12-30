use std::{
    fs,
    io::{Cursor, Read, Write},
    path::Path,
    process::Command,
};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const CONTAINER: &str = r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;
const OPF: &str = r##"<package xmlns="http://www.idpf.org/2007/opf" xmlns:dc="http://purl.org/dc/elements/1.1/"><metadata><dc:language id="epub-creator-0">en</dc:language><dc:creator id="epub-creator-0">Study</dc:creator><meta refines="#epub-creator-0" property="role">aut</meta></metadata><manifest><item id="chapter" href="chapter.xhtml" media-type="application/xhtml+xml" properties="scripted"/><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav mathml"/><item id="img" href="image.png" media-type="image/png"/></manifest><spine><itemref idref="chapter"/></spine></package>"##;
const CHAPTER: &str = r#"<html xmlns="http://www.w3.org/1999/xhtml"><body><math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi></math></body></html>"#;
const NAV: &str = r#"<html xmlns="http://www.w3.org/1999/xhtml"><body>Navigation</body></html>"#;

fn fixture(container: &str, opf: &str, chapter: &str) -> Vec<u8> {
    fixture_named(container, opf, chapter, "chapter.xhtml")
}

fn fixture_named(container: &str, opf: &str, chapter: &str, chapter_name: &str) -> Vec<u8> {
    let chapter_path = format!("OEBPS/{chapter_name}");
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let compressed = stored.compression_method(CompressionMethod::Deflated);
    for (name, bytes, options) in [
        ("mimetype", b"application/epub+zip".as_slice(), stored),
        ("META-INF/container.xml", container.as_bytes(), compressed),
        ("OEBPS/content.opf", opf.as_bytes(), compressed),
        (chapter_path.as_str(), chapter.as_bytes(), compressed),
        ("OEBPS/nav.xhtml", NAV.as_bytes(), compressed),
        ("OEBPS/image.png", &[0, 1, 255, 0, 128], stored),
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn read(bytes: &[u8]) -> Vec<(String, Vec<u8>, CompressionMethod)> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut f = zip.by_index(i).unwrap();
            let name = f.name().to_owned();
            let compression = f.compression();
            let mut data = Vec::new();
            f.read_to_end(&mut data).unwrap();
            (name, data, compression)
        })
        .collect()
}

fn cli(input: &Path, output: &Path) -> bool {
    Command::new(env!("CARGO_BIN_EXE_mdbook-plotters"))
        .arg("finalize-epub")
        .arg(input)
        .arg(output)
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn repairs_only_known_metadata_and_is_byte_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("raw.epub");
    let output = dir.path().join("published.epub");
    let again = dir.path().join("again.epub");
    let raw = fixture(CONTAINER, OPF, CHAPTER);
    fs::write(&input, &raw).unwrap();
    assert!(cli(&input, &output));
    assert_eq!(fs::read(&input).unwrap(), raw);
    let result = fs::read(&output).unwrap();
    let before = read(&raw);
    let after = read(&result);
    assert_eq!(before.len(), after.len());
    for ((name, data, method), (new_name, new_data, new_method)) in before.iter().zip(&after) {
        assert_eq!(name, new_name);
        assert_eq!(method, new_method);
        if name == "OEBPS/content.opf" {
            let expected = OPF
                .replace(
                    "<dc:language id=\"epub-creator-0\"",
                    "<dc:language id=\"epub-language-0\"",
                )
                .replace("properties=\"scripted\"", "properties=\"scripted mathml\"");
            assert_eq!(new_data, expected.as_bytes());
        } else {
            assert_eq!(data, new_data);
        }
    }
    assert_eq!(
        (&after[0].0, &after[0].1, after[0].2),
        (
            &"mimetype".to_owned(),
            &b"application/epub+zip".to_vec(),
            CompressionMethod::Stored
        )
    );
    assert_eq!(&result[28..30], &[0, 0]);
    assert!(cli(&output, &again));
    assert_eq!(fs::read(&again).unwrap(), result);
    assert!(!cli(&input, &input));
    assert!(!cli(&input, &output));
    assert_eq!(fs::read(&output).unwrap(), result);
    assert!(!cli(&input, &dir.path().join("missing/out.epub")));
}

#[test]
fn source_free_and_already_annotated_controls() {
    let dir = tempfile::tempdir().unwrap();
    let no_author = OPF
        .replace("<dc:creator id=\"epub-creator-0\">Study</dc:creator>", "")
        .replace(
            "<meta refines=\"#epub-creator-0\" property=\"role\">aut</meta>",
            "",
        )
        .replace("properties=\"scripted\"", "properties=\"scripted mathml\"");
    let raw = fixture(CONTAINER, &no_author, CHAPTER);
    let input = dir.path().join("raw.epub");
    let output = dir.path().join("out.epub");
    fs::write(&input, &raw).unwrap();
    assert!(cli(&input, &output));
    assert_eq!(fs::read(output).unwrap(), raw);
}

#[test]
fn rejects_malformed_unrecognized_and_escaping_inputs_without_output() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("raw.epub");
    let output = dir.path().join("out.epub");
    let cases = [
        fixture("<broken", OPF, CHAPTER),
        fixture(
            &CONTAINER.replace("OEBPS/content.opf", "../content.opf"),
            OPF,
            CHAPTER,
        ),
        fixture(CONTAINER, "<broken", CHAPTER),
        fixture(CONTAINER, &OPF.replace("epub-creator-0", "other"), CHAPTER),
        fixture(
            CONTAINER,
            &OPF.replace("id=\"img\"", "id=\"chapter\""),
            CHAPTER,
        ),
        fixture(
            CONTAINER,
            &OPF.replace("chapter.xhtml", "../../outside.xhtml"),
            CHAPTER,
        ),
        fixture(
            CONTAINER,
            &OPF.replace("chapter.xhtml", "missing.xhtml"),
            CHAPTER,
        ),
        fixture(CONTAINER, OPF, "<html>"),
        fixture(
            CONTAINER,
            &OPF.replace("<spine>", "<wrong>")
                .replace("</spine>", "</wrong>"),
            CHAPTER,
        ),
    ];
    for raw in cases {
        fs::write(&input, &raw).unwrap();
        assert!(!cli(&input, &output));
        assert!(!output.exists());
        assert_eq!(fs::read(&input).unwrap(), raw);
    }
    // Replace equal-length names in both ZIP headers to create duplicate entries.
    let mut duplicate = fixture(CONTAINER, OPF, CHAPTER);
    let needle = b"nav.xhtml";
    let replacement = b"img.xhtml";
    let positions: Vec<_> = duplicate
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, w)| (w == needle).then_some(i))
        .collect();
    for pos in positions {
        duplicate[pos..pos + needle.len()].copy_from_slice(replacement);
    }
    // Duplicate the existing chapter name instead, preserving byte lengths.
    let needle = b"image.png";
    let replacement = b"img.xhtml";
    let positions: Vec<_> = duplicate
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, w)| (w == needle).then_some(i))
        .collect();
    for pos in positions {
        duplicate[pos..pos + needle.len()].copy_from_slice(replacement);
    }
    fs::write(&input, &duplicate).unwrap();
    assert!(!cli(&input, &output) && !output.exists());
}

#[test]
fn rejects_wrong_container_hierarchy_without_output() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("raw.epub");
    let output = dir.path().join("out.epub");
    let cases = [
        CONTAINER
            .replace("container xmlns", "wrong xmlns")
            .replace("</container>", "</wrong>"),
        CONTAINER
            .replace("<rootfiles>", "<wrong>")
            .replace("</rootfiles>", "</wrong>"),
        CONTAINER.replace("<rootfiles>", "<rootfiles xmlns=\"urn:wrong\">"),
        CONTAINER
            .replace("<rootfile ", "<wrapper><rootfile ")
            .replace("/></rootfiles>", "/></wrapper></rootfiles>"),
        CONTAINER.replace("</container>", "<rootfiles/></container>"),
    ];
    for container in cases {
        let raw = fixture(&container, OPF, CHAPTER);
        fs::write(&input, &raw).unwrap();
        assert!(!cli(&input, &output), "{container}");
        assert!(!output.exists());
        assert_eq!(fs::read(&input).unwrap(), raw);
    }
}

#[test]
fn inserts_mathml_after_source_qualified_name_with_quoted_delimiter() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("raw.epub");
    let output = dir.path().join("out.epub");
    let original = r#"<item id="chapter" href="chapter.xhtml" media-type="application/xhtml+xml" properties="scripted"/>"#;
    for (item, inserted) in [
        (
            r#"<item id="chapter" href="a>b.xhtml" media-type="application/xhtml+xml"/>"#,
            r#"<item properties="mathml" id="chapter" href="a>b.xhtml" media-type="application/xhtml+xml"/>"#,
        ),
        (
            r#"<item id="chapter" href="a>b.xhtml" media-type="application/xhtml+xml"></item>"#,
            r#"<item properties="mathml" id="chapter" href="a>b.xhtml" media-type="application/xhtml+xml"></item>"#,
        ),
        (
            r#"<p:item xmlns:p="http://www.idpf.org/2007/opf" id="chapter" href="a>b.xhtml" media-type="application/xhtml+xml"></p:item>"#,
            r#"<p:item properties="mathml" xmlns:p="http://www.idpf.org/2007/opf" id="chapter" href="a>b.xhtml" media-type="application/xhtml+xml"></p:item>"#,
        ),
    ] {
        let opf = OPF.replace(original, item);
        assert_ne!(opf, OPF);
        let raw = fixture_named(CONTAINER, &opf, CHAPTER, "a>b.xhtml");
        fs::write(&input, &raw).unwrap();
        assert!(cli(&input, &output), "{item}");
        assert_eq!(fs::read(&input).unwrap(), raw);
        let result = fs::read(&output).unwrap();
        let entries = read(&result);
        let actual = &entries
            .iter()
            .find(|e| e.0 == "OEBPS/content.opf")
            .unwrap()
            .1;
        let expected = opf.replace(item, inserted).replace(
            "<dc:language id=\"epub-creator-0\"",
            "<dc:language id=\"epub-language-0\"",
        );
        assert_eq!(actual, expected.as_bytes());
        let before = read(&raw);
        for (old, new) in before.iter().zip(&entries) {
            assert_eq!(old.0, new.0);
            assert_eq!(old.2, new.2);
            if old.0 != "OEBPS/content.opf" {
                assert_eq!(old.1, new.1);
            }
        }
        fs::remove_file(&output).unwrap();
    }
}
