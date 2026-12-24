use eframe::egui;
use openribbon_core::{preview_cells, LayoutMode, Rect, WindowId};
use std::sync::{Arc, Mutex};

pub const OVERLAY_TITLE: &str = "OpenRibbon Snap Overlay";
const OVERLAY_W: i32 = 640;
const OVERLAY_H: i32 = 290;
const CARD_COLS: usize = 5;
const PAD: i32 = 12;
const CARD_GAP: i32 = 10;

#[derive(Debug, Clone)]
pub struct OverlayState {
    pub visible: bool,
    pub bounds: Rect,
    pub work_width: i32,
    pub dragging_win: Option<WindowId>,
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub hovered: Option<(LayoutMode, usize)>,
    pub ctx: Option<egui::Context>,
}

impl Default for OverlayState {
    fn default() -> Self {
        Self {
            visible: false,
            bounds: Rect::new(-10000, -10000, OVERLAY_W, OVERLAY_H),
            work_width: 1920,
            dragging_win: None,
            cursor_x: 0,
            cursor_y: 0,
            hovered: None,
            ctx: None,
        }
    }
}

impl OverlayState {
    pub fn wake(&self) {
        if let Some(ctx) = &self.ctx {
            ctx.request_repaint();
        }
    }
    pub fn update_hover(&mut self) {
        if !self.visible {
            self.hovered = None;
            return;
        }
        let card_w = (self.bounds.width - 2 * PAD - CARD_GAP) / CARD_COLS as i32;
        let rows = (LayoutMode::ALL.len() + CARD_COLS - 1) / CARD_COLS;
        let header_h = 28;
        let card_h = (self.bounds.height - header_h - 2 * PAD - (rows as i32 - 1) * CARD_GAP) / rows as i32;

        let lx = self.cursor_x - self.bounds.x;
        let ly = self.cursor_y - self.bounds.y;

        for (idx, &mode) in LayoutMode::ALL.iter().enumerate() {
            let col = (idx % CARD_COLS) as i32;
            let row = (idx / CARD_COLS) as i32;
            let cx = PAD + col * (card_w + CARD_GAP);
            let cy = header_h + PAD + row * (card_h + CARD_GAP);
            if lx >= cx && lx <= cx + card_w && ly >= cy && ly <= cy + card_h {
                let inner_x = cx + 6;
                let inner_y = cy + 6;
                let inner_w = (card_w - 12).max(1);
                let inner_h = (card_h - 22).max(1);
                let cells = preview_cells(mode, self.work_width);
                for (slot, &(nx, ny, nw, nh)) in cells.iter().enumerate() {
                    let zx = inner_x + (nx * inner_w as f64) as i32;
                    let zy = inner_y + (ny * inner_h as f64) as i32;
                    let zw = (nw * inner_w as f64) as i32;
                    let zh = (nh * inner_h as f64) as i32;
                    if lx >= zx && lx <= zx + zw && ly >= zy && ly <= zy + zh {
                        self.hovered = Some((mode, slot));
                        return;
                    }
                }
                self.hovered = Some((mode, 0));
                return;
            }
        }
        self.hovered = None;
    }
}

pub fn spawn_snap_overlay() -> Arc<Mutex<OverlayState>> {
    let state = Arc::new(Mutex::new(OverlayState::default()));
    let ui_state = Arc::clone(&state);

    std::thread::spawn(move || {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([OVERLAY_W as f32, OVERLAY_H as f32])
                .with_position([-10000.0, -10000.0])
                .with_decorations(false)
                .with_always_on_top()
                .with_mouse_passthrough(true)
                .with_taskbar(false)
                .with_transparent(true),
            ..Default::default()
        };
        let app = SnapOverlayApp {
            state: ui_state.clone(),
        };
        let _ = eframe::run_native(
            OVERLAY_TITLE,
            options,
            Box::new(move |cc| {
                if let Ok(mut g) = ui_state.lock() {
                    g.ctx = Some(cc.egui_ctx.clone());
                }
                Ok(Box::new(app))
            }),
        );
    });

    state
}

struct SnapOverlayApp {
    state: Arc<Mutex<OverlayState>>,
}

