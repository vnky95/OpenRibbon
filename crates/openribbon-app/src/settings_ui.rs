use eframe::egui;
use openribbon_core::Config;
use std::path::PathBuf;

pub fn open_settings_window(initial: Config, config_path: PathBuf, on_save: Box<dyn Fn(Config) + Send>) {
    std::thread::spawn(move || {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([440.0, 420.0])
                .with_title("OpenRibbon Settings"),
            ..Default::default()
        };
        let app = SettingsApp {
            cfg: initial,
            config_path,
            status: String::new(),
            on_save,
        };
        let _ = eframe::run_native(
            "OpenRibbon Settings",
            options,
            Box::new(|_cc| Ok(Box::new(app))),
        );
    });
}

struct SettingsApp {
    cfg: Config,
    config_path: PathBuf,
    status: String,
    on_save: Box<dyn Fn(Config) + Send>,
}

impl eframe::App for SettingsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("OpenRibbon Settings");
            ui.separator();

            ui.add(
                egui::Slider::new(&mut self.cfg.spring_duration_ms, 80.0..=600.0)
                    .text("Spring Duration (ms)"),
            );
            ui.add(
                egui::Slider::new(&mut self.cfg.spring_damping, 0.4..=1.8)
                    .text("Spring Damping"),
            );
            ui.add(egui::Slider::new(&mut self.cfg.gap_px, 0..=32).text("Gap (px)"));
            ui.add(egui::Slider::new(&mut self.cfg.margin_px, 0..=32).text("Margin (px)"));
            ui.add(
                egui::Slider::new(&mut self.cfg.default_width_ratio, 0.25..=1.0)
                    .text("Default Column Width"),
            );

            ui.separator();
            ui.checkbox(&mut self.cfg.scroll_pan.enabled, "Enable Alt + Scroll Panning");
            ui.add(
                egui::Slider::new(&mut self.cfg.scroll_pan.sensitivity, 0.2..=3.0)
                    .text("Scroll Pan Sensitivity"),
            );

            ui.separator();
            if ui.button("Save & Apply").clicked() {
                if let Some(parent) = self.config_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match self.cfg.to_toml_string() {
                    Ok(toml_str) => {
                        if let Err(e) = std::fs::write(&self.config_path, toml_str) {
                            self.status = format!("Write error: {e}");
                        } else {
                            (self.on_save)(self.cfg.clone());
                            self.status = "Saved & applied.".into();
                        }
                    }
                    Err(e) => self.status = format!("Serialize error: {e}"),
                }
            }
            if !self.status.is_empty() {
                ui.label(&self.status);
            }
            ui.add_space(8.0);
            ui.small(format!("Config: {}", self.config_path.display()));
        });
    }
}
