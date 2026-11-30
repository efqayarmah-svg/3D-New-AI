//! "Quantitativos": every count of what to buy, in one window. Each tab is
//! one count read from the plan — the wallpaper the rooms take, the boards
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
    /// Rolls of wallpaper for the rooms.
    Wallpaper,
    /// The joinery's boards: the cut list.
    Joinery,
    /// Points and lines of the electrical and plumbing projects.
    Installations,
}

impl Tab {
    pub(crate) const ALL: [Self; 3] = [Self::Wallpaper, Self::Joinery, Self::Installations];

    /// The tab's name, in the window's language.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Wallpaper => crate::i18n::tr("Papel de parede"),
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
    pub(crate) cut_list: CutListWindow,
}

/// Opens the window on `tab`, or brings it to that tab when already open.
pub(crate) fn open(app: &mut NewEraApp, tab: Tab) {
    if let Some(window) = &mut app.estimate {
        window.tab = tab;
        return;
    }
    let wallpaper = WallpaperTab::new(app.document.read().home());
    app.estimate = Some(EstimateWindow {
        tab,
        wallpaper,
        cut_list: CutListWindow::default(),
    });
}

/// Draws the window while it is open, then writes the file a tab asked for.
pub(crate) fn show(app: &mut NewEraApp, ctx: &egui::Context) {
    let Some(mut window) = app.estimate.take() else {
        return;
    };
    let mut open = true;
    let mut save_wallpaper = false;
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
        ui.horizontal(|ui| {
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
            Tab::Wallpaper => {
                save_wallpaper = crate::wallpaper::body(app, ui, &mut window.wallpaper);
            }
            Tab::Joinery => save_cut_list = crate::cutlist::body(app, ui, &mut window.cut_list),
            Tab::Installations => installations(app, ui),
        }
    });
    if save_wallpaper {
        crate::wallpaper::export(app, &mut window.wallpaper);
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
