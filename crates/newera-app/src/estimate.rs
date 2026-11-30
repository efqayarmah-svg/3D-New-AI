//! "Quantitativos": every count of what to buy, in one window. Each tab is
//! one count read from the plan — the wallpaper the rooms take, their
//! stretch ceilings, tiles, skirting, door trim, curtains and blinds,
//! paint, screed, concrete and masonry, the boards
//! the joinery is cut from, the points and lines of the electrical and
//! plumbing projects — so that what a home takes is found in one place,
//! whichever count is asked for.

use eframe::egui::{self, RichText};

use crate::app::NewEraApp;
use crate::cutlist::CutListWindow;
use crate::icon;
use crate::wallpaper::WallpaperTab;

/// A count of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tab {
    /// Every count's shopping list in one.
    Summary,
    /// Rolls of wallpaper for the rooms.
    Wallpaper,
    /// Film, profile and platforms of stretch ceilings.
    Ceiling,
    /// Floor and wall tiles, adhesive, grout and waterproofing.
    Tiles,
    /// Skirting boards, corners, joints and their parts.
    Skirting,
    /// Door casings and jamb extensions.
    DoorTrim,
    /// Rods, curtains, sheers and blinds for the windows.
    Curtains,
    /// Paint and primer for walls and ceilings.
    Paint,
    /// Screed of the rooms, concrete of the slabs and structure.
    Pour,
    /// Bricks or blocks, mortar and lintels of the walls.
    Masonry,
    /// The joinery's boards: the cut list.
    Joinery,
    /// Points and lines of the electrical and plumbing projects.
    Installations,
}

impl Tab {
    pub(crate) const ALL: [Self; 12] = [
        Self::Summary,
        Self::Wallpaper,
        Self::Ceiling,
        Self::Tiles,
        Self::Skirting,
        Self::DoorTrim,
        Self::Curtains,
        Self::Paint,
        Self::Pour,
        Self::Masonry,
        Self::Joinery,
        Self::Installations,
    ];

    /// The tab's name, in the window's language.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Summary => crate::i18n::tr("Resumo"),
            Self::Wallpaper => crate::i18n::tr("Papel de parede"),
            Self::Ceiling => crate::i18n::tr("Teto tensionado"),
            Self::Tiles => crate::i18n::tr("Pisos e azulejos"),
            Self::Skirting => crate::i18n::tr("Rodapé"),
            Self::DoorTrim => crate::i18n::tr("Guarnições e batentes"),
            Self::Curtains => crate::i18n::tr("Cortinas e persianas"),
            Self::Paint => crate::i18n::tr("Pintura"),
            Self::Pour => crate::i18n::tr("Contrapiso e concreto"),
            Self::Masonry => crate::i18n::tr("Alvenaria"),
            Self::Joinery => crate::i18n::tr("Marcenaria"),
            Self::Installations => crate::i18n::tr("Instalações"),
        }
    }
}

/// The window: which tab is shown, and each tab's choices.
#[derive(Debug)]
pub(crate) struct EstimateWindow {
    pub(crate) tab: Tab,
    pub(crate) wallpaper: WallpaperTab,
    pub(crate) ceiling: crate::stretch::CeilingTab,
    pub(crate) tiles: crate::tiling::TilesTab,
    pub(crate) skirting: crate::skirting::SkirtingTab,
    pub(crate) door_trim: crate::doortrim::DoorTrimTab,
    pub(crate) curtains: crate::drapes::CurtainsTab,
    pub(crate) paint: crate::painting::PaintTab,
    pub(crate) pour: crate::pour::PourTab,
    pub(crate) masonry: crate::brickwork::MasonryTab,
    pub(crate) cut_list: CutListWindow,
}

/// Opens the window on `tab`, or brings it to that tab when already open.
pub(crate) fn open(app: &mut NewEraApp, tab: Tab) {
    if let Some(window) = &mut app.estimate {
        window.tab = tab;
        return;
    }
    let wallpaper = WallpaperTab::new(app.document.read().home());
    let tiles = crate::tiling::TilesTab::new(app.document.read().home());
    let paint = crate::painting::PaintTab::new(app.document.read().home());
    let pour = crate::pour::PourTab::new(app.document.read().home());
    let masonry = crate::brickwork::MasonryTab::new(app.document.read().home());
    app.estimate = Some(EstimateWindow {
        tab,
        wallpaper,
        ceiling: crate::stretch::CeilingTab::default(),
        tiles,
        skirting: crate::skirting::SkirtingTab::default(),
        door_trim: crate::doortrim::DoorTrimTab::default(),
        curtains: crate::drapes::CurtainsTab::default(),
        paint,
        pour,
        masonry,
        cut_list: CutListWindow::default(),
    });
}

