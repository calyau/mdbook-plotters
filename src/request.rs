use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

// Bound layout work and SVG size for untrusted author input.
pub(crate) const MAX_PANELS: usize = 16;
pub(crate) const MAX_TICKS: i128 = 512;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Request {
    pub source: Option<String>,
    pub inline: Option<String>,
    pub calculation: Option<String>,
    pub theme: Option<String>,
    pub precision: Option<u8>,
    pub variant: Option<String>,
    #[serde(rename = "reference")]
    pub references: Option<Vec<Reference>>,
    #[serde(rename = "annotate")]
    pub annotations: Option<Vec<Annotation>>,
    pub records: Option<String>,
    pub order_by: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub x: Option<Axis>,
    pub y: Option<Axis>,
    pub equation: Option<Equation>,
    pub layout: Option<String>,
    pub panel: Option<Vec<Panel>>,
    pub caption: Option<String>,
    pub alt: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Panel {
    pub title: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub y: Axis,
    pub equation: Option<Equation>,
    #[serde(rename = "reference")]
    pub references: Option<Vec<Reference>>,
    #[serde(rename = "annotate")]
    pub annotations: Option<Vec<Annotation>>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Reference {
    pub parameter: String,
    pub label: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Annotation {
    pub selection: String,
    pub label: Option<String>,
    pub highlight: Option<String>,
    pub shade: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Equation {
    pub expression: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub(crate) enum Axis {
    Field(String),
    Labelled(Labelled),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Labelled {
    pub field: Option<String>,
    pub value: Option<String>,
    pub label: Option<String>,
    pub range: Option<[i64; 2]>,
    pub tick_step: Option<i64>,
    pub tick_labels: Option<String>,
}

impl Axis {
    pub fn field(&self) -> &str {
        match self {
            Self::Field(s) => s,
            Self::Labelled(a) => a.field.as_deref().or(a.value.as_deref()).unwrap_or(""),
        }
    }
    pub fn label(&self) -> &str {
        match self {
            Self::Field(s) => s,
            Self::Labelled(a) => a.label.as_deref().unwrap_or_else(|| self.field()),
        }
    }
}

pub(crate) struct PanelRef<'a> {
    pub title: &'a str,
    pub kind: &'a str,
    pub y: &'a Axis,
    pub equation: Option<&'a Equation>,
    pub references: &'a [Reference],
    pub annotations: &'a [Annotation],
}

impl Request {
    pub fn parse(text: &str) -> Result<Self> {
        let r: Self = toml::from_str(text).context("invalid plotters TOML")?;
        if [
            r.source.is_some(),
            r.inline.is_some(),
            r.calculation.is_some(),
        ]
        .into_iter()
        .filter(|x| *x)
        .count()
            != 1
        {
            bail!("require exactly one source, inline or calculation");
        }
        if r.source.is_some() {
            if r.records.is_none()
                || r.x.is_none()
                || r.panel.is_some()
                || r.layout.is_some()
                || r.equation.is_some()
                || r.precision.is_some()
                || r.variant.is_some()
                || r.references.is_some()
                || r.annotations.is_some()
            {
                bail!("raw source requires records, x and a single plot without equation");
            }
        } else if r.records.is_some() || r.order_by.is_some() {
            bail!("computed plots cannot specify records or order-by");
        }
        if let Some(panels) = &r.panel {
            if r.layout.as_deref() != Some("vertical")
                || r.kind.is_some()
                || r.y.is_some()
                || r.equation.is_some()
                || r.references.is_some()
                || r.annotations.is_some()
                || panels.is_empty()
                || panels.len() > MAX_PANELS
            {
                bail!(
                    "vertical layout requires 1 to {MAX_PANELS} panels and no top-level type, y or equation"
                );
            }
        } else if r.layout.is_some() || r.kind.is_none() || r.y.is_none() {
            bail!("single plot requires type and y without layout");
        }
        if let Some(x) = &r.x {
            match x {
                Axis::Field(s) if r.source.is_some() && !s.trim().is_empty() => (),
                Axis::Labelled(a)
                    if r.source.is_some()
                        && a.field.as_ref().is_some_and(|s| !s.trim().is_empty())
                        && a.value.is_none()
                        && a.range.is_none()
                        && a.tick_step.is_none()
                        && a.tick_labels.is_none() => {}
                Axis::Labelled(a)
                    if r.source.is_none() && a.field.is_none() && a.value.is_none() =>
                {
                    if a.tick_labels.is_some() {
                        bail!("x cannot have tick-labels");
                    }
                    if let Some([lo, hi]) = a.range {
                        let step = a.tick_step.unwrap_or(1);
                        if lo > hi
                            || lo < -9_007_199_254_740_991
                            || hi > 9_007_199_254_740_991
                            || step <= 0
                            || (hi as i128 - lo as i128) / step.max(1) as i128 + 1 > MAX_TICKS
                        {
                            bail!(
                                "x.range must be ordered and x.tick-step positive with at most {MAX_TICKS} ticks"
                            );
                        }
                    } else if a.tick_step.is_some() {
                        bail!("x.tick-step requires x.range");
                    }
                }
                _ => bail!("invalid x options"),
            }
        }
        for (i, p) in r.panels()?.iter().enumerate() {
            if !matches!(p.kind, "scatter" | "line" | "line-points") {
                bail!("panel {} type must be scatter, line or line-points", i + 1);
            }
            let field = p.y.field();
            if field.trim().is_empty()
                || matches!(p.y, Axis::Labelled(a) if a.range.is_some() || a.tick_step.is_some()
                || (a.field.is_some() == a.value.is_some()) || (r.source.is_some() && (a.field.is_none() || a.tick_labels.is_some()))
                || (r.source.is_none() && a.value.is_none()))
            {
                bail!("panel {} invalid y", i + 1);
            }
            if r.source.is_none() && !field.starts_with("field:") && !field.starts_with("column:") {
                bail!("panel {} y requires field:path or column:name", i + 1);
            }
            if let Axis::Labelled(a) = p.y
                && let Some(label) = &a.tick_labels
                && label.strip_prefix("field:").is_none_or(|s| s.is_empty())
            {
                bail!("panel {} y.tick-labels requires field:path", i + 1);
            }
            for a in p.annotations {
                if !matches!(a.highlight.as_deref(), None | Some("point" | "pair"))
                    || !matches!(a.shade.as_deref(), None | Some("row"))
                    || (a.shade.is_some() && a.highlight.as_deref() != Some("pair"))
                {
                    bail!("panel {} invalid annotation highlight or shade", i + 1);
                }
            }
            if let Some(e) = p.equation
                && (field.strip_prefix("column:") != Some(e.expression.as_str())
                    || e.expression.is_empty())
            {
                bail!(
                    "panel {} equation.expression must match the plotted column",
                    i + 1
                );
            }
        }
        Ok(r)
    }

    pub fn panels(&self) -> Result<Vec<PanelRef<'_>>> {
        if let Some(panels) = &self.panel {
            Ok(panels
                .iter()
                .map(|p| PanelRef {
                    title: p.title.as_deref().unwrap_or("Plot"),
                    kind: &p.kind,
                    y: &p.y,
                    equation: p.equation.as_ref(),
                    references: p.references.as_deref().unwrap_or_default(),
                    annotations: p.annotations.as_deref().unwrap_or_default(),
                })
                .collect())
        } else {
            Ok(vec![PanelRef {
                title: "Plot",
                kind: self.kind.as_deref().context("missing type")?,
                y: self.y.as_ref().context("missing y")?,
                equation: self.equation.as_ref(),
                references: self.references.as_deref().unwrap_or_default(),
                annotations: self.annotations.as_deref().unwrap_or_default(),
            }])
        }
    }

    pub fn range(&self) -> Option<[i64; 2]> {
        match &self.x {
            Some(Axis::Labelled(a)) => a.range,
            _ => None,
        }
    }
    pub fn tick_step(&self) -> Option<i64> {
        match &self.x {
            Some(Axis::Labelled(a)) => a.tick_step,
            _ => None,
        }
    }
}
