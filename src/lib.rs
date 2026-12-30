//! Local scientific figures and EPUB publication for mdBook 0.5.4.
mod assets;
mod computed;
mod figure;
mod labels;
mod layout;
mod markdown;
mod publication;
mod request;
pub use publication::finalize_epub;
mod equation;
mod raster;
mod style;
mod typography;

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
    default_theme: Option<String>,
    theme_file: Option<String>,
    #[serde(default)]
    variants: HashMap<String, HashMap<String, serde_json::Number>>,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Edition {
    Html,
    Epub,
}

impl Edition {
    fn parse(name: &str) -> Result<Self> {
        match name {
            "html" => Ok(Self::Html),
            "epub" => Ok(Self::Epub),
            _ => bail!("requires mdBook 0.5.4 HTML or EPUB renderer"),
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Epub => "epub",
        }
    }
}

fn reader_markup(
    r: &Request,
    f: &Figure,
    image: &str,
    data: &str,
    edition: Edition,
) -> Result<String> {
    let caption = r.caption.as_deref().unwrap_or("Scientific figure");
    let alt = r
        .alt
        .as_deref()
        .unwrap_or("Scientific plot; plotted coordinates follow.");
    let mut out = String::from("\n\n<div class=\"plotters-figure\">\n");
    if edition == Edition::Html {
        out.push_str("<style>.plotters-figure figure{margin:0 0 1rem}.plotters-figure img{width:100%;height:auto}.plotters-figure math{display:block;margin:1rem 0}.plotters-figure details{margin:.8rem 0}.plotters-figure section{margin:1.2rem 0}@media(max-width:600px){.plotters-figure{margin-inline:-.65rem}}@media print{.plotters-figure figure{break-inside:avoid}.plotters-figure .interactive{display:none}.plotters-figure details{display:block}.plotters-figure details::details-content{content-visibility:visible;display:block}.plotters-figure table{break-inside:auto}.plotters-figure tr{break-inside:avoid}}</style>\n");
    }
    out.push_str(&format!(
        "<figure>\n<img src=\"{}\" alt=\"{}\" />\n<figcaption>{}</figcaption>\n</figure>\n",
        escape(image),
        escape(alt),
        escape(caption)
    ));
    if edition == Edition::Html {
        out.push_str(&format!("<p class=\"interactive\"><a href=\"{}\">Open full-size plot (SVG)</a> · <a href=\"{}\">Download plotted data (JSON)</a></p>\n", escape(image), escape(data)));
        out.push_str(&format!("<details class=\"interactive\"><summary>Figure provenance</summary><p>Source {} · SHA-256 {}</p>", escape(&f.source), escape(&f.sha256)));
        if let Some(run) = &f.run_identity {
            out.push_str(&format!("<p>Calculation run {}</p>", escape(run)));
        }
        out.push_str("</details>\n");
    }
    for p in &f.panels {
        out.push_str(&format!("<section><h3>{}</h3>\n", escape(&p.title)));
        if let Some(mathml) = &p.mathml {
            let readable = equation::readable(mathml).context("published equation alternative")?;
            out.push_str(&format!(
                "<p>{}</p>\n",
                escape(p.equation.as_deref().unwrap_or("Equation"))
            ));
            if edition == Edition::Html {
                out.push_str(&format!("{}\n<details><summary>Equation in words and symbols</summary><p>{}</p></details>\n", mathml, escape(&readable)));
            } else {
                out.push_str(&format!("<div aria-hidden=\"true\">{}</div>\n<p>Equation in words and symbols: {}</p>\n", mathml, escape(&readable)));
            }
        }
        let first = p.points.iter().map(|v| v.0).fold(f64::INFINITY, f64::min);
        let last = p
            .points
            .iter()
            .map(|v| v.0)
            .fold(f64::NEG_INFINITY, f64::max);
        let lo = p.domain.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = p.domain.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if edition == Edition::Html {
            out.push_str("<details><summary>Plotted coordinates</summary>\n");
        } else {
            out.push_str("<h4>Plotted coordinates</h4>\n");
        }
        out.push_str(&format!(
            "<p>Plotted range {first}–{last}. Complete valid domain {lo}–{hi} ({} values).</p>\n",
            p.domain.len()
        ));
        if edition == Edition::Html {
            out.push_str(&format!("<table><thead><tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th></tr></thead><tbody>\n", escape(&p.x_label), escape(&p.y_label)));
        } else {
            out.push_str(&format!(
                "<table><thead><tr><th scope=\"col\">{} / {}</th></tr></thead><tbody>\n",
                escape(&p.x_label),
                escape(&p.y_label)
            ));
        }
        if r.source.is_none() && p.display_values.len() != p.points.len() {
            bail!(
                "computed table values must match plotted points for panel {}",
                p.title
            );
        }
        for (i, (x, y)) in p.points.iter().enumerate() {
            let value = if r.source.is_some() {
                y.to_string()
            } else {
                p.display_values[i].clone()
            };
            if edition == Edition::Html {
                out.push_str(&format!(
                    "<tr><td>{x}</td><td>{}</td></tr>\n",
                    escape(&value)
                ));
            } else {
                out.push_str(&format!("<tr><td>{x}<br />{}", escape(&value)));
                if value != y.to_string() {
                    out.push_str(&format!("<br />Full precision: {y}"));
                }
                out.push_str("</td></tr>\n");
            }
        }
        out.push_str("</tbody></table>\n");
        if edition == Edition::Html {
            out.push_str("</details>\n");
        }
        for reference in &p.references {
            out.push_str(&format!(
                "<p>Dashed reference · {}</p>",
                escape(&reference.label)
            ));
        }
        for a in &p.annotations {
            let label = escape(a.label.trim());
            let pair = a.highlight == "pair" && a.endpoints.len() == 2;
            match a.status.as_str() {
                "clipped" => {
                    let coordinates = a
                        .endpoints
                        .iter()
                        .map(|(x, _)| x.to_string())
                        .collect::<Vec<_>>()
                        .join(" and ");
                    if pair {
                        out.push_str(&format!("<p>{label}. Outside the plotted range.</p>"));
                    } else {
                        out.push_str(&format!(
                            "<p>{label}. Outside the plotted range. Coordinates {coordinates}.</p>"
                        ));
                    }
                }
                "no-match" => out.push_str(&format!("<p>No matching result. {label}</p>")),
                _ => out.push_str(&format!("<p>{label}</p>")),
            }
            if pair {
                if edition == Edition::Html {
                    out.push_str("<details><summary>Selected pair (full precision)</summary>\n");
                } else {
                    out.push_str("<h4>Selected pair (full precision)</h4>\n");
                }
                if edition == Edition::Html {
                    out.push_str(&format!("<table><thead><tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th></tr></thead><tbody>\n", escape(&p.x_label), escape(&p.y_label)));
                } else {
                    out.push_str(&format!(
                        "<table><thead><tr><th scope=\"col\">{} / {}</th></tr></thead><tbody>\n",
                        escape(&p.x_label),
                        escape(&p.y_label)
                    ));
                }
                for (x, y) in &a.endpoints {
                    if edition == Edition::Html {
                        out.push_str(&format!("<tr><td>{x}</td><td>{y}</td></tr>\n"));
                    } else {
                        out.push_str(&format!("<tr><td>{x}<br />{y}</td></tr>\n"));
                    }
                }
                out.push_str("</tbody></table>\n");
                if edition == Edition::Html {
                    out.push_str("</details>\n");
                }
            }
        }
        out.push_str("</section>\n");
    }
    out.push_str("</div>");
    out.push('\n');
    Ok(out)
}

