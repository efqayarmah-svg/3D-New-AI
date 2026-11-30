//! The "Pisos e azulejos" tab of the quantities window: the tiles the
//! floors and walls of the rooms take, whole and cut, with the reserve and
//! the boxes, the adhesive, grout and spacers, and the waterproofing of the
//! wet rooms — saved as a shopping list in CSV.

use eframe::egui::{self, RichText};
use newera_core::{LevelId, RoomId};
use newera_quantities::{Bond, Layout, Start, Surface, TileEstimate, Tiles, Totals, Walls};

use crate::app::NewEraApp;
use crate::icon;

/// The tab's choices, and the count last made.
#[derive(Debug)]
pub(crate) struct TilesTab {
    pub(crate) spec: Tiles,
    /// Whether the floors are tiled; the floor's tile is kept while not.
    pub(crate) floor_on: bool,
    pub(crate) floor: Layout,
    /// The rooms the user ticked or unticked, on any storey; a room never
    /// touched is counted if it is usually tiled.
    pub(crate) picked: Vec<(RoomId, bool)>,
    read: Option<Cached>,
}

/// A count, with what it was made from.
#[derive(Debug)]
struct Cached {
    revision: u64,
    level: Option<LevelId>,
    spec: Tiles,
    rooms: Vec<RoomId>,
    read: Result<TileEstimate, String>,
}

impl TilesTab {
    /// The tab for `home`, with the packs sold where it is.
    pub(crate) fn new(home: &newera_core::Home) -> Self {
        let spec = Tiles::local(home);
        let floor = spec.floor.clone().unwrap_or_default();
        Self {
            spec,
            floor_on: true,
            floor,
            picked: Vec::new(),
            read: None,
        }
    }