impl eframe::App for SnapOverlayApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let snap = self.state.lock().map(|g| g.clone()).unwrap_or_default();

        if !snap.visible {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));

        let panel_frame = egui::Frame::none()
            .fill(egui::Color32::from_rgba_premultiplied(20, 24, 34, 235))
            .rounding(egui::Rounding::same(12.0))
            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(70, 90, 130)));

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ctx, |ui| {
                let painter = ui.painter();
                let rect = ui.max_rect();
                painter.text(
                    egui::pos2(rect.center().x, rect.top() + 16.0),
                    egui::Align2::CENTER_CENTER,
                    "Drop to Snap Layout",
                    egui::FontId::proportional(13.0),
                    egui::Color32::from_rgb(226, 232, 240),
                );

                let ppp = ctx.pixels_per_point();
                let card_w = ((OVERLAY_W - 2 * PAD - CARD_GAP) as f32 / CARD_COLS as f32) / ppp;
                let rows = (LayoutMode::ALL.len() + CARD_COLS - 1) / CARD_COLS;
                let header_h = 28.0 / ppp;
                let card_h = ((OVERLAY_H - 28 - 2 * PAD - (rows as i32 - 1) * CARD_GAP) as f32
                    / rows as f32)
                    / ppp;
                let pad = PAD as f32 / ppp;
                let gap = CARD_GAP as f32 / ppp;

                for (idx, &mode) in LayoutMode::ALL.iter().enumerate() {
                    let col = (idx % CARD_COLS) as f32;
                    let row = (idx / CARD_COLS) as f32;
                    let cx = rect.left() + pad + col * (card_w + gap);
                    let cy = rect.top() + header_h + pad + row * (card_h + gap);
                    let card_rect = egui::Rect::from_min_size(
                        egui::pos2(cx, cy),
                        egui::vec2(card_w, card_h),
                    );
                    let is_card_hovered = snap.hovered.map(|(m, _)| m == mode).unwrap_or(false);
                    painter.rect(
                        card_rect,
                        6.0,
                        egui::Color32::from_rgb(30, 36, 50),
                        egui::Stroke::new(
                            1.0_f32,
                            if is_card_hovered {
                                egui::Color32::from_rgb(96, 165, 250)
                            } else {
                                egui::Color32::from_rgb(55, 65, 85)
                            },
                        ),
                    );

                    let inner_x = cx + 6.0 / ppp;
                    let inner_y = cy + 6.0 / ppp;
                    let inner_w = card_w - 12.0 / ppp;
                    let inner_h = card_h - 22.0 / ppp;
                    for (slot, &(nx, ny, nw, nh)) in
                        preview_cells(mode, snap.work_width).iter().enumerate()
                    {
                        let z_rect = egui::Rect::from_min_size(
                            egui::pos2(
                                inner_x + nx as f32 * inner_w + 1.5,
                                inner_y + ny as f32 * inner_h + 1.5,
                            ),
                            egui::vec2(
                                (nw as f32 * inner_w - 3.0).max(2.0),
                                (nh as f32 * inner_h - 3.0).max(2.0),
                            ),
                        );
                        let active = snap.hovered == Some((mode, slot));
                        painter.rect(
                            z_rect,
                            3.0,
                            if active {
                                egui::Color32::from_rgb(59, 130, 246)
                            } else {
                                egui::Color32::from_rgb(71, 85, 105)
                            },
                            egui::Stroke::NONE,
                        );
                    }

                    let short_name = match mode {
                        LayoutMode::Chain => "Chain",
                        LayoutMode::Grid2 => "2",
                        LayoutMode::Grid3 => "3",
                        LayoutMode::Grid2Plus1 => "2+1",
                        LayoutMode::Grid1Plus2 => "1+2",
                        LayoutMode::Grid4 => "4",
                        LayoutMode::Grid5 => "5",
                        LayoutMode::Grid6 => "6",
                        LayoutMode::Grid7 => "7",
                        LayoutMode::Grid8 => "8",
                        LayoutMode::Grid9 => "9",
                        LayoutMode::Grid10 => "10",
                        LayoutMode::Grid11 => "11",
                        LayoutMode::Grid12 => "12",
                    };
                    painter.text(
                        egui::pos2(card_rect.center().x, card_rect.bottom() - 8.0 / ppp),
                        egui::Align2::CENTER_CENTER,
                        short_name,
                        egui::FontId::proportional(10.0),
                        egui::Color32::from_rgb(180, 190, 210),
                    );
                }
            });
    }
}

pub fn monitor_overlay_bounds(work_area: Rect) -> Rect {
    let x = work_area.x + ((work_area.width - OVERLAY_W) / 2).max(0);
    let y = (work_area.bottom() - OVERLAY_H - 12).max(work_area.y);
    Rect::new(x, y, OVERLAY_W, OVERLAY_H)
}
