//! Cargo tool window (Daedalus Rust): the package from `Cargo.toml`, the
//! common cargo commands (double-click or ▶ runs one), feature toggles
//! passed as `--features`, dependencies, targets and workspace members; the
//! output of a command run here shows below; the footer has the last run,
//! the edition and the ticked features.

use daedalus_core::cargo::COMMANDS;
use daedalus_core::state::RunStatus;
use daedalus_core::{AppState, CargoAction, Command, CommandBus, WindowId};
use egui::{Align2, Rect, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use super::gradle::row;
use crate::theme;

const BAR_H: f32 = 34.0;
const FOOT_H: f32 = 28.0;

fn act(bus: &mut CommandBus, a: CargoAction) {
    bus.push(Command::Cargo(a));
}

pub fn show(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let full = ui.available_rect_before_wrap();
    let m = &state.cargo;
    let p = ui.painter().clone();
    let bar = Rect::from_min_size(full.min, vec2(full.width(), BAR_H));
    p.rect_filled(bar, 0.0, theme::bg_bar());
    p.hline(
        bar.x_range(),
        bar.bottom() - 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let t = p.text(
        pos2(bar.left() + 12.0, bar.center().y),
        Align2::LEFT_CENTER,
        "Cargo",
        theme::semibold(13.0),
        theme::accent(),
    );
    let button = |ui: &mut Ui, x: f32, glyph: &str, tip: &str| {
        let r = Rect::from_center_size(pos2(x, bar.center().y), vec2(22.0, 22.0));
        let resp = ui
            .interact(r, ui.scope_id().with(("cargo_bar", glyph)), Sense::click())
            .on_hover_text(tip);
        if resp.hovered() {
            ui.painter().rect_filled(r, 3.0, theme::hover());
        }
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            glyph,
            theme::ui_font(13.0),
            theme::text_secondary(),
        );
        resp.clicked()
    };
    if button(ui, bar.right() - 16.0, "–", "Hide") {
        bus.push(Command::CloseWindow(WindowId::Cargo));
    }
    let Some(info) = &m.info else {
        let msg = if state.project.root.is_none() {
            "Open a project to see its Cargo commands."
        } else {
            "This project has no Cargo.toml."
        };
        p.text(
            full.center(),
            Align2::CENTER_CENTER,
            msg,
            theme::ui_font(13.0),
            theme::text_secondary(),
        );
        ui.allocate_rect(full, Sense::hover());
        return;
    };
    p.text(
        pos2(t.right() + 10.0, bar.center().y),
        Align2::LEFT_CENTER,
        crate::widgets::elide(ui, &info.name, theme::ui_font(12.0), bar.width() - 200.0),
        theme::ui_font(12.0),
        theme::text_secondary(),
    );
    if button(ui, bar.right() - 42.0, "✎", "Open Cargo.toml") {
        bus.push(Command::OpenFile(info.manifest.clone()));
    }
    if button(ui, bar.right() - 68.0, "↻", "Reload Cargo.toml") {
        act(bus, CargoAction::Refresh);
    }
    let running = state.run.status == RunStatus::Running;
    if let Some(goal) = &m.selected
        && !running
        && button(ui, bar.right() - 94.0, "▶", &format!("Run cargo {goal}"))
    {
        act(bus, CargoAction::Run(goal.clone()));
    }

    // Footer.
    let foot = Rect::from_min_max(pos2(full.left(), full.bottom() - FOOT_H), full.max);
    p.hline(
        foot.x_range(),
        foot.top() + 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let ours = state.run.config_name.starts_with("cargo ");
    let dot = match (&state.run.status, ours) {
        (RunStatus::Running, true) => theme::accent(),
        (RunStatus::Finished { success: false, .. }, true) => theme::error(),
        (_, true) => theme::success(),
        _ => theme::text_dim(),
    };
    let d = p.text(
        pos2(foot.left() + 12.0, foot.center().y),
        Align2::LEFT_CENTER,
        "●",
        theme::ui_font(11.0),
        dot,
    );
    let last = match m.last_run {
        Some(t) => format!(
            "Last run: {}",
            daedalus_core::welcome::relative_time(daedalus_core::config::unix_now(), t)
        ),
        None => "Not run yet".into(),
    };
    let l = p.text(
        pos2(d.right() + 6.0, foot.center().y),
        Align2::LEFT_CENTER,
        last,
        theme::ui_font(12.0),
        theme::text_dim(),
    );
    let feats = if m.features.is_empty() {
        "default features".to_owned()
    } else {
        m.features.iter().cloned().collect::<Vec<_>>().join(", ")
    };
    let right = format!(
        "Edition {} · {feats}",
        info.edition.as_deref().unwrap_or("2015"),
    );
    if l.right() + 140.0 < foot.right() {
        p.text(
            pos2(foot.right() - 12.0, foot.center().y),
            Align2::RIGHT_CENTER,
            right,
            theme::ui_font(12.0),
            theme::text_dim(),
        );
    }

    // Tree on top, console below (when a command has run from here).
    let body = Rect::from_min_max(
        pos2(full.left(), bar.bottom()),
        pos2(full.right(), foot.top()),
    );
    let console_h = if ours {
        (body.height() * 0.45).max(120.0).min(body.height() - 120.0)
    } else {
        0.0
    };
    let tree = Rect::from_min_max(body.min, pos2(body.right(), body.bottom() - console_h));
    let mut tui = ui.new_child(egui::UiBuilder::new().max_rect(tree));
    tui.set_clip_rect(tree);
    command_tree(&mut tui, state, bus);
    if ours {
        let c = Rect::from_min_max(pos2(body.left(), tree.bottom()), body.max);
        p.hline(
            c.x_range(),
            c.top() + 0.5,
            Stroke::new(1.0, theme::border()),
        );
        let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(c.shrink2(vec2(0.0, 1.0))));
        cui.set_clip_rect(c);
        crate::windows::main_window::run_console(&mut cui, state, bus);
    }
    ui.allocate_rect(full, Sense::hover());
}

fn command_tree(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let m = &state.cargo;
    let Some(info) = &m.info else { return };
    ScrollArea::vertical()
        .id_salt("cargo_tree")
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(4.0);
            let mut detail = info.version.clone().unwrap_or_default();
            if let Some(msrv) = &info.rust_version {
                detail.push_str(&format!(" · MSRV {msrv}"));
            }
            row(ui, 0, Some(true), &info.name, &detail, false);
            if let Some(e) = &info.error {
                row(ui, 1, None, "⚠ Cargo.toml not read", e, false).on_hover_text(e);
            }
            if !info.lockfile && info.error.is_none() {
                row(
                    ui,
                    1,
                    None,
                    "No Cargo.lock yet",
                    "created by the first build",
                    false,
                );
            }
            let open = m.expanded.contains("Commands");
            if row(ui, 1, Some(open), "Commands", "", false).clicked() {
                act(bus, CargoAction::Toggle("Commands".into()));
            }
            if open {
                for (cmd, what) in COMMANDS {
                    let sel = m.selected.as_deref() == Some(cmd);
                    let resp = row(ui, 2, None, cmd, what, sel)
                        .on_hover_text(format!("{what}\nDouble-click to run cargo {cmd}"));
                    if resp.double_clicked() {
                        act(bus, CargoAction::Run(cmd.to_owned()));
                    } else if resp.clicked() {
                        act(bus, CargoAction::Select(cmd.to_owned()));
                    }
                    resp.context_menu(|ui| {
                        if ui.button(format!("Run '{cmd}'")).clicked() {
                            act(bus, CargoAction::Run(cmd.to_owned()));
                            ui.close();
                        }
                    });
                }
            }
            if !info.features.is_empty() {
                let open = m.expanded.contains("Features");
                let n = format!("{} of {}", m.features.len(), info.features.len());
                if row(ui, 1, Some(open), "Features", &n, false).clicked() {
                    act(bus, CargoAction::Toggle("Features".into()));
                }
                if open {
                    for f in &info.features {
                        let on = m.features.contains(f);
                        let label = format!("{} {f}", if on { "✓" } else { "  " });
                        let resp = row(ui, 2, None, &label, if on { "on" } else { "" }, on)
                            .on_hover_text("Click to pass this feature to cargo");
                        if resp.clicked() {
                            act(bus, CargoAction::ToggleFeature(f.clone()));
                        }
                    }
                }
            }
            for (name, items) in [
                ("Targets", &info.targets),
                ("Dependencies", &info.dependencies),
                ("Dev & build dependencies", &info.dev_dependencies),
                ("Workspace members", &info.members),
            ] {
                if items.is_empty() {
                    continue;
                }
                let open = m.expanded.contains(name);
                if row(ui, 1, Some(open), name, &items.len().to_string(), false).clicked() {
                    act(bus, CargoAction::Toggle(name.to_owned()));
                }
                if open {
                    for it in items {
                        row(ui, 2, None, it, "", false);
                    }
                }
            }
        });
}
