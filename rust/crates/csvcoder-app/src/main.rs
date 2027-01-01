//! CSVcoder — compact CSV viewer/editor (Rust rewrite of the FASM
//! original). Windows is the primary target; Linux/macOS build too.
//! No telemetry; the only network use is the manual update check.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod fonts;
mod theme;

use app::{App, PendingAction, View};
use egui::{Panel, ViewportBuilder, ViewportCommand};
use std::path::PathBuf;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.started {
            self.started = true;
            if let Some(path) = self.initial_path.take() {
                self.open_path(path);
            }
        }
        self.poll_jobs(&ctx);

        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if let Some(path) = dropped.into_iter().next() {
            self.request_action(PendingAction::OpenPath(path));
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.force_close && self.doc.dirty {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.dialog = app::Dialog::Confirm(PendingAction::Exit);
        }
        if self.force_close {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }

        self.handle_shortcuts(&ctx);
        self.refresh_visible();

        let title = format!(
            "CSVcoder — {}{}",
            self.doc.display_name(),
            if self.doc.dirty { " •" } else { "" }
        );
        if title != self.title_cache {
            self.title_cache = title.clone();
            ctx.send_viewport_cmd(ViewportCommand::Title(title));
        }

        let pal = self.pal();
        Panel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(pal.panel)
                    .inner_margin(egui::Margin::symmetric(10, 8)),
            )
            .resizable(false)
            .show(ui, |ui| {
                self.top_bar(ui);
            });
        self.context_strip(ui);
        Panel::bottom("status_bar")
            .frame(
                egui::Frame::new()
                    .fill(pal.panel)
                    .inner_margin(egui::Margin::symmetric(10, 5)),
            )
            .resizable(false)
            .show(ui, |ui| {
                self.status_bar(ui);
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.bg).inner_margin(0.0))
            .show(ui, |ui| {
                if self.doc.is_empty() && self.view == View::Grid {
                    self.empty_state(ui);
                } else {
                    match self.view {
                        View::Grid => self.grid_view(ui),
                        View::Raw => self.raw_view(ui),
                    }
                }
            });
        self.dialogs(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string("dark", self.dark.to_string());
        storage.set_string("wrap", self.wrap.to_string());
        storage.set_string("font", self.font.name().to_owned());
        storage.set_string("delimiter", (self.doc.delimiter as u32).to_string());
    }
}

fn main() -> eframe::Result<()> {
    let initial_path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty());
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("CSVcoder")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([720.0, 480.0]),
        persist_window: true,
        ..Default::default()
    };
    eframe::run_native(
        "CSVcoder",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, initial_path)))),
    )
}
