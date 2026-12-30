//! Shape and outline text with the same immutable face used for measurement.
use anyhow::{Context, Result, bail};
use rustybuzz::{Face as ShapingFace, UnicodeBuffer};
use serde::Serialize;
use std::{fmt::Write, sync::Arc};
use ttf_parser::{Face, GlyphId, OutlineBuilder};

#[derive(Clone, Serialize)]
pub(crate) struct Font {
    pub family: String,
    pub sha256: String,
    pub index: u32,
    #[serde(skip)]
    bytes: Arc<Vec<u8>>,
}

impl Font {
    pub fn new(bytes: Vec<u8>, index: u32, family: String) -> Result<Self> {
        Face::parse(&bytes, index).context("invalid font face")?;
        Ok(Self {
            sha256: crate::figure::digest(&bytes),
            bytes: Arc::new(bytes),
            index,
            family,
        })
    }

    fn shape(&self, text: &str) -> Result<(rustybuzz::GlyphBuffer, f64)> {
        let face =
            ShapingFace::from_slice(&self.bytes, self.index).context("invalid shaping face")?;
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        buffer.guess_segment_properties();
        let glyphs = rustybuzz::shape(&face, &[], buffer);
        if glyphs.glyph_infos().iter().any(|g| g.glyph_id == 0) {
            bail!("font {} lacks a glyph required by {text:?}", self.family);
        }
        Ok((glyphs, f64::from(face.units_per_em())))
    }

    pub fn width(&self, text: &str, size: u32) -> Result<f64> {
        let (glyphs, em) = self.shape(text)?;
        let face = Face::parse(&self.bytes, self.index).context("invalid measurement face")?;
        let mut pen = 0i64;
        let (mut left, mut right) = (0i64, 0i64);
        for (info, pos) in glyphs.glyph_infos().iter().zip(glyphs.glyph_positions()) {
            let id = GlyphId(u16::try_from(info.glyph_id).context("invalid glyph ID")?);
            if let Some(bounds) = face.glyph_bounding_box(id) {
                left = left.min(pen + i64::from(pos.x_offset) + i64::from(bounds.x_min));
                right = right.max(pen + i64::from(pos.x_offset) + i64::from(bounds.x_max));
            }
            pen += i64::from(pos.x_advance);
        }
        right = right.max(pen);
        Ok((right - left) as f64 * f64::from(size) / em)
    }

    pub fn ink_bounds(&self, text: &str, size: f64, anchor: &str) -> Result<[f64; 4]> {
        let (glyphs, em) = self.shape(text)?;
        let face = Face::parse(&self.bytes, self.index).context("invalid measurement face")?;
        let advance: i64 = glyphs
            .glyph_positions()
            .iter()
            .map(|p| i64::from(p.x_advance))
            .sum();
        let shift = match anchor {
            "middle" => -(advance as f64) / 2.,
            "end" => -(advance as f64),
            _ => 0.,
        };
        let (mut xmin, mut ymin, mut xmax, mut ymax) = (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        );
        let (mut x, mut y) = (0i64, 0i64);
        for (g, p) in glyphs.glyph_infos().iter().zip(glyphs.glyph_positions()) {
            let id = GlyphId(u16::try_from(g.glyph_id).context("invalid glyph ID")?);
            if let Some(b) = face.glyph_bounding_box(id) {
                let gx = x + i64::from(p.x_offset);
                let gy = y + i64::from(p.y_offset);
                xmin = xmin.min(gx as f64 + f64::from(b.x_min) + shift);
                xmax = xmax.max(gx as f64 + f64::from(b.x_max) + shift);
                ymin = ymin.min(-(gy as f64 + f64::from(b.y_max)));
                ymax = ymax.max(-(gy as f64 + f64::from(b.y_min)));
            }
            x += i64::from(p.x_advance);
            y += i64::from(p.y_advance);
        }
        if !xmin.is_finite() {
            return Ok([0.; 4]);
        }
        Ok([
            xmin * size / em,
            ymin * size / em,
            xmax * size / em,
            ymax * size / em,
        ])
    }

