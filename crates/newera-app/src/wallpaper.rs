//! The "Papel de parede" tab of the quantities window: the rolls the rooms
//! of the storey take, the wall they cover, what is lost, and the cutting
//! plan roll by roll — the full strips first, the short pieces over doors
//! and windows from the offcuts — saved as CSV for the shop or the hanger.

use eframe::egui::{self, RichText};
use newera_core::{LevelId, RoomId};
use newera_quantities::{Estimate, Wallpaper};

use crate::app::NewEraApp;
use crate::icon;

/// How the pattern meets from one strip to the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Match {
    /// No pattern to match: plain paper, or paper for painting.
    Free,
    /// The pattern lines up straight across.
    Straight,
    /// Every other strip is shifted half a repeat.
    HalfDrop,
}

/// The tab's choices, and the count last made.
#[derive(Debug)]
pub(crate) struct WallpaperTab {
    /// The paper and how it is hung; `repeat` and `drop` follow `pattern`.
    pub(crate) spec: Wallpaper,
    pub(crate) pattern: Match,
    /// The pattern's repeat, kept while the paper has none, cm.
    pub(crate) repeat: f64,
    /// The rooms the user ticked or unticked, on any storey; a room never
    /// touched is counted if it is usually papered.
    pub(crate) picked: Vec<(RoomId, bool)>,
    read: Option<Cached>,
}

/// A count, with what it was made from.
#[derive(Debug)]
struct Cached {
    revision: u64,
    level: Option<LevelId>,
    spec: Wallpaper,
    rooms: Vec<RoomId>,
    read: Result<Estimate, String>,
}

impl WallpaperTab {
    /// The window for `home`, with the roll sold where it is.
    pub(crate) fn new(home: &newera_core::Home) -> Self {
        Self {
            spec: Wallpaper::local(home),
            pattern: Match::Free,
            repeat: 53.0,
            picked: Vec::new(),
            read: None,
        }
    }

    /// The paper the choices describe.
    fn paper(&self) -> Wallpaper {
        let (repeat, drop) = match self.pattern {
            Match::Free => (0.0, 0.0),
            Match::Straight => (self.repeat, 0.0),
            Match::HalfDrop => (self.repeat, self.repeat / 2.0),
        };
        Wallpaper {
            repeat,
            drop,
            ..self.spec.clone()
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
                    .map_or_else(|| newera_quantities::usually_papered(r), |p| p.1);
                (r.id, r.name.clone(), counted)
            })
            .collect()
    }

    /// The count, made again only when the plan, the storey, the rooms or
    /// the paper changed.
    pub(crate) fn read(&mut self, app: &NewEraApp) -> Result<Estimate, String> {
        let rooms: Vec<RoomId> = self
            .rooms_here(app)
            .into_iter()
            .filter(|r| r.2)
            .map(|r| r.0)
            .collect();
        let spec = self.paper();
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
        let read =
            newera_quantities::estimate(doc.home(), &rooms, &[], &spec).map_err(|e| e.to_string());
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

/// A number as the window's language writes it, with at most one decimal.
fn num(v: f64) -> String {
    let text = if (v - v.round()).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    };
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

/// The "Papel de parede" tab of the quantities window. True when its button
/// asked for the cutting plan, which [`export`] writes once the window is
/// drawn.
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, window: &mut WallpaperTab) -> bool {
    let rooms = window.rooms_here(app);
    let names: Vec<(RoomId, String)> = rooms.iter().map(|r| (r.0, r.1.clone())).collect();
    let compass = app.document.read().home().compass.clone();
    let mut save_plan = false;
    room_choices(ui, window, &rooms);
    ui.separator();
    paper_choices(ui, window);
    ui.separator();
    match window.read(app) {
        Err(err) => {
            ui.colored_label(egui::Color32::from_rgb(200, 60, 50), format!("⚠ {err}"));
        }
        Ok(est) if est.faces.is_empty() => {
            skipped_walls(ui, &est, &names);
            if est.skipped.is_empty() {
                ui.weak(crate::i18n::tr(
                    "Nenhuma parede para revestir: marque os cômodos acima.",
                ));
            }
        }
        Ok(est) => {
            result(ui, &est, &names, &compass);
            ui.separator();
            if ui
                .button(format!(
                    "{} {}",
                    icon::EXPORT,
                    crate::i18n::tr("Salvar plano de corte (CSV)")
                ))
                .clicked()
            {
                save_plan = true;
            }
        }
    }
    save_plan
}

