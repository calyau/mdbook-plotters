use crate::style::Style;
use anyhow::{Context, Result, bail};
use plotters::coord::{
    ranged1d::{DefaultFormatting, KeyPointHint, Ranged},
    types::RangedCoordf64,
};
use plotters::prelude::*;
use std::ops::Range;

// Plotters' key-point decorator does not forward its numeric formatter.
struct XRange {
    inner: RangedCoordf64,
    ticks: Vec<f64>,
}
impl Ranged for XRange {
    type FormatOption = DefaultFormatting;
    type ValueType = f64;
    fn range(&self) -> Range<f64> {
        self.inner.range()
    }
    fn map(&self, value: &f64, limit: (i32, i32)) -> i32 {
        self.inner.map(value, limit)
    }
    fn key_points<H: KeyPointHint>(&self, _: H) -> Vec<f64> {
        self.ticks.clone()
    }
}
use serde::Serialize;
use sha2::{Digest, Sha256};

fn reference_dash(index: usize) -> f64 {
    0.5 - index as f64 / 160.0
}

pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Serialize)]
pub(crate) struct Figure {
    pub points: Vec<(i64, f64)>,
    pub bounds: [f64; 4],
    pub source: String,
    pub sha256: String,
    pub panels: Vec<Panel>,
    pub run_identity: Option<String>,
    pub layout: Vec<crate::layout::PanelLayout>,
}

#[derive(Serialize)]
pub(crate) struct Panel {
    pub title: String,
    pub kind: String,
    pub points: Vec<(f64, f64)>,
    pub domain: Vec<f64>,
    pub bounds: [f64; 4],
    pub x_label: String,
    pub y_label: String,
    pub mathml: Option<String>,
    pub equation: Option<String>,
    pub x_ticks: Option<Vec<f64>>,
    pub y_ticks: Vec<(f64, String)>,
    pub display_values: Vec<String>,
    pub references: Vec<Reference>,
    pub annotations: Vec<Annotation>,
}

#[derive(Serialize)]
pub(crate) struct Reference {
    pub parameter: String,
    pub value: f64,
    pub label: String,
}

#[derive(Serialize)]
pub(crate) struct Annotation {
    pub selection: String,
    pub highlight: String,
    pub shade: bool,
    pub status: String,
    pub endpoints: Vec<(f64, f64)>,
    pub label: String,
}

pub(crate) fn padded(lo: f64, hi: f64) -> Result<(f64, f64)> {
    let span = hi - lo;
    let pad = if span == 0.0 {
        lo.abs().max(1.0) * 0.1
    } else {
        span * 0.08
    };
    let (a, b) = (lo - pad, hi + pad);
    if !a.is_finite() || !b.is_finite() || !(b - a).is_finite() || b <= a {
        bail!("numeric domain is too large or too small to plot safely");
    }
    Ok((a, b))
}

