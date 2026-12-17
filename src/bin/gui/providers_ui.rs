//! Explicit provider execution. No inference or network activity on startup.
use eframe::egui;
use std::{collections::BTreeMap, path::PathBuf, process::Child, sync::mpsc::{self, Receiver, TryRecvError}, time::Duration};
use structural_english::providers::{self, Input, Outcome, Payload, Provider};

enum JobResult { Invocation(Outcome), Check(providers::HealthReport) }

pub struct ProviderView {
    config_path: String,
    active_path: String,
    providers: Vec<Provider>,
    selected: usize,
    file: String,
    error: Option<String>,
    pending: Option<Receiver<Result<JobResult, String>>>,
    pending_id: String,
    status: BTreeMap<String, String>,
    children: BTreeMap<String, (Child, PathBuf)>,
    history: Vec<Outcome>,
    viewed: usize,
}

impl ProviderView {
    pub fn new() -> Self {
        let mut view = Self {
            config_path: super::find_config_path(providers::DEFAULT_PATH),
            active_path: String::new(),
            providers: vec![], selected: 0, file: String::new(), error: None,
            pending: None, pending_id: String::new(), status: BTreeMap::new(),
            children: BTreeMap::new(), history: vec![], viewed: 0,
        };
        view.reload();
        view
    }

    fn reload(&mut self) {
        if !self.children.is_empty() {
            self.error = Some("Stop workbench-started services before reloading configuration.".into());
            return;
        }
        match providers::load_config(&self.config_path) {
            Ok(config) => {
                self.providers = config;
                self.selected = 0;
                self.status.clear();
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
        self.pending_id = p.id.clone();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(providers::invoke(&p, payload).map(JobResult::Invocation));
            ctx.request_repaint();
        });
    }

    fn check(&mut self, p: Provider, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        self.pending_id = p.id.clone();
        self.pending = Some(rx);
        self.error = None;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(providers::probe(&p).map(JobResult::Check));
            ctx.request_repaint();
        });
    }

    fn launch(&mut self, p: &Provider) {
        if self.children.contains_key(&p.id) { return; }
        match providers::launch(p, &self.active_path) {
            Ok((child, log)) => {
                self.status.insert(p.id.clone(), format!("Process started. Check readiness before use. Log: {}", log.display()));
                self.children.insert(p.id.clone(), (child, log));
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn stop(&mut self, id: &str) {
        if let Some((child, log)) = self.children.get_mut(id) {
            let result = child.try_wait().and_then(|state| {
                if state.is_none() { child.kill()?; child.wait()?; }
                Ok(())
            });
            match result {
                Ok(()) => {
                    let detail = format!("Stopped workbench-owned process. Log: {}", log.display());
                    self.children.remove(id);
                    self.status.insert(id.into(), detail);
                    self.error = None;
                }
                Err(error) => self.error = Some(format!("Could not stop {id}: {error}")),
            }
        }
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        let mut exited = Vec::new();
        for (id, (child, log)) in &mut self.children {
            match child.try_wait() {
                Ok(Some(code)) => {
                    self.status.insert(id.clone(), format!("Process exited: {code}. Log: {}", log.display()));
                    exited.push(id.clone());
                }
                Ok(None) => (),
                Err(error) => {
                    self.status.insert(id.clone(), format!("Could not query process: {error}"));
                }
            }
        }
        for id in exited { self.children.remove(&id); }
        if !self.children.is_empty() { ctx.request_repaint_after(Duration::from_secs(1)); }
        let Some(rx) = &self.pending else { return; };
        match rx.try_recv() {
            Ok(Ok(JobResult::Invocation(outcome))) => {
                self.status.insert(self.pending_id.clone(), "Invocation succeeded; response contract checked".into());
                self.history.push(outcome);
                self.viewed = self.history.len() - 1;
                self.pending = None;
                self.error = None;
            }
            Ok(Ok(JobResult::Check(report))) => {
                self.status.insert(self.pending_id.clone(), report.detail);
                self.pending = None;
                self.error = None;
            }
            Ok(Err(error)) => {
                self.status.insert(self.pending_id.clone(), format!("Check or invocation failed: {error}"));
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
            if let Some(p) = self.providers.get(self.selected).cloned() {
                ui.label(&p.description);
                if let Some(status) = self.status.get(&p.id) { ui.label(status); }
                ui.horizontal(|ui| {
                    if p.launch.is_some() {
                        if self.children.contains_key(&p.id) {
                            if ui.button("Stop service").clicked() { self.stop(&p.id); }
                        } else if ui.button("Start service").clicked() { self.launch(&p); }
                    }
                    if p.health_path.is_some() && ui.button("Check service / contract").clicked() { self.check(p.clone(), ctx); }
                });
                if p.launch.is_some() {
                    ui.label("Start executes the trusted configured program locally; no installation is performed.");
                }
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

impl Drop for ProviderView {
    fn drop(&mut self) {
        for (_, (child, _)) in &mut self.children {
            if matches!(child.try_wait(), Ok(None)) {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}
