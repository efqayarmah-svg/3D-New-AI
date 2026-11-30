//! The "Teto tensionado" tab of the quantities window: the film each room
//! takes and how it is laid, the perimeter profile cut from bars, the
//! corners and fasteners, a platform for every light on the ceiling, and
//! the drop below the slab — saved as a shopping list in CSV.

use eframe::egui::{self, RichText};
use newera_core::{LevelId, RoomId};
use newera_quantities::{CeilingEstimate, Platform, StretchCeiling};

use crate::app::NewEraApp;
use crate::icon;

/// The tab's choices, and the count last made.
#[derive(Debug, Default)]
pub(crate) struct CeilingTab {
    pub(crate) spec: StretchCeiling,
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
    spec: StretchCeiling,
    rooms: Vec<RoomId>,
    read: Result<CeilingEstimate, String>,
}

impl CeilingTab {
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
                    .map_or_else(|| newera_quantities::usually_ceiled(r), |p| p.1);
                (r.id, r.name.clone(), counted)
            })
            .collect()
    }

    /// The count, made again only when the plan, the storey, the rooms or
    /// the choices changed.
    pub(crate) fn read(&mut self, app: &NewEraApp) -> Result<CeilingEstimate, String> {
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
            newera_quantities::ceilings(doc.home(), &rooms, &self.spec).map_err(|e| e.to_string());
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

/// What a platform is, in words.
fn platform_name(p: &Platform) -> String {
    match p {
        Platform::Round { diameter } => {
            crate::i18n::fill("Anel Ø {} cm para spot", &[&num(*diameter)])
        }
        Platform::Square { width, depth } => {
            crate::i18n::fill("Base {}×{} cm para painel", &[&num(*width), &num(*depth)])
        }
        Platform::Hook => crate::i18n::tr("Base com gancho para pendente ou plafon").to_owned(),
    }
}

/// The platforms of the count by kind, with how many of each.
fn platforms(est: &CeilingEstimate) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for f in est.rooms.iter().flat_map(|r| &r.fixtures) {
        let name = platform_name(&f.platform);
        match out.iter_mut().find(|k| k.0 == name) {
            Some(k) => k.1 += 1,
            None => out.push((name, 1)),
        }
    }
    out
}

