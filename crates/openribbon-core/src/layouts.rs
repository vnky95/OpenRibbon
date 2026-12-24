use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self { x, y, width, height }
    }

    pub fn right(&self) -> i32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.height
    }

    /// Returns true if `self` is completely outside `bounds` horizontally.
    pub fn is_horizontally_outside(&self, bounds: Rect) -> bool {
        self.right() <= bounds.x || self.x >= bounds.right()
    }
}

/// The 14 layouts (Chain scrolling strip + 13 preset grids).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LayoutMode {
    Chain,
    #[default]
    Grid2,
    Grid3,
    Grid2Plus1,
    Grid1Plus2,
    Grid4,
    Grid5,
    Grid6,
    Grid7,
    Grid8,
    Grid9,
    Grid10,
    Grid11,
    Grid12,
}

impl LayoutMode {
    pub const ALL: [LayoutMode; 14] = [
        LayoutMode::Chain,
        LayoutMode::Grid2,
        LayoutMode::Grid3,
        LayoutMode::Grid2Plus1,
        LayoutMode::Grid1Plus2,
        LayoutMode::Grid4,
        LayoutMode::Grid5,
        LayoutMode::Grid6,
        LayoutMode::Grid7,
        LayoutMode::Grid8,
        LayoutMode::Grid9,
        LayoutMode::Grid10,
        LayoutMode::Grid11,
        LayoutMode::Grid12,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            LayoutMode::Chain => "Chain (Scrolling Strip)",
            LayoutMode::Grid2 => "2 — Side by Side",
            LayoutMode::Grid3 => "3 — Three in a Row",
            LayoutMode::Grid2Plus1 => "2+1 — Stacked Left + Full Right",
            LayoutMode::Grid1Plus2 => "1+2 — Full Left + Stacked Right",
            LayoutMode::Grid4 => "4 — 2x2 Grid",
            LayoutMode::Grid5 => "5 — Top 3 + Bottom 2",
            LayoutMode::Grid6 => "6 — 2x3 Grid",
            LayoutMode::Grid7 => "7 — 7-Window Grid",
            LayoutMode::Grid8 => "8 — 2x4 Grid",
            LayoutMode::Grid9 => "9 — 3x3 Grid",
            LayoutMode::Grid10 => "10 — 4 + 4 + 2 Grid",
            LayoutMode::Grid11 => "11 — 4 + 4 + 3 Grid",
            LayoutMode::Grid12 => "12 — 3x4 Grid",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "chain" | "strip" => Some(Self::Chain),
            "2" | "grid2" => Some(Self::Grid2),
            "3" | "grid3" => Some(Self::Grid3),
            "2+1" | "grid2plus1" | "2plus1" => Some(Self::Grid2Plus1),
            "1+2" | "grid1plus2" | "1plus2" => Some(Self::Grid1Plus2),
            "4" | "grid4" => Some(Self::Grid4),
            "5" | "grid5" => Some(Self::Grid5),
            "6" | "grid6" => Some(Self::Grid6),
            "7" | "grid7" => Some(Self::Grid7),
            "8" | "grid8" => Some(Self::Grid8),
            "9" | "grid9" => Some(Self::Grid9),
            "10" | "grid10" => Some(Self::Grid10),
            "11" | "grid11" => Some(Self::Grid11),
            "12" | "grid12" => Some(Self::Grid12),
            _ => None,
        }
    }
}

