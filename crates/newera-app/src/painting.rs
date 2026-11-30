//! The "Pintura" tab of the quantities window: the walls, reveals and
//! ceilings of the rooms, the litres of paint and primer they take and the
//! cans those come in — saved as a shopping list in CSV.

use eframe::egui::{self, RichText};
use newera_core::{LevelId, RoomId};
use newera_quantities::{Coat, Litres, Paint, PaintEstimate};

use crate::app::NewEraApp;
use crate::icon;

/// The tab's choices, and the count last made.
#[derive(Debug)]
pub(crate) struct PaintTab {
    pub(crate) spec: Paint,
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
    spec: Paint,
    rooms: Vec<RoomId>,
    read: Result<PaintEstimate, String>,
}

impl PaintTab {
    /// The tab for `home`, with the cans sold where it is.
    pub(crate) fn new(home: &newera_core::Home) -> Self {
        Self {
            spec: Paint::local(home),
            picked: Vec::new(),
            read: None,
        }
    }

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
                    .map_or_else(|| newera_quantities::usually_painted(r), |p| p.1);
                (r.id, r.name.clone(), counted)
            })
            .collect()
    }

    /// The count, made again only when the plan, the storey, the rooms or
    /// the choices changed.
    pub(crate) fn read(&mut self, app: &NewEraApp) -> Result<PaintEstimate, String> {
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
            newera_quantities::paint(doc.home(), &rooms, &self.spec).map_err(|e| e.to_string());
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

/// The cans, as "1 × 5 l + 3 × 1 l".
fn cans(l: &Litres) -> String {
    l.cans
        .iter()
        .map(|(size, n)| format!("{n} × {} l", num(*size)))
        .collect::<Vec<_>>()
        .join(" + ")
}

/// The shopping list as CSV: item, quantity, unit.
fn shopping_csv(est: &PaintEstimate) -> String {
    let mut rows: Vec<(String, usize)> = Vec::new();
    for (key, l) in [
        ("Tinta de parede, lata de {} l", &est.wall),
        ("Tinta de teto, lata de {} l", &est.ceiling),
        ("Fundo preparador, lata de {} l", &est.primer),
    ] {
        for (size, n) in l.iter().flat_map(|l| &l.cans) {
            rows.push((crate::i18n::fill(key, &[&num(*size)]), *n));
        }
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
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, tab: &mut PaintTab) -> bool {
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
        Ok(est) if est.wall.is_none() && est.ceiling.is_none() => {
            ui.weak(crate::i18n::tr(
                "Nada para pintar: marque os cômodos e as paredes ou os tetos acima.",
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

/// Coats and coverage of one paint.
fn coat(ui: &mut egui::Ui, c: &mut Coat) {
    ui.add(egui::DragValue::new(&mut c.coats).range(1..=6).speed(0.05));
    ui.label(crate::i18n::tr("demãos"));
    ui.add(
        egui::DragValue::new(&mut c.coverage)
            .range(1.0..=30.0)
            .speed(0.1)
            .max_decimals(1)
            .suffix(" m²/l"),
    );
}

/// What is painted, and with what.
fn choices(ui: &mut egui::Ui, spec: &mut Paint) {
    egui::Grid::new("paint-choices")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.checkbox(&mut spec.walls, crate::i18n::tr("Paredes"));
            ui.horizontal(|ui| coat(ui, &mut spec.wall));
            ui.end_row();
            ui.checkbox(&mut spec.ceilings, crate::i18n::tr("Tetos"));
            ui.horizontal(|ui| coat(ui, &mut spec.ceiling));
            ui.end_row();
            ui.label(crate::i18n::tr("Fundo preparador"));
            ui.add(
                egui::DragValue::new(&mut spec.primer)
                    .range(0.0..=30.0)
                    .speed(0.1)
                    .max_decimals(1)
                    .suffix(" m²/l"),
            );
            ui.end_row();
            ui.label(crate::i18n::tr("Paredes a partir de"));
            ui.add(
                egui::DragValue::new(&mut spec.from)
                    .range(0.0..=300.0)
                    .speed(1.0)
                    .suffix(" cm"),
            );
            ui.end_row();
            ui.label(crate::i18n::tr("Perda"));
            ui.add(
                egui::DragValue::new(&mut spec.loss)
                    .range(0.0..=50.0)
                    .speed(0.5)
                    .suffix(" %"),
            );
            ui.end_row();
        });
    ui.horizontal(|ui| {
        ui.checkbox(&mut spec.reveals, crate::i18n::tr("Pintar os requadros"));
        ui.checkbox(
            &mut spec.behind_built_ins,
            crate::i18n::tr("Pintar atrás da marcenaria"),
        );
    });
}

/// Which rooms are counted: every room under a roof until the user picks.
fn room_choices(ui: &mut egui::Ui, tab: &mut PaintTab, rooms: &[(RoomId, String, bool)]) {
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

/// The count: totals, the cans, each room's surfaces.
fn result(ui: &mut egui::Ui, est: &PaintEstimate, rooms: &[(RoomId, String, bool)]) {
    let name = |id: RoomId| {
        rooms
            .iter()
            .find(|r| r.0 == id)
            .map_or_else(|| id.to_string(), |r| r.1.clone())
    };
    let area = |l: &Option<Litres>| l.as_ref().map_or(0.0, |l| l.area);
    ui.label(
        RichText::new(crate::i18n::fill(
            "{} m² de parede e {} m² de teto",
            &[&num(area(&est.wall)), &num(area(&est.ceiling))],
        ))
        .heading()
        .strong(),
    );
    for (key, l) in [
        ("Tinta de parede: {} l: {}.", &est.wall),
        ("Tinta de teto: {} l: {}.", &est.ceiling),
        ("Fundo preparador: {} l: {}.", &est.primer),
    ] {
        if let Some(l) = l {
            ui.label(crate::i18n::fill(key, &[&num(l.litres), &cans(l)]));
        }
    }
    egui::ScrollArea::vertical()
        .max_height(240.0)
        .show(ui, |ui| {
            egui::Grid::new("paint-rooms").striped(true).show(ui, |ui| {
                for key in ["Cômodo", "Paredes", "Requadros", "Teto"] {
                    ui.weak(crate::i18n::tr(key));
                }
                ui.end_row();
                for r in &est.rooms {
                    ui.label(name(r.room));
                    ui.label(format!("{} m²", num(r.walls)));
                    ui.label(format!("{} m²", num(r.reveals)));
                    ui.label(format!("{} m²", num(r.ceiling)));
                    ui.end_row();
                }
            });
        });
    ui.weak(crate::i18n::tr(
        "Portas, janelas, vãos e marcenaria descontados; os requadros das janelas do lado do cômodo somados. Paredes de banheiros e lavanderias ficam para o azulejo. As latas são a combinação que sobra menos.",
    ));
}

/// Saves the shopping list [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, tab: &mut PaintTab) {
    let Ok(est) = tab.read(app) else {
        return;
    };
    let bytes = shopping_csv(&est).into_bytes();
    let name = format!("{}-pintura.csv", app.document.read().home().name);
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

    /// The tab counts the room on screen and the list names the cans.
    #[test]
    fn the_tab_counts_walls_ceiling_and_cans() {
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
        let p = Point2::new;
        home.rooms.push(Room::new(
            id,
            "Quarto",
            vec![p(7.5, 7.5), p(407.5, 7.5), p(407.5, 307.5), p(7.5, 307.5)],
        ));
        let document = SharedDocument::new(Document::new(home));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 900.0))
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Paint);
        h.run_steps(4);
        h.get_by_label("37,8 m² de parede e 12 m² de teto");
        h.get_by_label("Tinta de parede: 8 l: 1 × 5 l + 3 × 1 l.");
        let mut window = h.state_mut().estimate.take().unwrap();
        let est = window.paint.read(h.state()).unwrap();
        h.state_mut().estimate = Some(window);
        let csv = shopping_csv(&est);
        assert!(
            csv.contains("\"Tinta de parede, lata de 5 l\",\"1\",un"),
            "{csv}"
        );
        assert!(
            csv.contains("\"Tinta de teto, lata de 1 l\",\"3\",un"),
            "{csv}"
        );
    }
}
