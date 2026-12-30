use crate::{
    assets::read_source,
    figure::{Annotation, Figure, Panel, Reference, digest, padded},
    labels,
    request::Request,
};
use anyhow::{Context, Result, bail};
use mathscribe::{
    CoordinateRange, DataRequest, DataResolver, DisplaySettings, Document, InputSource,
    NumericColumn, OrderedData, TableColumn, ValueRef,
};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

fn numeric_key(value: f64) -> u64 {
    if value == 0.0 { 0 } else { value.to_bits() }
}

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
    source_root: &'a Path,
    base: PathBuf,
    allowed: &'a [PathBuf],
}

// Publication names are logical identities only. Physical reads always use
// read_source and its independently checked book-local paths.
fn publication_name(root: &Path, source_root: &Path, book_name: &str) -> Result<String> {
    let physical = root.join(book_name);
    if let Ok(relative) = physical.strip_prefix(source_root) {
        return Ok(relative
            .to_str()
            .context("publication name must be UTF-8")?
            .replace('\\', "/"));
    }
    Ok(format!("book-root://{book_name}"))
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
        let physical = self.root.join(&name);
        let (id, version) = match physical.strip_prefix(self.source_root) {
            Ok(relative) => (
                relative
                    .to_str()
                    .context("input name must be UTF-8")
                    .map_err(ResolveError)?
                    .replace('\\', "/"),
                "unversioned",
            ),
            Err(_) => (name, "document-data-v1"),
        };
        InputSource::new(&id, version, "json", &bytes).map_err(|e| ResolveError(e.into()))
    }
}

pub(crate) type Variants = HashMap<String, HashMap<String, f64>>;

#[derive(Clone, Copy)]
pub(crate) struct ProjectContext<'a> {
    pub root: &'a Path,
    pub source_root: &'a Path,
    pub chapter_dir: &'a Path,
    pub virtual_name: &'a str,
    pub allowed: &'a [PathBuf],
    pub fence_body: &'a str,
    pub fence_line: usize,
    pub variants: &'a Variants,
}

