use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{self, Color32, RichText};

use crate::config::{Config, ModEntry, PLATFORMS};
use crate::engine::{Engine, EngineEvent, RunResult};
use crate::mods::{self, ModInfo};

/// Upper bound of the kept log lines; the engine can log a lot.
const MAX_LOG_LINES: usize = 10_000;

struct LogLine {
    text: String,
    is_error: bool,
}

enum RunState {
    Idle,
    Running(Receiver<EngineEvent>),
}

pub struct NemesisApp {
    config: Config,
    mods: Vec<ModInfo>,
    state: RunState,
    progress: Option<(u32, u32)>,
    last_result: Option<RunResult>,
    log: Vec<LogLine>,
}

impl NemesisApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, config: Config) -> Self {
        let mut app = Self {
            config,
            mods: Vec::new(),
            state: RunState::Idle,
            progress: None,
            last_result: None,
            log: Vec::new(),
        };
        app.reload_mods();
        app
    }

    fn is_running(&self) -> bool {
        matches!(self.state, RunState::Running(_))
    }

    fn reload_mods(&mut self) {
        self.store_mod_order();
        self.mods = mods::scan(&self.config.engine_dir().join("mods"), &self.config.mods);
    }

    fn store_mod_order(&mut self) {
        if self.mods.is_empty() {
            return;
        }

        self.config.mods = self
            .mods
            .iter()
            .map(|info| ModEntry { code: info.code.clone(), checked: info.checked })
            .collect();
    }

    fn save_config(&mut self) {
        self.store_mod_order();

        if let Err(error) = self.config.save() {
            self.push_log(format!("[ERROR] Failed to save settings: {error}"));
        }
    }

    fn push_log(&mut self, text: String) {
        for line in text.lines() {
            self.log.push(LogLine { is_error: line.starts_with("[ERROR]"), text: line.to_owned() });
        }

        if self.log.len() > MAX_LOG_LINES {
            self.log.drain(..self.log.len() - MAX_LOG_LINES);
        }
    }

    /// Command line style arguments for the engine. `-m` must be last.
    fn engine_args(&self) -> Vec<String> {
        let exe = if cfg!(windows) { "Nemesis_Core_Engine.exe" } else { "Nemesis_Core_Engine" };
        let mut args = vec![
            self.config.engine_dir().join(exe).to_string_lossy().into_owned(),
            "-p".to_owned(),
            self.config.platform.clone(),
            "-d".to_owned(),
            self.config.data_dir.clone(),
        ];

        if !self.config.stage_dir.is_empty() {
            args.push("-o".to_owned());
            args.push(self.config.stage_dir.clone());
        }

        args.push("-m".to_owned());
        args.extend(self.mods.iter().filter(|info| info.checked).map(|info| info.code.clone()));
        args
    }

    fn start(&mut self, ctx: &egui::Context) {
        self.save_config();
        self.log.clear();
        self.progress = None;
        self.last_result = None;

        let args = self.engine_args();
        let (sender, receiver) = channel();
        let ctx = ctx.clone();

        std::thread::spawn(move || {
            let repaint_ctx = ctx.clone();
            let result = Engine.run(&args, sender.clone(), move || repaint_ctx.request_repaint());
            let _ = sender.send(EngineEvent::Finished(result));
            ctx.request_repaint();
        });

        self.state = RunState::Running(receiver);
    }

    fn poll_engine(&mut self) {
        let RunState::Running(receiver) = &self.state else {
            return;
        };

        let events: Vec<_> = receiver.try_iter().collect();

        for event in events {
            match event {
                EngineEvent::Log(text) => self.push_log(text),
                EngineEvent::Progress { step, max } => self.progress = Some((step, max)),
                EngineEvent::Finished(result) => {
                    self.last_result = Some(result);
                    self.state = RunState::Idle;
                }
            }
        }
    }

    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 6.0;

        path_row(ui, "Data directory", &mut self.config.data_dir, "Skyrim `Data` directory");
        path_row(ui, "Output directory", &mut self.config.stage_dir, "Empty: write into the Data directory");
        let engine_dir_changed = path_row(
            ui,
            "Engine directory",
            &mut self.config.engine_dir,
            "Contains `mods`, `behavior_templates`. Empty: the directory of this app",
        );

        ui.horizontal(|ui| {
            row_label(ui, "Platform");
            egui::ComboBox::from_id_salt("platform").selected_text(&self.config.platform).show_ui(ui, |ui| {
                for platform in PLATFORMS {
                    ui.selectable_value(&mut self.config.platform, platform.to_owned(), platform);
                }
            });
        });

        if engine_dir_changed {
            self.reload_mods();
        }
    }

    fn mod_list_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Mods");
            ui.label(RichText::new("(top: lowest priority, bottom: highest)").weak());

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Refresh").clicked() {
                    self.reload_mods();
                }
                if ui.button("None").clicked() {
                    self.mods.iter_mut().for_each(|info| info.checked = false);
                }
                if ui.button("All").clicked() {
                    self.mods.iter_mut().for_each(|info| info.checked = true);
                }
            });
        });
        ui.separator();

        if self.mods.is_empty() {
            ui.label(format!("No mods found in {}", self.config.engine_dir().join("mods").display()));
            return;
        }

        let mut moved: Option<(usize, usize)> = None;

        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (index, info) in self.mods.iter_mut().enumerate() {
                let id = egui::Id::unique(("mod", &info.code));

                let row = ui.horizontal(|ui| {
                    ui.dnd_drag_source(id, index, |ui| ui.label("☰")).response.on_hover_text("Drag to reorder");
                    ui.checkbox(&mut info.checked, "");
                    ui.label(RichText::new(format!("{:>3}", index + 1)).monospace().weak());

                    if info.site.is_empty() {
                        ui.label(&info.name);
                    } else {
                        ui.hyperlink_to(&info.name, &info.site);
                    }

                    if !info.author.is_empty() {
                        ui.label(RichText::new(format!("by {}", info.author)).weak());
                    }
                    ui.allocate_space(egui::vec2(ui.available_width(), 0.0));
                });
                let response = row.response;

                let (Some(pointer), Some(_)) =
                    (ui.input(|input| input.pointer.interact_pos()), response.dnd_hover_payload::<usize>())
                else {
                    continue;
                };

                let rect = response.rect;
                let stroke = egui::Stroke::new(2.0, ui.visuals().selection.stroke.color);
                let insert_at = if pointer.y < rect.center().y {
                    ui.painter().hline(rect.x_range(), rect.top(), stroke);
                    index
                } else {
                    ui.painter().hline(rect.x_range(), rect.bottom(), stroke);
                    index + 1
                };

                if let Some(from) = response.dnd_release_payload::<usize>() {
                    moved = Some((*from, insert_at));
                }
            }
        });

        if let Some((from, mut to)) = moved
            && from < self.mods.len() {
                let info = self.mods.remove(from);
                if to > from {
                    to -= 1;
                }
                self.mods.insert(to.min(self.mods.len()), info);
            }
    }

    fn run_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if let RunState::Running(_) = self.state {
                if ui.button(RichText::new("Cancel").strong()).clicked() {
                    Engine.cancel();
                }
            } else {
                let can_run = !self.config.data_dir.is_empty();
                let button = ui.add_enabled(can_run, egui::Button::new(RichText::new("Update Engine").strong()));

                if button.clicked() {
                    self.start(ui.ctx());
                }
            }

            let fraction = self.progress.map_or(0.0, |(step, max)| step as f32 / max.max(1) as f32);
            let text = match (&self.state, self.last_result) {
                (RunState::Running(_), _) => format!("{:.0}%", fraction * 100.0),
                (_, Some(RunResult::Success)) => "Done".to_owned(),
                (_, Some(RunResult::Cancelled)) => "Cancelled".to_owned(),
                (_, Some(RunResult::Busy)) => "Engine is busy".to_owned(),
                (_, Some(RunResult::InvalidArgs)) => "Invalid arguments".to_owned(),
                (_, Some(_)) => "Failed (see log)".to_owned(),
                (_, None) => String::new(),
            };
            ui.add(egui::ProgressBar::new(fraction).text(text).animate(self.is_running()));
        });

        ui.add_space(4.0);
        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink(false).show(ui, |ui| {
            for line in &self.log {
                let text = RichText::new(&line.text).monospace();
                ui.label(if line.is_error { text.color(Color32::LIGHT_RED) } else { text });
            }
        });
    }
}