fn asset_digest(r: &Request, data: &[u8], style: &style::Style) -> Result<String> {
    let mut identity = serde_json::to_vec(r)?;
    identity.extend_from_slice(data);
    identity.extend_from_slice(&serde_json::to_vec(style)?);
    identity.extend_from_slice(
        b"mdbook-plotters-0.1.0;plotters-0.3.7;mathscribe-0.1.0;resvg-0.46.0;measured-v3",
    );
    Ok(digest(&identity))
}

fn render(f: &Figure, style: &style::Style, layout: &[layout::PanelLayout]) -> Result<String> {
    let height: u32 = layout.iter().map(|p| p.height).sum();
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{height}\" viewBox=\"0 0 {} {height}\">\n",
        style.width, style.width
    );
    let mut y = 0;
    for (i, (p, geometry)) in f.panels.iter().zip(layout).enumerate() {
        let mut panel_style = style.clone();
        panel_style.point = style.series[i % style.series.len()];
        let child = p.svg_layout(&panel_style, geometry)?;
        let child = child
            .trim()
            .replacen("<svg ", &format!("<svg x=\"0\" y=\"{}\" ", y), 1);
        let heading = format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"{}\" fill=\"rgb({},{},{})\">{}</text>",
            geometry.heading_origin.0,
            geometry.heading_origin.1,
            escape(&style.font),
            style.heading_font_size,
            style.ink[0],
            style.ink[1],
            style.ink[2],
            escape(&p.title)
        );
        // Plotters emits its opaque background first. Paint the heading over
        // that rectangle, in the top margin above the plot area.
        let background = child.find("<rect ").context("missing panel background")?;
        let end = background
            + child[background..]
                .find("/>")
                .context("invalid panel background")?
            + 2;
        svg.push_str(&child[..end]);
        svg.push_str(&heading);
        svg.push_str(&child[end..]);
        svg.push('\n');
        y += geometry.height;
    }
    svg.push_str("</svg>");
    Ok(svg)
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
    if ctx.mdbook_version != "0.5.4" {
        bail!("requires mdBook 0.5.4");
    }
    let edition = Edition::parse(&ctx.renderer)?;
    let config: Config = ctx
        .config
        .get("preprocessor.plotters")?
        .unwrap_or_else(|| Config {
            assets: default_assets(),
            allow_source_writes: false,
            data_dirs: vec![],
            default_theme: None,
            theme_file: None,
            variants: HashMap::new(),
            _command: None,
            _before: None,
            _after: None,
            _renderers: None,
        });
    let variants = config
        .variants
        .iter()
        .map(|(name, values)| {
            let values = values
                .iter()
                .map(|(parameter, value)| {
                    Ok((
                        parameter.clone(),
                        value
                            .as_f64()
                            .filter(|v| v.is_finite())
                            .context("variant overrides must be finite numbers")?,
                    ))
                })
                .collect::<Result<HashMap<_, _>>>()?;
            Ok((name.clone(), values))
        })
        .collect::<Result<HashMap<_, _>>>()?;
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
    let mut themes = style::Themes::new(
        &root,
        config.theme_file.as_deref(),
        config.default_theme.as_deref(),
    )?;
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

    let mut replacements = Vec::new();
    let mut outputs: Vec<Asset> = Vec::new();
    for item in book.iter() {
        let BookItem::Chapter(chapter) = item else {
            continue;
        };
        let fs = markdown::fences(&chapter.content)
            .with_context(|| format!("chapter {}", chapter.name))?;
        for fence in fs {
            let mut prepare = || -> Result<(Asset, String)> {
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
                let virtual_name = format!(
                    "{}/{}-fence-{}.toml",
                    src.join(chapter_dir).strip_prefix(&root)?.to_string_lossy(),
                    source_path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("chapter"),
                    fence.line
                );
                let mut f = computed::project(
                    &r,
                    &computed::ProjectContext {
                        root: &root,
                        source_root: &src,
                        chapter_dir: &src.join(chapter_dir),
                        virtual_name: &virtual_name,
                        allowed: &allowed,
                        fence_body: &fence.body,
                        fence_line: fence.line,
                        variants: &variants,
                    },
                )?;
                for panel in &f.panels {
                    for annotation in &panel.annotations {
                        if annotation.status == "clipped" {
                            eprintln!(
                                "chapter {}, line {}, panel {}, selection {} clipped",
                                chapter.name, fence.line, panel.title, annotation.selection
                            );
                        }
                    }
                }
                let style = themes.resolve(r.theme.as_deref())?;
                f.layout = layout::measure(&f.panels, &style)?;
                let svg = style.face.outline_svg(&render(&f, &style, &f.layout)?)?;
                let data = serde_json::to_vec_pretty(&f)?;
                let png = match edition {
                    Edition::Html => None,
                    Edition::Epub => Some(raster::png(
                        &svg,
                        style.width,
                        f.layout.iter().map(|p| p.height).sum(),
                        style.png_scale,
                    )?),
                };
                let stem = format!(
                    "scatter-{}-{}",
                    edition.name(),
                    asset_digest(&r, &data, &style)?
                );
                let rel_dir = chapter_dir.join(&config.assets);
                let asset = Asset {
                    dir: src.join(&rel_dir),
                    stem: stem.clone(),
                    svg: svg.into_bytes(),
                    data,
                    png,
                };
                let svg_link = link_from(rendered, &rel_dir.join(format!("{stem}.svg")))?;
                let data_link = link_from(rendered, &rel_dir.join(format!("{stem}.json")))?;
                let image_link = match edition {
                    Edition::Html => svg_link,
                    Edition::Epub => link_from(rendered, &rel_dir.join(format!("{stem}.png")))?,
                };
                Ok((
                    asset,
                    reader_markup(&r, &f, &image_link, &data_link, edition)?,
                ))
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
    fn resolved_style_changes_drawing_and_identity() {
        let request =
            Request::parse("source='data.json'\nrecords=''\ntype='line-points'\nx='x'\ny='y'\n")
                .unwrap();
        let panel = figure::Panel {
            title: "Plot".into(),
            kind: "line-points".into(),
            points: vec![(1., -1.), (2., 1.)],
            domain: vec![1., 2.],
            bounds: [0., 3., -2., 2.],
            x_label: "X".into(),
            y_label: "Y".into(),
            mathml: None,
            equation: None,
            x_ticks: None,
            y_ticks: vec![],
            display_values: vec![],
            references: vec![],
            annotations: vec![],
        };
        let data = serde_json::to_vec(&panel).unwrap();
        let default = style::Style::default();
        let svg = panel.svg(&default).unwrap();
        let identity = asset_digest(&request, &data, &default).unwrap();
        let mut palette = default.clone();
        palette.point = [160, 20, 30];
        let mut typography = default.clone();
        typography.font = "Another face".into();
        let mut layout = default.clone();
        layout.width += 40;
        let mut weight = default.clone();
        weight.zero_width += 1;
        for style in [palette, typography, layout, weight] {
            assert_ne!(panel.svg(&style).unwrap(), svg);
            assert_ne!(asset_digest(&request, &data, &style).unwrap(), identity);
            assert_eq!(serde_json::to_vec(&panel).unwrap(), data);
        }
    }
}
