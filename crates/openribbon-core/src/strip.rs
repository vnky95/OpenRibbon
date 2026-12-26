use crate::layouts::{compute_grid_rects, LayoutMode, Rect};
use crate::spring::SpringAxis;
use serde::{Deserialize, Serialize};

pub type WindowId = isize;

pub const WIDTH_PRESETS: [f64; 6] = [0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 0.75, 1.0];
pub const CYCLE_PRESETS: [f64; 4] = [1.0 / 3.0, 0.5, 2.0 / 3.0, 1.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    West,
    East,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StackMode {
    #[default]
    VerticalSplit,
    Tabbed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub windows: Vec<WindowId>,
    pub width_ratio: f64,
    pub stack_mode: StackMode,
    pub active_tab: usize,
}

impl Column {
    pub fn single(win: WindowId, width_ratio: f64) -> Self {
        Self {
            windows: vec![win],
            width_ratio: width_ratio.clamp(0.15, 1.0),
            stack_mode: StackMode::VerticalSplit,
            active_tab: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowPlacement {
    pub window: WindowId,
    pub rect: Rect,
    pub cloak: bool,
}

#[derive(Debug, Clone)]
pub struct MonitorStrip {
    pub columns: Vec<Column>,
    pub floating: Vec<WindowId>,
    pub focused_col: usize,
    pub scroll_x: SpringAxis,
    pub layout_mode: LayoutMode,
    pub gap_px: i32,
    pub margin_px: i32,
    pub default_width_ratio: f64,
    minimum_widths: std::collections::HashMap<WindowId, i32>,
}

impl MonitorStrip {
    pub fn new(gap_px: i32, margin_px: i32, default_width_ratio: f64) -> Self {
        Self {
            columns: Vec::new(),
            floating: Vec::new(),
            focused_col: 0,
            scroll_x: SpringAxis::new(0.0),
            layout_mode: LayoutMode::Chain,
            gap_px,
            margin_px,
            default_width_ratio: default_width_ratio.clamp(0.15, 1.0),
            minimum_widths: Default::default(),
        }
    }

    pub fn contains_window(&self, win: WindowId) -> bool {
        self.floating.contains(&win) || self.columns.iter().any(|c| c.windows.contains(&win))
    }

    pub fn focused_window(&self) -> Option<WindowId> {
        let col = self.columns.get(self.focused_col)?;
        col.windows.get(col.active_tab).or_else(|| col.windows.first()).copied()
    }

    /// Inserts a new window immediately to the right of the focused column.
    pub fn insert_beside_focus(&mut self, win: WindowId, work_area: Rect) {
        if self.contains_window(win) {
            return;
        }
        let col = Column::single(win, self.default_width_ratio);
        if self.columns.is_empty() {
            self.columns.push(col);
            self.focused_col = 0;
        } else {
            let insert_idx = (self.focused_col + 1).min(self.columns.len());
            self.columns.insert(insert_idx, col);
            self.focused_col = insert_idx;
        }
        self.ensure_focused_visible(work_area);
    }

    pub fn remove_window(&mut self, win: WindowId, work_area: Rect) -> bool {
        self.minimum_widths.remove(&win);
        if let Some(pos) = self.floating.iter().position(|&w| w == win) {
            self.floating.remove(pos);
            return true;
        }
        for idx in 0..self.columns.len() {
            if let Some(w_pos) = self.columns[idx].windows.iter().position(|&w| w == win) {
                self.columns[idx].windows.remove(w_pos);
                if self.columns[idx].windows.is_empty() {
                    self.columns.remove(idx);
                    if self.focused_col >= self.columns.len() && !self.columns.is_empty() {
                        self.focused_col = self.columns.len() - 1;
                    }
                } else if self.columns[idx].active_tab >= self.columns[idx].windows.len() {
                    self.columns[idx].active_tab = self.columns[idx].windows.len() - 1;
                }
                self.ensure_focused_visible(work_area);
                if self.layout_mode == LayoutMode::Chain {
                    let end = (self.total_strip_width(work_area) - work_area.width).max(0);
                    self.scroll_x.target = self.scroll_x.target.min(end as f64);
                }
                return true;
            }
        }
        false
    }

    pub fn focus_window(&mut self, win: WindowId, work_area: Rect) -> bool {
        for (c_idx, col) in self.columns.iter_mut().enumerate() {
            if let Some(w_idx) = col.windows.iter().position(|&w| w == win) {
                col.active_tab = w_idx;
                self.focused_col = c_idx;
                self.ensure_focused_visible(work_area);
                return true;
            }
        }
        false
    }

    pub fn focus_delta(&mut self, delta: isize, work_area: Rect) -> Option<WindowId> {
        if self.columns.is_empty() {
            return None;
        }
        let next = (self.focused_col as isize + delta).clamp(0, self.columns.len() as isize - 1) as usize;
        self.focused_col = next;
        self.ensure_focused_visible(work_area);
        self.focused_window()
    }

    pub fn focus_first(&mut self, work_area: Rect) -> Option<WindowId> {
        if self.columns.is_empty() {
            return None;
        }
        self.focused_col = 0;
        self.ensure_focused_visible(work_area);
        self.focused_window()
    }

    pub fn focus_last(&mut self, work_area: Rect) -> Option<WindowId> {
        if self.columns.is_empty() {
            return None;
        }
        self.focused_col = self.columns.len() - 1;
        self.ensure_focused_visible(work_area);
        self.focused_window()
    }

    pub fn jump_to(&mut self, one_based_idx: usize, work_area: Rect) -> Option<WindowId> {
        if self.columns.is_empty() || one_based_idx == 0 {
            return None;
        }
        self.focused_col = (one_based_idx - 1).min(self.columns.len() - 1);
        self.ensure_focused_visible(work_area);
        self.focused_window()
    }

    pub fn swap_with_neighbour(&mut self, dir: Direction, work_area: Rect) -> bool {
        if self.columns.len() < 2 {
            return false;
        }
        let target = match dir {
            Direction::West if self.focused_col > 0 => self.focused_col - 1,
            Direction::East if self.focused_col + 1 < self.columns.len() => self.focused_col + 1,
            _ => return false,
        };
        self.columns.swap(self.focused_col, target);
        self.focused_col = target;
        self.ensure_focused_visible(work_area);
        true
    }

    /// Swap individual visible windows in reading order, even across row boundaries.
    pub fn swap_grid_window(&mut self, win: WindowId, dir: Direction, work_area: Rect) -> bool {
        if self.layout_mode == LayoutMode::Chain {
            return false;
        }
        let mut slots = self.compute_placements(work_area);
        slots.retain(|p| !p.cloak);
        // The 2+1 preset stores both left cells before the tall right cell.
        slots.sort_by_key(|p| (p.rect.y, p.rect.x));
        let Some(index) = slots.iter().position(|p| p.window == win) else {
            return false;
        };
        let neighbour = match dir {
            Direction::West if index > 0 => slots[index - 1].window,
            Direction::East if index + 1 < slots.len() => slots[index + 1].window,
            _ => return false,
        };
        // Grid flattens Chain stacks. Keep column sizes and stack boundaries intact.
        for id in self.columns.iter_mut().flat_map(|col| &mut col.windows) {
            if *id == win {
                *id = neighbour;
            } else if *id == neighbour {
                *id = win;
            }
        }
        self.focus_window(win, work_area)
    }

    pub fn set_width(&mut self, ratio: f64, work_area: Rect) {
        if let Some(col) = self.columns.get_mut(self.focused_col) {
            col.width_ratio = ratio.clamp(0.15, 1.0);
            self.ensure_focused_visible(work_area);
        }
    }

    pub fn cycle_width(&mut self, work_area: Rect) {
        let Some(col) = self.columns.get_mut(self.focused_col) else {
            return;
        };
        let next = CYCLE_PRESETS
            .iter()
            .find(|&&p| p > col.width_ratio + 0.02)
            .copied()
            .unwrap_or(CYCLE_PRESETS[0]);
        col.width_ratio = next;
        self.ensure_focused_visible(work_area);
    }

    /// Stacks the focused column into the column on its right (or left if at end).
    pub fn stack_with_next(&mut self, work_area: Rect) -> bool {
        if self.columns.len() < 2 {
            return false;
        }
        let (target_idx, src_idx) = if self.focused_col + 1 < self.columns.len() {
            (self.focused_col, self.focused_col + 1)
        } else {
            (self.focused_col - 1, self.focused_col)
        };
        let mut src = self.columns.remove(src_idx);
        self.columns[target_idx].windows.append(&mut src.windows);
        self.focused_col = target_idx;
        self.ensure_focused_visible(work_area);
        true
    }

    /// Splits a stacked column back into separate columns.
    pub fn unstack(&mut self, work_area: Rect) -> bool {
        let Some(col) = self.columns.get_mut(self.focused_col) else {
            return false;
        };
        if col.windows.len() <= 1 {
            return false;
        }
        let popped = col.windows.pop().unwrap();
        let width = col.width_ratio;
        let insert_idx = self.focused_col + 1;
        self.columns.insert(insert_idx, Column::single(popped, width));
        self.ensure_focused_visible(work_area);
        true
    }

    pub fn toggle_floating(&mut self, win: WindowId, work_area: Rect) -> bool {
        if let Some(pos) = self.floating.iter().position(|&w| w == win) {
            self.floating.remove(pos);
            self.insert_beside_focus(win, work_area);
            false
        } else if self.remove_window(win, work_area) {
            self.floating.push(win);
            true
        } else {
            false
        }
    }

    /// Switches to `mode` and places `win` at the requested 0-based `slot` index.
    pub fn place_window_at_slot(
        &mut self,
        win: WindowId,
        mode: LayoutMode,
        slot: usize,
        work_area: Rect,
    ) {
        self.floating.retain(|&w| w != win);
        let mut ordered: Vec<WindowId> = self
            .columns
            .iter()
            .flat_map(|c| c.windows.iter().copied())
            .filter(|&w| w != win)
            .collect();
        let target = slot.min(ordered.len());
        ordered.insert(target, win);

        self.columns = ordered
            .into_iter()
            .map(|w| Column::single(w, self.default_width_ratio))
            .collect();
        self.focused_col = target;
        self.layout_mode = mode;
        self.ensure_focused_visible(work_area);
    }

    /// Smoothly pans the strip horizontally (e.g., from Alt + Scroll) and focuses the landed column.
    pub fn pan_by(&mut self, delta_px: f64, work_area: Rect) -> Option<WindowId> {
        if self.columns.is_empty() {
            return None;
        }
        let max_scroll = (self.total_strip_width(work_area) - work_area.width).max(0) as f64;
        self.scroll_x.target = (self.scroll_x.target + delta_px).clamp(0.0, max_scroll);
        let center_x = self.scroll_x.target + work_area.width as f64 / 2.0;
        let mut cursor = self.margin_px as f64;
        for (idx, col) in self.columns.iter().enumerate() {
            let w = self.column_pixel_width(col, work_area) as f64;
            if center_x <= cursor + w + self.gap_px as f64 / 2.0 {
                self.focused_col = idx;
                break;
            }
            cursor += w + self.gap_px as f64;
        }
        self.focused_window()
    }

    /// Remember only widths that the OS actually clamped after a resize.
    pub fn record_minimum_width(&mut self, win: WindowId, width: i32) {
        self.minimum_widths.insert(win, width);
    }

    fn column_pixel_width(&self, col: &Column, work_area: Rect) -> i32 {
        let usable = (work_area.width - 2 * self.margin_px).max(1);
        let requested = (usable as f64 * col.width_ratio).round() as i32;
        col.windows
            .iter()
            .filter_map(|win| self.minimum_widths.get(win).copied())
            .fold(requested, i32::max)
    }

    fn total_strip_width(&self, work_area: Rect) -> i32 {
        if self.columns.is_empty() {
            return 0;
        }
        let cols_w: i32 = self
            .columns
            .iter()
            .map(|c| self.column_pixel_width(c, work_area))
            .sum();
        let gaps = (self.columns.len().saturating_sub(1) as i32) * self.gap_px;
        cols_w + gaps + 2 * self.margin_px
    }

    /// Adjusts `scroll_x.target` minimally so the focused column fits inside `work_area`.
    pub fn ensure_focused_visible(&mut self, work_area: Rect) {
        if self.columns.is_empty() || self.layout_mode != LayoutMode::Chain {
            return;
        }
        let mut col_left = self.margin_px;
        for i in 0..self.focused_col {
            col_left += self.column_pixel_width(&self.columns[i], work_area) + self.gap_px;
        }
        let col_w = self.column_pixel_width(&self.columns[self.focused_col], work_area);
        let col_right = col_left + col_w;

        let view_left = self.scroll_x.target.round() as i32;
        let view_right = view_left + work_area.width;

        if col_left - self.margin_px < view_left {
            self.scroll_x.target = (col_left - self.margin_px).max(0) as f64;
        } else if col_right + self.margin_px > view_right {
            self.scroll_x.target = (col_right + self.margin_px - work_area.width).max(0) as f64;
        }
    }

    /// Computes exact pixel rectangles and `DWMWA_CLOAK` flags for all managed windows.
    pub fn compute_placements(&self, work_area: Rect) -> Vec<WindowPlacement> {
        if self.columns.is_empty() {
            return Vec::new();
        }
        if self.layout_mode != LayoutMode::Chain {
            let windows: Vec<WindowId> = self.columns.iter().flat_map(|c| c.windows.iter().copied()).collect();
            let rects = compute_grid_rects(
                self.layout_mode,
                work_area,
                windows.len(),
                self.gap_px,
                self.margin_px,
            );
            let mut out = Vec::with_capacity(windows.len());
            for (idx, win) in windows.into_iter().enumerate() {
                if let Some(&rect) = rects.get(idx) {
                    out.push(WindowPlacement { window: win, rect, cloak: false });
                } else {
                    out.push(WindowPlacement { window: win, rect: work_area, cloak: true });
                }
            }
            return out;
        }

        let scroll = self.scroll_x.value.round() as i32;
        let mut cursor_x = work_area.x + self.margin_px - scroll;
        let top_y = work_area.y + self.margin_px;
        let col_h = (work_area.height - 2 * self.margin_px).max(1);
        let mut out = Vec::new();

        for col in &self.columns {
            let col_w = self.column_pixel_width(col, work_area);
            let col_rect = Rect::new(cursor_x, top_y, col_w, col_h);
            let off_screen = col_rect.is_horizontally_outside(work_area);

            match col.stack_mode {
                StackMode::VerticalSplit => {
                    let n = col.windows.len().max(1) as i32;
                    let total_gaps = (n - 1) * self.gap_px;
                    let each_h = ((col_h - total_gaps) / n).max(1);
                    for (i, &win) in col.windows.iter().enumerate() {
                        let y = top_y + i as i32 * (each_h + self.gap_px);
                        let h = if i as i32 == n - 1 {
                            (top_y + col_h) - y
                        } else {
                            each_h
                        };
                        out.push(WindowPlacement {
                            window: win,
                            rect: Rect::new(cursor_x, y, col_w, h.max(1)),
                            cloak: off_screen,
                        });
                    }
                }
                StackMode::Tabbed => {
                    for (i, &win) in col.windows.iter().enumerate() {
                        out.push(WindowPlacement {
                            window: win,
                            rect: col_rect,
                            cloak: off_screen || i != col.active_tab,
                        });
                    }
                }
            }
            cursor_x += col_w + self.gap_px;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_swap_crosses_rows_and_leaves_overflow_minimized() {
        let work = Rect::new(0, 0, 1920, 1080);
        let mut strip = MonitorStrip::new(0, 0, 0.5);
        for win in 1..=7 {
            strip.insert_beside_focus(win, work);
        }
        assert!(!strip.swap_grid_window(4, Direction::West, work));
        strip.layout_mode = LayoutMode::Grid6;
        let before = strip.compute_placements(work);
        assert!(strip.swap_grid_window(4, Direction::West, work));
        let after = strip.compute_placements(work);
        assert_eq!(after[2].window, 4);
        assert_eq!(after[3].window, 3);
        assert_eq!(strip.focused_window(), Some(4));
        assert!(strip.swap_grid_window(4, Direction::East, work));
        assert!(!strip.swap_grid_window(1, Direction::West, work));
        assert!(!strip.swap_grid_window(6, Direction::East, work));
        assert!(!strip.swap_grid_window(7, Direction::West, work));
        assert!(!strip.swap_grid_window(99, Direction::West, work));
        assert_eq!(strip.compute_placements(work), before);
        assert!(before[6].cloak);
    }

    #[test]
    fn grid_swap_uses_visual_order_and_moves_only_one_stack_member() {
        let work = Rect::new(0, 0, 1920, 1080);
        let mut strip = MonitorStrip::new(0, 0, 0.5);
        strip.insert_beside_focus(1, work);
        strip.insert_beside_focus(2, work);
        strip.focus_first(work);
        strip.stack_with_next(work);
        strip.insert_beside_focus(3, work);
        strip.layout_mode = LayoutMode::Grid2Plus1;
        assert!(strip.swap_grid_window(1, Direction::East, work));
        assert_eq!(strip.columns[0].windows, [3, 2]);
        assert_eq!(strip.columns[1].windows, [1]);
        assert_eq!(strip.focused_window(), Some(1));
        assert!(strip.swap_grid_window(1, Direction::East, work));
        assert_eq!(strip.columns[0].windows, [3, 1]);
        assert_eq!(strip.focused_window(), Some(1));
    }

    #[test]
    fn closing_rightmost_window_fills_the_vacated_space() {
        let work = Rect::new(0, 0, 1920, 1080);
        let mut strip = MonitorStrip::new(0, 0, 0.5);
        for window in 1..=3 {
            strip.insert_beside_focus(window, work);
        }
        assert_eq!(strip.scroll_x.target, 960.0);
        strip.remove_window(3, work);
        assert_eq!(strip.scroll_x.target, 0.0);
    }

    #[test]
    fn chain_reserves_clamped_width_through_scroll_and_return() {
        let work = Rect::new(0, 0, 1920, 1080);
        let mut strip = MonitorStrip::new(0, 0, 0.5);
        for win in 1..=4 {
            strip.insert_beside_focus(win, work);
        }
        // OBS accepts 1040 pixels when asked for 960.
        let obs_width = 1040;
        strip.record_minimum_width(1, obs_width);
        for offset in [0, 500, 960, 1040, 1500, 960, 0] {
            strip.scroll_x.value = offset as f64;
            let p = strip.compute_placements(work);
            assert_eq!(p[1].rect.x, p[0].rect.x + obs_width);
            assert_eq!(p[0].cloak, offset >= obs_width);
        }
        strip.pan_by(10000.0, work);
        assert_eq!(strip.scroll_x.target, 2000.0);
    }

    #[test]
    fn insert_beside_focus_tiles_into_grid() {
        let work = Rect::new(0, 0, 1920, 1080);
        let mut strip = MonitorStrip::new(0, 0, 0.5);
        strip.insert_beside_focus(1, work);
        strip.insert_beside_focus(2, work);

        assert_eq!(strip.columns.len(), 2);
        assert_eq!(strip.focused_col, 1);
        let placements = strip.compute_placements(work);
        assert_eq!(placements.len(), 2);
        assert_eq!(placements[0].rect.width, 960);
        assert_eq!(placements[1].rect.width, 960);
    }

    #[test]
    fn chain_scrolls_without_shrinking() {
        let work = Rect::new(0, 0, 1920, 1080);
        let mut strip = MonitorStrip::new(0, 0, 0.5);
        strip.layout_mode = LayoutMode::Chain;
        strip.insert_beside_focus(1, work);
        strip.insert_beside_focus(2, work);
        strip.insert_beside_focus(3, work);

        assert_eq!(strip.columns.len(), 3);
        assert!(strip.scroll_x.target > 0.0);
        strip.scroll_x.snap_to(strip.scroll_x.target);
        let placements = strip.compute_placements(work);
        assert!(placements[0].cloak);
        assert!(!placements[2].cloak);
    }

    #[test]
    fn stack_and_unstack_roundtrip() {
        let work = Rect::new(0, 0, 1920, 1080);
        let mut strip = MonitorStrip::new(12, 12, 0.5);
        strip.insert_beside_focus(10, work);
        strip.insert_beside_focus(20, work);
        strip.focus_first(work);
        assert!(strip.stack_with_next(work));
        assert_eq!(strip.columns.len(), 1);
        assert_eq!(strip.columns[0].windows, vec![10, 20]);

        assert!(strip.unstack(work));
        assert_eq!(strip.columns.len(), 2);
    }
}
