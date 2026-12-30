//! Resolve a book-local theme into one immutable drawing style.
use crate::typography::Font;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io::Read, path::Path};

const BUNDLED: &[u8] = include_bytes!("fonts/LatinModernMath-Regular.otf");
const FONT_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Clone, Serialize)]
pub(crate) struct Style {
    pub width: u32,
    pub height: u32,
    pub png_scale: u32,
    pub margin: u32,
    pub right_margin: u32,
    pub x_label_area: u32,
    pub y_label_area: u32,
    pub font: String,
    pub face: Font,
    pub axis_font_size: u32,
    pub heading_font_size: u32,
    pub tick_font_size: u32,
    pub line_width: u32,
    pub background: [u8; 3],
    pub ink: [u8; 3],
    pub grid: [u8; 3],
    pub zero: [u8; 3],
    pub point: [u8; 3],
    pub series: Vec<[u8; 3]>,
    pub reference: [u8; 3],
    pub axis_width: u32,
    pub grid_width: u32,
    pub zero_width: u32,
    pub point_radius: i32,
    pub x_labels: usize,
    pub y_labels: usize,
    pub light_lines: usize,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            width: 960,
            height: 560,
            png_scale: 2,
            margin: 28,
            right_margin: 38,
            x_label_area: 60,
            y_label_area: 95,
            font: "Latin Modern Math".into(),
            face: Font::new(BUNDLED.to_vec(), 0, "Latin Modern Math".into()).expect("bundled font"),
            axis_font_size: 22,
            heading_font_size: 17,
            tick_font_size: 19,
            line_width: 2,
            background: [255, 255, 255],
            ink: [0, 0, 0],
            grid: [218, 218, 218],
            zero: [95, 95, 95],
            point: [0, 90, 105],
            series: vec![[0, 90, 105], [113, 56, 156]],
            reference: [167, 72, 14],
            axis_width: 1,
            grid_width: 1,
            zero_width: 2,
            point_radius: 6,
            x_labels: 10,
            y_labels: 8,
            light_lines: 0,
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct Theme {
    font: Option<String>,
    font_file: Option<String>,
    width: Option<u32>,
    panel_height: Option<u32>,
    png_scale: Option<u32>,
    background: Option<String>,
    ink: Option<String>,
    series: Option<Vec<String>>,
    reference: Option<String>,
    grid: Option<String>,
    axis_font_size: Option<u32>,
    heading_font_size: Option<u32>,
    tick_font_size: Option<u32>,
    line_width: Option<u32>,
    point_radius: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalogue {
    themes: HashMap<String, Theme>,
}

fn colour(text: &str) -> Result<[u8; 3]> {
    let hex = text
        .strip_prefix('#')
        .filter(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .context("colour must be #RRGGBB")?;
    let value = u32::from_str_radix(hex, 16)?;
    Ok([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn font_file(root: &Path, name: &str, family: &str) -> Result<Font> {
    let path = root
        .join(crate::assets::relative(name)?)
        .canonicalize()
        .context("font file not found")?;
    ensure!(
        path.starts_with(root) && path.is_file(),
        "font must be a contained book-local file"
    );
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(FONT_LIMIT + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= FONT_LIMIT,
        "font exceeds {FONT_LIMIT} bytes"
    );
    let mut db = fontdb::Database::new();
    db.load_font_data(bytes);
    let id = db
        .query(&fontdb::Query {
            families: &[fontdb::Family::Name(family)],
            ..Default::default()
        })
        .with_context(|| format!("font family {family} not found in {name}"))?;
    let (bytes, index) = db
        .with_face_data(id, |data, index| (data.to_vec(), index))
        .context("font face unavailable")?;
    Font::new(bytes, index, family.into())
}

pub(crate) struct Themes {
    root: std::path::PathBuf,
    file: String,
    catalogue: Option<Catalogue>,
    default: Option<String>,
}

impl Themes {
    pub fn new(root: &Path, file: Option<&str>, default: Option<&str>) -> Result<Self> {
        let mut result = Self {
            root: root.into(),
            file: file.unwrap_or("theme/plots.toml").into(),
            catalogue: None,
            default: default.map(str::to_owned),
        };
        if file.is_some() {
            result.load()?;
        }
        Ok(result)
    }

    fn load(&mut self) -> Result<()> {
        if self.catalogue.is_none() {
            let (_, bytes) = crate::assets::read_source(
                &self.root,
                &self.root,
                &self.file,
                std::slice::from_ref(&self.root),
            )
            .with_context(|| format!("theme file {}", self.file))?;
            self.catalogue = Some(
                toml::from_str(std::str::from_utf8(&bytes)?).context("invalid theme catalogue")?,
            );
        }
        Ok(())
    }

    pub fn resolve(&mut self, explicit: Option<&str>) -> Result<Style> {
        let name = explicit.or(self.default.as_deref()).map(str::to_owned);
        let mut style = Style::default();
        let Some(name) = name else { return Ok(style) };
        self.load()?;
        let theme = self
            .catalogue
            .as_ref()
            .and_then(|c| c.themes.get(&name))
            .with_context(|| format!("unknown theme {name}"))?;
        if let Some(v) = theme.width {
            style.width = v;
        }
        if let Some(v) = theme.panel_height {
            style.height = v;
        }
        if let Some(v) = theme.png_scale {
            style.png_scale = v;
        }
        if let Some(v) = &theme.background {
            style.background = colour(v)?;
        }
        if let Some(v) = &theme.ink {
            style.ink = colour(v)?;
        }
        if let Some(v) = &theme.grid {
            style.grid = colour(v)?;
        }
        if let Some(v) = &theme.reference {
            style.reference = colour(v)?;
        }
        if let Some(v) = &theme.series {
            ensure!(
                !v.is_empty() && v.len() <= 16,
                "series requires 1 to 16 colours"
            );
            style.series = v.iter().map(|v| colour(v)).collect::<Result<_>>()?;
            style.point = style.series[0];
        }
        if let Some(v) = theme.axis_font_size {
            style.axis_font_size = v;
        }
        if let Some(v) = theme.heading_font_size {
            style.heading_font_size = v;
        }
        if let Some(v) = theme.tick_font_size {
            style.tick_font_size = v;
        }
        if let Some(v) = theme.line_width {
            style.line_width = v;
        }
        if let Some(v) = theme.point_radius {
            style.point_radius = v;
        }
        ensure!(
            (480..=2400).contains(&style.width) && (300..=1200).contains(&style.height),
            "theme dimensions must be width 480–2400 and panel-height 300–1200"
        );
        ensure!((1..=4).contains(&style.png_scale), "png-scale must be 1–4");
        ensure!(
            [
                style.axis_font_size,
                style.heading_font_size,
                style.tick_font_size
            ]
            .iter()
            .all(|v| (8..=48).contains(v)),
            "font sizes must be 8–48"
        );
        ensure!(
            (1..=12).contains(&style.line_width) && (1..=16).contains(&style.point_radius),
            "invalid line width or point radius"
        );
        let family = theme.font.as_deref().unwrap_or(&style.font);
        if let Some(file) = &theme.font_file {
            style.face =
                font_file(&self.root, file, family).with_context(|| format!("theme {name}"))?;
            style.font = family.into();
        } else if family != style.font {
            bail!("theme {name}: font {family} requires a contained font-file");
        }
        Ok(style)
    }
}