pub(crate) fn project(r: &Request, context: &ProjectContext<'_>) -> Result<Figure> {
    let ProjectContext {
        root,
        source_root,
        chapter_dir,
        virtual_name,
        allowed,
        fence_body,
        fence_line,
        variants,
    } = *context;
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
                y_ticks: vec![],
                display_values: vec![],
                references: vec![],
                annotations: vec![],
            });
        }
        (logical, digest(&bytes), None)
    } else {
        let (logical, publication_location, text, base) = if let Some(file) = &r.calculation {
            let (logical, bytes) = read_source(root, chapter_dir, file, allowed)
                .with_context(|| format!("calculation {file}"))?;
            let base = root
                .join(&logical)
                .parent()
                .context("document directory")?
                .to_path_buf();
            let publication_location = publication_name(root, source_root, &logical)?;
            (
                logical,
                publication_location,
                String::from_utf8(bytes).context("document must be UTF-8")?,
                base,
            )
        } else {
            (
                virtual_name.to_owned(),
                format!(
                    "inline://{}",
                    publication_name(root, source_root, virtual_name)?
                ),
                r.inline.clone().context("missing inline document")?,
                chapter_dir.to_path_buf(),
            )
        };
        let document = Document::parse(&publication_location, &text).map_err(|error| {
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
            source_root,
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
        let run = if let Some(name) = &r.variant {
            let overrides = variants
                .get(name)
                .with_context(|| format!("unknown variant {name}"))?;
            let values: Vec<_> = overrides.iter().map(|(k, v)| (k.as_str(), *v)).collect();
            run.replay(&values)
                .with_context(|| format!("replay variant {name}"))?
        } else {
            run
        };
        let run = if let Some(precision) = r.precision {
            run.with_display_settings(DisplaySettings::new(precision)?)
        } else {
            run
        };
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
                let equation = p.equation.map(|e| {
                    let column = run.column(&e.expression);
                    let description = column
                        .map(|c| c.description())
                        .filter(|s| !s.is_empty())
                        .unwrap_or(&e.expression);
                    let unit = column
                        .and_then(|c| c.unit())
                        .map_or(String::new(), |u| format!(" ({u})"));
                    format!("{description}{unit}")
                });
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
                let mut references = Vec::new();
                for reference in p.references {
                    let value = run
                        .parameters()
                        .iter()
                        .find(|(name, _)| name == &reference.parameter)
                        .with_context(|| format!("unknown parameter {}", reference.parameter))?
                        .1;
                    let label = if let Some(template) = &reference.label {
                        labels::resolve(template, &run, None, true)?
                    } else {
                        let cell =
                            publication.resolve(ValueRef::Parameter(&reference.parameter))?;
                        let unit = cell.unit().map_or(String::new(), |u| format!(" {u}"));
                        format!("{}: {}{unit}", reference.parameter, cell.text())
                    };
                    references.push(Reference {
                        parameter: reference.parameter.clone(),
                        value,
                        label,
                    });
                }
                let mut annotations = Vec::new();
                for a in p.annotations {
                    let selection = run
                        .selection(&a.selection)
                        .with_context(|| format!("unknown selection {}", a.selection))?;
                    let matched = selection.first().is_some();
                    let highlight = a.highlight.clone().unwrap_or_else(|| "point".into());
                    let default_pair = a.label.is_none() && highlight == "pair" && matched;
                    let mut label = if default_pair {
                        String::new()
                    } else {
                        labels::resolve(
                            a.label.as_deref().unwrap_or("{first}"),
                            &run,
                            Some(&a.selection),
                            matched,
                        )?
                    };
                    let shade = a.shade.is_some();
                    let mut endpoints = Vec::new();
                    let mut status = "no-match";
                    if matched {
                        let annotation = publication.annotation(&a.selection, column, viewport)?;
                        endpoints.push((
                            annotation.point().coordinate() as f64,
                            annotation.point().y(),
                        ));
                        if highlight == "pair" {
                            let table = publication.table(&[TableColumn::Coordinate], None)?;
                            let next = table
                                .rows()
                                .get(annotation.matched().ordered_index() + 1)
                                .context("selected pair has no successor")?
                                .coordinate();
                            let index = full
                                .points()
                                .binary_search_by_key(&next, |v| v.coordinate())
                                .map_err(|_| {
                                    anyhow::anyhow!("selected pair successor has undefined Y")
                                })?;
                            let point = &full.points()[index];
                            endpoints.push((next as f64, point.y()));
                            if shade && endpoints[0].1 != endpoints[1].1 {
                                bail!("row shade requires equal numeric Y");
                            }
                        }
                        let visible = endpoints.iter().all(|(x, _)| {
                            r.range()
                                .is_none_or(|[lo, hi]| *x >= lo as f64 && *x <= hi as f64)
                        });
                        status = if visible { "visible" } else { "clipped" };
                    }
                    if default_pair {
                        label = format!("Coordinates {} and {}", endpoints[0].0, endpoints[1].0);
                    }
                    annotations.push(Annotation {
                        selection: a.selection.clone(),
                        highlight,
                        shade,
                        status: status.into(),
                        endpoints,
                        label,
                    });
                }
                let mut y_ticks: Vec<(f64, String)> = Vec::new();
                if let crate::request::Axis::Labelled(axis) = p.y
                    && let Some(field) = &axis.tick_labels
                {
                    let path = field.strip_prefix("field:").context("invalid tick label")?;
                    let mut labels_by_value: HashMap<u64, String> = HashMap::new();
                    let visible_values: HashSet<_> = visible
                        .points()
                        .iter()
                        .map(|p| numeric_key(p.y()))
                        .collect();
                    for point in full.points() {
                        let label = labels::tick_text(&run, path, point.coordinate())?;
                        let key = numeric_key(point.y());
                        if let Some(previous) = labels_by_value.get(&key) {
                            if previous != &label {
                                bail!("conflicting tick labels at numeric Y {}", point.y());
                            }
                        } else {
                            labels_by_value.insert(key, label.clone());
                            if visible_values.contains(&key) {
                                y_ticks.push((point.y(), label));
                            }
                        }
                    }
                }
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
                    y_ticks,
                    display_values: visible
                        .points()
                        .iter()
                        .map(|v| v.cell().text().to_owned())
                        .collect(),
                    references,
                    annotations,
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
        let lo = p.references.iter().fold(lo, |v, r| v.min(r.value));
        let hi = p.references.iter().fold(hi, |v, r| v.max(r.value));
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
        layout: vec![],
    })
}
