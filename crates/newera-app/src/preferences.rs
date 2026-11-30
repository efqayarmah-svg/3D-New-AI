//! The "Preferências" window: what the window keeps between runs, in one
//! place — language, theme, unit, how furniture is drawn, error reports —
//! and the folders it reads models and plugins from. The menus that set
//! some of these one at a time (Ver, Ajuda) keep doing so.
//!
//! None of this belongs to the project or reaches an agent: MCP answers in
//! cm and in the words the tools are written in whatever the window shows.

use eframe::egui;
use newera_core::LengthUnit;

use crate::app::{FurnitureLook, NewEraApp};
use crate::icon;

/// Draws the window while it is open.
pub(crate) fn show(app: &mut NewEraApp, ctx: &egui::Context) {
    if !app.preferences {
        return;
    }
    let mut open = true;
    egui::Window::new(format!(
        "{} {}",
        icon::SLIDERS_HORIZONTAL,
        crate::i18n::tr("Preferências")
    ))
    // The title follows the language; the id does not, so the window keeps
    // its place when the language is changed from inside it.
    .id(egui::Id::unique("preferences"))
    .open(&mut open)
    .auto_sized()
    .max_width(620.0)
    .collapsible(false)
    // Opens in the middle of the screen.
    .pivot(egui::Align2::CENTER_CENTER)
    .default_pos(ctx.content_rect().center())
    .show(ctx, |ui| {
        // As tall as it needs up to the screen itself; a shorter screen
        // scrolls it to reach the folders at the bottom.
        egui::ScrollArea::vertical()
            .max_height((ctx.content_rect().height() - 120.0).max(120.0))
            .show(ui, |ui| contents(app, ui));
    });
    app.preferences = open;
}

/// Everything the window holds, top to bottom.
fn contents(app: &mut NewEraApp, ui: &mut egui::Ui) {
    egui::Grid::new("preferences-grid")
        .num_columns(2)
        .spacing([16.0, 10.0])
        .show(ui, |ui| {
            language(app, ui);
            theme(app, ui);
            unit(app, ui);
            furniture(app, ui);
            #[cfg(not(target_arch = "wasm32"))]
            autosave(app, ui);
            #[cfg(not(target_arch = "wasm32"))]
            reports(ui);
        });
    #[cfg(not(target_arch = "wasm32"))]
    {
        ui.separator();
        folders(ui);
    }
}

/// The language the window speaks.
fn language(app: &mut NewEraApp, ui: &mut egui::Ui) {
    ui.label(format!(
        "{} {}",
        icon::TRANSLATE,
        crate::i18n::language_menu_label()
    ));
    let current = crate::i18n::lang();
    // Two rows of three: six names one under another made the window tall.
    egui::Grid::new("preferences-langs")
        .num_columns(3)
        .show(ui, |ui| {
            for (i, lang) in crate::i18n::Lang::ALL.into_iter().enumerate() {
                if ui.radio(lang == current, lang.label()).clicked() && lang != current {
                    app.set_lang(lang);
                }
                if i % 3 == 2 {
                    ui.end_row();
                }
            }
        });
    ui.end_row();
}

/// Day, night, or whatever the system is set to.
fn theme(app: &mut NewEraApp, ui: &mut egui::Ui) {
    ui.label(crate::i18n::tr("Tema"));
    ui.horizontal(|ui| {
        for mode in crate::theme::Mode::ALL {
            if ui.radio(app.settings.theme == mode, mode.label()).clicked() {
                app.set_theme(ui.ctx(), mode);
            }
        }
    });
    ui.end_row();
}

/// The unit lengths are shown in; the project is kept in cm whatever it is.
fn unit(app: &mut NewEraApp, ui: &mut egui::Ui) {
    ui.label(crate::i18n::tr("Unidade"));
    ui.horizontal(|ui| {
        for unit in LengthUnit::ALL {
            ui.radio_value(&mut app.settings.unit, unit, unit.label());
        }
    });
    ui.end_row();
}

/// How furniture is drawn on the plan.
fn furniture(app: &mut NewEraApp, ui: &mut egui::Ui) {
    ui.label(crate::i18n::tr("Móveis na planta"));
    ui.vertical(|ui| {
        for look in FurnitureLook::ALL {
            ui.radio_value(&mut app.settings.furniture_look, look, look.label());
        }
    });
    ui.end_row();
}

/// How often unsaved work is copied aside, to be offered back after a
/// crash; the browser mirrors every change and needs no choice.
#[cfg(not(target_arch = "wasm32"))]
fn autosave(app: &mut NewEraApp, ui: &mut egui::Ui) {
    ui.label(crate::i18n::tr("Salvamento automático"));
    egui::ComboBox::from_id_salt("preferences-autosave")
        .selected_text(app.settings.autosave.label())
        .show_ui(ui, |ui| {
            for choice in crate::autosave::Interval::CHOICES {
                ui.selectable_value(&mut app.settings.autosave, choice, choice.label());
            }
        })
        .response
        .on_hover_text(crate::i18n::tr(
            "Guarda uma cópia do projeto com alterações não salvas; se o programa fechar sem salvar, ela é oferecida ao abrir de novo.",
        ));
    ui.end_row();
}

