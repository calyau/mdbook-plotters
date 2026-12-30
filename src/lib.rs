//! Local raw scatter figures for the mdBook 0.5.4 HTML preprocessor protocol.
mod assets;
mod figure;
mod markdown;
mod request;
mod style;

use anyhow::{Context, Result, bail};
use assets::{Asset, safe_component};
use figure::{Figure, digest};
use mdbook_preprocessor::{
    PreprocessorContext,
    book::{Book, BookItem},
    parse_input,
};
use request::Request;
use serde::Deserialize;
use std::{
    collections::HashMap,
    io::Read,
    path::{Component, Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Config {
    #[serde(default = "default_assets")]
    assets: String,
    #[serde(default)]
    allow_source_writes: bool,
    #[serde(default)]
    data_dirs: Vec<String>,
    #[serde(rename = "command")]
    _command: Option<String>,
    #[serde(rename = "before")]
    _before: Option<Vec<String>>,
    #[serde(rename = "after")]
    _after: Option<Vec<String>>,
    #[serde(rename = "renderers")]
    _renderers: Option<Vec<String>>,
}

fn default_assets() -> String {
    "plotters-assets".into()
}

struct Replacement {
    chapter: PathBuf,
    range: std::ops::Range<usize>,
    text: String,
}

fn escape(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '&' => "&amp;".into(),
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '"' => "&quot;".into(),
            '\'' => "&#39;".into(),
            '{' => "&#123;".into(),
            '}' => "&#125;".into(),
            '\n' => "&#10;".into(),
            '\r' => "&#13;".into(),
            _ => c.to_string(),
        })
        .collect()
}

fn link_from(chapter: &Path, asset: &Path) -> Result<String> {
    fn parts(p: &Path) -> Result<Vec<String>> {
        p.components()
            .map(|c| match c {
                Component::Normal(v) => v.to_str().map(str::to_owned).context("non-UTF-8 path"),
                _ => bail!("invalid book-relative path"),
            })
            .collect()
    }
    let from = parts(chapter.parent().unwrap_or(Path::new("")))?;
    let to = parts(asset)?;
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut out = vec!["..".to_owned(); from.len() - common];
    out.extend(to[common..].iter().cloned());
    Ok(out.join("/"))
}

fn html(r: &Request, f: &Figure, svg: &str, data: &str) -> String {
    let caption = r.caption.as_deref().unwrap_or("Scatter plot");
    let alt = r
        .alt
        .as_deref()
        .unwrap_or("Scatter plot; complete coordinates follow in the table.");
    let mut out = format!(
        "\n\n<figure>\n<img src=\"{}\" alt=\"{}\">\n<figcaption>{}</figcaption>\n</figure>\n<p><a href=\"{}\">Open full-size plot (SVG)</a> · <a href=\"{}\">Download plotted data (JSON)</a></p>\n<details><summary>Plotted coordinates</summary>\n<table><thead><tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th></tr></thead><tbody>\n",
        escape(svg),
        escape(alt),
        escape(caption),
        escape(svg),
        escape(data),
        escape(&f.x_label),
        escape(&f.y_label)
    );
    for (x, y) in &f.points {
        out.push_str(&format!("<tr><td>{x}</td><td>{y}</td></tr>\n"));
    }
    out.push_str("</tbody></table>\n</details>\n\n");
    out
}

fn asset_digest(r: &Request, data: &[u8], style: &style::Style) -> Result<String> {
    let mut identity = serde_json::to_vec(r)?;
    identity.extend_from_slice(data);
    identity.extend_from_slice(&serde_json::to_vec(style)?);
    identity
        .extend_from_slice(b"mdbook-plotters-0.1.0;plotters-0.3.7;mathscribe-0.1.0;svg;layout-v6");
    Ok(digest(&identity))
}

/// Transform a host input stream into a book after all assets have been installed.
///
/// # Errors
/// Returns an error for incompatible protocol, invalid configuration, figure data,
/// source paths or asset conflicts, and I/O failures.
pub fn run(reader: impl Read) -> Result<Book> {
    let (ctx, book) = parse_input(reader)?;
    process(&ctx, book)
}

