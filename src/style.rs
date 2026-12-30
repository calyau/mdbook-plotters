use serde::Serialize;

/// Resolved drawing values. This private value also participates in asset identity.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Style {
    pub width: u32,
    pub height: u32,
    pub margin: u32,
    pub right_margin: u32,
    pub x_label_area: u32,
    pub y_label_area: u32,
    pub font: &'static str,
    pub axis_font_size: u32,
    pub heading_font_size: u32,
    pub line_width: u32,
    pub tick_font_size: u32,
    pub background: [u8; 3],
    pub ink: [u8; 3],
    pub grid: [u8; 3],
    pub zero: [u8; 3],
    pub point: [u8; 3],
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
            margin: 28,
            right_margin: 38,
            x_label_area: 60,
            y_label_area: 95,
            font: "Arial, Helvetica, sans-serif",
            axis_font_size: 22,
            heading_font_size: 17,
            line_width: 2,
            tick_font_size: 19,
            background: [255, 255, 255],
            ink: [0, 0, 0],
            grid: [218, 218, 218],
            zero: [95, 95, 95],
            point: [0, 90, 105],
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
