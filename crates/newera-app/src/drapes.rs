//! The "Cortinas e persianas" tab of the quantities window: the rod, the
//! curtain and sheer fabric, the heading tape and hooks, and the blinds every
//! window of the rooms takes — saved as a shopping list in CSV.

use eframe::egui::{self, RichText};
use newera_core::{LevelId, RoomId};
use newera_quantities::{CurtainEstimate, Curtains, DropTo, Fabric, RodAt};

use crate::app::NewEraApp;
use crate::icon;

/// The tab's choices, and the count last made.
#[derive(Debug, Default)]
pub(crate) struct CurtainsTab {
    pub(crate) spec: Curtains,
    /// The rooms the user ticked or unticked, on any storey; a room never
    /// touched is counted if it is under a roof.
    pub(crate) picked: Vec<(RoomId, bool)>,
    read: Option<Cached>,
}

/// A count, with what it was made from.
#[derive(Debug)]
struct Cached {
    revision: u64,
    level: Option<LevelId>,
    spec: Curtains,
    rooms: Vec<RoomId>,
    read: Result<CurtainEstimate, String>,
}

impl CurtainsTab {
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
                    .map_or_else(|| newera_quantities::usually_curtained(r), |p| p.1);
                (r.id, r.name.clone(), counted)
            })
            .collect()
    }

    /// The count, made again only when the plan, the storey, the rooms or
    /// the choices changed.
    pub(crate) fn read(&mut self, app: &NewEraApp) -> Result<CurtainEstimate, String> {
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
            newera_quantities::curtains(doc.home(), &rooms, &self.spec).map_err(|e| e.to_string());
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
        .speed(1.0)
        .max_decimals(1)
}

/// The shopping list as CSV: item, quantity, unit.
fn shopping_csv(est: &CurtainEstimate) -> String {
    let mut rows: Vec<(String, String, &str)> = Vec::new();
    for (length, n) in &est.rods {
        rows.push((
            crate::i18n::fill("Varão de {} cm", &[&num(*length)]),
            n.to_string(),
            "un",
        ));
    }
    if est.brackets > 0 {
        rows.push((
            crate::i18n::tr("Suportes do varão").to_owned(),
            est.brackets.to_string(),
            "un",
        ));
    }
    for (key, m) in [
        ("Tecido da cortina", est.curtain_fabric),
        ("Voal", est.sheer_fabric),
        ("Fita franzidora", est.tape),
    ] {
        if m > 0.0 {
            rows.push((crate::i18n::tr(key).to_owned(), num(m), "m"));
        }
    }
    if est.hooks > 0 {
        rows.push((
            crate::i18n::tr("Ganchos").to_owned(),
            est.hooks.to_string(),
            "un",
        ));
    }
    for (size, n) in &est.blinds {
        rows.push((
            crate::i18n::fill("Persiana {} × {} cm", &[&num(size[0]), &num(size[1])]),
            n.to_string(),
            "un",
        ));
    }
    let quote = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("item,qty,unit\n");
    for (item, qty, unit) in rows {
        out.push_str(&quote(&item));
        out.push(',');
        out.push_str(&quote(&qty));
        out.push(',');
        out.push_str(unit);
        out.push('\n');
    }
    out
}