fn process(ctx: &PreprocessorContext, mut book: Book) -> Result<Book> {
    if ctx.mdbook_version != "0.5.4" || ctx.renderer != "html" {
        bail!("requires mdBook 0.5.4 HTML renderer");
    }
    let config: Config = ctx
        .config
        .get("preprocessor.plotters")?
        .unwrap_or_else(|| Config {
            assets: default_assets(),
            allow_source_writes: false,
            data_dirs: vec![],
            _command: None,
            _before: None,
            _after: None,
            _renderers: None,
        });
    if !safe_component(&config.assets) {
        bail!("assets must be a single safe directory component");
    }
    let root = ctx.root.canonicalize().context("book root")?;
    let src = root
        .join(&ctx.config.book.src)
        .canonicalize()
        .context("book source root")?;
    if !src.starts_with(&root) {
        bail!("book source must be within book root");
    }
    let mut allowed = vec![src.clone()];
    for d in &config.data_dirs {
        let p = root
            .join(assets::relative(d)?)
            .canonicalize()
            .context("invalid data-dirs entry")?;
        if !p.starts_with(&root) || !p.is_dir() {
            bail!("data-dirs must be book-local directories");
        }
        allowed.push(p);
    }
    // Each replacement range belongs to exactly one rendered chapter.
    let mut paths = HashMap::new();
    for item in book.iter() {
        if let BookItem::Chapter(chapter) = item
            && let Some(path) = &chapter.path
            && let Some(previous) = paths.insert(path, &chapter.name)
        {
            bail!(
                "duplicate rendered chapter path {} for chapters {} and {}",
                path.display(),
                previous,
                chapter.name
            );
        }
    }
    let style = style::Style::default();
    let mut replacements = Vec::new();
    let mut outputs: Vec<Asset> = Vec::new();
    for item in book.iter() {
        let BookItem::Chapter(chapter) = item else {
            continue;
        };
        let fs = markdown::fences(&chapter.content)
            .with_context(|| format!("chapter {}", chapter.name))?;
        for fence in fs {
            let prepare = || -> Result<(Asset, String)> {
                if !config.allow_source_writes {
                    bail!("generated assets require allow-source-writes = true");
                }
                let source_path = chapter
                    .source_path
                    .as_ref()
                    .context("missing chapter source_path")?;
                let rendered = chapter.path.as_ref().context("missing chapter path")?;
                validate_chapter_path(source_path)?;
                validate_chapter_path(rendered)?;
                let chapter_dir = source_path.parent().unwrap_or(Path::new(""));
                let r = Request::parse(&fence.body)?;
                let (logical, bytes) =
                    assets::read_source(&root, &src.join(chapter_dir), &r.source, &allowed)
                        .with_context(|| format!("source {}", r.source))?;
                let f = Figure::read(&r, &logical, &bytes)?;
                let svg = f.svg(&style)?;
                let data = serde_json::to_vec_pretty(&f)?;
                let stem = format!("scatter-{}", asset_digest(&r, &data, &style)?);
                let rel_dir = chapter_dir.join(&config.assets);
                let asset = Asset {
                    dir: src.join(&rel_dir),
                    stem: stem.clone(),
                    svg: svg.into_bytes(),
                    data,
                };
                let svg_link = link_from(rendered, &rel_dir.join(format!("{stem}.svg")))?;
                let data_link = link_from(rendered, &rel_dir.join(format!("{stem}.json")))?;
                Ok((asset, html(&r, &f, &svg_link, &data_link)))
            };
            let (asset, text) = prepare()
                .with_context(|| format!("chapter {}, line {}", chapter.name, fence.line))?;
            replacements.push(Replacement {
                chapter: chapter.path.clone().context("missing chapter path")?,
                range: fence.range,
                text,
            });
            outputs.push(asset);
        }
    }
    // Validate every destination before creating any file.
    for asset in &outputs {
        asset.validate(&src)?;
    }
    for asset in &outputs {
        asset.install(&src)?;
    }
    book.for_each_mut(|item| {
        let BookItem::Chapter(ch) = item else { return };
        for replacement in replacements
            .iter()
            .rev()
            .filter(|r| Some(&r.chapter) == ch.path.as_ref())
        {
            ch.content
                .replace_range(replacement.range.clone(), &replacement.text);
        }
    });
    Ok(book)
}

fn validate_chapter_path(path: &Path) -> Result<()> {
    if path.as_os_str().is_empty()
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        bail!("chapter path must be book-relative without traversal");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escapes_all_html_and_directives() {
        assert_eq!(
            escape("<&\"'{{#include x}}"),
            "&lt;&amp;&quot;&#39;&#123;&#123;#include x&#125;&#125;"
        );
    }
    #[test]
    fn links_follow_rendered_chapter() {
        assert_eq!(
            link_from(Path::new("a/index.md"), Path::new("a/plots/a.svg")).unwrap(),
            "plots/a.svg"
        );
        assert_eq!(
            link_from(Path::new("a/b.md"), Path::new("plots/a.svg")).unwrap(),
            "../plots/a.svg"
        );
    }
}

#[cfg(test)]
mod style_tests {
    use super::*;

    #[test]
    fn resolved_style_controls_drawing_and_identity_without_changing_data() {
        let request = Request::parse(
            "source='data.json'\nrecords='series'\ntype='scatter'\nx='partial'\ny='deviation_cents'\n",
        ).unwrap();
        let bytes = include_bytes!("../examples/raw-scatter/src/study/data/c2.json");
        let figure = Figure::read(&request, "src/data.json", bytes).unwrap();
        let data = serde_json::to_vec(&figure).unwrap();
        let default = style::Style::default();
        let svg = figure.svg(&default).unwrap();
        let identity = asset_digest(&request, &data, &default).unwrap();
        let mut palette = default.clone();
        palette.point = [160, 20, 30];
        let mut typography = default.clone();
        typography.font = "Helvetica, sans-serif";
        let mut layout = default.clone();
        layout.width += 40;
        let mut weight = default.clone();
        weight.zero_width += 1;
        for style in [palette, typography, layout, weight] {
            assert_ne!(figure.svg(&style).unwrap(), svg);
            assert_ne!(asset_digest(&request, &data, &style).unwrap(), identity);
            assert_eq!(serde_json::to_vec(&figure).unwrap(), data);
        }
    }
}
