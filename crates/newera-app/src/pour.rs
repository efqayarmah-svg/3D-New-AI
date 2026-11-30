//! The "Contrapiso e concreto" tab of the quantities window: the screed of
//! the rooms, in bags of ready mix or cement and sand, with its film, edge
//! strip and mesh; and the concrete of the home's slabs and structure, with
//! what mixing it on site takes and its usual steel — saved as a shopping
//! list in CSV.

use eframe::egui::{self, RichText};
use newera_core::{LevelId, RoomId};
use newera_quantities::{Concrete, ConcreteEstimate, Element, Mix, Screed, ScreedEstimate};

use crate::app::NewEraApp;
use crate::icon;

/// The tab's choices, and the counts last made.
#[derive(Debug)]
pub(crate) struct PourTab {
    pub(crate) screed: Screed,
    pub(crate) concrete: Concrete,
    /// The rooms the user ticked or unticked, on any storey; a room never
    /// touched is counted if it is under a roof.
    pub(crate) picked: Vec<(RoomId, bool)>,
    read: Option<Cached>,
}

/// The counts, with what they were made from.
#[derive(Debug)]
struct Cached {
    revision: u64,
    level: Option<LevelId>,
    screed: Screed,
    concrete: Concrete,
    rooms: Vec<RoomId>,
    read: Result<(ScreedEstimate, ConcreteEstimate), String>,
}

impl PourTab {
    /// The tab for `home`, with the bags sold where it is.
    pub(crate) fn new(home: &newera_core::Home) -> Self {
        Self {
            screed: Screed::local(home),
            concrete: Concrete::local(home),
            picked: Vec::new(),
            read: None,
        }
    }

    /// Drops the rooms picked and the counts made, for another project.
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