/// The shopping list: the rolls, by their size.
pub(crate) fn rows(est: &Estimate) -> Vec<crate::estimate::Row> {
    if est.rolls == 0 {
        return Vec::new();
    }
    vec![(
        crate::i18n::fill(
            "Papel de parede, rolo de {} × {} cm",
            &[&num(est.spec.roll_width), &num(est.spec.roll_length)],
        ),
        est.rolls.to_string(),
        "un",
    )]
}

/// Saves the cutting plan [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, window: &mut WallpaperTab) {
    if let Ok(est) = window.read(app) {
        save(app, newera_quantities::cut_plan_csv(&est).into_bytes());
    }
}

/// Which rooms are counted: the ones usually papered until the user picks.
fn room_choices(ui: &mut egui::Ui, window: &mut WallpaperTab, rooms: &[(RoomId, String, bool)]) {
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
                if let Some(p) = window.picked.iter_mut().find(|p| p.0 == *id) {
                    p.1 = on;
                } else {
                    window.picked.push((*id, on));
                }
            }
        }
    });
}

/// The roll, the pattern, and where the paper goes.
fn paper_choices(ui: &mut egui::Ui, window: &mut WallpaperTab) {
    egui::Grid::new("quantities-paper")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(crate::i18n::tr("Rolo"));
            ui.horizontal(|ui| {
                ui.add(cm(&mut window.spec.roll_width, 10.0..=500.0));
                ui.label("×");
                ui.add(cm(&mut window.spec.roll_length, 100.0..=5000.0).speed(5.0));
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Estampa"));
            ui.horizontal(|ui| {
                ui.radio_value(
                    &mut window.pattern,
                    Match::Free,
                    crate::i18n::tr("Sem encaixe"),
                );
                ui.radio_value(
                    &mut window.pattern,
                    Match::Straight,
                    crate::i18n::tr("Encaixe reto"),
                );
                ui.radio_value(
                    &mut window.pattern,
                    Match::HalfDrop,
                    crate::i18n::tr("Encaixe desencontrado"),
                );
            });
            ui.end_row();
            if window.pattern != Match::Free {
                ui.label(crate::i18n::tr("Rapport"));
                ui.add(cm(&mut window.repeat, 1.0..=200.0));
                ui.end_row();
            }
            ui.label(crate::i18n::tr("Sobra para corte"));
            ui.add(cm(&mut window.spec.trim, 0.0..=50.0));
            ui.end_row();
            ui.label(crate::i18n::tr("Faixa livre sob o teto"));
            ui.add(cm(&mut window.spec.below_ceiling, 0.0..=100.0));
            ui.end_row();
            ui.label(crate::i18n::tr("Rolos de reserva"));
            ui.add(egui::DragValue::new(&mut window.spec.spare).range(0..=20));
            ui.end_row();
        });
    ui.checkbox(
        &mut window.spec.behind_built_ins,
        crate::i18n::tr("Revestir atrás da marcenaria"),
    );
    ui.checkbox(
        &mut window.spec.splashback,
        crate::i18n::tr("Revestir entre os armários da cozinha"),
    );
}

