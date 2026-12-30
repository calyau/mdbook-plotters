use crate::{
    assets::read_source,
    figure::{Figure, Panel, digest, padded},
    request::Request,
};
use anyhow::{Context, Result, bail};
use mathscribe::{
    CoordinateRange, DataRequest, DataResolver, Document, InputSource, NumericColumn, OrderedData,
};
use std::path::{Path, PathBuf};

#[derive(Debug)]
struct ResolveError(anyhow::Error);

impl std::fmt::Display for ResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:#}", self.0)
    }
}
impl std::error::Error for ResolveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.0.as_ref())
    }
}

struct Resolver<'a> {
    root: &'a Path,
    base: PathBuf,
    allowed: &'a [PathBuf],
}

impl DataResolver for Resolver<'_> {
    type Error = ResolveError;

    fn resolve(&mut self, request: &DataRequest) -> Result<InputSource, Self::Error> {
        let (name, bytes) = read_source(
            self.root,
            &self.base,
            request.source_reference(),
            self.allowed,
        )
        .map_err(ResolveError)?;
        InputSource::new(&name, "document-data-v1", "json", &bytes)
            .map_err(|e| ResolveError(e.into()))
    }
}

pub(crate) fn project(
    r: &Request,
    root: &Path,
    chapter_dir: &Path,
    virtual_name: &str,
    allowed: &[PathBuf],
    fence_body: &str,
    fence_line: usize,
) -> Result<Figure> {
    let mut panels = Vec::new();
    let (source, sha256, run_identity) = if let Some(source) = &r.source {
        let (logical, bytes) = read_source(root, chapter_dir, source, allowed)
            .with_context(|| format!("source {source}"))?;
        let x = r.x.as_ref().context("missing x")?;
        let key = r.order_by.as_deref().unwrap_or(x.field());
        let input = InputSource::new(&logical, "raw-v1", "json", &bytes)?;
        let data = OrderedData::from_json(
            input,
            r.records.as_deref().context("missing records")?,
            key,
            None,
        )
        .with_context(|| format!("ordering key {key} must be a unique integer"))?;
        if data.is_empty() {
            bail!("raw series is empty");
        }
        for p in r.panels()? {
            let points = data
                .rows()
                .iter()
                .map(|row| Ok((row.number(x.field())?, row.number(p.y.field())?)))
                .collect::<Result<Vec<_>, mathscribe::DataError>>()
                .with_context(|| {
                    format!("invalid coordinates for {} and {}", x.field(), p.y.field())
                })?;
            panels.push(Panel {
                title: p.title.into(),
                kind: p.kind.into(),
                domain: points.iter().map(|p| p.0).collect(),
                points,
                bounds: [0.; 4],
                x_label: x.label().into(),
                y_label: p.y.label().into(),
                mathml: None,
                equation: None,
                x_ticks: None,
            });
        }
        (logical, digest(&bytes), None)
    } else {
        let (logical, text, base) = if let Some(file) = &r.calculation {
            let (logical, bytes) = read_source(root, chapter_dir, file, allowed)
                .with_context(|| format!("calculation {file}"))?;
            let base = root
                .join(&logical)
                .parent()
                .context("document directory")?
                .to_path_buf();
            (
                logical,
                String::from_utf8(bytes).context("document must be UTF-8")?,
                base,
            )
        } else {
            (
                virtual_name.to_owned(),
                r.inline.clone().context("missing inline document")?,
                chapter_dir.to_path_buf(),
            )
        };
        let document = Document::parse(&logical, &text).map_err(|error| {
            let offset = match &error {
                mathscribe::DocumentError::Expression { span, .. } => Some(span.start),
                mathscribe::DocumentError::Schema(_) => toml::from_str::<toml::Value>(&text)
                    .err()
                    .and_then(|e| e.span())
                    .map(|s| s.start),
                _ => None,
            };
            let location = if r.inline.is_some() {
                offset
                    .and_then(|offset| {
                        let start = fence_body.find(&text)?;
                        let prefix = fence_body.get(..start + offset)?;
                        Some(fence_line + 1 + prefix.bytes().filter(|b| *b == b'\n').count())
                    })
                    .map(|line| format!("inline document at chapter line {line}"))
            } else {
                None
            };
            anyhow::Error::new(error)
                .context(location.unwrap_or_else(|| "parse calculation document".into()))
        })?;
        let mut resolver = Resolver {
            root,
            base,
            allowed,
        };
        // The public schema distinguishes generated domains from external data.
        // Parsing has already validated that exactly one input is present.
        let schema: toml::Value = toml::from_str(&text).context("inspect document input")?;
        let run = if schema.get("domain").is_some() {
            document.evaluate_generated(&[])
        } else {
            document.evaluate(&mut resolver, &[])
        }
        .context("evaluate calculation document")?;
        let publication = run.publication();
        for (i, p) in r.panels()?.iter().enumerate() {
            let project_panel = || -> Result<Panel> {
                let field = p.y.field();
                let column = if let Some(path) = field.strip_prefix("field:") {
                    NumericColumn::Field(path)
                } else {
                    NumericColumn::Column(field.strip_prefix("column:").context("invalid column")?)
                };
                let full = publication.series(column, None)?;
                let viewport = r
                    .range()
                    .map(|[a, b]| CoordinateRange::new(a, b))
                    .transpose()?;
                let visible = publication.series(column, viewport)?;
                if visible.points().is_empty() {
                    bail!("empty viewport, valid domain {:?}", full.domain());
                }
                let mathml = p
                    .equation
                    .map(|e| {
                        publication
                            .equation(&e.expression)
                            .map(|m| m.mathml().to_owned())
                    })
                    .transpose()?;
                let equation = p
                    .equation
                    .map(|e| format!("Definition of {}", e.expression));
                let x_label = match &r.x {
                    Some(x) if !x.label().is_empty() => x.label().to_owned(),
                    _ => "Coordinate".into(),
                };
                let name = field.split_once(':').map_or(field, |(_, s)| s);
                let description = field
                    .strip_prefix("column:")
                    .and_then(|n| run.column(n))
                    .map(|c| c.description())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(name);
                let unit = full.points().first().and_then(|p| p.cell().unit());
                let default_label = unit.map_or_else(
                    || description.to_owned(),
                    |u| format!("{description} ({u})"),
                );
                let y_label = match p.y {
                    crate::request::Axis::Labelled(a) => a.label.clone().unwrap_or(default_label),
                    _ => default_label,
                };
                Ok(Panel {
                    title: p.title.into(),
                    kind: p.kind.into(),
                    points: visible
                        .points()
                        .iter()
                        .map(|v| (v.coordinate() as f64, v.y()))
                        .collect(),
                    domain: full.domain().iter().map(|&v| v as f64).collect(),
                    bounds: [0.; 4],
                    x_label,
                    y_label,
                    mathml,
                    equation,
                    x_ticks: r.range().zip(r.tick_step()).map(|([lo, hi], step)| {
                        let count = (hi as i128 - lo as i128) / step as i128 + 1;
                        (0..count)
                            .map(|i| (lo as i128 + i * step as i128) as f64)
                            .collect()
                    }),
                })
            };
            panels.push(
                project_panel().with_context(|| format!("panel {} y {}", i + 1, p.y.field()))?,
            );
        }
        (
            logical,
            digest(text.as_bytes()),
            Some(run.provenance().identity().to_owned()),
        )
    };
    let xlo = panels
        .iter()
        .flat_map(|p| p.points.iter().map(|v| v.0))
        .fold(f64::INFINITY, f64::min);
    let xhi = panels
        .iter()
        .flat_map(|p| p.points.iter().map(|v| v.0))
        .fold(f64::NEG_INFINITY, f64::max);
    let (xl, xh) = if let Some([a, b]) = r.range() {
        if a == b {
            padded(a as f64, b as f64)?
        } else {
            (a as f64, b as f64)
        }
    } else if xlo == xhi && r.source.is_some() && r.order_by.is_none() {
        (xlo - 1., xhi + 1.)
    } else {
        padded(xlo, xhi)?
    };
    for p in &mut panels {
        let lo = p.points.iter().map(|v| v.1).fold(f64::INFINITY, f64::min);
        let hi = p
            .points
            .iter()
            .map(|v| v.1)
            .fold(f64::NEG_INFINITY, f64::max);
        let (yl, yh) = padded(lo, hi)?;
        p.bounds = [xl, xh, yl, yh];
    }
    let points = if r.source.is_some() && r.order_by.is_none() {
        panels[0]
            .points
            .iter()
            .map(|&(x, y)| (x as i64, y))
            .collect()
    } else {
        Vec::new()
    };
    let bounds = panels[0].bounds;
    Ok(Figure {
        points,
        bounds,
        source,
        sha256,
        panels,
        run_identity,
    })
}
