//! "Lista de móveis": every piece of the storey on show — or of the whole
//! home — in a table that sorts by any column, picks out on the plan the row
//! clicked (and lights up the rows of what is picked on the plan), opens a
//! piece's dialog on a double click and writes the table as CSV.
//!
//! The rows come from [`newera_core::inventory`], which the CSV and the
//! printed furniture page share, so the three always agree.

use std::cmp::Ordering;

use eframe::egui::{self, RichText};
use newera_core::inventory::{self, FurnitureRow};
use newera_core::{ElementId, LengthUnit};

use crate::app::NewEraApp;
use crate::icon;

/// A column of the table, which is also what it can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Column {
    #[default]
    Name,
    Catalog,
    Width,
    Depth,
    Height,
    Elevation,
    Angle,
    Color,
    Level,
    Room,
    Brand,
    Price,
}

impl Column {
    /// Every column, left to right.
    const ALL: [Self; 12] = [
        Self::Name,
        Self::Catalog,
        Self::Width,
        Self::Depth,
        Self::Height,
        Self::Elevation,
        Self::Angle,
        Self::Color,
        Self::Level,
        Self::Room,
        Self::Brand,
        Self::Price,
    ];

    /// The heading, in the window's language.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Name => crate::i18n::tr("Nome"),
            Self::Catalog => crate::i18n::tr("Catálogo"),
            Self::Width => crate::i18n::tr("Largura"),
            Self::Depth => crate::i18n::tr("Profundidade"),
            Self::Height => crate::i18n::tr("Altura"),
            Self::Elevation => crate::i18n::tr("Elevação"),
            Self::Angle => crate::i18n::tr("Ângulo"),
            Self::Color => crate::i18n::tr("Cor"),
            Self::Level => crate::i18n::tr("Pavimento"),
            Self::Room => crate::i18n::tr("Cômodo"),
            Self::Brand => crate::i18n::tr("Marca"),
            Self::Price => crate::i18n::tr("Preço"),
        }
    }

    /// How two rows compare in this column: numbers as numbers, text
    /// without regard to case.
    fn compare(self, a: &FurnitureRow, b: &FurnitureRow) -> Ordering {
        let text = |x: &str, y: &str| x.to_lowercase().cmp(&y.to_lowercase());
        let opt = |x: &Option<String>, y: &Option<String>| {
            text(
                x.as_deref().unwrap_or_default(),
                y.as_deref().unwrap_or_default(),
            )
        };
        match self {
            Self::Name => text(&a.name, &b.name),
            Self::Catalog => text(&a.catalog, &b.catalog),
            Self::Width => a.width.total_cmp(&b.width),
            Self::Depth => a.depth.total_cmp(&b.depth),
            Self::Height => a.height.total_cmp(&b.height),
            Self::Elevation => a.elevation.total_cmp(&b.elevation),
            Self::Angle => a.angle.total_cmp(&b.angle),
            Self::Color => a.color.cmp(&b.color),
            Self::Level => text(&a.level_name, &b.level_name),
            Self::Room => opt(&a.room, &b.room),
            Self::Brand => opt(&a.brand, &b.brand),
            Self::Price => price(a)
                .total_cmp(&price(b))
                .then_with(|| opt(&a.price, &b.price)),
        }
    }

    /// The column's share of the width of a printed page.
    pub(crate) const fn print_width(self) -> f64 {
        match self {
            Self::Name => 3.2,
            Self::Catalog | Self::Room | Self::Brand => 2.0,
            Self::Level | Self::Price => 1.6,
            Self::Width | Self::Depth | Self::Height | Self::Elevation => 1.3,
            Self::Angle | Self::Color => 1.0,
        }
    }

    /// What the cell shows.
    pub(crate) fn cell(self, row: &FurnitureRow, unit: LengthUnit) -> String {
        match self {
            Self::Name => crate::i18n::shown(&row.name),
            Self::Catalog => row.catalog.clone(),
            Self::Width => unit.format_length(row.width),
            Self::Depth => unit.format_length(row.depth),
            Self::Height => unit.format_length(row.height),
            Self::Elevation => unit.format_length(row.elevation),
            Self::Angle => format!("{:.0}°", row.angle),
            Self::Color => inventory::hex(row.color),
            Self::Level => row.level_name.clone(),
            Self::Room => row.room.clone().unwrap_or_default(),
            Self::Brand => row.brand.clone().unwrap_or_default(),
            Self::Price => match (&row.price, &row.currency) {
                (Some(p), Some(c)) => format!("{p} {c}"),
                (Some(p), None) => p.clone(),
                _ => String::new(),
            },
        }
    }
}

