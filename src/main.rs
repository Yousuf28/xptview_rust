#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use egui_extras::{Column as TableColumn, TableBuilder};
use xportrs::{Xpt, ColumnData};
use std::env;

fn main() -> eframe::Result<()> {
    // Capture path if opened via "Open With" or terminal argument
    let args: Vec<String> = env::args().collect();
    let initial_file = args.get(1).cloned();

    let options = eframe::NativeOptions::default();
    
    eframe::run_native(
        "XPT Viewer",
        options,
        Box::new(|_cc| {
            let mut app = XptViewer::default();
            if let Some(path) = initial_file {
                app.load_file(&path);
            }
            Box::new(app)
        }),
    )
}

struct XptViewer {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    filename: String,
}

impl Default for XptViewer {
    fn default() -> Self {
        Self {
            headers: Vec::new(),
            rows: Vec::new(),
            filename: "No file loaded".to_string(),
        }
    }
}

impl XptViewer {
    fn load_file(&mut self, path: &str) {
        if let Ok(dataset) = Xpt::read(path) {
            self.filename = path.to_string();
            
            // Extract column names using the dataset iterator
            self.headers = dataset.column_names().map(|s| s.to_string()).collect();

            let n_rows = dataset.nrows();
            let n_cols = dataset.ncols();
            let mut grid = vec![vec![String::new(); n_cols]; n_rows];
            
            for (col_idx, column) in dataset.columns().iter().enumerate() {
                match column.data() {
                    ColumnData::String(values) => {
                        for (r_idx, val) in values.iter().enumerate() {
                            grid[r_idx][col_idx] = val.clone().unwrap_or_default();
                        }
                    }
                    ColumnData::F64(values) | ColumnData::I64(_) => {
                        // Using common logic for numeric types
                        // Note: xportrs 0.0.8 stores numbers in specific variants
                        if let ColumnData::F64(v) = column.data() {
                            for (r_idx, val) in v.iter().enumerate() {
                                grid[r_idx][col_idx] = val.map(|n| n.to_string()).unwrap_or_else(|| ".".into());
                            }
                        } else if let ColumnData::I64(v) = column.data() {
                            for (r_idx, val) in v.iter().enumerate() {
                                grid[r_idx][col_idx] = val.map(|n| n.to_string()).unwrap_or_else(|| ".".into());
                            }
                        }
                    }
                    ColumnData::Bool(values) => {
                        for (r_idx, val) in values.iter().enumerate() {
                            grid[r_idx][col_idx] = val.map(|b| b.to_string()).unwrap_or_default();
                        }
                    }
                    _ => {
                        for r_idx in 0..n_rows {
                            grid[r_idx][col_idx] = "...".to_string();
                        }
                    }
                }
            }
            self.rows = grid;
        }
    }
}

impl eframe::App for XptViewer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // --- macOS Double-Click Handler ---
        // This listens for files "dropped" onto the app by the OS
        ctx.input(|i| {
            for event in &i.raw.events {
                if let egui::Event::OpenFile(file) = event {
                    if let Some(path) = file.path() {
                        self.load_file(&path.display().to_string());
                    }
                }
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📊 XPT Viewer");
                ui.separator();
                if self.rows.is_empty() {
                    ui.label("No file active");
                } else {
                    ui.label(egui::RichText::new(&self.filename).color(egui::Color32::from_rgb(100, 150, 250)));
                }
            });

            ui.add_space(10.0);

            if self.rows.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label("Double-click an .xpt file to begin viewing clinical data.");
                });
            } else {
                self.render_table(ui);
            }
        });
    }
}

impl XptViewer {
    fn render_table(&self, ui: &mut egui::Ui) {
        let text_height = egui::TextStyle::Body.resolve(ui.style()).size;
        
        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .columns(TableColumn::initial(120.0).at_least(60.0).resizable(true), self.headers.len())
            .header(25.0, |mut header| {
                for h in &self.headers {
                    header.col(|ui| {
                        ui.strong(h);
                    });
                }
            })
            .body(|body| {
                body.rows(text_height + 8.0, self.rows.len(), |mut row| {
                    let r_idx = row.index();
                    for cell_val in &self.rows[r_idx] {
                        row.col(|ui| {
                            ui.label(cell_val);
                        });
                    }
                });
            });
    }
}
