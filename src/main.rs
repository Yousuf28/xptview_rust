#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use egui_extras::{Column as TableColumn, TableBuilder};
use xportrs::{Xpt, ColumnData, Dataset};
use std::{env, sync::{Arc, Mutex}, thread};

fn main() -> eframe::Result<()> {
    // Get terminal argument for direct file opening
    let initial_file = env::args().nth(1);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_title("XPT Viewer Pro"),
        ..Default::default()
    };
    
    eframe::run_native(
        "XPT Viewer Pro",
        options,
        Box::new(|cc| {
            let app = XptViewer::new(cc.egui_ctx.clone());
            if let Some(path) = initial_file {
                app.load_file_async(path);
            }
            Ok(Box::new(app))
        }),
    )
}

struct DataState {
    dataset: Option<Dataset>,
    headers: Vec<String>,
    filename: String,
    row_count: usize,
    is_loading: bool,
}

struct XptViewer {
    state: Arc<Mutex<DataState>>,
    ctx: egui::Context,
}

impl XptViewer {
    fn new(ctx: egui::Context) -> Self {
        Self {
            ctx,
            state: Arc::new(Mutex::new(DataState {
                dataset: None,
                headers: Vec::new(),
                filename: "No file loaded".to_string(),
                row_count: 0,
                is_loading: false,
            })),
        }
    }

    /// Background loader to keep the UI responsive for 1GB+ files
    fn load_file_async(&self, path: String) {
        let state_lock = Arc::clone(&self.state);
        let ctx_clone = self.ctx.clone();
        
        // Update state to loading immediately
        {
            let mut state = state_lock.lock().unwrap();
            state.is_loading = true;
            state.dataset = None; 
            state.filename = path.clone();
        }

        thread::spawn(move || {
            if let Ok(ds) = Xpt::read(&path) {
                let mut state = state_lock.lock().unwrap();
                state.headers = ds.column_names().map(|s| s.to_string()).collect();
                state.row_count = ds.nrows();
                state.dataset = Some(ds);
                state.is_loading = false;
                ctx_clone.request_repaint();
            } else {
                let mut state = state_lock.lock().unwrap();
                state.is_loading = false;
                state.filename = format!("Error: Could not load {}", path);
            }
        });
    }

    /// Optimized cell data fetcher for the Virtual Table
    fn get_cell_val(state: &DataState, row: usize, col: usize) -> String {
        let Some(column) = state.dataset.as_ref().and_then(|ds| ds.columns().get(col)) else { 
            return String::new(); 
        };

        match column.data() {
            ColumnData::String(v) => v.get(row).and_then(|o| o.as_ref()).cloned().unwrap_or_default(),
            ColumnData::F64(v) => v.get(row).and_then(|o| o.as_ref()).map(|n| n.to_string()).unwrap_or_else(|| ".".into()),
            ColumnData::I64(v) => v.get(row).and_then(|o| o.as_ref()).map(|n| n.to_string()).unwrap_or_else(|| ".".into()),
            _ => "N/A".into(),
        }
    }
}

impl eframe::App for XptViewer {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // File drop handler
        if let Some(file) = ui.input(|i| i.raw.dropped_files.first().cloned()) {
            if let Some(path) = file.path {
                self.load_file_async(path.display().to_string());
            }
        }

        let state = self.state.lock().unwrap();

        ui.vertical(|ui| {
            // Header Section
            ui.horizontal(|ui| {
                ui.heading("📊 XPT Viewer");
                ui.separator();
                if state.is_loading {
                    ui.spinner();
                    ui.label("Processing 1GB Dataset...");
                } else {
                    ui.label(format!("{}: {} rows", state.filename, state.row_count));
                }
            });

            ui.add_space(8.0);

            // Body Section
            if state.is_loading {
                ui.centered_and_justified(|ui| ui.label("Parsing data, please wait..."));
            } else if state.dataset.is_none() {
                ui.centered_and_justified(|ui| {
                    ui.label("Drag an .xpt file here or use terminal:\n\n./xpt_viewer data.xpt");
                });
            } else {
                // FIXED: Horizontal ScrollArea added to support many columns
                egui::ScrollArea::horizontal()
                    .auto_shrink([false; 2]) 
                    .show(ui, |ui| {
                        TableBuilder::new(ui)
                            .striped(true)
                            .resizable(true)
                            .columns(
                                TableColumn::initial(140.0).at_least(80.0).resizable(true), 
                                state.headers.len()
                            )
                            .header(28.0, |mut header| {
                                for h in &state.headers {
                                    header.col(|ui| { ui.strong(h); });
                                }
                            })
                            .body(|body| {
                                // Virtual Rows: Only renders what you see on screen
                                body.rows(18.0, state.row_count, |mut row| {
                                    let idx = row.index();
                                    for col in 0..state.headers.len() {
                                        row.col(|ui| { 
                                            ui.label(Self::get_cell_val(&state, idx, col)); 
                                        });
                                    }
                                });
                            });
                    });
            }
        });
    }
}
