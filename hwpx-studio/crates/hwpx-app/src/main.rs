#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod canvas;
mod canvas_objects;
mod capture;
mod clipboard;
mod config;
mod dialogs;
mod fonts;
mod icons;
mod pagination;
mod platform;
mod quick_bar;
mod ribbon;
mod rulers;
mod rulers_tabs;
mod settings_store;
mod shortcuts;
mod state;
mod status_bar;
mod table_view;
mod text_engine;
mod text_tabs;
mod theme;
mod ui_helpers;

use eframe::egui;

use crate::capture::CaptureController;
use crate::config::window as win_cfg;
use crate::fonts::SkinTheme;
use crate::state::YachaeApp;

struct AppShell {
    app: YachaeApp,
    applied_skin: SkinTheme,
    capture: Option<CaptureController>,
}

impl eframe::App for AppShell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(cap) = self.capture.as_mut() {
            cap.prepare_frame(&mut self.app);
        }

        if self.app.skin != self.applied_skin {
            fonts::apply_skin_theme(ctx, self.app.skin);
            self.applied_skin = self.app.skin;
        }

        let title_now = format_window_title(&self.app);
        if title_now != self.app.last_window_title {
            self.app.last_window_title = title_now.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title_now));
        }

        shortcuts::handle_shortcuts(&mut self.app, ctx);
        ribbon::draw_ribbon_and_tabs(&mut self.app, ctx);
        canvas::draw_status_bar(&mut self.app, ctx);
        ribbon::draw_bottom_doc_tabs(&mut self.app, ctx);
        canvas::draw_left_outline_panel(&mut self.app, ctx);
        canvas::draw_right_inspector(&mut self.app, ctx);
        canvas::draw_editor_canvas(&mut self.app, ctx);
        dialogs::draw_all_dialogs(&mut self.app, ctx);

        if let Some(cap) = self.capture.as_mut() {
            cap.finalize_frame(ctx);
        }
    }
}

fn format_window_title(app: &YachaeApp) -> String {
    let tab = app.current();
    let name = tab.display_name(app.active_tab);
    let star = if tab.dirty { "*" } else { "" };
    if let Some(dir) = tab
        .file_path
        .as_ref()
        .or(tab.source_path.as_ref())
        .and_then(|p| p.parent())
        .and_then(|p| p.to_str())
        .filter(|s| !s.is_empty())
    {
        format!("{name}{star} [{dir}] - 야채한글 2018")
    } else {
        format!("{name}{star} - 야채한글 2018")
    }
}

fn parse_window_size() -> [f32; 2] {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--size" {
            if let Some(val) = args.next() {
                if let Some((w, h)) = val.split_once('x') {
                    if let (Ok(wf), Ok(hf)) = (w.parse::<f32>(), h.parse::<f32>()) {
                        return [wf.max(640.0), hf.max(480.0)];
                    }
                }
            }
        }
    }
    win_cfg::DEFAULT_SIZE
}

fn main() -> eframe::Result<()> {
    let capture = CaptureController::from_args();
    let win_size = parse_window_size();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(win_cfg::INITIAL_TITLE)
        .with_inner_size(win_size)
        .with_min_inner_size(win_cfg::MIN_SIZE);

    if let Some(icon) = fonts::load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        win_cfg::APP_ID,
        options,
        Box::new(move |cc| {
            let loaded_fonts = fonts::configure_korean_fonts(&cc.egui_ctx);
            fonts::apply_skin_theme(&cc.egui_ctx, SkinTheme::Default);
            Ok(Box::new(AppShell {
                app: YachaeApp::new(loaded_fonts),
                applied_skin: SkinTheme::Default,
                capture,
            }))
        }),
    )
}