/// A price as a number to sort by, read with a comma or a dot for the
/// decimals; a price that is not a number sorts first.
fn price(row: &FurnitureRow) -> f64 {
    row.price.as_deref().map_or(f64::MIN, |p| {
        let digits: String = p
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == ',' || *c == '.')
            .collect();
        // "1.999,90" and "1,999.90" both mean the same price: the last
        // separator is the decimal one.
        let last = digits.rfind([',', '.']);
        let (whole, cents) =
            last.map_or((digits.as_str(), ""), |i| (&digits[..i], &digits[i + 1..]));
        let whole: String = whole.chars().filter(char::is_ascii_digit).collect();
        format!("{whole}.{cents}").parse().unwrap_or(f64::MIN)
    })
}

/// The window's choices.
#[derive(Debug, Clone, Default)]
pub(crate) struct FurnitureListWindow {
    /// Every storey instead of the one on show.
    pub(crate) all_levels: bool,
    /// The column the rows are sorted by.
    pub(crate) sort: Column,
    /// Largest first.
    pub(crate) descending: bool,
}

impl FurnitureListWindow {
    /// The rows of the home, sorted as the window says.
    pub(crate) fn rows(&self, home: &newera_core::Home) -> Vec<FurnitureRow> {
        let mut rows = inventory::rows(home, self.all_levels);
        rows.sort_by(|a, b| {
            let order = self.sort.compare(a, b);
            if self.descending {
                order.reverse()
            } else {
                order
            }
        });
        rows
    }

    /// The columns on show: the storey's only when every storey is listed.
    fn columns(&self) -> Vec<Column> {
        Column::ALL
            .into_iter()
            .filter(|c| self.all_levels || *c != Column::Level)
            .collect()
    }

    /// Sorts by `column`, or turns the order around when it already is.
    pub(crate) fn sort_by(&mut self, column: Column) {
        if self.sort == column {
            self.descending = !self.descending;
        } else {
            self.sort = column;
            self.descending = false;
        }
    }
}

/// What a click in the table asked for.
enum Clicked {
    /// Pick the piece out, alone or added to what is picked.
    Select(FurnitureRow, bool),
    /// Open the piece's dialog.
    Modify(FurnitureRow),
}