/// The count: rolls, areas, the walls, and the plan roll by roll.
fn result(
    ui: &mut egui::Ui,
    est: &Estimate,
    names: &[(RoomId, String)],
    compass: &newera_core::Compass,
) {
    let side =
        |face: usize| wall_name(newera_quantities::bearing(est.faces[face].outward, compass));
    let name = |id: RoomId| room_name(names, id);
    ui.label(
        RichText::new(crate::i18n::count_of("{} rolo|{} rolos", est.rolls as u64))
            .heading()
            .strong(),
    );
    ui.label(crate::i18n::fill(
        "{} m² de parede, {} m² de papel, {}% de perda.",
        &[&num(est.area), &num(est.paper), &num(est.waste * 100.0)],
    ));
    if est.rolls_at_least < est.rolls {
        ui.weak(crate::i18n::fill(
            "Sem perda nenhuma seriam {}.",
            &[&crate::i18n::count_of(
                "{} rolo|{} rolos",
                est.rolls_at_least as u64,
            )],
        ));
    }
    skipped_walls(ui, est, names);
    egui::ScrollArea::vertical()
        .max_height(360.0)
        .show(ui, |ui| {
            egui::Grid::new("quantities-faces")
                .striped(true)
                .show(ui, |ui| {
                    ui.weak(crate::i18n::tr("Cômodo"));
                    ui.weak(crate::i18n::tr("Parede"));
                    ui.weak(crate::i18n::tr("Comprimento"));
                    ui.weak(crate::i18n::tr("Área"));
                    ui.weak(crate::i18n::tr("Faixas"));
                    ui.end_row();
                    for (i, f) in est.faces.iter().enumerate() {
                        ui.label(name(f.room));
                        ui.label(side(i));
                        ui.label(format!("{} cm", num(f.length)));
                        ui.label(format!("{} m²", num(f.area)));
                        ui.label(f.strips.to_string());
                        ui.end_row();
                    }
                });
            egui::CollapsingHeader::new(RichText::new(crate::i18n::tr("Plano de corte")).strong())
                .id_salt("quantities-plan")
                .show(ui, |ui| {
                    for roll in 0..est.rolls.saturating_sub(est.spec.spare as usize) {
                        let mut pieces: Vec<&newera_quantities::Piece> =
                            est.pieces.iter().filter(|p| p.roll == roll).collect();
                        pieces.sort_by(|a, b| a.at.total_cmp(&b.at));
                        let used: f64 = pieces.iter().map(|p| p.length).sum();
                        ui.label(
                            RichText::new(crate::i18n::fill(
                                "Rolo {}: {} cm usados",
                                &[&(roll + 1), &num(used)],
                            ))
                            .strong(),
                        );
                        for p in pieces {
                            let strip = &est.strips[p.strip];
                            let mut line = format!(
                                "  {} cm · {} · {}–{} cm",
                                num(p.length),
                                side(strip.face),
                                num(p.z[0]),
                                num(p.z[1])
                            );
                            if p.offcut {
                                line = format!("{line} · {}", crate::i18n::tr("da sobra"));
                            }
                            ui.monospace(line);
                        }
                    }
                });
        });
    ui.weak(crate::i18n::tr(
        "Portas, janelas e marcenaria descontadas; os pedaços acima e abaixo das janelas saem das sobras dos rolos.",
    ));
}

/// A room's name, or its id when it has none here.
fn room_name(names: &[(RoomId, String)], id: RoomId) -> String {
    names
        .iter()
        .find(|n| n.0 == id)
        .map_or_else(|| id.to_string(), |n| n.1.clone())
}

/// The walls that could not be measured, one warning each.
fn skipped_walls(ui: &mut egui::Ui, est: &Estimate, names: &[(RoomId, String)]) {
    for s in &est.skipped {
        ui.colored_label(
            egui::Color32::from_rgb(200, 140, 40),
            format!(
                "⚠ {}",
                crate::i18n::fill(
                    "Parede curva não medida: {} em {}",
                    &[&s.wall, &room_name(names, s.room)]
                )
            ),
        );
    }
}

/// The wall a room sees on that side, by the compass: the north wall is
/// the one standing north of the room.
pub(crate) fn wall_name(bearing: f64) -> String {
    let b = (bearing + 45.0).rem_euclid(360.0);
    let name = if b < 90.0 {
        "Parede norte"
    } else if b < 180.0 {
        "Parede leste"
    } else if b < 270.0 {
        "Parede sul"
    } else {
        "Parede oeste"
    };
    crate::i18n::tr(name).to_owned()
}