/// The tab. True when its button asked for the shopping list, which
/// [`export`] writes once the window is drawn.
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, tab: &mut CurtainsTab) -> bool {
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
        Ok(est) if est.windows.is_empty() => {
            ui.weak(crate::i18n::tr("Nenhuma janela nos cômodos marcados."));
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

/// A fabric's width and fullness.
fn fabric(ui: &mut egui::Ui, f: &mut Fabric) {
    ui.add(cm(&mut f.width, 50.0..=600.0).speed(5.0));
    ui.label(crate::i18n::tr("franzido"));
    ui.add(
        egui::DragValue::new(&mut f.fullness)
            .range(1.0..=4.0)
            .speed(0.05)
            .max_decimals(2)
            .prefix("× "),
    );
}

/// What the windows get, and how.
fn choices(ui: &mut egui::Ui, spec: &mut Curtains) {
    ui.horizontal(|ui| {
        ui.checkbox(&mut spec.curtains, crate::i18n::tr("Cortinas"));
        ui.checkbox(&mut spec.sheers, crate::i18n::tr("Voal"));
        ui.checkbox(&mut spec.blinds, crate::i18n::tr("Persianas"));
    });
    egui::Grid::new("curtain-choices")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(crate::i18n::tr("Varão"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut spec.rod_at, RodAt::Ceiling, crate::i18n::tr("No teto"));
                ui.radio_value(
                    &mut spec.rod_at,
                    RodAt::Window,
                    crate::i18n::tr("Acima da janela"),
                );
                ui.label(crate::i18n::tr("passa"));
                ui.add(cm(&mut spec.overhang, 0.0..=100.0));
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Cortina até"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut spec.drop_to, DropTo::Floor, crate::i18n::tr("O piso"));
                ui.radio_value(
                    &mut spec.drop_to,
                    DropTo::Sill,
                    crate::i18n::tr("Abaixo do peitoril"),
                );
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Tecido da cortina"));
            ui.horizontal(|ui| fabric(ui, &mut spec.curtain));
            ui.end_row();
            ui.label(crate::i18n::tr("Voal"));
            ui.horizontal(|ui| fabric(ui, &mut spec.sheer));
            ui.end_row();
            ui.label(crate::i18n::tr("Persiana sobre o vão"));
            ui.add(cm(&mut spec.blind_overlap, 0.0..=30.0));
            ui.end_row();
        });
}

/// Which rooms are counted: every room under a roof until the user picks.
fn room_choices(ui: &mut egui::Ui, tab: &mut CurtainsTab, rooms: &[(RoomId, String, bool)]) {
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

/// The count: totals and each window.
fn result(ui: &mut egui::Ui, est: &CurtainEstimate, rooms: &[(RoomId, String, bool)]) {
    let name = |id: RoomId| {
        rooms
            .iter()
            .find(|r| r.0 == id)
            .map_or_else(|| id.to_string(), |r| r.1.clone())
    };
    ui.label(
        RichText::new(crate::i18n::count_of(
            "{} janela|{} janelas",
            est.windows.len() as u64,
        ))
        .heading()
        .strong(),
    );
    if !est.rods.is_empty() {
        let rods: Vec<String> = est
            .rods
            .iter()
            .map(|(l, n)| format!("{n} × {} cm", num(*l)))
            .collect();
        ui.label(crate::i18n::fill(
            "Varões: {}; {} suportes.",
            &[&rods.join(", "), &est.brackets],
        ));
    }
    if est.spec.curtains || est.spec.sheers {
        ui.label(crate::i18n::fill(
            "Tecido: {} m de cortina, {} m de voal. Fita: {} m, {} ganchos.",
            &[
                &num(est.curtain_fabric),
                &num(est.sheer_fabric),
                &num(est.tape),
                &est.hooks,
            ],
        ));
    }
    if !est.blinds.is_empty() {
        let blinds: Vec<String> = est
            .blinds
            .iter()
            .map(|(s, n)| format!("{n} × {}×{} cm", num(s[0]), num(s[1])))
            .collect();
        ui.label(crate::i18n::fill("Persianas: {}.", &[&blinds.join(", ")]));
    }
    egui::ScrollArea::vertical()
        .max_height(240.0)
        .show(ui, |ui| {
            egui::Grid::new("curtain-windows")
                .striped(true)
                .show(ui, |ui| {
                    for key in ["Cômodo", "Vão", "Varão", "Queda", "Cortina", "Persiana"] {
                        ui.weak(crate::i18n::tr(key));
                    }
                    ui.end_row();
                    for w in &est.windows {
                        ui.label(name(w.room));
                        ui.label(format!("{}×{} cm", num(w.width), num(w.top - w.sill)));
                        ui.label(format!("{} ({}) cm", num(w.rod), num(w.rod_bought)));
                        ui.label(format!("{} cm", num(w.drop)));
                        ui.label(w.curtain.as_ref().map_or_else(
                            || "—".to_owned(),
                            |c| format!("{} × {} cm", c.panels, num(c.panel_width)),
                        ));
                        ui.label(w.blind.map_or_else(
                            || "—".to_owned(),
                            |b| format!("{}×{} cm", num(b[0]), num(b[1])),
                        ));
                        ui.end_row();
                    }
                });
        });
    ui.weak(crate::i18n::tr(
        "O varão passa da janela dos dois lados, sem passar da parede. Tecido mais largo que a queda é cortado no comprimento, como o voal; o mais estreito, em panos da altura, com barra e bainha.",
    ));
}

/// Saves the shopping list [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, tab: &mut CurtainsTab) {
    let Ok(est) = tab.read(app) else {
        return;
    };
    let bytes = shopping_csv(&est).into_bytes();
    let name = format!("{}-cortinas.csv", app.document.read().home().name);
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

    /// The tab counts the window of the room on screen, and the list names
    /// the rod, the fabrics and, when asked, the blind.
    #[test]
    fn the_tab_counts_the_window() {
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
            catalog: "window".into(),
            position: p(200.0, 0.0),
            width: 120.0,
            depth: 15.0,
            height: 110.0,
            elevation: 90.0,
            opening: Some(Opening {
                kind: OpeningKind::Window,
                ..Opening::default()
            }),
            ..Furniture::default()
        });
        let document = SharedDocument::new(Document::new(home));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 900.0))
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Curtains);
        h.run_steps(4);
        h.get_by_label("1 janela");
        h.get_by_label("Varões: 1 × 150 cm; 2 suportes.");
        h.get_by_label("Tecido: 11,6 m de cortina, 4 m de voal. Fita: 7,2 m, 72 ganchos.");
        let mut window = h.state_mut().estimate.take().unwrap();
        window.curtains.spec.blinds = true;
        let est = window.curtains.read(h.state()).unwrap();
        h.state_mut().estimate = Some(window);
        let csv = shopping_csv(&est);
        assert!(csv.contains("\"Varão de 150 cm\",\"1\",un"), "{csv}");
        assert!(csv.contains("\"Tecido da cortina\",\"11,6\",m"), "{csv}");
        assert!(csv.contains("\"Persiana 130 × 120 cm\",\"1\",un"), "{csv}");
    }
}