impl Panel {
    #[cfg(test)]
    pub fn svg(&self, style: &Style) -> Result<String> {
        let layout = crate::layout::measure(std::slice::from_ref(self), style)?;
        self.svg_layout(style, &layout[0])
    }
    pub fn measured_y_ticks(&self, style: &Style) -> Result<Vec<(f64, String)>> {
        if !self.y_ticks.is_empty() {
            return Ok(self.y_ticks.clone());
        }
        let [_, _, lo, hi] = self.bounds;
        let span = hi - lo;
        let scale = if !(0.0001..=10_000.).contains(&span) {
            span
        } else {
            1.
        };
        let ticks = RangedCoordf64::from((lo / scale)..(hi / scale)).key_points(style.y_labels);
        Ok(ticks
            .into_iter()
            .map(|v| {
                let n = v * scale;
                (n, format!("{n:.4e}"))
            })
            .collect())
    }
    pub fn svg_layout(&self, style: &Style, layout: &crate::layout::PanelLayout) -> Result<String> {
        let color = |rgb: [u8; 3]| RGBColor(rgb[0], rgb[1], rgb[2]);
        let [xl, xh, yl, yh] = self.bounds;
        let offset =
            if xl.abs().max(xh.abs()) > 1_000_000.0 && xh - xl < xl.abs().max(xh.abs()) * 0.0001 {
                self.points[0].0
            } else {
                0.0
            };
        let x_label = if offset == 0.0 {
            self.x_label.clone()
        } else {
            format!("{} (offset {offset:.0})", self.x_label)
        };
        let magnitude = yl.abs().max(yh.abs());
        let y_offset = if magnitude > 0.0 && yh - yl < magnitude * 0.0001 {
            self.points[0].1
        } else {
            0.0
        };
        let y_span = (yh - y_offset) - (yl - y_offset);
        // Plotters' tick selection also benefits from a unit-sized range.
        // Scale coordinates for drawing only, and format ticks back in the
        // original residual units.
        let y_scale = if !(0.0001..=10_000.0).contains(&y_span) {
            y_span
        } else {
            1.0
        };
        let y_magnitude = (yl - y_offset).abs().max((yh - y_offset).abs());
        let scientific = y_magnitude >= 10_000.0 || (y_magnitude > 0.0 && y_magnitude < 0.001);
        // Plotters chooses ticks near the requested count. Keep enough digits
        // to distinguish their spacing, including on a narrow residual axis.
        let decimals = ((-((y_span / 8.0).log10())).ceil() + 1.0).clamp(0.0, 15.0) as usize;
        let significant = if y_magnitude > 0.0 {
            ((y_magnitude / y_span * 8.0).log10().ceil() + 1.0).clamp(1.0, 15.0) as usize
        } else {
            1
        };
        let y_label = if y_offset == 0.0 {
            self.y_label.clone()
        } else {
            format!("{} (offset {y_offset:e})", self.y_label)
        };
        let mut svg = String::new();
        {
            let root =
                SVGBackend::with_string(&mut svg, (style.width, style.height)).into_drawing_area();
            root.fill(&color(style.background)).context("fill SVG")?;
            let x_range = (xl - offset)..(xh - offset);
            let ticks = match &self.x_ticks {
                Some(ticks) => ticks.iter().map(|x| x - offset).collect(),
                None => RangedCoordf64::from(x_range.clone()).key_points(style.x_labels),
            };
            let mut chart = ChartBuilder::on(&root)
                .margin(style.margin)
                .margin_top(layout.plot.y as u32)
                .margin_right(style.right_margin)
                .x_label_area_size(style.x_label_area)
                .y_label_area_size(layout.y_label_area)
                .build_cartesian_2d(
                    XRange {
                        inner: RangedCoordf64::from(x_range),
                        ticks,
                    },
                    {
                        let range = ((yl - y_offset) / y_scale)..((yh - y_offset) / y_scale);
                        let ticks = if self.y_ticks.is_empty() {
                            RangedCoordf64::from(range.clone()).key_points(style.y_labels)
                        } else {
                            layout
                                .y_ticks
                                .iter()
                                .map(|(y, _)| (y - y_offset) / y_scale)
                                .collect()
                        };
                        XRange {
                            inner: RangedCoordf64::from(range),
                            ticks,
                        }
                    },
                )
                .context("create axes")?;
            chart
                .configure_mesh()
                .x_desc(x_label.as_str())
                .y_desc(y_label.as_str())
                .axis_desc_style(
                    (style.font.as_str(), style.axis_font_size)
                        .into_font()
                        .color(&color(style.ink)),
                )
                .label_style(
                    (style.font.as_str(), style.tick_font_size)
                        .into_font()
                        .color(&color(style.ink)),
                )
                .axis_style(ShapeStyle::from(&color(style.ink)).stroke_width(style.axis_width))
                .max_light_lines(style.light_lines)
                .bold_line_style(
                    ShapeStyle::from(&color(style.grid)).stroke_width(style.grid_width),
                )
                .x_label_formatter(&|v| {
                    if v.fract() == 0.0 {
                        format!("{v:.0}")
                    } else if v.abs() < 0.000001 {
                        format!("{v:e}")
                    } else {
                        let precision =
                            ((-((xh - xl) / 8.0).log10()).ceil() + 2.0).clamp(3.0, 15.0) as usize;
                        format!("{v:.precision$}")
                            .trim_end_matches('0')
                            .trim_end_matches('.')
                            .to_owned()
                    }
                })
                .y_label_formatter(&|v| {
                    if let Some((_, label)) = self
                        .y_ticks
                        .iter()
                        .find(|(y, _)| (*y - y_offset) / y_scale == *v)
                    {
                        return label.clone();
                    }
                    let v = v * y_scale;
                    if v == 0.0 {
                        "0".to_owned()
                    } else if scientific {
                        format!("{v:.significant$e}")
                    } else {
                        let label = format!("{v:.decimals$}");
                        if decimals == 0 {
                            label
                        } else {
                            label.trim_end_matches('0').trim_end_matches('.').to_owned()
                        }
                    }
                })
                .x_labels(style.x_labels)
                .y_labels(style.y_labels)
                .draw()
                .context("draw axes")?;
            if yl < 0.0 && yh > 0.0 {
                chart
                    .draw_series(std::iter::once(PathElement::new(
                        vec![
                            ((xl - offset), -y_offset / y_scale),
                            ((xh - offset), -y_offset / y_scale),
                        ],
                        color(style.zero).stroke_width(style.zero_width),
                    )))
                    .context("draw zero reference")?;
            }
            for (index, reference) in self.references.iter().enumerate() {
                let y = (reference.value - y_offset) / y_scale;
                let period = (xh - xl) / 16.0;
                let width = period * reference_dash(index);
                chart
                    .draw_series((0..16).map(|i| {
                        let start = xl + (i as f64) * period;
                        PathElement::new(
                            vec![(start - offset, y), (start + width - offset, y)],
                            color(style.reference).stroke_width(style.axis_width),
                        )
                    }))
                    .context("draw dashed reference")?;
            }
            for annotation in self
                .annotations
                .iter()
                .filter(|a| a.status == "visible" && a.shade)
            {
                let points = annotation
                    .endpoints
                    .iter()
                    .map(|&(x, y)| (x - offset, (y - y_offset) / y_scale))
                    .collect::<Vec<_>>();
                chart
                    .draw_series(std::iter::once(PathElement::new(
                        points,
                        color(style.grid).stroke_width((style.point_radius * 4) as u32),
                    )))
                    .context("draw selected row")?;
            }
            if self.kind != "scatter" {
                chart
                    .draw_series(std::iter::once(PathElement::new(
                        self.points
                            .iter()
                            .map(|&(x, y)| (x - offset, (y - y_offset) / y_scale))
                            .collect::<Vec<_>>(),
                        color(style.point).stroke_width(style.line_width),
                    )))
                    .context("draw connected series")?;
            }
            if self.kind != "line" {
                chart
                    .draw_series(self.points.iter().map(|&(x, y)| {
                        Circle::new(
                            (x - offset, (y - y_offset) / y_scale),
                            style.point_radius,
                            ShapeStyle::from(&color(style.point)).filled(),
                        )
                    }))
                    .context("draw scatter marks")?;
            }
            for annotation in self.annotations.iter().filter(|a| a.status == "visible") {
                for &(x, y) in &annotation.endpoints {
                    chart
                        .draw_series(std::iter::once(Circle::new(
                            (x - offset, (y - y_offset) / y_scale),
                            style.point_radius + 3,
                            ShapeStyle::from(&color(style.ink)).stroke_width(2),
                        )))
                        .context("draw selection outline")?;
                }
            }
            root.present().context("finish SVG")?;
        }
        let mut overlay = String::new();
        let ink = format!(
            "#{:02x}{:02x}{:02x}",
            style.ink[0], style.ink[1], style.ink[2]
        );
        let background = format!(
            "#{:02x}{:02x}{:02x}",
            style.background[0], style.background[1], style.background[2]
        );
        let mut note_y = style.height;
        let reference_colour = format!(
            "#{:02x}{:02x}{:02x}",
            style.reference[0], style.reference[1], style.reference[2]
        );
        if layout.height > style.height {
            overlay.push_str(&format!(
                r#"<rect x="0" y="{}" width="{}" height="{}" fill="{background}"/>"#,
                style.height,
                style.width,
                layout.height - style.height
            ));
        }
        for (index, reference) in self.references.iter().enumerate() {
            note_y += 26;
            overlay.push_str(&format!("<g><path d=\"M{} {}h28\" stroke=\"{reference_colour}\" stroke-dasharray=\"{} {}\" fill=\"none\"/><text x=\"{}\" y=\"{}\" font-size=\"{}\" fill=\"{ink}\">{}</text></g>",
                style.margin,note_y-6, 28. * reference_dash(index), 28. * (1. - reference_dash(index)), style.margin+36,note_y,crate::layout::CALLOUT_SIZE,crate::escape(&format!("R{} · {}", index + 1, reference.label))));
        }
        for callout in &layout.callouts {
            let label = &self.annotations[callout.annotation].label;
            if let (Some(r), Some((a, b)), Some(origin)) =
                (callout.rect, callout.leader, callout.text_origin)
            {
                overlay.push_str(&format!("<g class=\"callout\"><path d=\"M{} {}L{} {}\" stroke=\"{ink}\" fill=\"none\"/><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"3\" fill=\"{background}\" stroke=\"{ink}\"/><text x=\"{}\" y=\"{}\" font-size=\"{}\" fill=\"{ink}\">{}</text></g>",
                    a.0,a.1,b.0,b.1,r.x,r.y,r.w,r.h,origin.0,origin.1,crate::layout::CALLOUT_SIZE,crate::escape(label)));
            } else if let Some(note) = &callout.note {
                overlay.push_str(&format!(
                    "<text x=\"{}\" y=\"{}\" font-size=\"{}\" fill=\"{ink}\">{}</text>",
                    (callout.anchor.0 + style.point_radius as f64 + 3.)
                        .min(f64::from(style.width - style.margin) - 20.),
                    (callout.anchor.1 - 8.).max(f64::from(style.margin)),
                    12,
                    callout.key
                ));
                note_y += 26;
                overlay.push_str(&format!(
                    "<text x=\"{}\" y=\"{note_y}\" font-size=\"{}\" fill=\"{ink}\">{}</text>",
                    style.margin,
                    crate::layout::CALLOUT_SIZE,
                    crate::escape(note)
                ));
            }
        }
        if !overlay.is_empty() {
            let end = svg.rfind("</svg>").context("missing SVG end")?;
            svg.insert_str(end, &overlay);
            if layout.height != style.height {
                svg = svg
                    .replacen(
                        &format!("height=\"{}\"", style.height),
                        &format!("height=\"{}\"", layout.height),
                        1,
                    )
                    .replacen(
                        &format!("viewBox=\"0 0 {} {}\"", style.width, style.height),
                        &format!("viewBox=\"0 0 {} {}\"", style.width, layout.height),
                        1,
                    );
            }
        }
        Ok(svg)
    }
}