/// Writes the cutting plan where the user says: a save dialog on the
/// desktop, a download in the browser.
fn save(app: &mut NewEraApp, bytes: Vec<u8>) {
    let name = format!("{}-papel-de-parede.csv", app.document.read().home().name);
    #[cfg(target_arch = "wasm32")]
    match crate::files::save_bytes("CSV", "csv", &name, move || Ok(bytes)) {
        Ok(Some(path)) => app.set_status(crate::i18n::fill("Plano de corte salvo em {}", &[&path])),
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
                Ok(()) => app.set_status(crate::i18n::fill(
                    "Plano de corte salvo em {}",
                    &[&path.display()],
                )),
                Err(err) => {
                    app.set_status(crate::i18n::fill("⚠ Não foi possível salvar: {}", &[&err]));
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use newera_core::{Document, Point2, Room, SharedDocument, Wall};

    use super::*;

    /// A 4 × 3 m bedroom and a bathroom beside it, walls 270 cm high.
    fn app() -> Harness<'static, NewEraApp> {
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
        let p = Point2::new;
        let id = home.new_room_id();
        home.rooms.push(Room::new(
            id,
            "Quarto",
            vec![p(7.5, 7.5), p(407.5, 7.5), p(407.5, 307.5), p(7.5, 307.5)],
        ));
        let id = home.new_room_id();
        home.rooms.push(Room::new(
            id,
            "Banheiro",
            vec![
                p(500.0, 0.0),
                p(600.0, 0.0),
                p(600.0, 100.0),
                p(500.0, 100.0),
            ],
        ));
        let document = SharedDocument::new(Document::new(home));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 900.0))
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        h
    }

    /// The window opens from the Planta menu on the wallpaper tab and
    /// counts the bedroom alone: the bathroom is not papered unless ticked.
    #[test]
    fn the_plan_menu_opens_the_count_for_the_rooms_usually_papered() {
        let mut h = app();
        h.get_by_label("Planta").click();
        h.run_steps(3);
        h.get_by_label_contains("Quantitativos…").click();
        h.run_steps(4);
        let open = h.state().estimate.as_ref().map(|w| w.tab);
        assert_eq!(open, Some(crate::estimate::Tab::Wallpaper));
        h.get_by_label("10 rolos");
        let mut window = h.state_mut().estimate.take().unwrap();
        let est = window.wallpaper.read(h.state()).unwrap();
        h.state_mut().estimate = Some(window);
        assert_eq!(est.faces.len(), 4, "the bedroom's four walls, no bathroom");
    }

    /// A room ticked or unticked keeps its choice and every other room keeps
    /// its own, or the usual default: a pick on another storey changes
    /// nothing here.
    #[test]
    fn each_room_keeps_its_own_pick() {
        let h = app();
        let (bedroom, bath) = {
            let doc = h.state().document.read();
            let rooms = &doc.home().rooms;
            (rooms[0].id, rooms[1].id)
        };
        let mut tab = WallpaperTab::new(h.state().document.read().home());
        tab.picked = vec![(RoomId(999), false), (bath, true)];
        let here = tab.rooms_here(h.state());
        assert!(
            here.iter().any(|r| r.0 == bedroom && r.2),
            "untouched: usually papered"
        );
        assert!(here.iter().any(|r| r.0 == bath && r.2), "ticked");
    }

    /// A pattern with a long repeat costs rolls, and the count follows the
    /// choice at once.
    #[test]
    fn a_pattern_changes_the_count() {
        let mut h = app();
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Wallpaper);
        h.run_steps(3);
        h.get_by_label("10 rolos");
        {
            let tab = &mut h.state_mut().estimate.as_mut().unwrap().wallpaper;
            tab.pattern = Match::Straight;
            tab.repeat = 120.0;
        }
        h.run_steps(3);
        h.get_by_label("14 rolos");
    }

    /// The other counts are tabs of the same window, and the tab row
    /// switches between them.
    #[test]
    fn the_installations_are_a_tab_of_the_same_window() {
        let mut h = app();
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Installations);
        h.run_steps(3);
        assert!(
            h.get_all_by_label_contains("Nenhum ponto").count() >= 2,
            "one line per project"
        );
        h.get_by_label("Papel de parede").click();
        h.run_steps(3);
        h.get_by_label("10 rolos");
        // Asking for another count brings the open window to its tab.
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Joinery);
        let tab = h.state().estimate.as_ref().map(|w| w.tab);
        assert_eq!(tab, Some(crate::estimate::Tab::Joinery));
    }
}