    fn outline(&self, text: &str, size: f64, anchor: &str) -> Result<String> {
        let (glyphs, em) = self.shape(text)?;
        let face = Face::parse(&self.bytes, self.index).context("invalid outline face")?;
        let advance: i64 = glyphs
            .glyph_positions()
            .iter()
            .map(|p| i64::from(p.x_advance))
            .sum();
        let shift = match anchor {
            "middle" => -(advance as f64) / 2.,
            "end" => -(advance as f64),
            _ => 0.,
        };
        let mut out = format!(
            "<g transform=\"scale({} {}) translate({shift} 0)\">",
            size / em,
            -size / em
        );
        let mut x = 0i64;
        let mut y = 0i64;
        for (info, pos) in glyphs.glyph_infos().iter().zip(glyphs.glyph_positions()) {
            let id = GlyphId(u16::try_from(info.glyph_id).context("invalid glyph ID")?);
            let mut path = Outline(String::new());
            if face.outline_glyph(id, &mut path).is_some() {
                write!(
                    out,
                    "<path transform=\"translate({} {})\" d=\"{}\"/>",
                    x + i64::from(pos.x_offset),
                    y + i64::from(pos.y_offset),
                    path.0
                )?;
            }
            x += i64::from(pos.x_advance);
            y += i64::from(pos.y_advance);
        }
        out.push_str("</g>");
        Ok(out)
    }

    // Outline only text nodes. Keep Plotters' primitive geometry intact for inspection.
    pub fn outline_svg(&self, svg: &str) -> Result<String> {
        let doc = roxmltree::Document::parse(svg).context("parse generated SVG")?;
        let mut replacements = Vec::new();
        for node in doc.descendants().filter(|n| n.has_tag_name("text")) {
            let text = node
                .text()
                .unwrap_or("")
                .trim_matches(['\n', '\r'])
                .to_owned();
            let x: f64 = node
                .attribute("x")
                .unwrap_or("0")
                .parse()
                .context("SVG text x")?;
            let y: f64 = node
                .attribute("y")
                .unwrap_or("0")
                .parse()
                .context("SVG text y")?;
            let size: f64 = node
                .attribute("font-size")
                .unwrap_or("16")
                .parse()
                .context("SVG font size")?;
            let anchor = node.attribute("text-anchor").unwrap_or("start");
            let ink = self.ink_bounds(&text, size, anchor)?;
            let mut baseline = y;
            match node.attribute("dy") {
                Some("0.5ex") => baseline = y - (ink[1] + ink[3]) / 2.,
                Some("-0.5ex") => {
                    let height = node
                        .ancestors()
                        .find(|n| n.has_tag_name("svg"))
                        .and_then(|n| n.attribute("height"))
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or(0.);
                    baseline = if anchor == "middle"
                        && node.attribute("transform").is_none()
                        && y < height - 45.
                    {
                        y + size * 0.85
                    } else {
                        y - size * 0.24
                    };
                }
                Some("0.76em") => baseline = y + size * 0.76,
                _ => {}
            }
            let fill = node.attribute("fill").unwrap_or("#000000");
            let transform = node.attribute("transform").map_or(String::new(), |v| {
                format!(" transform=\"{}\"", crate::escape(v))
            });
            let group = format!(
                "<g data-text=\"{}\" data-x=\"{x}\" data-y=\"{y}\" data-baseline=\"{baseline}\" data-ink=\"{} {} {} {}\" data-size=\"{size}\" data-anchor=\"{}\" fill=\"{}\"{transform}><title>{}</title><g transform=\"translate({x} {baseline})\">{}</g></g>",
                crate::escape(&text),
                ink[0],
                ink[1],
                ink[2],
                ink[3],
                crate::escape(anchor),
                crate::escape(fill),
                crate::escape(&text),
                self.outline(&text, size, anchor)?
            );
            replacements.push((node.range(), group));
        }
        let mut out = svg.to_owned();
        for (range, replacement) in replacements.into_iter().rev() {
            out.replace_range(range, &replacement);
        }
        Ok(out)
    }
}

struct Outline(String);
impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "M{x} {y}");
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "L{x} {y}");
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let _ = write!(self.0, "Q{x1} {y1} {x} {y}");
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let _ = write!(self.0, "C{x1} {y1} {x2} {y2} {x} {y}");
    }
    fn close(&mut self) {
        self.0.push('Z');
    }
}
