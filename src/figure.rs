use crate::{request::Request, style::Style};
use anyhow::{Context, Result, bail};
use mathscribe::{InputSource, OrderedData};
use plotters::prelude::*;
use serde::Serialize;
use sha2::{Digest, Sha256};

pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Serialize)]
pub(crate) struct Figure {
    pub points: Vec<(i64, f64)>,
    pub bounds: [f64; 4],
    pub source: String,
    pub sha256: String,
    pub x_label: String,
    pub y_label: String,
}

fn padded(lo: f64, hi: f64) -> Result<(f64, f64)> {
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

impl Figure {
    pub fn read(r: &Request, logical: &str, bytes: &[u8]) -> Result<Self> {
        let input = InputSource::new(logical, "raw-v1", "json", bytes)?;
        let data = OrderedData::from_json(input, &r.records, r.x.field(), None)
            .with_context(|| format!("x field {} must be a unique integer ordering key; explicit order-by support is planned", r.x.field()))?;
        if data.is_empty() {
            bail!("scatter series is empty");
        }
        let points = data
            .rows()
            .iter()
            .map(|row| Ok((row.coordinate(), row.number(r.y.field())?)))
            .collect::<Result<Vec<_>, mathscribe::DataError>>()
            .with_context(|| format!("invalid y field {}", r.y.field()))?;
        let xlo = points
            .iter()
            .map(|p| p.0 as f64)
            .fold(f64::INFINITY, f64::min);
        let xhi = points
            .iter()
            .map(|p| p.0 as f64)
            .fold(f64::NEG_INFINITY, f64::max);
        let ylo = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        let yhi = points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
        let (xlo, xhi) = if xlo == xhi {
            (xlo - 1.0, xhi + 1.0)
        } else {
            padded(xlo, xhi)?
        };
        let (ylo, yhi) = padded(ylo, yhi)?;
        Ok(Self {
            points,
            bounds: [xlo, xhi, ylo, yhi],
            source: logical.into(),
            sha256: digest(bytes),
            x_label: r.x.label().into(),
            y_label: r.y.label().into(),
        })
    }

    pub fn svg(&self, style: &Style) -> Result<String> {
        let color = |rgb: [u8; 3]| RGBColor(rgb[0], rgb[1], rgb[2]);
        let [xl, xh, yl, yh] = self.bounds;
        let offset =
            if xl.abs().max(xh.abs()) > 1_000_000.0 && xh - xl < xl.abs().max(xh.abs()) * 0.0001 {
                self.points[0].0 as f64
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
            let mut chart = ChartBuilder::on(&root)
                .margin(style.margin)
                .margin_right(style.right_margin)
                .x_label_area_size(style.x_label_area)
                .y_label_area_size(style.y_label_area)
                .build_cartesian_2d(
                    (xl - offset)..(xh - offset),
                    ((yl - y_offset) / y_scale)..((yh - y_offset) / y_scale),
                )
                .context("create axes")?;
            chart
                .configure_mesh()
                .x_desc(x_label.as_str())
                .y_desc(y_label.as_str())
                .axis_desc_style(
                    (style.font, style.axis_font_size)
                        .into_font()
                        .color(&color(style.ink)),
                )
                .label_style(
                    (style.font, style.tick_font_size)
                        .into_font()
                        .color(&color(style.ink)),
                )
                .axis_style(ShapeStyle::from(&color(style.ink)).stroke_width(style.axis_width))
                .max_light_lines(style.light_lines)
                .bold_line_style(
                    ShapeStyle::from(&color(style.grid)).stroke_width(style.grid_width),
                )
                .x_label_formatter(&|v| {
                    if v.fract().abs() < 1e-9 {
                        format!("{v:.0}")
                    } else {
                        format!("{v:.3}")
                            .trim_end_matches('0')
                            .trim_end_matches('.')
                            .to_owned()
                    }
                })
                .y_label_formatter(&|v| {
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
            chart
                .draw_series(self.points.iter().map(|&(x, y)| {
                    Circle::new(
                        (x as f64 - offset, (y - y_offset) / y_scale),
                        style.point_radius,
                        ShapeStyle::from(&color(style.point)).filled(),
                    )
                }))
                .context("draw scatter marks")?;
            root.present().context("finish SVG")?;
        }
        Ok(svg)
    }
}
