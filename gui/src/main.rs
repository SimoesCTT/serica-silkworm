//! Serica desktop GUI (Linux/Windows/macOS) — same Rust engine as Android + CLI.
use eframe::egui;
use serica_core::*;
use std::fs;
use std::path::PathBuf;

const GOLD: egui::Color32 = egui::Color32::from_rgb(212, 175, 55);
const CREAM: egui::Color32 = egui::Color32::from_rgb(238, 230, 210);

struct SericaApp {
    stage: usize, // 1..=6
    batch: String,
    temp: f32, rh: f32, co2: f32, nh3: f32, leaf: f32, lux: f32,
    use_co2: bool, use_nh3: bool, use_leaf: bool, use_lux: bool,
    larvae: u32, price: f32,
    report: String,
    score: Option<f64>,
    actuators: Option<Actuators>,
    history: Vec<(f32, f32)>,
    pro_code: String,
    pro_active: bool,
    status: String,
    temp_pid: Pid, rh_pid: Pid,
}

impl Default for SericaApp {
    fn default() -> Self {
        let mut app = SericaApp {
            stage: 5, batch: "Batch 1".into(),
            temp: 24.5, rh: 72.0, co2: 900.0, nh3: 4.0, leaf: 72.0, lux: 200.0,
            use_co2: false, use_nh3: false, use_leaf: false, use_lux: false,
            larvae: 20000, price: 8.0,
            report: String::new(), score: None, actuators: None,
            history: Vec::new(), pro_code: String::new(), pro_active: false,
            status: "Enter a reading and press Analyze.".into(),
            temp_pid: Pid::new(18.0, 0.02, 2.0), rh_pid: Pid::new(2.0, 0.005, 0.0),
        };
        app.load_history();
        app.analyze(false);
        app
    }
}

impl SericaApp {
    fn history_path(&self) -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let safe: String = self.batch.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
        PathBuf::from(home).join(".serica").join(format!("history_{safe}.csv"))
    }
    fn load_history(&mut self) {
        self.history.clear();
        if let Ok(text) = fs::read_to_string(self.history_path()) {
            if let Ok(rs) = parse_csv(&text) {
                self.history = rs.iter().map(|r| (r.temp_c as f32, r.rh as f32)).collect();
            }
        }
    }
    fn reading(&self) -> Reading {
        let mut r = Reading::new(self.temp as f64, self.rh as f64);
        if self.use_co2 { r.co2_ppm = Some(self.co2 as f64); }
        if self.use_nh3 { r.ammonia_ppm = Some(self.nh3 as f64); }
        if self.use_leaf { r.leaf_moisture_pct = Some(self.leaf as f64); }
        if self.use_lux { r.light_lux = Some(self.lux as f64); }
        r
    }
    fn analyze(&mut self, save: bool) {
        let stage = Stage::from_u8(self.stage as u8);
        let r = self.reading();
        self.score = Some(assess(stage, &r).score);
        self.actuators = Some(actuators(stage, &r, &mut self.temp_pid, &mut self.rh_pid, 60.0));
        self.report = report(stage, &r, self.larvae, self.price as f64);
        if save {
            let path = self.history_path();
            if let Some(dir) = path.parent() { let _ = fs::create_dir_all(dir); }
            let mut rows: Vec<Reading> = fs::read_to_string(&path)
                .ok().and_then(|t| parse_csv(&t).ok()).unwrap_or_default();
            rows.push(r);
            if !self.pro_active && rows.len() > 168 { rows = rows.split_off(rows.len() - 168); }
            match fs::write(&path, to_csv(&rows)) {
                Ok(()) => self.status = format!("Saved reading to {} ({} total).", path.display(), rows.len()),
                Err(e) => self.status = format!("Could not save: {e}"),
            }
            self.load_history();
        }
    }
}