/// Draws the window while it is open.
pub(crate) fn show(app: &mut NewEraApp, ctx: &egui::Context) {
    let Some(mut window) = app.furniture_list.take() else {
        return;
    };
    let rows = window.rows(app.document.read().home());
    let unit = app.unit();
    let mut open = true;
    let mut clicked = None;
    let mut export = false;
    egui::Window::new(format!(
        "{} {}",
        icon::TABLE,
        crate::i18n::tr("Lista de móveis")
    ))
    .id(egui::Id::unique("furniture-list"))
    .open(&mut open)
    // Wide enough for every column, opening in the middle of the screen.
    .default_width(980.0_f32.min(ctx.content_rect().width() - 40.0))
    .default_height(380.0)
    .pivot(egui::Align2::CENTER_CENTER)
    .default_pos(ctx.content_rect().center())
    .show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut window.all_levels,
                crate::i18n::tr("Todos os pavimentos"),
            );
            ui.weak(crate::i18n::count(rows.len() as u64, "móveis"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button(format!(
                        "{} {}",
                        icon::EXPORT,
                        crate::i18n::tr("Exportar CSV…")
                    ))
                    .clicked()
                {
                    export = true;
                }
            });
        });
        ui.separator();
        if rows.is_empty() {
            ui.weak(crate::i18n::tr(
                "Nenhum móvel neste pavimento: arraste peças do catálogo para a planta.",
            ));
            return;
        }
        let columns = window.columns();
        egui::ScrollArea::both()
            .auto_shrink([false, true])
            .max_height(ctx.content_rect().height() * 0.6)
            .show(ui, |ui| {
                egui::Grid::new("furniture-list-grid")
                    .striped(true)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| {
                        for column in &columns {
                            let mut heading = column.label().to_owned();
                            if window.sort == *column {
                                heading.push(' ');
                                heading.push_str(if window.descending {
                                    icon::CARET_DOWN
                                } else {
                                    icon::CARET_UP
                                });
                            }
                            if ui
                                .add(egui::Button::new(RichText::new(heading).strong()).frame(false))
                                .on_hover_text(crate::i18n::tr("Ordenar por esta coluna"))
                                .clicked()
                            {
                                window.sort_by(*column);
                            }
                        }
                        ui.end_row();
                        for row in &rows {
                            let id = ElementId::from(row.id);
                            let selected = app.selection.contains(&id);
                            for column in &columns {
                                let response = if *column == Column::Color {
                                    swatch(ui, row.color, selected)
                                } else {
                                    ui.selectable_label(selected, column.cell(row, unit))
                                };
                                if response.double_clicked() {
                                    clicked = Some(Clicked::Modify(row.clone()));
                                } else if response.clicked() {
                                    let add = ui.input(|i| i.modifiers.command || i.modifiers.shift);
                                    clicked = Some(Clicked::Select(row.clone(), add));
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
        ui.weak(crate::i18n::tr(
            "Clique numa linha para selecionar a peça na planta; clique duas vezes para modificá-la.",
        ));
    });
    match clicked {
        Some(Clicked::Select(row, add)) => select(app, &row, add),
        Some(Clicked::Modify(row)) => {
            select(app, &row, false);
            app.open_modify(&[row.id.into()]);
        }
        None => {}
    }
    if export {
        save_csv(app, &rows);
    }
    if open {
        app.furniture_list = Some(window);
    }
}

/// A square of the piece's color, or a dash for its own colors, that picks
/// the row like the other cells.
fn swatch(ui: &mut egui::Ui, color: Option<[u8; 3]>, selected: bool) -> egui::Response {
    let Some([r, g, b]) = color else {
        return ui.selectable_label(selected, "–");
    };
    let size = egui::vec2(28.0, ui.spacing().interact_size.y);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if selected {
        ui.painter()
            .rect_filled(rect, 2.0, ui.visuals().selection.bg_fill);
    }
    let square = egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 12.0));
    ui.painter()
        .rect_filled(square, 2.0, egui::Color32::from_rgb(r, g, b));
    ui.painter().rect_stroke(
        square,
        2.0,
        ui.visuals().widgets.noninteractive.bg_stroke,
        egui::StrokeKind::Inside,
    );
    // The color by name, for a screen reader and for a test.
    let name = inventory::hex(color);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, &name));
    response.on_hover_text(inventory::hex(color))
}

/// Picks the row's piece out on the plan — alone, or added to (taken out
/// of) what is already picked. A piece on another storey brings that storey
/// up the way its tab does: what was picked on the other one is let go, so a
/// selection never spans two storeys.
fn select(app: &mut NewEraApp, row: &FurnitureRow, add: bool) {
    let id = ElementId::from(row.id);
    let elsewhere = row.level.is_some() && app.document.read().home().current_level() != row.level;
    if elsewhere {
        app.document.write().select_level(row.level);
        app.after_variant_change();
    }
    if add && !elsewhere {
        if !app.selection.remove(&id) {
            app.selection.insert(id);
        }
    } else {
        app.selection = std::iter::once(id).collect();
    }
}

