#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use egui_extras::{Column as TableColumn, TableBuilder};
use xportrs::{Xpt, ColumnData, Dataset};
use std::env;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = env::args().collect();
    let initial_file = args.get(1).cloned();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0]),
        ..Default::default()
    };
    
    eframe::run_native(
        "XPT Viewer Pro",
        options,
        Box::new(|_cc| {
            let mut app = XptViewer::default();
            if let Some(path) = initial_file {
                app.load_file(&path);
            }
            Ok(Box::new(app))
        }),
    )
}

struct XptViewer {
    dataset: Option<Dataset>,
    headers: Vec<String>,
    filename: String,
    row_count: usize,
}

impl Default for XptViewer {
    fn default() -> Self {
        Self {
            dataset: None,
            headers: Vec::new(),
            filename: "No file loaded".to_string(),
            row_count: 0,
        }
    }
}

impl XptViewer {
    fn load_file(&mut self, path: &str) {
        if let Ok(ds) = Xpt::read(path) {
            self.filename = path.to_string();
            self.headers = ds.column_names().map(|s| s.to_string()).collect();
            self.row_count = ds.nrows();
            self.dataset = Some(ds);
        }
    }

    fn get_cell_content(&self, row: usize, col: usize) -> String {
        let Some(ds) = &self.dataset else { return String::new() };
        let Some(column) = ds.columns().get(col) else { return String::new() };

        match column.data() {
            ColumnData::String(v) => v.get(row).and_then(|o| o.as_ref()).cloned().unwrap_or_default(),
            ColumnData::F64(v) => v.get(row).and_then(|o| o.as_ref()).map(|n| n.to_string()).unwrap_or_else(|| ".".into()),
            ColumnData::I64(v) => v.get(row).and_then(|o| o.as_ref()).map(|n| n.to_string()).unwrap_or_else(|| ".".into()),
            _ => "N/A".to_string(),
        }
    }
}

impl eframe::App for XptViewer {
    // The compiler was asking for this specific signature
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Access input directly from the ui
        ui.input(|i| {
            if !i.raw.dropped_files.is_empty() {
                if let Some(file) = i.raw.dropped_files.first() {
                    if let Some(path) = &file.path {
                        self.load_file(&path.display().to_string());
                    }
                }
            }
        });

        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.heading("⚡ XPT Viewer Pro");
                ui.separator();
                ui.label(format!("{}: {} rows", self.filename, self.row_count));
            });

            ui.add_space(8.0);

            if self.dataset.is_none() {
                ui.centered_and_justified(|ui| {
                    ui.label("Drag an .xpt file here or launch via terminal.");
                });
            } else {
                let text_height = 18.0; 

                TableBuilder::new(ui)
                    .striped(true)
                    .resizable(true)
                    .columns(TableColumn::initial(130.0).at_least(80.0).resizable(true), self.headers.len())
                    .header(28.0, |mut header| {
                        for h in &self.headers {
                            header.col(|ui| {
                                ui.strong(h);
                            });
                        }
                    })
                    .body(|body| {
                        body.rows(text_height, self.row_count, |mut row| {
                            let row_idx = row.index();
                            for col_idx in 0..self.headers.len() {
                                row.col(|ui| {
                                    ui.label(self.get_cell_content(row_idx, col_idx));
                                });
                            }
                        });
                    });
            }
        });
    }
}