/// Crash reports and usage notes, kept by the telemetry crate on its own.
#[cfg(not(target_arch = "wasm32"))]
fn reports(ui: &mut egui::Ui) {
    ui.label(format!(
        "{} {}",
        icon::HEARTBEAT,
        crate::i18n::tr("Relatórios")
    ));
    let mut on = newera_telemetry::enabled();
    if ui
        .checkbox(&mut on, crate::i18n::tr("Enviar relatórios de erro"))
        .on_hover_text(crate::i18n::tr(
            "Falhas e notas de uso vão para os desenvolvedores, sem o seu projeto, sem IP e sem nome da máquina.",
        ))
        .changed()
        && let Err(e) = newera_telemetry::set_enabled(on)
    {
        tracing::warn!("telemetry setting not saved: {e}");
    }
    ui.end_row();
}

/// Where models and plugins are read from, to be found without the docs.
#[cfg(not(target_arch = "wasm32"))]
fn folders(ui: &mut egui::Ui) {
    ui.label(format!(
        "{} {}",
        icon::FOLDER_OPEN,
        crate::i18n::tr("Pastas")
    ));
    egui::Grid::new("preferences-folders")
        .num_columns(2)
        .spacing([16.0, 6.0])
        .show(ui, |ui| {
            ui.weak(crate::i18n::tr("Minha biblioteca"));
            path_label(ui, &crate::library::root());
            ui.end_row();
            ui.weak(crate::i18n::tr("Plugins"));
            ui.vertical(|ui| {
                for dir in newera_plugins::plugin_dirs() {
                    path_label(ui, &dir);
                }
            });
            ui.end_row();
        });
    ui.weak(crate::i18n::tr(
        "NEWERA_LIBRARY e NEWERA_PLUGINS, ao abrir o programa, trocam essas pastas.",
    ));
}

/// A folder shown so it can be selected and copied.
#[cfg(not(target_arch = "wasm32"))]
fn path_label(ui: &mut egui::Ui, path: &std::path::Path) {
    ui.add(
        egui::Label::new(egui::RichText::new(path.display().to_string()).monospace())
            .selectable(true),
    );
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use newera_core::{Document, SharedDocument};

    use super::*;

    /// An editor on an empty project, settled for a few frames.
    fn app() -> Harness<'static, NewEraApp> {
        let document = SharedDocument::new(Document::default());
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .with_step_dt(1.0 / 60.0)
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(5);
        h
    }

    /// Editar → Preferências… opens the window, folders and reports included.
    #[test]
    fn the_edit_menu_opens_the_preferences() {
        let mut h = app();
        assert!(
            h.query_by_label("Minha biblioteca").is_none(),
            "closed at first"
        );
        h.get_by_label("Editar").click();
        h.run_steps(3);
        h.get_by_label_contains("Preferências…").click();
        h.run_steps(3);
        assert!(h.state().preferences);
        h.get_by_label("Minha biblioteca");
        h.get_by_label("Enviar relatórios de erro");
    }

    /// Ctrl+, opens the window and closes it again.
    #[test]
    fn ctrl_comma_opens_and_closes_them() {
        let mut h = app();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Comma);
        h.run_steps(3);
        assert!(h.state().preferences);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Comma);
        h.run_steps(3);
        assert!(!h.state().preferences);
    }

    /// The unit and the furniture look picked in the window are the ones kept.
    #[test]
    fn the_unit_and_the_furniture_look_change_from_the_window() {
        let mut h = app();
        h.state_mut().preferences = true;
        // The window settles where it stays once its scroll area is measured.
        h.run_steps(6);
        h.get_by_label("mm").click();
        h.run_steps(3);
        h.get_by_label("Símbolos arquitetônicos").click();
        h.run_steps(3);
        assert_eq!(h.state().settings.unit, LengthUnit::Millimeter);
        assert_eq!(h.state().settings.furniture_look, FurnitureLook::Symbols);
    }

    /// The autosave interval is picked in the window, off included.
    #[test]
    fn the_autosave_interval_changes_from_the_window() {
        let mut h = app();
        assert_eq!(h.state().settings.autosave, crate::autosave::Interval(5));
        h.state_mut().preferences = true;
        h.run_steps(6);
        h.get_by(|node| {
            node.role() == egui::accesskit::Role::ComboBox
                && node.value().is_some_and(|v| v.contains("5 min"))
        })
        .click();
        h.run_steps(3);
        h.get_by_label("Desligado").click();
        h.run_steps(3);
        assert_eq!(h.state().settings.autosave, crate::autosave::Interval(0));
    }

    /// The language is global to the process and the other window tests read
    /// Portuguese labels, so this one lists the languages without picking one.
    #[test]
    fn the_window_lists_every_language() {
        let mut h = app();
        h.state_mut().preferences = true;
        h.run_steps(3);
        for lang in crate::i18n::Lang::ALL {
            assert!(
                h.query_all_by_label(lang.label()).next().is_some(),
                "{} offered",
                lang.label()
            );
        }
    }
}
