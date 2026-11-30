//! The "Guarnições e batentes" tab of the quantities window: the casings
//! round every door of the rooms and the jamb extensions that line the
//! reveal where the wall is deeper than the frame — saved as a shopping
//! list in CSV.

use eframe::egui::{self, RichText};
use newera_core::{LevelId, RoomId};
use newera_quantities::{DoorTrim, TrimEstimate};

use crate::app::NewEraApp;
use crate::icon;

/// The tab's choices, and the count last made.
#[derive(Debug, Default)]
pub(crate) struct DoorTrimTab {
    pub(crate) spec: DoorTrim,
    /// The rooms the user unticked or ticked, on any storey; a room never
    /// touched is counted.
    pub(crate) picked: Vec<(RoomId, bool)>,
    /// The extension widths as typed.
    widths: Option<String>,
    read: Option<Cached>,
}

/// A count, with what it was made from.
#[derive(Debug)]
struct Cached {
    revision: u64,
    level: Option<LevelId>,
    spec: DoorTrim,
    rooms: Vec<RoomId>,
    read: Result<TrimEstimate, String>,
}

impl DoorTrimTab {
    /// Drops the rooms picked and the count made, for another project.
    pub(crate) fn forget(&mut self) {
        self.picked.clear();
        self.read = None;
    }

    /// The rooms of the storey on screen, `(id, name, counted)`.
    fn rooms_here(&self, app: &NewEraApp) -> Vec<(RoomId, String, bool)> {
        let doc = app.document.read();
        let home = doc.home();
        let shown = home.current_level();
        home.rooms
            .iter()
            .filter(|r| home.resolve_level(r.level) == shown)
            .map(|r| {
                let counted = self.picked.iter().find(|p| p.0 == r.id).is_none_or(|p| p.1);
                (r.id, r.name.clone(), counted)
            })
            .collect()
    }

    /// The count, made again only when the plan, the storey, the rooms or
    /// the choices changed.
    pub(crate) fn read(&mut self, app: &NewEraApp) -> Result<TrimEstimate, String> {
        let rooms: Vec<RoomId> = self
            .rooms_here(app)
            .into_iter()
            .filter(|r| r.2)
            .map(|r| r.0)
            .collect();
        let doc = app.document.read();
        let revision = doc.revision();
        let level = doc.home().current_level();
        if let Some(c) = &self.read
            && c.revision == revision
            && c.level == level
            && c.spec == self.spec
            && c.rooms == rooms
        {
            return c.read.clone();
        }
        let read =
            newera_quantities::door_trim(doc.home(), &rooms, &self.spec).map_err(|e| e.to_string());
        self.read = Some(Cached {
            revision,
            level,
            spec: self.spec.clone(),
            rooms,
            read: read.clone(),
        });
        read
    }
}

/// A number as the window's language writes it, with at most two decimals.
fn num(v: f64) -> String {
    let text = format!("{:.2}", v + 0.0);
    let text = text.trim_end_matches('0').trim_end_matches('.').to_owned();
    if crate::i18n::decimal_comma() {
        text.replace('.', ",")
    } else {
        text
    }
}

/// A field of centimetres.
fn cm(value: &mut f64, range: std::ops::RangeInclusive<f64>) -> egui::DragValue<'_> {
    egui::DragValue::new(value)
        .range(range)
        .suffix(" cm")
        .speed(0.5)
        .max_decimals(1)
}

/// Widths typed as "10; 15; 20" or "10, 15, 20", a decimal comma allowed
/// inside a number ("12,5").
fn parse_widths(text: &str) -> Vec<f64> {
    text.split([';', ' '])
        .map(|w| w.trim().trim_matches(',').replace(',', "."))
        .filter_map(|w| w.parse::<f64>().ok())
        .filter(|w| (1.0..=100.0).contains(w))
        .collect()
}

/// The shopping list as CSV: item, quantity, unit.
fn shopping_csv(est: &TrimEstimate) -> String {
    let mut rows: Vec<(String, usize)> = Vec::new();
    if est.casings.count > 0 {
        rows.push((
            crate::i18n::fill("Guarnições de {} cm", &[&num(est.casings.length)]),
            est.casings.count,
        ));
    }
    for s in &est.extensions {
        rows.push((
            crate::i18n::fill(
                "Aumentos de batente de {} × {} cm",
                &[&num(s.width.unwrap_or(0.0)), &num(s.length)],
            ),
            s.count,
        ));
    }
    let quote = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("item,qty,unit\n");
    for (item, qty) in rows {
        out.push_str(&quote(&item));
        out.push_str(",\"");
        out.push_str(&qty.to_string());
        out.push_str("\",un\n");
    }
    out
}

