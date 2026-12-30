//! Bounded pixel-space layout. Scientific coordinates remain untouched.
use crate::{figure::Panel, style::Style};
use anyhow::{Result, ensure};
use serde::Serialize;

const GAP: f64 = 8.0;
const MAX_CALLOUTS: usize = 64;
const NOTE_SIZE: u32 = 16;

#[derive(Clone, Copy, Debug, Serialize)]
pub(crate) struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
impl Rect {
    fn overlaps(self, b: Self) -> bool {
        self.x < b.x + b.w && self.x + self.w > b.x && self.y < b.y + b.h && self.y + self.h > b.y
    }
    fn expand(self, d: f64) -> Self {
        Self {
            x: self.x - d,
            y: self.y - d,
            w: self.w + 2. * d,
            h: self.h + 2. * d,
        }
    }
    fn contains(self, b: Self) -> bool {
        b.x >= self.x
            && b.y >= self.y
            && b.x + b.w <= self.x + self.w
            && b.y + b.h <= self.y + self.h
    }
    fn hits(self, a: (f64, f64), b: (f64, f64)) -> bool {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for (p, q) in [
            (-dx, a.0 - self.x),
            (dx, self.x + self.w - a.0),
            (-dy, a.1 - self.y),
            (dy, self.y + self.h - a.1),
        ] {
            if p == 0. {
                if q < 0. {
                    return false;
                }
            } else {
                let t = q / p;
                if p < 0. {
                    lo = lo.max(t)
                } else {
                    hi = hi.min(t)
                };
                if lo > hi {
                    return false;
                }
            }
        }
        true
    }
}

#[derive(Clone, Serialize)]
pub(crate) struct Callout {
    pub annotation: usize,
    pub anchor: (f64, f64),
    pub rect: Option<Rect>,
    pub text_origin: Option<(f64, f64)>,
    pub leader: Option<((f64, f64), (f64, f64))>,
    pub key: usize,
    pub note: Option<String>,
}
#[derive(Clone, Serialize)]
pub(crate) struct PanelLayout {
    pub plot: Rect,
    pub heading_origin: (f64, f64),
    pub y_label_area: u32,
    pub height: u32,
    pub y_ticks: Vec<(f64, String)>,
    pub callouts: Vec<Callout>,
}

fn intersects(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    fn cross(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    }
    let overlap = |a: f64, b: f64, c: f64, d: f64| a.min(b) <= c.max(d) && c.min(d) <= a.max(b);
    overlap(a.0, b.0, c.0, d.0)
        && overlap(a.1, b.1, c.1, d.1)
        && cross(a, b, c) * cross(a, b, d) <= 0.
        && cross(c, d, a) * cross(c, d, b) <= 0.
}

fn pixel(plot: Rect, bounds: [f64; 4], p: (f64, f64)) -> (f64, f64) {
    let [xl, xh, yl, yh] = bounds;
    (
        plot.x + (p.0 - xl) / (xh - xl) * plot.w,
        plot.y + plot.h - (p.1 - yl) / (yh - yl) * plot.h,
    )
}