/// Computes normalized `(x, y, w, h)` cells in `[0.0, 1.0]` for preset grids.
fn normalized_cells(mode: LayoutMode, count: usize, work_width: i32) -> Vec<(f64, f64, f64, f64)> {
    match mode {
        LayoutMode::Chain => Vec::new(),
        LayoutMode::Grid2 => (0..count.min(2))
            .map(|i| (i as f64 / 2.0, 0.0, 0.5, 1.0))
            .collect(),
        LayoutMode::Grid3 => (0..count.min(3))
            .map(|i| (i as f64 / 3.0, 0.0, 1.0 / 3.0, 1.0))
            .collect(),
        LayoutMode::Grid2Plus1 => vec![
            (0.0, 0.0, 0.5, 0.5),
            (0.0, 0.5, 0.5, 0.5),
            (0.5, 0.0, 0.5, 1.0),
        ]
        .into_iter()
        .take(count)
        .collect(),
        LayoutMode::Grid1Plus2 => vec![
            (0.0, 0.0, 0.5, 1.0),
            (0.5, 0.0, 0.5, 0.5),
            (0.5, 0.5, 0.5, 0.5),
        ]
        .into_iter()
        .take(count)
        .collect(),
        LayoutMode::Grid4 => (0..count.min(4))
            .map(|i| ((i % 2) as f64 * 0.5, (i / 2) as f64 * 0.5, 0.5, 0.5))
            .collect(),
        LayoutMode::Grid5 => {
            // Top row: 3 equal windows; bottom row: 2 stretched windows.
            let mut cells = vec![
                (0.0, 0.0, 1.0 / 3.0, 0.5),
                (1.0 / 3.0, 0.0, 1.0 / 3.0, 0.5),
                (2.0 / 3.0, 0.0, 1.0 / 3.0, 0.5),
                (0.0, 0.5, 0.5, 0.5),
                (0.5, 0.5, 0.5, 0.5),
            ];
            cells.truncate(count);
            cells
        }
        LayoutMode::Grid6 => (0..count.min(6))
            .map(|i| {
                (
                    (i % 3) as f64 / 3.0,
                    (i / 3) as f64 * 0.5,
                    1.0 / 3.0,
                    0.5,
                )
            })
            .collect(),
        LayoutMode::Grid7 => {
            let mut cells = if work_width >= 2080 {
                // Ultrawide: 4 top + 3 bottom
                vec![
                    (0.0, 0.0, 0.25, 0.5),
                    (0.25, 0.0, 0.25, 0.5),
                    (0.5, 0.0, 0.25, 0.5),
                    (0.75, 0.0, 0.25, 0.5),
                    (0.0, 0.5, 1.0 / 3.0, 0.5),
                    (1.0 / 3.0, 0.5, 1.0 / 3.0, 0.5),
                    (2.0 / 3.0, 0.5, 1.0 / 3.0, 0.5),
                ]
            } else {
                // Standard <= 1920px: 3 + 3 + 1 so columns stay >= 1/3 width (above Windows min-width)
                let r = 1.0 / 3.0;
                vec![
                    (0.0, 0.0, r, r),
                    (r, 0.0, r, r),
                    (2.0 * r, 0.0, r, r),
                    (0.0, r, r, r),
                    (r, r, r, r),
                    (2.0 * r, r, r, r),
                    (0.0, 2.0 * r, 1.0, r),
                ]
            };
            cells.truncate(count);
            cells
        }
        LayoutMode::Grid8 => (0..count.min(8))
            .map(|i| ((i % 4) as f64 * 0.25, (i / 4) as f64 * 0.5, 0.25, 0.5))
            .collect(),
        LayoutMode::Grid9 => {
            let r = 1.0 / 3.0;
            (0..count.min(9))
                .map(|i| ((i % 3) as f64 * r, (i / 3) as f64 * r, r, r))
                .collect()
        }
        LayoutMode::Grid10 => {
            let r = 1.0 / 3.0;
            let mut cells = vec![
                (0.0, 0.0, 0.25, r),
                (0.25, 0.0, 0.25, r),
                (0.5, 0.0, 0.25, r),
                (0.75, 0.0, 0.25, r),
                (0.0, r, 0.25, r),
                (0.25, r, 0.25, r),
                (0.5, r, 0.25, r),
                (0.75, r, 0.25, r),
                (0.0, 2.0 * r, 0.5, r),
                (0.5, 2.0 * r, 0.5, r),
            ];
            cells.truncate(count);
            cells
        }
        LayoutMode::Grid11 => {
            let r = 1.0 / 3.0;
            let mut cells = vec![
                (0.0, 0.0, 0.25, r),
                (0.25, 0.0, 0.25, r),
                (0.5, 0.0, 0.25, r),
                (0.75, 0.0, 0.25, r),
                (0.0, r, 0.25, r),
                (0.25, r, 0.25, r),
                (0.5, r, 0.25, r),
                (0.75, r, 0.25, r),
                (0.0, 2.0 * r, r, r),
                (r, 2.0 * r, r, r),
                (2.0 * r, 2.0 * r, r, r),
            ];
            cells.truncate(count);
            cells
        }
        LayoutMode::Grid12 => {
            let r = 1.0 / 3.0;
            (0..count.min(12))
                .map(|i| ((i % 4) as f64 * 0.25, (i / 4) as f64 * r, 0.25, r))
                .collect()
        }
    }
}

