//! The "Resumo" tab of the quantities window: what every count takes, in
//! one shopping list. Each count is made with its own tab's choices and
//! rooms, so the list says what the tabs say — saved as one CSV with the
//! count each line comes from.

use eframe::egui::{self, RichText};

use crate::app::NewEraApp;
use crate::estimate::{EstimateWindow, Row, Tab};
use crate::icon;

/// Every count's lines, in the window's order: the tab, and its lines with
/// something to buy (none of a nought) or why it could not be made.
fn sections(app: &NewEraApp, window: &mut EstimateWindow) -> Vec<(Tab, Result<Vec<Row>, String>)> {
    let lines = vec![
        (
            Tab::Wallpaper,
            window
                .wallpaper
                .read(app)
                .map(|e| crate::wallpaper::rows(&e)),
        ),
        (
            Tab::Ceiling,
            window.ceiling.read(app).map(|e| crate::stretch::rows(&e)),
        ),
        (
            Tab::Tiles,
            window.tiles.read(app).map(|e| crate::tiling::rows(&e)),
        ),
        (
            Tab::Skirting,
            window.skirting.read(app).map(|e| crate::skirting::rows(&e)),
        ),
        (
            Tab::DoorTrim,
            window
                .door_trim
                .read(app)
                .map(|e| crate::doortrim::rows(&e)),
        ),
        (
            Tab::Curtains,
            window.curtains.read(app).map(|e| crate::drapes::rows(&e)),
        ),
        (
            Tab::Paint,
            window.paint.read(app).map(|e| crate::painting::rows(&e)),
        ),
        (
            Tab::Pour,
            window
                .pour
                .read(app)
                .map(|(s, c)| crate::pour::rows(&s, &c)),
        ),
        (
            Tab::Masonry,
            window.masonry.read(app).map(|e| crate::brickwork::rows(&e)),
        ),
    ];
    lines
        .into_iter()
        .map(|(tab, rows)| {
            let rows = rows.map(|r| r.into_iter().filter(|(_, qty, _)| qty != "0").collect());
            (tab, rows)
        })
        .collect()
}

/// The whole list as CSV: the count, then item, quantity and unit.
fn csv(sections: &[(Tab, Result<Vec<Row>, String>)]) -> String {
    let quote = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("count,item,qty,unit\n");
    for (tab, rows) in sections {
        for (item, qty, unit) in rows.iter().flatten() {
            out.push_str(&quote(tab.label()));
            out.push(',');
            out.push_str(&quote(item));
            out.push(',');
            out.push_str(&quote(qty));
            out.push(',');
            out.push_str(unit);
            out.push('\n');
        }
    }
    out
}

/// The tab. True when its button asked for the list, which [`export`]
/// writes once the window is drawn.
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, window: &mut EstimateWindow) -> bool {
    let sections = sections(app, window);
    let mut save = false;
    ui.weak(crate::i18n::tr(
        "Cada contagem segue as escolhas e os cômodos marcados na sua aba.",
    ));
    let mut any = false;
    egui::ScrollArea::vertical()
        .max_height(480.0)
        .show(ui, |ui| {
            for (tab, rows) in &sections {
                match rows {
                    Err(err) => {
                        ui.colored_label(
                            egui::Color32::from_rgb(200, 140, 40),
                            format!("⚠ {}: {err}", tab.label()),
                        );
                    }
                    Ok(rows) if rows.is_empty() => {}
                    Ok(rows) => {
                        any = true;
                        ui.add_space(4.0);
                        ui.label(RichText::new(tab.label()).strong());
                        egui::Grid::new(("summary", tab.label()))
                            .striped(true)
                            .num_columns(2)
                            .show(ui, |ui| {
                                for (item, qty, unit) in rows {
                                    ui.label(item);
                                    ui.label(format!("{qty} {unit}"));
                                    ui.end_row();
                                }
                            });
                    }
                }
            }
        });
    if any {
        ui.separator();
        if ui
            .button(format!(
                "{} {}",
                icon::EXPORT,
                crate::i18n::tr("Salvar lista completa (CSV)")
            ))
            .clicked()
        {
            save = true;
        }
    } else {
        ui.weak(crate::i18n::tr(
            "Nada para comprar ainda: marque os cômodos nas abas.",
        ));
    }
    save
}

/// Saves the list [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, window: &mut EstimateWindow) {
    let bytes = csv(&sections(app, window)).into_bytes();
    let name = format!("{}-lista-de-compras.csv", app.document.read().home().name);
    #[cfg(target_arch = "wasm32")]
    match crate::files::save_bytes("CSV", "csv", &name, move || Ok(bytes)) {
        Ok(Some(path)) => app.set_status(crate::i18n::fill("Lista salva em {}", &[&path])),
        Ok(None) => {}
        Err(err) => app.set_status(crate::i18n::fill("⚠ Não foi possível salvar: {}", &[&err])),
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dialog = crate::files::save_dialog("CSV", "csv", &name);
        app.ask_file(dialog, move |app, path| {
            let Some(path) = path else {
                return;
            };
            match std::fs::write(&path, bytes) {
                Ok(()) => {
                    app.set_status(crate::i18n::fill("Lista salva em {}", &[&path.display()]));
                }
                Err(err) => {
                    app.set_status(crate::i18n::fill("⚠ Não foi possível salvar: {}", &[&err]));
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The summary lists what the tabs count, each line with its count.
    #[test]
    fn the_summary_lists_every_count() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        use newera_core::{Document, Point2, Room, SharedDocument, Wall};
        let mut home = newera_core::Home::default();
        home.wall_height = 270.0;
        let corners = [(0.0, 0.0), (415.0, 0.0), (415.0, 315.0), (0.0, 315.0)];
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            let id = home.new_wall_id();
            let mut w = Wall::new(id, Point2::new(a.0, a.1), Point2::new(b.0, b.1));
            w.thickness = 15.0;
            w.height = 270.0;
            home.walls.push(w);
        }
        let id = home.new_room_id();
        home.rooms.push(Room::new(
            id,
            "Quarto",
            corners.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
        ));
        let document = SharedDocument::new(Document::new(home));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 900.0))
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        crate::estimate::open(h.state_mut(), Tab::Summary);
        h.run_steps(4);
        h.get_by_label("Papel de parede, rolo de 53 × 1005 cm");
        let mut window = h.state_mut().estimate.take().unwrap();
        let list = csv(&sections(h.state(), &mut window));
        h.state_mut().estimate = Some(window);
        assert!(list.starts_with("count,item,qty,unit\n"));
        for count in [
            "Papel de parede",
            "Teto tensionado",
            "Rodapé",
            "Pintura",
            "Alvenaria",
        ] {
            assert!(list.contains(&format!("\"{count}\",")), "{count}: {list}");
        }
        // Nothing of a nought: a bedroom has no tiles, a box no outside corner.
        assert!(!list.contains("\"0\""), "{list}");
    }
}
