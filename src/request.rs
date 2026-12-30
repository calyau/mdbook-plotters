use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    pub source: String,
    pub records: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub x: Axis,
    pub y: Axis,
    pub caption: Option<String>,
    pub alt: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub(crate) enum Axis {
    Field(String),
    Labelled(Labelled),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Labelled {
    field: String,
    label: Option<String>,
}

impl Axis {
    pub fn field(&self) -> &str {
        match self {
            Self::Field(s) => s,
            Self::Labelled(a) => &a.field,
        }
    }
    pub fn label(&self) -> &str {
        match self {
            Self::Field(s) => s,
            Self::Labelled(a) => a.label.as_deref().unwrap_or(&a.field),
        }
    }
}

impl Request {
    pub fn parse(text: &str) -> Result<Self> {
        let r: Self = toml::from_str(text).context("invalid raw scatter TOML")?;
        if r.kind != "scatter" {
            bail!("type must be scatter in this profile");
        }
        if r.source.trim().is_empty() {
            bail!("source must be nonempty");
        }
        if r.x.field().trim().is_empty() || r.y.field().trim().is_empty() {
            bail!("x and y fields must be nonempty");
        }
        Ok(r)
    }
}