/// The shopping list as CSV: item, quantity, unit.
fn shopping_csv(est: &CeilingEstimate) -> String {
    let mut rows: Vec<(String, String, &str)> = vec![
        (crate::i18n::tr("Filme").to_owned(), num(est.film), "m²"),
        (
            crate::i18n::fill("Barras de perfil de {} cm", &[&num(est.spec.bar_length)]),
            est.bars.to_string(),
            "un",
        ),
        (
            crate::i18n::tr("Inserto de acabamento").to_owned(),
            num(est.perimeter),
            "m",
        ),
        (
            crate::i18n::tr("Fixações do perfil").to_owned(),
            est.fasteners.to_string(),
            "un",
        ),
        (
            crate::i18n::tr("Cantos internos").to_owned(),
            est.inside_corners.to_string(),
            "un",
        ),
        (
            crate::i18n::tr("Cantos externos").to_owned(),
            est.outside_corners.to_string(),
            "un",
        ),
    ];
    for (name, n) in platforms(est) {
        rows.push((name, n.to_string(), "un"));
    }
    let pipes: usize = est.rooms.iter().map(|r| r.pipes.len()).sum();
    if pipes > 0 {
        rows.push((
            crate::i18n::tr("Passagens de tubo").to_owned(),
            pipes.to_string(),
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
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, tab: &mut CeilingTab) -> bool {
    let rooms = tab.rooms_here(app);
    let mut save = false;
    room_choices(ui, tab, &rooms);
    ui.separator();
    egui::Grid::new("ceiling-choices")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(crate::i18n::tr("Largura do filme"));
            ui.horizontal(|ui| {
                ui.add(cm(&mut tab.spec.film_width, 50.0..=1000.0).speed(5.0));
                for w in [320.0, 500.0] {
                    if ui.small_button(format!("{} m", num(w / 100.0))).clicked() {
                        tab.spec.film_width = w;
                    }
                }
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Barra de perfil"));
            ui.add(cm(&mut tab.spec.bar_length, 50.0..=600.0).speed(5.0));
            ui.end_row();
            ui.label(crate::i18n::tr("Rebaixo mínimo"));
            ui.add(cm(&mut tab.spec.drop, 0.0..=100.0));
            ui.end_row();
        });
    ui.separator();
    match tab.read(app) {
        Err(err) => {
            ui.colored_label(egui::Color32::from_rgb(200, 60, 50), format!("⚠ {err}"));
        }
        Ok(est) if est.rooms.is_empty() => {
            ui.weak(crate::i18n::tr(
                "Nenhum teto para calcular: marque os cômodos acima.",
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

/// Which rooms are counted: every room under a roof until the user picks.
fn room_choices(ui: &mut egui::Ui, tab: &mut CeilingTab, rooms: &[(RoomId, String, bool)]) {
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

/// The count: totals, each room's film and drop, the platforms.
fn result(ui: &mut egui::Ui, est: &CeilingEstimate, rooms: &[(RoomId, String, bool)]) {
    let name = |id: RoomId| {
        rooms
            .iter()
            .find(|r| r.0 == id)
            .map_or_else(|| id.to_string(), |r| r.1.clone())
    };
    ui.label(
        RichText::new(crate::i18n::fill("{} m² de teto", &[&num(est.area)]))
            .heading()
            .strong(),
    );
    ui.label(crate::i18n::fill(
        "{} m² de filme, {} m de emendas, {} m de perfil e inserto.",
        &[&num(est.film), &num(est.seams), &num(est.perimeter)],
    ));
    ui.label(crate::i18n::fill(
        "{} de {} cm (sem perda seriam {}), {} fixações, {} cantos internos e {} externos.",
        &[
            &crate::i18n::count_of("{} barra|{} barras", est.bars as u64),
            &num(est.spec.bar_length),
            &est.bars_at_least,
            &est.fasteners,
            &est.inside_corners,
            &est.outside_corners,
        ],
    ));
    egui::ScrollArea::vertical()
        .max_height(300.0)
        .show(ui, |ui| {
            egui::Grid::new("ceiling-rooms")
                .striped(true)
                .show(ui, |ui| {
                    ui.weak(crate::i18n::tr("Cômodo"));
                    ui.weak(crate::i18n::tr("Área"));
                    ui.weak(crate::i18n::tr("Perímetro"));
                    ui.weak(crate::i18n::tr("Panos de filme"));
                    ui.weak(crate::i18n::tr("Emendas"));
                    ui.weak(crate::i18n::tr("Rebaixo"));
                    ui.weak(crate::i18n::tr("Altura final"));
                    ui.end_row();
                    for r in &est.rooms {
                        ui.label(name(r.room));
                        ui.label(format!("{} m²", num(r.area)));
                        ui.label(format!("{} m", num(r.perimeter)));
                        let panels: Vec<String> = r
                            .panels
                            .iter()
                            .map(|p| format!("{}×{}", num(p.width), num(p.length)))
                            .collect();
                        ui.label(format!("{} cm", panels.join(" + ")));
                        ui.label(format!("{} m", num(r.seams)));
                        ui.label(format!("{} cm", num(r.drop)));
                        ui.label(format!("{} cm", num(r.height)));
                        ui.end_row();
                    }
                });
            let kinds = platforms(est);
            if !kinds.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(crate::i18n::tr("Plataformas para as luminárias")).strong());
                for (kind, n) in kinds {
                    ui.label(format!("{n} × {kind}"));
                }
            }
            for r in &est.rooms {
                if !r.pipes.is_empty() {
                    ui.label(crate::i18n::fill(
                        "{}: {}",
                        &[
                            &name(r.room),
                            &crate::i18n::count_of(
                                "{} tubo atravessa o teto|{} tubos atravessam o teto",
                                r.pipes.len() as u64,
                            ),
                        ],
                    ));
                }
                if r.sloping {
                    ui.colored_label(
                        egui::Color32::from_rgb(200, 140, 40),
                        format!(
                            "⚠ {}",
                            crate::i18n::fill(
                                "{}: teto inclinado, área medida na inclinação.",
                                &[&name(r.room)]
                            )
                        ),
                    );
                }
            }
        });
    ui.weak(crate::i18n::tr(
        "O rebaixo cresce onde há spots embutidos (7 cm) ou painéis (6 cm). Os panos seguem a direção com menos emendas.",
    ));
}

/// Saves the shopping list [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, tab: &mut CeilingTab) {
    let Ok(est) = tab.read(app) else {
        return;
    };
    let bytes = shopping_csv(&est).into_bytes();
    let name = format!("{}-teto-tensionado.csv", app.document.read().home().name);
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

    /// The tab counts the room on screen with its spots, from the window.
    #[test]
    fn the_tab_counts_the_room_and_its_spots() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        use newera_core::{Document, Furniture, FurnitureId, Point2, Room, SharedDocument, Wall};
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
            catalog: "downlight".into(),
            position: p(200.0, 150.0),
            width: 10.0,
            depth: 10.0,
            height: 3.0,
            elevation: 267.0,
            ..Furniture::default()
        });
        let document = SharedDocument::new(Document::new(home));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 900.0))
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Ceiling);
        h.run_steps(4);
        h.get_by_label("12 m² de teto");
        h.get_by_label("1 × Anel Ø 10 cm para spot");
        let mut window = h.state_mut().estimate.take().unwrap();
        let est = window.ceiling.read(h.state()).unwrap();
        h.state_mut().estimate = Some(window);
        assert_eq!(est.rooms[0].height, 263.0, "270 less the spot's 7 cm");
        // A pick elsewhere (another storey's room) leaves this one counted;
        // its own untick does not.
        let mut tab = CeilingTab {
            picked: vec![(RoomId(999), false)],
            ..CeilingTab::default()
        };
        assert!(tab.rooms_here(h.state())[0].2);
        tab.picked.push((id, false));
        assert!(!tab.rooms_here(h.state())[0].2);
        // Another project forgets the picks, the film stays.
        tab.spec.film_width = 500.0;
        h.state_mut().estimate.as_mut().unwrap().ceiling = tab;
        h.state_mut().perform(crate::app::Pending::New);
        let window = h.state().estimate.as_ref().unwrap();
        assert!(window.ceiling.picked.is_empty());
        assert_eq!(window.ceiling.spec.film_width, 500.0);
    }

    /// The shopping list names every part with its quantity.
    #[test]
    fn the_shopping_list_has_the_film_the_bars_and_the_platforms() {
        let est = CeilingEstimate {
            spec: StretchCeiling::default(),
            rooms: vec![newera_quantities::RoomCeiling {
                room: RoomId(1),
                area: 12.0,
                perimeter: 14.0,
                inside_corners: 4,
                outside_corners: 0,
                angle: 0.0,
                panels: vec![],
                film: 12.0,
                seams: 0.0,
                fixtures: vec![newera_quantities::Fixture {
                    id: newera_core::FurnitureId(5),
                    name: "Spot".into(),
                    platform: Platform::Round { diameter: 10.0 },
                }],
                pipes: vec![],
                drop: 7.0,
                drop_for: "recessed light",
                height: 263.0,
                sloping: false,
            }],
            area: 12.0,
            film: 12.0,
            seams: 0.0,
            perimeter: 14.0,
            bars: 6,
            bars_at_least: 6,
            pieces: vec![],
            fasteners: 98,
            inside_corners: 4,
            outside_corners: 0,
        };
        let csv = shopping_csv(&est);
        assert!(csv.starts_with("item,qty,unit\n"));
        assert!(
            csv.contains("\"Barras de perfil de 250 cm\",\"6\",un"),
            "{csv}"
        );
        assert!(csv.contains("\"Anel Ø 10 cm para spot\",\"1\",un"), "{csv}");
        assert_eq!(csv.lines().count(), 1 + 6 + 1);
    }
}