    /// The counts, made again only when the plan, the storey, the rooms or
    /// the choices changed.
    pub(crate) fn read(
        &mut self,
        app: &NewEraApp,
    ) -> Result<(ScreedEstimate, ConcreteEstimate), String> {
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
            && c.screed == self.screed
            && c.concrete == self.concrete
            && c.rooms == rooms
        {
            return c.read.clone();
        }
        let read = newera_quantities::screed(doc.home(), &rooms, &self.screed)
            .and_then(|s| newera_quantities::concrete(doc.home(), &self.concrete).map(|c| (s, c)))
            .map_err(|e| e.to_string());
        self.read = Some(Cached {
            revision,
            level,
            screed: self.screed.clone(),
            concrete: self.concrete.clone(),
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

/// An element's name.
fn element(e: Element) -> &'static str {
    crate::i18n::tr(match e {
        Element::Slab => "Laje",
        Element::Column => "Pilar",
        Element::Beam => "Viga",
        Element::Footing => "Sapata",
    })
}

/// The shopping list as CSV: item, quantity, unit.
fn shopping_csv(s: &ScreedEstimate, c: &ConcreteEstimate) -> String {
    let mut rows: Vec<(String, String, &str)> = Vec::new();
    if s.area > 0.0 {
        match s.spec.mix {
            Mix::Bagged => rows.push((
                crate::i18n::fill("Contrapiso pronto, saco de {} kg", &[&num(s.spec.bag_kg)]),
                s.bags.to_string(),
                "un",
            )),
            Mix::Site => {
                rows.push((
                    crate::i18n::fill("Cimento, saco de {} kg", &[&num(s.spec.cement_kg)]),
                    s.cement_bags.to_string(),
                    "un",
                ));
                rows.push((crate::i18n::tr("Areia").to_owned(), num(s.sand), "m³"));
            }
        }
        rows.push((
            crate::i18n::tr("Lona plástica").to_owned(),
            num(s.film),
            "m²",
        ));
        rows.push((
            crate::i18n::tr("Fita de borda").to_owned(),
            num(s.edge_strip),
            "m",
        ));
        if s.mesh > 0.0 {
            rows.push((crate::i18n::tr("Tela").to_owned(), num(s.mesh), "m²"));
        }
    }
    if c.volume > 0.0 {
        rows.push((crate::i18n::tr("Concreto").to_owned(), num(c.volume), "m³"));
        rows.push((
            crate::i18n::fill(
                "Cimento para concreto, saco de {} kg",
                &[&num(c.spec.cement_kg)],
            ),
            c.cement_bags.to_string(),
            "un",
        ));
        rows.push((
            crate::i18n::tr("Areia para concreto").to_owned(),
            num(c.sand),
            "m³",
        ));
        rows.push((crate::i18n::tr("Brita").to_owned(), num(c.gravel), "m³"));
        rows.push((
            crate::i18n::tr("Aço (estimativa)").to_owned(),
            num(c.steel),
            "kg",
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
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, tab: &mut PourTab) -> bool {
    let rooms = tab.rooms_here(app);
    let mut save = false;
    room_choices(ui, tab, &rooms);
    ui.separator();
    screed_choices(ui, &mut tab.screed);
    ui.horizontal(|ui| {
        ui.label(RichText::new(crate::i18n::tr("Concreto")).strong());
        ui.checkbox(&mut tab.concrete.slabs, crate::i18n::tr("Lajes"));
        ui.checkbox(
            &mut tab.concrete.structure,
            crate::i18n::tr("Pilares e sapatas"),
        );
        ui.checkbox(
            &mut tab.concrete.beams,
            crate::i18n::tr("Vigas de concreto"),
        );
    });
    ui.separator();
    match tab.read(app) {
        Err(err) => {
            ui.colored_label(egui::Color32::from_rgb(200, 60, 50), format!("⚠ {err}"));
        }
        Ok((s, c)) => {
            result(ui, &s, &c);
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

/// The screed: thickness and mix.
fn screed_choices(ui: &mut egui::Ui, spec: &mut Screed) {
    ui.label(RichText::new(crate::i18n::tr("Contrapiso")).strong());
    egui::Grid::new("screed-choices")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(crate::i18n::tr("Espessura"));
            ui.add(
                egui::DragValue::new(&mut spec.thickness)
                    .range(1.0..=20.0)
                    .speed(0.1)
                    .max_decimals(1)
                    .suffix(" cm"),
            );
            ui.end_row();
            ui.label(crate::i18n::tr("Mistura"));
            ui.horizontal(|ui| {
                ui.radio_value(
                    &mut spec.mix,
                    Mix::Bagged,
                    crate::i18n::tr("Pronta em sacos"),
                );
                ui.radio_value(
                    &mut spec.mix,
                    Mix::Site,
                    crate::i18n::tr("Cimento e areia na obra"),
                );
            });
            ui.end_row();
            match spec.mix {
                Mix::Bagged => {
                    ui.label(crate::i18n::tr("Consumo e saco"));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut spec.kg_per_cm)
                                .range(5.0..=40.0)
                                .speed(0.5)
                                .suffix(" kg/m²·cm"),
                        );
                        ui.add(
                            egui::DragValue::new(&mut spec.bag_kg)
                                .range(1.0..=100.0)
                                .speed(1.0)
                                .suffix(" kg"),
                        );
                    });
                }
                Mix::Site => {
                    ui.label(crate::i18n::tr("Traço e saco de cimento"));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut spec.sand_parts)
                                .range(1.0..=8.0)
                                .speed(0.1)
                                .max_decimals(1)
                                .prefix("1:"),
                        );
                        ui.add(
                            egui::DragValue::new(&mut spec.cement_kg)
                                .range(1.0..=100.0)
                                .speed(1.0)
                                .suffix(" kg"),
                        );
                    });
                }
            }
            ui.end_row();
        });
    ui.checkbox(&mut spec.mesh, crate::i18n::tr("Tela no contrapiso"));
}