/// A line of a shopping list: what, how many, in what unit.
pub(crate) type Row = (String, String, &'static str);

/// A shopping list as CSV: item, quantity, unit, every field but the unit
/// quoted.
pub(crate) fn csv(rows: &[Row]) -> String {
    let quote = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("item,qty,unit\n");
    for (item, qty, unit) in rows {
        out.push_str(&quote(item));
        out.push(',');
        out.push_str(&quote(qty));
        out.push(',');
        out.push_str(unit);
        out.push('\n');
    }
    out
}

/// Forgets the rooms picked in every tab and the counts made: another
/// project has replaced the one they belong to, and its rooms may have the
/// same ids. The choices of paper, film and the rest stay.
pub(crate) fn forget_rooms(app: &mut NewEraApp) {
    if let Some(window) = &mut app.estimate {
        window.wallpaper.forget();
        window.ceiling.forget();
        window.tiles.forget();
        window.skirting.forget();
        window.door_trim.forget();
        window.curtains.forget();
        window.paint.forget();
        window.pour.forget();
        window.masonry.forget();
    }
}

/// Draws the window while it is open, then writes the file a tab asked for.
pub(crate) fn show(app: &mut NewEraApp, ctx: &egui::Context) {
    let Some(mut window) = app.estimate.take() else {
        return;
    };
    let mut open = true;
    let mut save_wallpaper = false;
    let mut save_ceiling = false;
    let mut save_tiles = false;
    let mut save_skirting = false;
    let mut save_door_trim = false;
    let mut save_curtains = false;
    let mut save_paint = false;
    let mut save_pour = false;
    let mut save_masonry = false;
    let mut save_summary = false;
    let mut save_cut_list = None;
    egui::Window::new(format!(
        "{} {}",
        icon::CALCULATOR,
        crate::i18n::tr("Quantitativos")
    ))
    .id(egui::Id::unique("quantities-window"))
    .open(&mut open)
    .default_width(580.0)
    .show(ctx, |ui| {
        // Eleven counts: on a narrow window the tabs wrap onto a second row.
        ui.horizontal_wrapped(|ui| {
            for tab in Tab::ALL {
                if ui
                    .selectable_label(window.tab == tab, tab.label())
                    .clicked()
                {
                    window.tab = tab;
                }
            }
        });
        ui.separator();
        match window.tab {
            Tab::Summary => save_summary = crate::summary::body(app, ui, &mut window),
            Tab::Wallpaper => {
                save_wallpaper = crate::wallpaper::body(app, ui, &mut window.wallpaper);
            }
            Tab::Ceiling => save_ceiling = crate::stretch::body(app, ui, &mut window.ceiling),
            Tab::Tiles => save_tiles = crate::tiling::body(app, ui, &mut window.tiles),
            Tab::Skirting => {
                save_skirting = crate::skirting::body(app, ui, &mut window.skirting);
            }
            Tab::DoorTrim => {
                save_door_trim = crate::doortrim::body(app, ui, &mut window.door_trim);
            }
            Tab::Curtains => {
                save_curtains = crate::drapes::body(app, ui, &mut window.curtains);
            }
            Tab::Paint => save_paint = crate::painting::body(app, ui, &mut window.paint),
            Tab::Pour => save_pour = crate::pour::body(app, ui, &mut window.pour),
            Tab::Masonry => {
                save_masonry = crate::brickwork::body(app, ui, &mut window.masonry);
            }
            Tab::Joinery => save_cut_list = crate::cutlist::body(app, ui, &mut window.cut_list),
            Tab::Installations => installations(app, ui),
        }
    });
    if save_wallpaper {
        crate::wallpaper::export(app, &mut window.wallpaper);
    }
    if save_ceiling {
        crate::stretch::export(app, &mut window.ceiling);
    }
    if save_tiles {
        crate::tiling::export(app, &mut window.tiles);
    }
    if save_skirting {
        crate::skirting::export(app, &mut window.skirting);
    }
    if save_door_trim {
        crate::doortrim::export(app, &mut window.door_trim);
    }
    if save_curtains {
        crate::drapes::export(app, &mut window.curtains);
    }
    if save_paint {
        crate::painting::export(app, &mut window.paint);
    }
    if save_pour {
        crate::pour::export(app, &mut window.pour);
    }
    if save_masonry {
        crate::brickwork::export(app, &mut window.masonry);
    }
    if save_summary {
        crate::summary::export(app, &mut window);
    }
    if let Some(format) = save_cut_list {
        crate::cutlist::export(app, &mut window.cut_list, format);
    }
    if open {
        app.estimate = Some(window);
    }
}

/// The "Instalações" tab: the electrical and plumbing points by kind, and
/// the length of each project's lines.
fn installations(app: &NewEraApp, ui: &mut egui::Ui) {
    let unit = app.unit();
    let (rows, lengths) = {
        let doc = app.document.read();
        let home = doc.home();
        let lengths: Vec<(newera_core::Discipline, f64)> = newera_core::Discipline::ALL
            .iter()
            .map(|d| {
                let total = home
                    .polylines
                    .iter()
                    .filter(|p| p.discipline == Some(*d))
                    .map(|p| {
                        p.points
                            .windows(2)
                            .map(|s| s[0].distance(s[1]))
                            .sum::<f64>()
                    })
                    .sum();
                (*d, total)
            })
            .collect();
        (crate::tabs::quantity_rows(home), lengths)
    };
    egui::ScrollArea::vertical()
        .max_height(520.0)
        .show(ui, |ui| {
            for d in newera_core::Discipline::ALL {
                ui.strong(crate::i18n::tr(d.name()));
                let mine: Vec<_> = rows.iter().filter(|r| r.discipline == d).collect();
                if mine.is_empty() {
                    ui.weak(crate::i18n::tr("Nenhum ponto"));
                }
                egui::Grid::new(format!("q-{d:?}"))
                    .striped(true)
                    .show(ui, |ui| {
                        for row in mine {
                            ui.label(&row.name);
                            ui.label(RichText::new(row.count.to_string()).strong());
                            ui.end_row();
                        }
                        if let Some((_, length)) = lengths.iter().find(|(x, _)| *x == d)
                            && *length > 0.0
                        {
                            ui.label(crate::i18n::tr("Linhas (tubulação / eletroduto)"));
                            ui.label(RichText::new(unit.format_length(*length)).strong());
                            ui.end_row();
                        }
                    });
                ui.add_space(8.0);
            }
        });
}