impl eframe::App for SericaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
        style.visuals.dark_mode = true;
        style.visuals.panel_fill = egui::Color32::from_rgb(14, 14, 18);
        style.visuals.window_fill = egui::Color32::from_rgb(14, 14, 18);
        style.visuals.override_text_color = Some(CREAM);
        style.visuals.selection.bg_fill = GOLD;
        ctx.set_style_of(egui::Theme::Dark, style);

        egui::Panel::left("inputs").resizable(true).default_size(330.0).show(ui, |ui| {
            ui.colored_label(GOLD, egui::RichText::new("SERICA").size(34.0).strong());
            ui.label("Silkworm sericulture monitor — instar-aware climate, offline.");
            ui.separator();
            ui.label("Batch name");
            if ui.text_edit_singleline(&mut self.batch).changed() { self.load_history(); }
            ui.label("Stage");
            egui::ComboBox::from_id_salt("stage")
                .selected_text(Stage::from_u8(self.stage as u8).name())
                .show_ui(ui, |ui| {
                    for n in 1..=6usize {
                        ui.selectable_value(&mut self.stage, n, Stage::from_u8(n as u8).name());
                    }
                });
            let (tlo, thi, rlo, rhi) = Stage::from_u8(self.stage as u8).targets();
            ui.colored_label(GOLD, format!("Target {tlo:.1}–{thi:.1} °C · {rlo:.0}–{rhi:.0}% RH"));
            ui.separator();
            ui.add(egui::Slider::new(&mut self.temp, 10.0..=40.0).text("Temperature °C"));
            ui.add(egui::Slider::new(&mut self.rh, 20.0..=100.0).text("Humidity %RH"));
            ui.checkbox(&mut self.use_co2, "CO₂ sensor");
            if self.use_co2 { ui.add(egui::Slider::new(&mut self.co2, 350.0..=5000.0).text("CO₂ ppm")); }
            ui.checkbox(&mut self.use_nh3, "Ammonia sensor");
            if self.use_nh3 { ui.add(egui::Slider::new(&mut self.nh3, 0.0..=60.0).text("Ammonia ppm")); }
            ui.checkbox(&mut self.use_leaf, "Leaf moisture");
            if self.use_leaf { ui.add(egui::Slider::new(&mut self.leaf, 40.0..=95.0).text("Leaf moisture %")); }
            ui.checkbox(&mut self.use_lux, "Light sensor");
            if self.use_lux { ui.add(egui::Slider::new(&mut self.lux, 0.0..=3000.0).text("Light lux")); }
            ui.add(egui::Slider::new(&mut self.larvae, 100..=200000).text("Larvae in batch"));
            ui.add(egui::Slider::new(&mut self.price, 0.0..=50.0).text("Cocoon price /kg"));
            ui.separator();
            if ui.add_sized([ui.available_width(), 42.0],
                egui::Button::new(egui::RichText::new("Analyze & save reading").strong())).clicked() {
                self.analyze(true);
            }
            if ui.button("Analyze only (don't save)").clicked() { self.analyze(false); }
            ui.label(&self.status);
            ui.separator();
            if self.pro_active {
                ui.colored_label(GOLD, "SERICA PRO active — unlimited batches, full history.");
            } else {
                ui.label("Free: 1 batch, 7-day history. Serica Pro US$9/month: unlimited batches, full history, CSV export.");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.pro_code);
                    if ui.button("Unlock Pro").clicked() {
                        let month = self.pro_code.trim().to_uppercase()
                            .split('-').nth(1).unwrap_or("").to_string();
                        if pro::verify_pro(&self.pro_code, &month) {
                            self.pro_active = true;
                            self.status = format!("Pro unlocked for {month}.");
                        } else {
                            self.status = "Invalid or expired code. Email amexsimoes@gmail.com to subscribe.".into();
                        }
                    }
                });
            }
            ui.separator();
            ui.small("Environmental guidance only — Serica does not diagnose disease. Pebrine/flacherie confirmation needs microscopic examination.");
        });

        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(score) = self.score {
                let color = if score >= 75.0 { egui::Color32::from_rgb(120, 200, 120) }
                    else if score >= 55.0 { GOLD } else { egui::Color32::from_rgb(230, 90, 80) };
                ui.horizontal(|ui| {
                    ui.colored_label(color, egui::RichText::new(format!("Health {score:.0}/100")).size(30.0).strong());
                    ui.add(egui::ProgressBar::new((score / 100.0) as f32).desired_width(320.0));
                });
            }
            if let Some(a) = self.actuators {
                ui.horizontal(|ui| {
                    for (label, v) in [("Heater", a.heater_pct), ("Fan", a.fan_pct),
                                       ("Humidifier", a.humidifier_pct), ("Dehumidify", a.dehumidify_pct)] {
                        ui.vertical(|ui| {
                            ui.label(label);
                            ui.add(egui::ProgressBar::new((v / 100.0) as f32)
                                .text(format!("{v:.0}%")).desired_width(120.0));
                        });
                    }
                });
            }
            ui.separator();
            ui.label(egui::RichText::new("History — temperature (gold) · humidity (green)").small());
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), 220.0), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(18, 18, 22));
            for i in 1..4 {
                let y = rect.top() + rect.height() * i as f32 / 4.0;
                painter.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(60, 60, 66)));
            }
            let draw = |vals: &[f32], color: egui::Color32| {
                if vals.len() < 2 { return; }
                let lo = vals.iter().cloned().fold(f32::INFINITY, f32::min);
                let hi = vals.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
                let span = if hi - lo < 0.1 { 1.0 } else { hi - lo };
                let pts: Vec<egui::Pos2> = vals.iter().enumerate().map(|(i, v)| {
                    egui::pos2(
                        rect.left() + rect.width() * i as f32 / (vals.len() - 1) as f32,
                        rect.bottom() - 12.0 - (v - lo) / span * (rect.height() - 24.0))
                }).collect();
                painter.add(egui::Shape::line(pts, egui::Stroke::new(2.5_f32, color)));
            };
            draw(&self.history.iter().map(|h| h.0).collect::<Vec<_>>(), GOLD);
            draw(&self.history.iter().map(|h| h.1).collect::<Vec<_>>(),
                 egui::Color32::from_rgb(120, 200, 120));
            if self.history.len() < 2 {
                painter.text(rect.center(), egui::Align2::CENTER_CENTER,
                    "Save readings to build the history chart",
                    egui::FontId::proportional(15.0), CREAM);
            }
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(egui::RichText::new(&self.report).monospace().size(14.0));
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([860.0, 560.0])
            .with_title("Serica — Silkworm Sericulture Monitor"),
        ..Default::default()
    };
    eframe::run_native("Serica", options,
        Box::new(|_cc| Ok(Box::new(SericaApp::default()))))
}
