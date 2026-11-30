//! The "Rodapé" tab of the quantities window: the skirting each room takes,
//! the boards it is cut from, its corners and joints, and the parts a fitted
//! system needs or the adhesive a mitred one does — saved as a shopping list
//! in CSV.

use eframe::egui::{self, RichText};
use newera_core::{LevelId, RoomId};
use newera_quantities::{Skirting, SkirtingEstimate, System};

use crate::app::NewEraApp;
use crate::icon;

/// The tab's choices, and the count last made.
#[derive(Debug, Default)]
pub(crate) struct SkirtingTab {
    pub(crate) spec: Skirting,
    /// The rooms the user ticked or unticked, on any storey; a room never
    /// touched is counted if it usually has skirting.
    pub(crate) picked: Vec<(RoomId, bool)>,
    read: Option<Cached>,
}

/// A count, with what it was made from.
#[derive(Debug)]
struct Cached {
    revision: u64,
    level: Option<LevelId>,
    spec: Skirting,
    rooms: Vec<RoomId>,
    read: Result<SkirtingEstimate, String>,
}

impl SkirtingTab {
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
                let counted = self
                    .picked
                    .iter()
                    .find(|p| p.0 == r.id)
                    .map_or_else(|| newera_quantities::usually_skirted(r), |p| p.1);
                (r.id, r.name.clone(), counted)
            })
            .collect()
    }

    /// The count, made again only when the plan, the storey, the rooms or
    /// the choices changed.
    pub(crate) fn read(&mut self, app: &NewEraApp) -> Result<SkirtingEstimate, String> {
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
            newera_quantities::skirting(doc.home(), &rooms, &self.spec).map_err(|e| e.to_string());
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

/// The shopping list as CSV: item, quantity, unit.
fn shopping_csv(est: &SkirtingEstimate) -> String {
    let mut rows: Vec<(String, String)> = vec![(
        crate::i18n::fill("Barras de rodapé de {} cm", &[&num(est.spec.bar_length)]),
        est.bars.to_string(),
    )];
    match est.spec.system {
        System::Fitted => {
            for (key, n) in [
                ("Cantos internos", est.inside_corners),
                ("Cantos externos", est.outside_corners),
                ("Conectores", est.connectors),
                ("Terminais esquerdos", est.caps[0]),
                ("Terminais direitos", est.caps[1]),
                ("Fixações", est.fasteners),
            ] {
                if n > 0 {
                    rows.push((crate::i18n::tr(key).to_owned(), n.to_string()));
                }
            }
        }
        System::Mitred => {
            if est.tubes > 0 {
                rows.push((
                    crate::i18n::tr("Tubos de cola").to_owned(),
                    est.tubes.to_string(),
                ));
            }
        }
    }
    let quote = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("item,qty,unit\n");
    for (item, qty) in rows {
        out.push_str(&quote(&item));
        out.push(',');
        out.push_str(&quote(&qty));
        out.push_str(",un\n");
    }
    out
}

/// The tab. True when its button asked for the shopping list, which
/// [`export`] writes once the window is drawn.
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, tab: &mut SkirtingTab) -> bool {
    let rooms = tab.rooms_here(app);
    let mut save = false;
    room_choices(ui, tab, &rooms);
    ui.separator();
    choices(ui, &mut tab.spec);
    ui.separator();
    match tab.read(app) {
        Err(err) => {
            ui.colored_label(egui::Color32::from_rgb(200, 60, 50), format!("⚠ {err}"));
        }
        Ok(est) if est.runs.is_empty() => {
            ui.weak(crate::i18n::tr(
                "Nenhum rodapé para calcular: marque os cômodos acima.",
            ));
        }
        Ok(est) => {
            result(ui, &est, &rooms);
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

/// The system, the board and where it stops.
fn choices(ui: &mut egui::Ui, spec: &mut Skirting) {
    egui::Grid::new("skirting-choices")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(crate::i18n::tr("Sistema"));
            ui.horizontal(|ui| {
                ui.radio_value(
                    &mut spec.system,
                    System::Fitted,
                    crate::i18n::tr("Com peças de encaixe"),
                );
                ui.radio_value(
                    &mut spec.system,
                    System::Mitred,
                    crate::i18n::tr("Cortado a 45° e colado"),
                );
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Barra de rodapé"));
            ui.horizontal(|ui| {
                ui.add(cm(&mut spec.bar_length, 50.0..=600.0).speed(5.0));
                for length in [220.0, 240.0, 250.0, 300.0] {
                    if ui
                        .small_button(format!("{} m", num(length / 100.0)))
                        .clicked()
                    {
                        spec.bar_length = length;
                    }
                }
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Altura e espessura"));
            ui.horizontal(|ui| {
                ui.add(cm(&mut spec.height, 1.0..=40.0));
                ui.label("×");
                ui.add(cm(&mut spec.depth, 0.0..=10.0));
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Guarnição da porta"));
            ui.add(cm(&mut spec.casing, 0.0..=40.0));
            ui.end_row();
        });
    ui.checkbox(
        &mut spec.behind_built_ins,
        crate::i18n::tr("Passar atrás da marcenaria"),
    );
}

/// Which rooms are counted: the dry rooms under a roof until the user
/// picks.
fn room_choices(ui: &mut egui::Ui, tab: &mut SkirtingTab, rooms: &[(RoomId, String, bool)]) {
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

/// The count: totals, the parts, each room's length, corners and joints.
fn result(ui: &mut egui::Ui, est: &SkirtingEstimate, rooms: &[(RoomId, String, bool)]) {
    let name = |id: RoomId| {
        rooms
            .iter()
            .find(|r| r.0 == id)
            .map_or_else(|| id.to_string(), |r| r.1.clone())
    };
    ui.label(
        RichText::new(crate::i18n::fill("{} m de rodapé", &[&num(est.length)]))
            .heading()
            .strong(),
    );
    ui.label(crate::i18n::fill(
        "{} de {} cm (sem perda seriam {}).",
        &[
            &crate::i18n::count_of("{} barra|{} barras", est.bars as u64),
            &num(est.spec.bar_length),
            &est.bars_at_least,
        ],
    ));
    ui.label(crate::i18n::fill(
        "Cantos internos: {}, externos: {}. Junções: {}, {} atrás de móveis.",
        &[
            &est.inside_corners,
            &est.outside_corners,
            &est.connectors,
            &est.hidden_joints,
        ],
    ));
    match est.spec.system {
        System::Fitted => {
            ui.label(crate::i18n::fill(
                "Terminais: {} esquerdos e {} direitos. Fixações: {}.",
                &[&est.caps[0], &est.caps[1], &est.fasteners],
            ));
        }
        System::Mitred => {
            ui.label(crate::i18n::fill("Tubos de cola: {}.", &[&est.tubes]));
        }
    }
    egui::ScrollArea::vertical()
        .max_height(260.0)
        .show(ui, |ui| {
            egui::Grid::new("skirting-rooms")
                .striped(true)
                .show(ui, |ui| {
                    for key in [
                        "Cômodo",
                        "Comprimento",
                        "Cantos internos",
                        "Cantos externos",
                        "Portas",
                        "Peças fixas",
                        "Junções",
                    ] {
                        ui.weak(crate::i18n::tr(key));
                    }
                    ui.end_row();
                    for r in &est.rooms {
                        ui.label(name(r.room));
                        ui.label(format!("{} m", num(r.length)));
                        ui.label(r.inside_corners.to_string());
                        ui.label(r.outside_corners.to_string());
                        ui.label(r.doors.to_string());
                        ui.label(r.built_ins.to_string());
                        ui.label(format!("{} ({})", r.joints, r.hidden_joints));
                        ui.end_row();
                    }
                });
        });
    ui.weak(crate::i18n::tr(
        "O rodapé para nas guarnições das portas e nas peças fixas no piso (marcenaria, lava-louças, banheira, escada) e passa atrás dos móveis soltos, onde ficam as junções. Em vãos sem porta, contorna o requadro.",
    ));
}

/// Saves the shopping list [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, tab: &mut SkirtingTab) {
    let Ok(est) = tab.read(app) else {
        return;
    };
    let bytes = shopping_csv(&est).into_bytes();
    let name = format!("{}-rodape.csv", app.document.read().home().name);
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

    /// The tab counts the room on screen with its door, from the window,
    /// and the list names the boards and the parts.
    #[test]
    fn the_tab_counts_the_room_and_its_door() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        use newera_core::{
            Document, Furniture, FurnitureId, Opening, OpeningKind, Point2, Room, SharedDocument,
            Wall,
        };
        let mut home = newera_core::Home::default();
        home.wall_height = 270.0;
        let corners = [(0.0, 0.0), (415.0, 0.0), (415.0, 315.0), (0.0, 315.0)];
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            let id = home.new_wall_id();
            let mut w = Wall::new(id, Point2::new(a.0, a.1), Point2::new(b.0, b.1));
            w.thickness = 15.0;
            home.walls.push(w);
        }
        let id = home.new_room_id();
        let p = Point2::new;
        home.rooms.push(Room::new(
            id,
            "Quarto",
            vec![p(7.5, 7.5), p(407.5, 7.5), p(407.5, 307.5), p(7.5, 307.5)],
        ));
        home.furniture.push(Furniture {
            id: FurnitureId(50),
            catalog: "door".into(),
            position: p(200.0, 0.0),
            width: 80.0,
            depth: 15.0,
            height: 210.0,
            opening: Some(Opening {
                kind: OpeningKind::Door,
                ..Opening::default()
            }),
            ..Furniture::default()
        });
        let document = SharedDocument::new(Document::new(home));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 900.0))
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Skirting);
        h.run_steps(4);
        // 14 m round the room less the door and its casings.
        h.get_by_label("13,06 m de rodapé");
        // Clips: 4 and 5 either side of the door, 7, 9 and 7 on the other walls.
        h.get_by_label("Terminais: 1 esquerdos e 1 direitos. Fixações: 32.");
        let mut window = h.state_mut().estimate.take().unwrap();
        let est = window.skirting.read(h.state()).unwrap();
        h.state_mut().estimate = Some(window);
        let csv = shopping_csv(&est);
        assert!(csv.starts_with("item,qty,unit\n"));
        assert!(csv.contains("\"Barras de rodapé de 250 cm\""), "{csv}");
        assert!(csv.contains("\"Terminais esquerdos\",\"1\",un"), "{csv}");
        assert!(!csv.contains("Cantos externos"), "none to buy: {csv}");
        // A pick elsewhere leaves this room counted; its own untick does not.
        let mut tab = SkirtingTab {
            picked: vec![(RoomId(999), false)],
            ..SkirtingTab::default()
        };
        assert!(tab.rooms_here(h.state())[0].2);
        tab.picked.push((id, false));
        assert!(!tab.rooms_here(h.state())[0].2);
        // Mitred: no parts, adhesive.
        let mitred = SkirtingEstimate {
            spec: Skirting {
                system: System::Mitred,
                ..Skirting::default()
            },
            tubes: 2,
            ..est
        };
        let csv = shopping_csv(&mitred);
        assert_eq!(csv.lines().count(), 3, "{csv}");
        assert!(csv.contains("\"Tubos de cola\",\"2\",un"), "{csv}");
    }
}