pub(crate) fn measure(panels: &[Panel], style: &Style) -> Result<Vec<PanelLayout>> {
    let mut left = style.y_label_area;
    let mut ticks_by_panel = Vec::new();
    for p in panels {
        let ticks = p.measured_y_ticks(style)?;
        let widest = ticks
            .iter()
            .map(|(_, s)| style.face.width(s, style.tick_font_size))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .fold(0., f64::max);
        left = left.max((widest + f64::from(style.axis_font_size) + 22.).ceil() as u32);
        ticks_by_panel.push(ticks);
    }
    let x = f64::from(style.margin + left);
    let right = f64::from(style.width - style.right_margin - 1);
    // Use a common title band so all panels retain the same X mapping.
    let heading_ink = panels
        .iter()
        .map(|p| {
            style
                .face
                .ink_bounds(&p.title, f64::from(style.heading_font_size), "start")
        })
        .collect::<Result<Vec<_>>>()?;
    let heading_baseline = heading_ink
        .iter()
        .fold(f64::from(style.margin.saturating_sub(7)), |y, ink| {
            y.max(4. - ink[1])
        });
    let top = heading_ink.iter().fold(f64::from(style.margin), |y, ink| {
        y.max((heading_baseline + ink[3].max(0.) + 4.).ceil())
    });
    let bottom = f64::from(style.height - style.margin - style.x_label_area - 1);
    let plot = Rect {
        x,
        y: top,
        w: right - x,
        h: bottom - top,
    };
    ensure!(
        plot.w >= 180. && plot.h >= 100.,
        "theme leaves insufficient plot space"
    );
    let mut result = Vec::new();
    for ((p, y_ticks), title_ink) in panels.iter().zip(ticks_by_panel).zip(heading_ink) {
        ensure!(
            style.face.width(&p.title, style.heading_font_size)?
                <= f64::from(style.width - 2 * style.margin),
            "panel heading exceeds width"
        );
        ensure!(
            style.face.width(&p.x_label, style.axis_font_size)? <= plot.w,
            "X axis description exceeds plot width"
        );
        ensure!(
            style.face.width(&p.y_label, style.axis_font_size)? <= plot.h,
            "Y axis description exceeds plot height"
        );
        if let Some(ticks) = &p.x_ticks
            && ticks.len() > 1
        {
            let spacing = plot.w / (ticks.len() - 1) as f64;
            for tick in ticks {
                ensure!(
                    style
                        .face
                        .width(&format!("{tick:.0}"), style.tick_font_size)?
                        + 6.
                        <= spacing,
                    "explicit X ticks do not fit; widen the theme or increase tick-step"
                );
            }
        }
        let mut ticks = y_ticks;
        ticks.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Retain all supplied labels that fit their actual numeric spacing.
        let mut fitting = Vec::new();
        let mut last_y = f64::NEG_INFINITY;
        for (v, s) in ticks {
            let py = pixel(plot, p.bounds, (p.bounds[0], v)).1;
            let from_top = plot.y + plot.h - py;
            if from_top - last_y >= f64::from(style.tick_font_size) + 4. {
                fitting.push((v, s));
                last_y = from_top;
            }
        }
        ensure!(p.annotations.len() <= MAX_CALLOUTS, "too many annotations");
        let points: Vec<_> = p.points.iter().map(|&v| pixel(plot, p.bounds, v)).collect();
        let mut occupied: Vec<Rect> = Vec::new();
        let mut leaders: Vec<((f64, f64), (f64, f64))> = Vec::new();
        let mut callouts = Vec::new();
        let mut notes = u32::try_from(p.references.len()).unwrap_or(u32::MAX);
        ensure!(p.references.len() <= MAX_CALLOUTS, "too many references");
        let mut bottom_padding = 8.0_f64;
        for (index, reference) in p.references.iter().enumerate() {
            let label = format!("R{} · {}", index + 1, reference.label);
            ensure!(
                style.face.width(&label, NOTE_SIZE)? + 45.
                    <= f64::from(style.width - 2 * style.margin),
                "reference label exceeds figure width"
            );
            bottom_padding = bottom_padding.max(
                style
                    .face
                    .ink_bounds(&label, f64::from(NOTE_SIZE), "start")?[3]
                    + 4.,
            );
        }
        for (i, a) in p
            .annotations
            .iter()
            .enumerate()
            .filter(|(_, a)| a.status == "visible")
        {
            let anchors: Vec<_> = a
                .endpoints
                .iter()
                .map(|&v| pixel(plot, p.bounds, v))
                .collect();
            let anchor = anchors[0];
            let ink = style
                .face
                .ink_bounds(&a.label, f64::from(NOTE_SIZE), "start")?;
            let origin_x = 7. - ink[0].min(0.);
            let baseline = 20.0_f64.max(4. - ink[1]);
            let w = (style.face.width(&a.label, NOTE_SIZE)? + 14.).max(origin_x + ink[2] + 4.);
            let h = 26.0_f64.max(baseline + ink[3] + 4.);
            let mut found = None;
            // Prefer nearby placements, in a stable order, with increasing distance.
            for distance in [GAP + 6., GAP + 22., GAP + 44., GAP + 72.] {
                for (dx, dy) in [
                    (distance, -h - distance),
                    (distance, distance),
                    (-w - distance, -h - distance),
                    (-w - distance, distance),
                    (-w / 2., -h - distance),
                    (-w / 2., distance),
                ] {
                    let r = Rect {
                        x: anchor.0 + dx,
                        y: anchor.1 + dy,
                        w,
                        h,
                    };
                    if !plot.expand(-3.).contains(r)
                        || occupied.iter().any(|o| r.expand(3.).overlaps(*o))
                    {
                        continue;
                    }
                    if points
                        .iter()
                        .any(|q| r.expand(f64::from(style.point_radius) + 3.).hits(*q, *q))
                    {
                        continue;
                    }
                    if points.windows(2).any(|s| r.expand(3.).hits(s[0], s[1])) {
                        continue;
                    }
                    if p.references.iter().any(|v| {
                        let y = pixel(plot, p.bounds, (p.bounds[0], v.value)).1;
                        r.expand(3.).hits((plot.x, y), (plot.x + plot.w, y))
                    }) {
                        continue;
                    }
                    let edge = (
                        anchor.0.clamp(r.x, r.x + r.w),
                        anchor.1.clamp(r.y, r.y + r.h),
                    );
                    if occupied.iter().any(|o| o.expand(3.).hits(anchor, edge))
                        || leaders.iter().any(|(a, b)| r.expand(3.).hits(*a, *b))
                    {
                        continue;
                    }
                    // The anchor belongs to its incident curve segments.
                    let near_anchor = |p: (f64, f64)| {
                        anchors
                            .iter()
                            .any(|a| (p.0 - a.0).abs() < 0.5 && (p.1 - a.1).abs() < 0.5)
                    };
                    if points.windows(2).any(|s| {
                        !near_anchor(s[0])
                            && !near_anchor(s[1])
                            && intersects(anchor, edge, s[0], s[1])
                    }) || leaders
                        .iter()
                        .any(|(a, b)| intersects(anchor, edge, *a, *b))
                        || p.references.iter().any(|v| {
                            let y = pixel(plot, p.bounds, (p.bounds[0], v.value)).1;
                            (anchor.1 - y).abs() > 1.
                                && intersects(anchor, edge, (plot.x, y), (plot.x + plot.w, y))
                        })
                    {
                        continue;
                    }
                    found = Some((r, (anchor, edge)));
                    break;
                }
                if found.is_some() {
                    break;
                }
            }
            if let Some((rect, leader)) = found {
                occupied.push(rect);
                leaders.push(leader);
                callouts.push(Callout {
                    annotation: i,
                    anchor,
                    rect: Some(rect),
                    text_origin: Some((rect.x + origin_x, rect.y + baseline)),
                    leader: Some(leader),
                    key: i + 1,
                    note: None,
                });
            } else {
                let note = format!("{}  {}", i + 1, a.label);
                ensure!(
                    style.face.width(&note, NOTE_SIZE)?
                        <= f64::from(style.width - 2 * style.margin),
                    "annotation label exceeds figure width"
                );
                bottom_padding = bottom_padding.max(
                    style
                        .face
                        .ink_bounds(&note, f64::from(NOTE_SIZE), "start")?[3]
                        + 4.,
                );
                notes += 1;
                callouts.push(Callout {
                    annotation: i,
                    anchor,
                    rect: None,
                    text_origin: None,
                    leader: None,
                    key: i + 1,
                    note: Some(note),
                });
            }
        }
        let height = style
            .height
            .checked_add(
                notes * 26
                    + if notes > 0 {
                        bottom_padding.ceil() as u32
                    } else {
                        0
                    },
            )
            .ok_or_else(|| anyhow::anyhow!("panel height overflow"))?;
        result.push(PanelLayout {
            plot,
            heading_origin: (
                f64::from(style.margin) - title_ink[0].min(0.),
                heading_baseline,
            ),
            y_label_area: left,
            height,
            y_ticks: fitting,
            callouts,
        });
    }
    let total: u64 = result.iter().map(|p| u64::from(p.height)).sum();
    ensure!(
        total <= 9000 && total * u64::from(style.width) <= 18_000_000,
        "figure exceeds safe canvas budget"
    );
    Ok(result)
}
pub(crate) const CALLOUT_SIZE: u32 = NOTE_SIZE;