/// Width of the labels in front of the settings fields, so that the fields line up.
const LABEL_WIDTH: f32 = 110.0;

fn row_label(ui: &mut egui::Ui, label: &str) {
    let size = egui::vec2(LABEL_WIDTH, ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(size);
        ui.label(label);
    });
}

/// A labeled path text field, as wide as the window, with a "Browse" button.
/// Returns whether the value changed.
fn path_row(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) -> bool {
    ui.horizontal(|ui| {
        row_label(ui, label);

        // Right to left: the button takes its size first, the text field fills the rest.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut changed = false;

            if ui.button("Browse…").clicked() {
                let mut dialog = rfd::FileDialog::new();

                if !value.is_empty() {
                    dialog = dialog.set_directory(&*value);
                }

                if let Some(dir) = dialog.pick_folder() {
                    *value = dir.to_string_lossy().into_owned();
                    changed = true;
                }
            }

            let text = egui::TextEdit::singleline(value).hint_text(hint).desired_width(ui.available_width());
            changed |= ui.add(text).lost_focus();
            changed
        })
        .inner
    })
    .inner
}

impl eframe::App for NemesisApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_engine();
        let running = self.is_running();

        egui::Panel::top("settings_panel").show(ui, |ui| {
            ui.add_space(6.0);
            ui.add_enabled_ui(!running, |ui| self.settings_ui(ui));
            ui.add_space(6.0);
        });

        egui::Panel::bottom("run_panel").resizable(true).default_size(260.0).show(ui, |ui| self.run_ui(ui));

        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_enabled_ui(!running, |ui| self.mod_list_ui(ui));
        });
    }

    fn on_exit(&mut self) {
        if self.is_running() {
            Engine.cancel();
        }

        self.save_config();
    }
}