/// The tab. True when its button asked for the shopping list, which
/// [`export`] writes once the window is drawn.
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, tab: &mut DoorTrimTab) -> bool {
    let rooms = tab.rooms_here(app);
    let mut save = false;
    room_choices(ui, tab, &rooms);
    ui.separator();
    choices(ui, tab);
    ui.separator();
    match tab.read(app) {
        Err(err) => {
            ui.colored_label(egui::Color32::from_rgb(200, 60, 50), format!("⚠ {err}"));
        }
        Ok(est) if est.doors.is_empty() => {
            ui.weak(crate::i18n::tr("Nenhuma porta nos cômodos marcados."));
        }
        Ok(est) => {
            result(ui, &est);
            ui.separator();
            if ui
                .button(format!(
                    "{} {}",
                    icon::EXPORT,
                    crate::i18n::tr("Salvar lista de compras (CSV)")
                ))
                .clicked()
            {
                save = true;
            }
        }
    }
    save
}

/// The casing, the frame and the extensions.
fn choices(ui: &mut egui::Ui, tab: &mut DoorTrimTab) {
    let spec = &mut tab.spec;
    egui::Grid::new("door-trim-choices")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(crate::i18n::tr("Guarnição da porta"));
            ui.horizontal(|ui| {
                ui.add(cm(&mut spec.casing_width, 1.0..=30.0));
                ui.label("×");
                ui.add(cm(&mut spec.casing_length, 50.0..=600.0).speed(5.0));
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Canto da guarnição"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut spec.mitred, true, crate::i18n::tr("Cortado a 45°"));
                ui.radio_value(
                    &mut spec.mitred,
                    false,
                    crate::i18n::tr("Travessa sobre os montantes"),
                );
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Recuo da guarnição"));
            ui.add(cm(&mut spec.reveal, 0.0..=5.0).speed(0.1));
            ui.end_row();
            ui.label(crate::i18n::tr("Profundidade do batente"));
            ui.add(cm(&mut spec.frame_depth, 0.0..=60.0));
            ui.end_row();
            ui.label(crate::i18n::tr("Aumentos de batente"));
            ui.horizontal(|ui| {
                let text = tab.widths.get_or_insert_with(|| {
                    spec.extension_widths
                        .iter()
                        .map(|w| num(*w))
                        .collect::<Vec<_>>()
                        .join("; ")
                });
                if ui
                    .add(egui::TextEdit::singleline(text).desired_width(110.0))
                    .changed()
                {
                    let widths = parse_widths(text);
                    if !widths.is_empty() {
                        spec.extension_widths = widths;
                    }
                }
                ui.label("×");
                ui.add(cm(&mut spec.extension_length, 50.0..=600.0).speed(5.0));
            });
            ui.end_row();
        });
    ui.checkbox(
        &mut spec.passages,
        crate::i18n::tr("Incluir vãos sem porta"),
    );
}

/// Which rooms' doors are counted: every room's until the user picks.
fn room_choices(ui: &mut egui::Ui, tab: &mut DoorTrimTab, rooms: &[(RoomId, String, bool)]) {
    ui.label(RichText::new(crate::i18n::tr("Cômodos")).strong());
    if rooms.is_empty() {
        ui.weak(crate::i18n::tr("Nenhum cômodo neste pavimento."));
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (id, name, counted) in rooms {
            let mut on = *counted;
            let label = if name.is_empty() {
                id.to_string()
            } else {
                name.clone()
            };
            if ui.checkbox(&mut on, label).changed() {
                if let Some(p) = tab.picked.iter_mut().find(|p| p.0 == *id) {
                    p.1 = on;
                } else {
                    tab.picked.push((*id, on));
                }
            }
        }
    });
}