/// Returns normalized `(x, y, w, h)` cells for rendering miniature layout previews.
pub fn preview_cells(mode: LayoutMode, work_width: i32) -> Vec<(f64, f64, f64, f64)> {
    match mode {
        LayoutMode::Chain => vec![(0.0, 0.0, 0.48, 1.0), (0.52, 0.0, 0.48, 1.0)],
        LayoutMode::Grid2 => normalized_cells(mode, 2, work_width),
        LayoutMode::Grid3 => normalized_cells(mode, 3, work_width),
        LayoutMode::Grid2Plus1 | LayoutMode::Grid1Plus2 => normalized_cells(mode, 3, work_width),
        LayoutMode::Grid4 => normalized_cells(mode, 4, work_width),
        LayoutMode::Grid5 => normalized_cells(mode, 5, work_width),
        LayoutMode::Grid6 => normalized_cells(mode, 6, work_width),
        LayoutMode::Grid7 => normalized_cells(mode, 7, work_width),
        LayoutMode::Grid8 => normalized_cells(mode, 8, work_width),
        LayoutMode::Grid9 => normalized_cells(mode, 9, work_width),
        LayoutMode::Grid10 => normalized_cells(mode, 10, work_width),
        LayoutMode::Grid11 => normalized_cells(mode, 11, work_width),
        LayoutMode::Grid12 => normalized_cells(mode, 12, work_width),
    }
}

/// Converts normalized grid cells into pixel `Rect`s inside `work_area` with `gap` and `margin`.
pub fn compute_grid_rects(
    mode: LayoutMode,
    work_area: Rect,
    count: usize,
    gap: i32,
    margin: i32,
) -> Vec<Rect> {
    let inner_x = work_area.x + margin;
    let inner_y = work_area.y + margin;
    let inner_w = (work_area.width - 2 * margin).max(1);
    let inner_h = (work_area.height - 2 * margin).max(1);
    let half_gap = gap / 2;

    normalized_cells(mode, count, work_area.width)
        .into_iter()
        .map(|(nx, ny, nw, nh)| {
            let x0 = inner_x + (nx * inner_w as f64).round() as i32;
            let y0 = inner_y + (ny * inner_h as f64).round() as i32;
            let x1 = inner_x + ((nx + nw) * inner_w as f64).round() as i32;
            let y1 = inner_y + ((ny + nh) * inner_h as f64).round() as i32;

            let left_pad = if nx > 0.001 { half_gap } else { 0 };
            let right_pad = if nx + nw < 0.999 { gap - half_gap } else { 0 };
            let top_pad = if ny > 0.001 { half_gap } else { 0 };
            let bot_pad = if ny + nh < 0.999 { gap - half_gap } else { 0 };

            Rect::new(
                x0 + left_pad,
                y0 + top_pad,
                (x1 - x0 - left_pad - right_pad).max(1),
                (y1 - y0 - top_pad - bot_pad).max(1),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_5_stretches_bottom_row() {
        let work = Rect::new(0, 0, 1920, 1080);
        let rects = compute_grid_rects(LayoutMode::Grid5, work, 5, 8, 8);
        assert_eq!(rects.len(), 5);
        assert!(rects[3].width > rects[0].width);
        assert_eq!(rects[3].y, rects[4].y);
    }

    #[test]
    fn layout_from_name_parses_all_variants() {
        for mode in ["chain", "2", "3", "2+1", "1+2", "4", "5", "6", "7", "8", "9", "10", "11", "12"] {
            assert!(LayoutMode::from_name(mode).is_some(), "failed on {mode}");
        }
    }

    #[test]
    fn grid_7_through_12_count_and_gapless() {
        let work = Rect::new(0, 0, 1920, 1080);
        let r7 = compute_grid_rects(LayoutMode::Grid7, work, 7, 0, 0);
        assert_eq!(r7.len(), 7);
        assert_eq!(r7[6].width, 1920);

        let r8 = compute_grid_rects(LayoutMode::Grid8, work, 8, 0, 0);
        assert_eq!(r8.len(), 8);
        assert_eq!(r8[3].right(), 1920);
        assert_eq!(r8[7].bottom(), 1080);

        let r9 = compute_grid_rects(LayoutMode::Grid9, work, 9, 0, 0);
        assert_eq!(r9.len(), 9);
        assert_eq!(r9[2].right(), 1920);
        assert_eq!(r9[8].bottom(), 1080);

        let r12 = compute_grid_rects(LayoutMode::Grid12, work, 12, 0, 0);
        assert_eq!(r12.len(), 12);
        assert_eq!(r12[3].right(), 1920);
        assert_eq!(r12[11].bottom(), 1080);
    }
}