    /// The job the choices describe: the floor's layout, and the walls'
    /// joint, bond and start taken from it.
    fn job(&self) -> Tiles {
        let wall = Layout {
            joint: self.floor.joint,
            bond: self.floor.bond,
            start: self.floor.start,
            ..self.spec.wall.clone()
        };
        Tiles {
            floor: self.floor_on.then(|| self.floor.clone()),
            wall,
            ..self.spec.clone()
        }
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
                    .map_or_else(|| newera_quantities::usually_tiled(r), |p| p.1);
                (r.id, r.name.clone(), counted)
            })
            .collect()
    }

    /// Drops the rooms picked and the count made, for another project.
    pub(crate) fn forget(&mut self) {
        self.picked.clear();
        self.read = None;
    }

    /// The count, made again only when the plan, the storey, the rooms or
    /// the choices changed.
    pub(crate) fn read(&mut self, app: &NewEraApp) -> Result<TileEstimate, String> {
        self.read_holding(app, false)
    }

    /// [`Self::read`]; while `holding` (a size being dragged) the last
    /// count stands until the drag ends, rather than a count a frame — a
    /// small tile on a large floor takes a while.
    fn read_holding(&mut self, app: &NewEraApp, holding: bool) -> Result<TileEstimate, String> {
        if holding && let Some(c) = &self.read {
            return c.read.clone();
        }
        let rooms: Vec<RoomId> = self
            .rooms_here(app)
            .into_iter()
            .filter(|r| r.2)
            .map(|r| r.0)
            .collect();
        let spec = self.job();
        let doc = app.document.read();
        let revision = doc.revision();
        let level = doc.home().current_level();
        if let Some(c) = &self.read
            && c.revision == revision
            && c.level == level
            && c.spec == spec
            && c.rooms == rooms
        {
            return c.read.clone();
        }
        let read = newera_quantities::tiles(doc.home(), &rooms, &spec).map_err(|e| e.to_string());
        self.read = Some(Cached {
            revision,
            level,
            spec,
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

/// A field of centimetres, written as the window's language writes numbers.
fn cm(value: &mut f64) -> egui::DragValue<'_> {
    number(value).range(1.0..=300.0).suffix(" cm").speed(0.5)
}

/// A field that writes its number as [`num`] does and reads it back with a
/// comma or a dot for the decimals.
fn number(value: &mut f64) -> egui::DragValue<'_> {
    egui::DragValue::new(value)
        .custom_formatter(|v, _| num(v))
        .custom_parser(|text| text.trim().replace(',', ".").parse().ok())
}

/// The tab. True when its button asked for the shopping list, which
/// [`export`] writes once the window is drawn.
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, tab: &mut TilesTab) -> bool {
    let rooms = tab.rooms_here(app);
    let compass = app.document.read().home().compass.clone();
    let mut save = false;
    room_choices(ui, tab, &rooms);
    ui.separator();
    choices(ui, tab);
    ui.separator();
    let dragging = ui.ctx().dragged_id().is_some();
    match tab.read_holding(app, dragging) {
        Err(err) => {
            ui.colored_label(egui::Color32::from_rgb(200, 60, 50), format!("⚠ {err}"));
        }
        Ok(est) if est.laid.is_empty() => {
            ui.weak(crate::i18n::tr(
                "Nada para revestir: marque os cômodos e o piso ou as paredes acima.",
            ));
        }
        Ok(est) => {
            result(ui, &est, &rooms, &compass);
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

/// Which rooms are counted: the ones usually tiled until the user picks.
fn room_choices(ui: &mut egui::Ui, tab: &mut TilesTab, rooms: &[(RoomId, String, bool)]) {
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

/// The tiles, how they are laid, and what is left bare.
fn choices(ui: &mut egui::Ui, tab: &mut TilesTab) {
    egui::Grid::new("tiles-choices")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.checkbox(&mut tab.floor_on, crate::i18n::tr("Piso"));
            ui.horizontal(|ui| {
                ui.add_enabled(tab.floor_on, cm(&mut tab.floor.tile[0]));
                ui.label("×");
                ui.add_enabled(tab.floor_on, cm(&mut tab.floor.tile[1]));
                ui.label(crate::i18n::tr("m² por caixa"));
                ui.add_enabled(
                    tab.floor_on,
                    number(&mut tab.floor.box_m2).range(0.0..=10.0).speed(0.01),
                );
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Paredes"));
            ui.horizontal(|ui| {
                for (mode, label) in [
                    (Walls::Auto, "Conforme o cômodo"),
                    (Walls::Full, "Até o teto"),
                    (Walls::Splashback, "Só entre os armários"),
                    (Walls::None, "Nenhuma"),
                ] {
                    ui.radio_value(&mut tab.spec.walls, mode, crate::i18n::tr(label));
                }
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Azulejo"));
            ui.horizontal(|ui| {
                let on = tab.spec.walls != Walls::None;
                ui.add_enabled(on, cm(&mut tab.spec.wall.tile[0]));
                ui.label("×");
                ui.add_enabled(on, cm(&mut tab.spec.wall.tile[1]));
                ui.label(crate::i18n::tr("m² por caixa"));
                ui.add_enabled(
                    on,
                    number(&mut tab.spec.wall.box_m2)
                        .range(0.0..=10.0)
                        .speed(0.01),
                );
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Junta"));
            ui.add(
                number(&mut tab.floor.joint)
                    .range(0.0..=20.0)
                    .suffix(" mm")
                    .speed(0.1),
            );
            ui.end_row();
            ui.label(crate::i18n::tr("Paginação"));
            ui.horizontal(|ui| {
                for (bond, label) in [
                    (Bond::Straight, "Reta"),
                    (Bond::Running, "Amarrada"),
                    (Bond::Diagonal, "Diagonal"),
                ] {
                    ui.radio_value(&mut tab.floor.bond, bond, crate::i18n::tr(label));
                }
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Início"));
            ui.horizontal(|ui| {
                for (start, label) in [
                    (Start::Auto, "O que gastar menos"),
                    (Start::Center, "Centro"),
                    (Start::Corner, "Canto"),
                ] {
                    ui.radio_value(&mut tab.floor.start, start, crate::i18n::tr(label));
                }
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Reserva para quebras"));
            ui.add(
                number(&mut tab.spec.reserve)
                    .range(0.0..=50.0)
                    .suffix(" %")
                    .speed(0.5),
            );
            ui.end_row();
        });
    ui.checkbox(
        &mut tab.spec.under_built_ins,
        crate::i18n::tr("Revestir sob e atrás da marcenaria"),
    );
    ui.checkbox(
        &mut tab.spec.behind_bath,
        crate::i18n::tr("Revestir sob e atrás da banheira"),
    );
    ui.checkbox(
        &mut tab.spec.waterproofing,
        crate::i18n::tr("Impermeabilizar as áreas molhadas"),
    );
}

/// A line for one kind of tile.
fn totals_line(label: &str, t: &Totals) -> String {
    let mut line = crate::i18n::fill(
        "{}: {} m², {} inteiras e {} recortes: {} peças, {} com a reserva",
        &[&label, &num(t.area), &t.whole, &t.cut, &t.tiles, &t.buy],
    );
    if let Some(boxes) = t.boxes {
        line = format!(
            "{line} ({})",
            crate::i18n::count_of("{} caixa|{} caixas", boxes as u64)
        );
    }
    line
}

/// The count: tiles, materials, waterproofing and each surface.
fn result(
    ui: &mut egui::Ui,
    est: &TileEstimate,
    rooms: &[(RoomId, String, bool)],
    compass: &newera_core::Compass,
) {
    let name = |id: RoomId| {
        rooms
            .iter()
            .find(|r| r.0 == id)
            .map_or_else(|| id.to_string(), |r| r.1.clone())
    };
    if let Some(t) = &est.floor {
        ui.label(RichText::new(totals_line(crate::i18n::tr("Piso"), t)).strong());
    }
    if let Some(t) = &est.walls {
        ui.label(RichText::new(totals_line(crate::i18n::tr("Paredes"), t)).strong());
    }
    ui.label(crate::i18n::fill(
        "Argamassa: {} ({} kg). Rejunte: {} ({} kg). Espaçadores: cerca de {}.",
        &[
            &crate::i18n::count_of("{} saco|{} sacos", est.adhesive_bags as u64),
            &num(est
                .floor
                .iter()
                .chain(est.walls.iter())
                .map(|t| t.adhesive)
                .sum()),
            &crate::i18n::count_of("{} embalagem|{} embalagens", est.grout_packs as u64),
            &num(est
                .floor
                .iter()
                .chain(est.walls.iter())
                .map(|t| t.grout)
                .sum()),
            &est.spacers,
        ],
    ));
    if est.waterproofing > 0.0 {
        ui.label(crate::i18n::fill(
            "Impermeabilização: {} m².",
            &[&num(est.waterproofing)],
        ));
    }
    egui::ScrollArea::vertical()
        .max_height(260.0)
        .show(ui, |ui| {
            egui::Grid::new("tiles-surfaces")
                .striped(true)
                .show(ui, |ui| {
                    ui.weak(crate::i18n::tr("Cômodo"));
                    ui.weak(crate::i18n::tr("Superfície"));
                    ui.weak(crate::i18n::tr("Área"));
                    ui.weak(crate::i18n::tr("Peças inteiras"));
                    ui.weak(crate::i18n::tr("Recortes"));
                    ui.weak(crate::i18n::tr("Início"));
                    ui.end_row();
                    for l in &est.laid {
                        ui.label(name(l.room));
                        ui.label(match l.surface {
                            Surface::Floor => crate::i18n::tr("Piso").to_owned(),
                            Surface::Wall { outward, .. } => crate::wallpaper::wall_name(
                                newera_quantities::bearing(outward, compass),
                            ),
                        });
                        ui.label(format!("{} m²", num(l.area)));
                        ui.label(l.whole.to_string());
                        ui.label(l.cut.to_string());
                        ui.label(crate::i18n::tr(match l.start {
                            Start::Center => "Centro",
                            Start::Corner => "Canto",
                            Start::Auto => "O que gastar menos",
                        }));
                        ui.end_row();
                    }
                });
        });
    ui.weak(crate::i18n::tr(
        "Recortes saem das sobras de outras peças quando cabem. Sem piso sob a banheira e a marcenaria, sem azulejo atrás da banheira abaixo da borda: lá vai só a impermeabilização.",
    ));
}

/// The shopping list as CSV: item, quantity, unit.
fn shopping_csv(est: &TileEstimate) -> String {
    let mut rows: Vec<(String, String, &str)> = Vec::new();
    let tile = |t: &Totals, l: &Layout, what: &str, rows: &mut Vec<(String, String, &str)>| {
        rows.push((
            format!("{what} {}×{} cm", num(l.tile[0]), num(l.tile[1])),
            t.buy.to_string(),
            "un",
        ));
        if let Some(b) = t.boxes {
            rows.push((
                crate::i18n::fill("Caixas de {} m²", &[&num(l.box_m2)]),
                b.to_string(),
                "un",
            ));
        }
    };
    if let (Some(t), Some(l)) = (&est.floor, &est.spec.floor) {
        tile(t, l, crate::i18n::tr("Piso"), &mut rows);
    }
    if let Some(t) = &est.walls {
        tile(t, &est.spec.wall, crate::i18n::tr("Azulejo"), &mut rows);
    }
    rows.push((
        crate::i18n::fill("Argamassa, sacos de {} kg", &[&num(est.spec.bag_kg)]),
        est.adhesive_bags.to_string(),
        "un",
    ));
    rows.push((
        crate::i18n::fill("Rejunte, embalagens de {} kg", &[&num(est.spec.grout_kg)]),
        est.grout_packs.to_string(),
        "un",
    ));
    rows.push((
        crate::i18n::tr("Espaçadores").to_owned(),
        est.spacers.to_string(),
        "un",
    ));
    if est.waterproofing > 0.0 {
        rows.push((
            crate::i18n::tr("Impermeabilização").to_owned(),
            num(est.waterproofing),
            "m²",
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

/// Saves the shopping list [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, tab: &mut TilesTab) {
    let Ok(est) = tab.read(app) else {
        return;
    };
    let bytes = shopping_csv(&est).into_bytes();
    let name = format!("{}-revestimentos.csv", app.document.read().home().name);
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
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use newera_core::{Document, Point2, Room, SharedDocument, Wall};

    /// A 4 × 3 m bathroom inside 15 cm walls 270 cm high.
    fn bathroom() -> Harness<'static, NewEraApp> {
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
            "Banheiro",
            vec![p(7.5, 7.5), p(407.5, 7.5), p(407.5, 307.5), p(7.5, 307.5)],
        ));
        let document = SharedDocument::new(Document::new(home));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 900.0))
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        h
    }

    /// The tab counts the bathroom's floor and walls and its waterproofing,
    /// and the list names every item with its quantity.
    #[test]
    fn a_bathroom_is_counted_floor_walls_and_waterproofing() {
        let mut h = bathroom();
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Tiles);
        h.run_steps(4);
        h.get_by_label_contains("Impermeabilização: 14,8 m²");
        let mut window = h.state_mut().estimate.take().unwrap();
        let est = window.tiles.read(h.state()).unwrap();
        h.state_mut().estimate = Some(window);
        assert_eq!(est.floor.as_ref().unwrap().area, 12.0);
        assert!((est.walls.as_ref().unwrap().area - 37.8).abs() < 0.01);
        let csv = shopping_csv(&est);
        assert!(csv.starts_with("item,qty,unit\n"));
        assert!(csv.contains("\"Piso 60×60 cm\""), "{csv}");
        assert!(csv.contains("\"Impermeabilização\",\"14,8\",m²"), "{csv}");
        // A pick on another storey's room leaves the bathroom counted; its
        // own untick does not.
        let bath = h.state().document.read().home().rooms[0].id;
        let mut tab = TilesTab::new(h.state().document.read().home());
        tab.picked = vec![(RoomId(999), false)];
        assert!(tab.rooms_here(h.state())[0].2);
        tab.picked.push((bath, false));
        assert!(!tab.rooms_here(h.state())[0].2);
        // While a size is dragged the last count stands; then it is made
        // again.
        let before = tab.read(h.state()).unwrap();
        tab.floor.tile = [20.0, 20.0];
        assert_eq!(tab.read_holding(h.state(), true).unwrap(), before);
        assert_ne!(tab.read(h.state()).unwrap(), before);
        // Another project forgets the picks.
        h.state_mut().estimate.as_mut().unwrap().tiles = tab;
        h.state_mut().perform(crate::app::Pending::New);
        assert!(h.state().estimate.as_ref().unwrap().tiles.picked.is_empty());
    }
}