/// Writes the rows as CSV where the user says: a save dialog on the
/// desktop, a download in the browser.
fn save_csv(app: &mut NewEraApp, rows: &[FurnitureRow]) {
    let bytes = inventory::to_csv(rows).into_bytes();
    let name = format!("{}-moveis.csv", app.document.read().home().name);
    #[cfg(target_arch = "wasm32")]
    match crate::files::save_bytes("CSV", "csv", &name, move || Ok(bytes)) {
        Ok(Some(path)) => {
            app.set_status(crate::i18n::fill("Lista de móveis salva em {}", &[&path]));
        }
        Ok(None) => {}
        Err(err) => app.set_status(crate::i18n::fill("⚠ Não foi possível salvar: {}", &[&err])),
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dialog = crate::files::save_dialog("CSV", "csv", &name);
        app.ask_file(dialog, move |app, path| {
            let Some(mut path) = path else {
                return;
            };
            if path.extension().is_none() {
                path.set_extension("csv");
            }
            match std::fs::write(&path, &bytes) {
                Ok(()) => app.set_status(crate::i18n::fill(
                    "Lista de móveis salva em {}",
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
    use newera_core::{Command, Document, Furniture, Point2, SharedDocument};

    use super::*;

    /// An editor with three pieces of different widths, settled for a few
    /// frames.
    fn app() -> Harness<'static, NewEraApp> {
        let mut doc = Document::default();
        for (name, width, x) in [
            ("Sofá", 200.0, 100.0),
            ("Abajur", 30.0, 300.0),
            ("Mesa", 120.0, 500.0),
        ] {
            let id = doc.new_furniture_id();
            doc.execute(Command::insert(Furniture {
                id,
                catalog: "box".into(),
                name: name.into(),
                position: Point2::new(x, 100.0),
                width,
                depth: 50.0,
                height: 70.0,
                ..Furniture::default()
            }))
            .unwrap();
        }
        let document = SharedDocument::new(doc);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .with_step_dt(1.0 / 60.0)
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(5);
        h
    }

    /// Ver → Lista de móveis… opens the table, every piece in it.
    #[test]
    fn the_view_menu_opens_the_furniture_list() {
        let mut h = app();
        h.get_by_label("Ver").click();
        h.run_steps(3);
        h.get_by_label_contains("Lista de móveis…").click();
        h.run_steps(4);
        assert!(h.state().furniture_list.is_some());
        // Names are in the project panel too; the widths are the table's.
        h.get_by_label("30 cm");
        h.get_by_label("120 cm");
        h.get_by_label_contains("Exportar CSV…");
    }

    /// A click on a row picks the piece out on the plan; a piece picked on
    /// the plan shows as a picked row.
    #[test]
    fn rows_and_the_plan_share_the_selection() {
        use egui::accesskit::Toggled;
        use egui_kittest::kittest::NodeT as _;

        let mut h = app();
        h.state_mut().furniture_list = Some(FurnitureListWindow::default());
        h.run_steps(4);
        h.get_by_label("120 cm").click();
        h.run_steps(3);
        let mesa = h.state().document.read().home().furniture[2].id;
        assert!(h.state().selection.contains(&mesa.into()));
        let sofa = h.state().document.read().home().furniture[0].id;
        h.state_mut().selection = std::iter::once(sofa.into()).collect();
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("200 cm").accesskit_node().toggled(),
            Some(Toggled::True)
        );
        assert_eq!(
            h.get_by_label("120 cm").accesskit_node().toggled(),
            Some(Toggled::False)
        );
    }

    /// A double click opens the piece's own dialog.
    #[test]
    fn a_double_click_opens_the_piece() {
        let mut h = app();
        h.state_mut().furniture_list = Some(FurnitureListWindow::default());
        h.run_steps(4);
        // Two clicks in a row are a double click.
        let abajur = h.get_by_label("30 cm");
        abajur.click();
        abajur.click();
        h.run_steps(4);
        assert!(matches!(
            h.state().dialog,
            Some(crate::dialogs::Dialog::ModifyFurniture { .. })
        ));
    }

    /// The headings sort the rows, a second click the other way round.
    #[test]
    fn a_heading_sorts_the_rows() {
        let mut h = app();
        h.state_mut().furniture_list = Some(FurnitureListWindow::default());
        h.run_steps(4);
        let names = |h: &Harness<'_, NewEraApp>| -> Vec<String> {
            let window = h.state().furniture_list.clone().unwrap();
            window
                .rows(h.state().document.read().home())
                .into_iter()
                .map(|r| r.name)
                .collect()
        };
        assert_eq!(names(&h), ["Abajur", "Mesa", "Sofá"], "by name at first");
        h.get_by_label("Largura").click();
        h.run_steps(3);
        assert_eq!(names(&h), ["Abajur", "Mesa", "Sofá"]);
        h.get_by_label_contains("Largura").click();
        h.run_steps(3);
        assert_eq!(names(&h), ["Sofá", "Mesa", "Abajur"]);
    }

    /// A piece's own color shows as a swatch named by its hex, which picks
    /// the row like any other cell.
    #[test]
    fn a_color_shows_as_a_swatch() {
        let mut h = app();
        let sofa = h.state().document.read().home().furniture[0].clone();
        h.state()
            .document
            .write()
            .execute(Command::update(Furniture {
                color: Some([255, 0, 16]),
                ..sofa.clone()
            }))
            .unwrap();
        h.state_mut().furniture_list = Some(FurnitureListWindow::default());
        h.run_steps(4);
        h.get_by_label("#ff0010").click();
        h.run_steps(3);
        assert!(h.state().selection.contains(&sofa.id.into()));
    }

    /// A Ctrl+click on a piece of another storey brings that storey up and
    /// picks it alone: nothing stays picked on the storey left behind.
    #[test]
    fn a_piece_on_another_storey_is_picked_alone() {
        let mut h = app();
        let (sofa, upper) = {
            let document = h.state().document.clone();
            let mut doc = document.write();
            let ground = doc.new_level_id();
            let upper = doc.new_level_id();
            for (id, elevation) in [(ground, 0.0), (upper, 280.0)] {
                doc.execute(Command::insert(newera_core::Level {
                    id,
                    name: format!("Piso {elevation}"),
                    elevation,
                    ..newera_core::Level::default()
                }))
                .unwrap();
            }
            let mut sofa = doc.home().furniture[0].clone();
            sofa.level = Some(upper);
            doc.execute(Command::update(sofa.clone())).unwrap();
            doc.select_level(Some(ground));
            (sofa.id, upper)
        };
        let mesa = h.state().document.read().home().furniture[2].id;
        h.state_mut().selection = std::iter::once(mesa.into()).collect();
        h.state_mut().furniture_list = Some(FurnitureListWindow {
            all_levels: true,
            ..FurnitureListWindow::default()
        });
        h.run_steps(4);
        h.get_by_label("200 cm")
            .click_modifiers(egui::Modifiers::COMMAND);
        h.run_steps(3);
        assert_eq!(
            h.state().document.read().home().current_level(),
            Some(upper)
        );
        let picked: Vec<ElementId> = h.state().selection.iter().copied().collect();
        assert_eq!(picked, vec![ElementId::from(sofa)]);
    }

    /// Prices sort as numbers, whichever separator they are written with.
    #[test]
    fn prices_sort_as_numbers() {
        let row = |p: &str| FurnitureRow {
            price: Some(p.into()),
            ..FurnitureRow::of(&newera_core::Home::default(), &Furniture::default())
        };
        assert!((price(&row("R$ 1.999,90")) - 1999.9).abs() < 1e-9);
        assert!((price(&row("1,999.90")) - 1999.9).abs() < 1e-9);
        assert!((price(&row("300")) - 300.0).abs() < 1e-9);
        assert_eq!(price(&row("sob consulta")), f64::MIN);
    }
}