/// Which rooms get screed: every room under a roof until the user picks.
fn room_choices(ui: &mut egui::Ui, tab: &mut PourTab, rooms: &[(RoomId, String, bool)]) {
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

/// The counts: the screed, then the concrete.
fn result(ui: &mut egui::Ui, s: &ScreedEstimate, c: &ConcreteEstimate) {
    ui.label(
        RichText::new(crate::i18n::fill(
            "Contrapiso: {} m², {} m³",
            &[&num(s.area), &num(s.volume)],
        ))
        .heading()
        .strong(),
    );
    match s.spec.mix {
        Mix::Bagged => ui.label(crate::i18n::fill(
            "Mistura pronta: {} kg, {} sacos de {} kg.",
            &[&num(s.mix_kg), &s.bags, &num(s.spec.bag_kg)],
        )),
        Mix::Site => ui.label(crate::i18n::fill(
            "Cimento: {} kg, {} sacos de {} kg; areia: {} m³.",
            &[
                &num(s.cement_kg),
                &s.cement_bags,
                &num(s.spec.cement_kg),
                &num(s.sand),
            ],
        )),
    };
    ui.label(crate::i18n::fill(
        "Lona plástica: {} m². Fita de borda: {} m.",
        &[&num(s.film), &num(s.edge_strip)],
    ));
    if s.mesh > 0.0 {
        ui.label(crate::i18n::fill("Tela: {} m².", &[&num(s.mesh)]));
    }
    ui.add_space(6.0);
    ui.label(
        RichText::new(crate::i18n::fill("Concreto: {} m³", &[&num(c.volume)]))
            .heading()
            .strong(),
    );
    egui::Grid::new("concrete-pours")
        .striped(true)
        .show(ui, |ui| {
            for key in ["Elemento", "Quantidade", "Volume"] {
                ui.weak(crate::i18n::tr(key));
            }
            ui.end_row();
            for p in &c.pours {
                ui.label(element(p.element));
                ui.label(p.count.to_string());
                ui.label(format!("{} m³", num(p.volume)));
                ui.end_row();
            }
        });
    if c.volume > 0.0 {
        ui.label(crate::i18n::fill(
            "Na obra (1:2:3): {} sacos de cimento de {} kg, {} m³ de areia, {} m³ de brita, {} l de água.",
            &[
                &c.cement_bags,
                &num(c.spec.cement_kg),
                &num(c.sand),
                &num(c.gravel),
                &num(c.water),
            ],
        ));
        ui.label(crate::i18n::fill("Aço: cerca de {} kg.", &[&num(c.steel)]));
    }
    ui.weak(crate::i18n::tr(
        "Contrapiso sobre o piso de cada cômodo dentro das paredes. Concreto das lajes de cada pavimento até a face externa das paredes, dos pilares e sapatas desenhados e, se marcadas, das vigas. O aço é a taxa usual de cada elemento: confirme com o projeto estrutural.",
    ));
}

/// Saves the shopping list [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, tab: &mut PourTab) {
    let Ok((s, c)) = tab.read(app) else {
        return;
    };
    let bytes = shopping_csv(&s, &c).into_bytes();
    let name = format!(
        "{}-contrapiso-concreto.csv",
        app.document.read().home().name
    );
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

    /// The tab counts the room's screed and the home's slab, and the list
    /// names the bags and the concrete.
    #[test]
    fn the_tab_counts_screed_and_concrete() {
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
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Pour);
        h.run_steps(4);
        h.get_by_label("Contrapiso: 12 m², 0,63 m³");
        h.get_by_label("Mistura pronta: 1260 kg, 51 sacos de 25 kg.");
        let mut window = h.state_mut().estimate.take().unwrap();
        let (s, c) = window.pour.read(h.state()).unwrap();
        h.state_mut().estimate = Some(window);
        let csv = shopping_csv(&s, &c);
        assert!(
            csv.contains("\"Contrapiso pronto, saco de 25 kg\",\"51\",un"),
            "{csv}"
        );
        assert!(csv.contains("\"Concreto\""), "{csv}");
    }
}