/// The count: totals and each door.
fn result(ui: &mut egui::Ui, est: &TrimEstimate) {
    ui.label(
        RichText::new(crate::i18n::count_of(
            "{} porta|{} portas",
            est.doors.len() as u64,
        ))
        .heading()
        .strong(),
    );
    ui.label(crate::i18n::fill(
        "Guarnições: {} de {} cm.",
        &[
            &crate::i18n::count_of("{} barra|{} barras", est.casings.count as u64),
            &num(est.casings.length),
        ],
    ));
    for s in &est.extensions {
        ui.label(crate::i18n::fill(
            "Aumentos de batente de {} cm: {} de {} cm.",
            &[
                &num(s.width.unwrap_or(0.0)),
                &crate::i18n::count_of("{} barra|{} barras", s.count as u64),
                &num(s.length),
            ],
        ));
    }
    for (_, length) in &est.too_long {
        ui.colored_label(
            egui::Color32::from_rgb(200, 140, 40),
            format!(
                "⚠ {}",
                crate::i18n::fill(
                    "Peça de {} cm maior que a barra: compre barras mais longas.",
                    &[&num(*length)]
                )
            ),
        );
    }
    egui::ScrollArea::vertical()
        .max_height(260.0)
        .show(ui, |ui| {
            egui::Grid::new("door-trim-doors")
                .striped(true)
                .show(ui, |ui| {
                    for key in ["Porta", "Vão", "Parede", "Lados", "Aumento"] {
                        ui.weak(crate::i18n::tr(key));
                    }
                    ui.end_row();
                    for d in &est.doors {
                        ui.label(if d.name.is_empty() {
                            d.id.to_string()
                        } else {
                            format!("{} {}", d.name, d.id)
                        });
                        ui.label(format!("{}×{} cm", num(d.width), num(d.height)));
                        ui.label(format!("{} cm", num(d.wall_thickness)));
                        ui.label(d.sides.to_string());
                        ui.label(d.extension.as_ref().map_or_else(
                            || "—".to_owned(),
                            |e| {
                                if e.across > 1 {
                                    format!(
                                        "{} cm: {} × {} cm",
                                        num(e.need),
                                        e.across,
                                        num(e.board)
                                    )
                                } else {
                                    format!("{} cm: {} cm", num(e.need), num(e.board))
                                }
                            },
                        ));
                        ui.end_row();
                    }
                });
        });
    ui.weak(crate::i18n::tr(
        "Cada lado da parede com um cômodo desenhado leva guarnição; o aumento de batente cobre o que a parede tem além do batente.",
    ));
}

/// Saves the shopping list [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, tab: &mut DoorTrimTab) {
    let Ok(est) = tab.read(app) else {
        return;
    };
    let bytes = shopping_csv(&est).into_bytes();
    let name = format!("{}-guarnicoes.csv", app.document.read().home().name);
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

    /// The tab counts the partition door of the window's plan, both sides,
    /// with its extension, and the list names the lengths to buy.
    #[test]
    fn the_tab_counts_a_door_with_casings_and_extensions() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        use newera_core::{
            Document, Furniture, FurnitureId, Opening, Point2, Room, SharedDocument, Wall,
        };
        let mut home = newera_core::Home::default();
        home.wall_height = 270.0;
        let p = Point2::new;
        let outline = [p(0.0, 0.0), p(630.0, 0.0), p(630.0, 315.0), p(0.0, 315.0)];
        for k in 0..4 {
            let id = home.new_wall_id();
            let mut w = Wall::new(id, outline[k], outline[(k + 1) % 4]);
            w.thickness = 15.0;
            home.walls.push(w);
        }
        let id = home.new_wall_id();
        let mut w = Wall::new(id, p(315.0, 0.0), p(315.0, 315.0));
        w.thickness = 20.0;
        home.walls.push(w);
        for (x0, x1) in [(0.0, 315.0), (315.0, 630.0)] {
            let id = home.new_room_id();
            home.rooms.push(Room::new(
                id,
                "Quarto",
                vec![p(x0, 0.0), p(x1, 0.0), p(x1, 315.0), p(x0, 315.0)],
            ));
        }
        home.furniture.push(Furniture {
            id: FurnitureId(50),
            catalog: "door".into(),
            name: "Porta".into(),
            position: p(315.0, 150.0),
            angle: 90.0,
            width: 80.0,
            depth: 20.0,
            height: 210.0,
            opening: Some(Opening::default()),
            ..Furniture::default()
        });
        let document = SharedDocument::new(Document::new(home));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 900.0))
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::DoorTrim);
        h.run_steps(4);
        h.get_by_label("1 porta");
        h.get_by_label("Guarnições: 5 barras de 220 cm.");
        h.get_by_label("Aumentos de batente de 15 cm: 3 barras de 220 cm.");
        let mut window = h.state_mut().estimate.take().unwrap();
        let est = window.door_trim.read(h.state()).unwrap();
        h.state_mut().estimate = Some(window);
        let csv = shopping_csv(&est);
        assert!(csv.contains("\"Guarnições de 220 cm\",\"5\",un"), "{csv}");
        assert!(
            csv.contains("\"Aumentos de batente de 15 × 220 cm\",\"3\",un"),
            "{csv}"
        );
        assert_eq!(parse_widths("10; 12,5; 20"), [10.0, 12.5, 20.0]);
        assert_eq!(parse_widths("10, 15, 20"), [10.0, 15.0, 20.0]);
    }
}
