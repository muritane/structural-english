//! Local native GUI; all analysis uses the same Rust engine as the CLI.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use eframe::egui;
#[path = "gui/providers_ui.rs"]
mod providers_ui;
use providers_ui::ProviderView;
use structural_english::{
    inspection::write_inspection,
    model::{Model, DEFAULT_PATH},
    tree::{analyze_with, write_tree},
};

fn find_config_path(relative: &str) -> String {
    if std::path::Path::new(relative).is_file() {
        return relative.into();
    }
    // A directly launched binary in target/debug or target/release can still
    // locate its repository's editable config even from another directory.
    if let Ok(exe) = std::env::current_exe() {
        for parent in exe.ancestors().skip(1) {
            let path = parent.join(relative);
            if path.is_file() {
                return path.to_string_lossy().into_owned();
            }
        }
    }
    relative.into()
}

struct Workbench {
    source: String,
    config_path: String,
    document_path: String,
    model: Option<Model>,
    active_config: String,
    config_error: Option<String>,
    document_error: Option<String>,
    tree: String,
    inspection: String,
    live: bool,
    dirty: bool,
    providers: ProviderView,
    show_providers: bool,
}

impl Workbench {
    fn new() -> Self {
        let mut app = Self {
            source: "I can help. Can you help?\nI for sure can help.".into(),
            config_path: find_config_path(DEFAULT_PATH),
            document_path: String::new(),
            model: None,
            active_config: String::new(),
            config_error: None,
            document_error: None,
            tree: String::new(),
            inspection: String::new(),
            live: true,
            dirty: true,
            providers: ProviderView::new(),
            show_providers: false,
        };
        app.reload();
        app
    }

    fn reload(&mut self) {
        match Model::load(&self.config_path) {
            Ok(model) => {
                self.model = Some(model);
                self.active_config = self.config_path.clone();
                self.config_error = None;
                self.refresh();
            }
            Err(error) => {
                // A failed reload never replaces the last valid model or its results.
                self.config_error = Some(error);
            }
        }
    }

    fn refresh(&mut self) {
        let Some(model) = &self.model else { return; };
        let root = analyze_with(&self.source, model);
        let mut tree = Vec::new();
        let mut inspection = Vec::new();
        // Vec<u8> writes cannot fail through an ordinary I/O error.
        write_tree(&root, &self.source, &mut tree).expect("write to memory");
        write_inspection(&root, &self.source, &mut inspection).expect("write to memory");
        self.tree = String::from_utf8(tree).expect("UTF-8 tree");
        self.inspection = String::from_utf8(inspection).expect("UTF-8 inspection");
        self.dirty = false;
    }

    fn open_document(&mut self) {
        match std::fs::read_to_string(&self.document_path) {
            Ok(text) => {
                self.source = text;
                self.document_error = None;
                self.dirty = true;
            }
            Err(error) => self.document_error = Some(error.to_string()),
        }
    }
}

fn output_panel(ui: &mut egui::Ui, title: &str, data: &str) {
    ui.heading(title);
    ui.separator();
    egui::ScrollArea::both().show(ui, |ui| {
        // &str implements the read-only TextBuffer interface; the view is
        // selectable/copyable but cannot modify the engine's result.
        let mut text = data;
        ui.add(egui::TextEdit::multiline(&mut text)
            .font(egui::TextStyle::Monospace)
            .code_editor()
            .desired_width(f32::INFINITY)
            .desired_rows(30));
    });
}

impl eframe::App for Workbench {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("controls").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Structural English");
                ui.selectable_value(&mut self.show_providers, false, "Language");
                ui.selectable_value(&mut self.show_providers, true, "HTTP providers");
            });
            if self.show_providers { return; }
            ui.horizontal(|ui| {
                ui.label("Language config");
                ui.add(egui::TextEdit::singleline(&mut self.config_path).desired_width(330.0));
                if ui.button("Reload config").clicked() { self.reload(); }
            });
            if let Some(model) = &self.model {
                ui.label(format!("Active: {} | {} word forms | {} productions",
                    self.active_config, model.word_count(), model.rules().len()));
            } else {
                ui.label("No valid language configuration loaded.");
            }
            if let Some(error) = &self.config_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.horizontal(|ui| {
                ui.label("Text file");
                ui.add(egui::TextEdit::singleline(&mut self.document_path).desired_width(330.0));
                if ui.button("Open").clicked() { self.open_document(); }
            });
            if let Some(error) = &self.document_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.horizontal(|ui| {
                ui.label("Source text");
                ui.checkbox(&mut self.live, "Live analysis");
                if ui.button("Analyze").clicked() { self.refresh(); }
                if self.dirty { ui.label("Results need refresh"); }
            });
            if ui.add(egui::TextEdit::multiline(&mut self.source)
                .desired_rows(5).desired_width(f32::INFINITY)).changed() {
                self.dirty = true;
            }
        });
        self.providers.poll(ctx);
        if self.live && self.dirty { self.refresh(); }
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.show_providers {
                if let Some(text) = self.providers.show(ui, ctx, &self.source) {
                    self.source = text;
                    self.dirty = true;
                    self.refresh();
                    self.show_providers = false;
                }
                return;
            }
            ui.columns(2, |columns| {
                columns[0].push_id("tree", |ui| output_panel(ui, "Structure tree", &self.tree));
                columns[1].push_id("inspection", |ui| output_panel(ui, "Word inspection", &self.inspection));
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 850.0]),
        ..Default::default()
    };
    eframe::run_native("Structural English", options, Box::new(|_| Ok(Box::new(Workbench::new()))))
}
