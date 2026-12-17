//! Explicit provider execution. No inference or network activity on startup.
use eframe::egui;
use std::{sync::mpsc::{self, Receiver, TryRecvError}, time::Duration};
use structural_english::providers::{self, Input, Outcome, Payload, Provider};

pub struct ProviderView {
    config_path: String,
    active_path: String,
    providers: Vec<Provider>,
    selected: usize,
    file: String,
    error: Option<String>,
    pending: Option<Receiver<Result<Outcome, String>>>,
    history: Vec<Outcome>,
    viewed: usize,
}

impl ProviderView {
    pub fn new() -> Self {
        let mut view = Self {
            config_path: super::find_config_path(providers::DEFAULT_PATH),
            active_path: String::new(),
            providers: vec![], selected: 0, file: String::new(), error: None,
            pending: None, history: vec![], viewed: 0,
        };
        view.reload();
        view
    }

    fn reload(&mut self) {
        match providers::load_config(&self.config_path) {
            Ok(config) => {
                self.providers = config;
                self.selected = 0;
                self.active_path = self.config_path.clone();
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn start(&mut self, source: &str, ctx: &egui::Context) {
        let Some(p) = self.providers.get(self.selected).cloned() else { return; };
        let payload = match p.input {
            Input::None => Payload::None,
            Input::Text => Payload::Text(source.to_owned()),
            Input::File => {
                if self.file.trim().is_empty() {
                    self.error = Some("Enter an input file path first.".into());
                    return;
                }
                Payload::File(self.file.clone())
            }
        };
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        self.error = None;
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(providers::invoke(&p, payload));
            ctx.request_repaint();
        });
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.pending else { return; };
        match rx.try_recv() {
            Ok(Ok(outcome)) => {
                self.history.push(outcome);
                self.viewed = self.history.len() - 1;
                self.pending = None;
                self.error = None;
            }
            Ok(Err(error)) => {
                self.error = Some(error);
                self.pending = None;
            }
            Err(TryRecvError::Disconnected) => {
                self.error = Some("Provider worker stopped without a response.".into());
                self.pending = None;
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, source: &str) -> Option<String> {
        ui.heading("HTTP providers");
        let busy = self.pending.is_some();
        ui.add_enabled_ui(!busy, |ui| {
            ui.horizontal(|ui| {
                ui.label("Provider config");
                ui.add(egui::TextEdit::singleline(&mut self.config_path).desired_width(330.0));
                if ui.button("Reload").clicked() { self.reload(); }
            });
            ui.label(format!("Active: {} | {} configured endpoints", self.active_path, self.providers.len()));
            egui::ComboBox::from_id_salt("provider")
                .selected_text(self.providers.get(self.selected).map(|p| p.id.as_str()).unwrap_or("Select provider"))
                .show_ui(ui, |ui| {
                    for (i,p) in self.providers.iter().enumerate() {
                        ui.selectable_value(&mut self.selected, i, &p.id);
                    }
                });
            if let Some(p) = self.providers.get(self.selected) {
                ui.label(&p.description);
                ui.monospace(format!("{} {}", p.method, p.url));
                match p.input {
                    Input::File => {
                        ui.horizontal(|ui| {
                            ui.label("Input file");
                            ui.add(egui::TextEdit::singleline(&mut self.file).desired_width(400.0));
                        });
                        ui.label("The selected file will be sent to this endpoint.");
                    }
                    Input::Text => { ui.label(format!("The current Language source ({} bytes) will be sent.", source.len())); }
                    Input::None => { ui.label("No source text or file will be sent."); }
                }
                ui.label("Only invoke endpoints you trust. Remote calls may send data outside your computer or incur costs.");
                if ui.button("Invoke provider").clicked() { self.start(source, ctx); }
            }
        });
        if busy { ui.horizontal(|ui| { ui.spinner(); ui.label("Waiting for provider response…"); }); }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        ui.separator();
        let mut use_text = None;
        if !self.history.is_empty() {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("provider_history").selected_text(format!("Result {}", self.viewed + 1))
                    .show_ui(ui, |ui| {
                        for (i, outcome) in self.history.iter().enumerate() {
                            ui.selectable_value(&mut self.viewed, i, format!("{} · {}", i + 1, outcome.provider));
                        }
                    });
                if ui.button("Clear history").clicked() { self.history.clear(); self.viewed = 0; }
            });
        }
        if let Some(outcome) = self.history.get(self.viewed) {
            ui.label(format!("{} | HTTP {} | {}", outcome.provider, outcome.http_status, outcome.input_description));
            ui.monospace(&outcome.endpoint);
            if let Some(note) = &outcome.mapping_note { ui.label(note); }
            if let Some(text) = &outcome.text {
                if ui.button("Use extracted text in Language").clicked() { use_text = Some(text.clone()); }
                ui.label("This explicitly replaces the Language editor text; the provider response remains in history.");
            }
            ui.columns(2, |cols| {
                let json = serde_json::to_string_pretty(&outcome.response).unwrap_or_default();
                cols[0].push_id("response", |ui| super::output_panel(ui, "Provider response (JSON)", &json));
                cols[1].push_id("extracted", |ui| super::output_panel(ui, "Mapped text", outcome.text.as_deref().unwrap_or("No text mapped. Inspect the JSON response.")));
            });
        } else {
            ui.label("No response yet. Start an installed service or configure an existing endpoint, then invoke it.");
        }
        use_text
    }
}
