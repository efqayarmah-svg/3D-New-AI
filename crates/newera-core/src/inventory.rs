//! The furniture list: every piece of a storey (or of the whole home) as a
//! row of what a schedule or a quote asks for — name, catalog id, size,
//! place, color, storey, room and the commercial fields a piece carries —
//! and the same rows as a CSV file for a spreadsheet.
//!
//! A group is one row, as it is one thing to select on the plan.

use std::fmt::Write as _;

use crate::furniture::Furniture;
use crate::home::Home;
use crate::ids::{FurnitureId, LevelId};

/// One piece of furniture as the list shows it. Lengths in cm, angle in
/// degrees clockwise.
#[derive(Debug, Clone, PartialEq)]
pub struct FurnitureRow {
    pub id: FurnitureId,
    pub name: String,
    /// Catalog entry, e.g. `bed-double`; `imported` or `group` otherwise.
    pub catalog: String,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    /// Height of its bottom above its storey's floor.
    pub elevation: f64,
    pub angle: f64,
    /// Main color override.
    pub color: Option<[u8; 3]>,
    /// Storey it stands on; `None` is the lowest one.
    pub level: Option<LevelId>,
    /// That storey's name, empty in a home with a single storey.
    pub level_name: String,
    /// Name of the room its center is in, the smallest one when rooms nest.
    pub room: Option<String>,
    pub brand: Option<String>,
    /// Commercial model name or code.
    pub model_name: Option<String>,
    pub price: Option<String>,
    pub currency: Option<String>,
    /// Product page.
    pub url: Option<String>,
}

impl FurnitureRow {
    /// The row of one piece of `home`.
    #[must_use]
    pub fn of(home: &Home, piece: &Furniture) -> Self {
        let level = home.resolve_level(piece.level);
        let level_name = level
            .and_then(|id| home.level(id))
            .map(|l| l.name.clone())
            .unwrap_or_default();
        let room = home
            .rooms
            .iter()
            .filter(|r| {
                home.resolve_level(r.level) == level
                    && r.points.len() >= 3
                    && crate::electrical::inside(&r.points, piece.position)
            })
            .min_by(|a, b| a.area().total_cmp(&b.area()))
            .map(|r| r.name.clone())
            .filter(|n| !n.trim().is_empty());
        Self {
            id: piece.id,
            name: piece.name.clone(),
            catalog: piece.catalog.clone(),
            width: piece.width,
            depth: piece.depth,
            height: piece.height,
            elevation: piece.elevation,
            angle: piece.angle.rem_euclid(360.0),
            color: piece.color,
            level,
            level_name,
            room,
            brand: piece.info.brand.clone(),
            model_name: piece.info.model_name.clone(),
            price: piece.info.price.clone(),
            currency: piece.info.currency.clone(),
            url: piece.info.url.clone(),
        }
    }
}

/// The pieces of the storey on show, or of every storey with `all_levels`,
/// in the order they were placed.
#[must_use]
pub fn rows(home: &Home, all_levels: bool) -> Vec<FurnitureRow> {
    let current = home.current_level();
    home.furniture
        .iter()
        .filter(|f| all_levels || home.on_level(f.level, current))
        .map(|f| FurnitureRow::of(home, f))
        .collect()
}

/// `#rrggbb` of a color, or nothing.
#[must_use]
pub fn hex(color: Option<[u8; 3]>) -> String {
    color.map_or_else(String::new, |[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
}

/// The rows as a CSV file the way the cut list writes one: `;` between
/// fields and a decimal comma, which is what a spreadsheet set to
/// Portuguese (or most of Europe) opens straight into columns. It starts
/// with a UTF-8 byte order mark, so a spreadsheet reads accents and Cyrillic
/// names as they are rather than in its local code page. Fields with a `;`,
/// a quote or a line break are quoted, and text a spreadsheet would run as
/// a formula (`=`, `+`, `-`, `@` first) is kept as text.
#[must_use]
pub fn to_csv(rows: &[FurnitureRow]) -> String {
    let mut out = String::from(
        "\u{feff}id;nome;catalogo;largura_cm;profundidade_cm;altura_cm;elevacao_cm;angulo_graus;cor;pavimento;comodo;marca;modelo;preco;moeda;link\n",
    );
    let n = |v: f64| {
        // `+ 0.0` turns a -0 into 0: "-0" is not a length.
        let rounded = (v * 10.0).round() / 10.0 + 0.0;
        format!("{rounded}").replace('.', ",")
    };
    let opt = |v: &Option<String>| field(v.as_deref().unwrap_or_default());
    for r in rows {
        let _ = writeln!(
            out,
            "{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}",
            r.id,
            field(&r.name),
            field(&r.catalog),
            n(r.width),
            n(r.depth),
            n(r.height),
            n(r.elevation),
            n(r.angle),
            hex(r.color),
            field(&r.level_name),
            opt(&r.room),
            opt(&r.brand),
            opt(&r.model_name),
            opt(&r.price),
            opt(&r.currency),
            opt(&r.url),
        );
    }
    out
}

/// A CSV field, quoted when it holds a separator, a quote or a line break.
/// One a spreadsheet would read as a formula gets a `'` in front, which
/// spreadsheets take as "this is text".
fn field(text: &str) -> String {
    let text = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{text}")
    } else {
        text.to_owned()
    };
    if text.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Command, Document, Level, Point2, Room};

    /// A home with a room on the ground floor, a piece in it and one on an
    /// upper storey.
    fn home() -> Document {
        let mut doc = Document::default();
        let ground = doc.new_level_id();
        let upper = doc.new_level_id();
        for (id, name, elevation) in [(ground, "Térreo", 0.0), (upper, "Superior", 280.0)] {
            doc.execute(Command::insert(Level {
                id,
                name: name.into(),
                elevation,
                ..Level::default()
            }))
            .unwrap();
        }
        let room = doc.new_room_id();
        let mut sala = Room::new(
            room,
            "Sala",
            vec![
                Point2::new(0.0, 0.0),
                Point2::new(400.0, 0.0),
                Point2::new(400.0, 300.0),
                Point2::new(0.0, 300.0),
            ],
        );
        sala.level = Some(ground);
        doc.execute(Command::insert(sala)).unwrap();
        for (name, x, level) in [("Sofá; 3 lugares", 100.0, ground), ("Cama", 50.0, upper)] {
            let id = doc.new_furniture_id();
            let mut piece = Furniture {
                id,
                catalog: "sofa".into(),
                name: name.into(),
                position: Point2::new(x, 100.0),
                width: 200.0,
                depth: 90.5,
                height: 80.0,
                angle: -90.0,
                color: Some([255, 0, 16]),
                level: Some(level),
                ..Furniture::default()
            };
            piece.info.brand = Some("Tok".into());
            piece.info.price = Some("1999,90".into());
            doc.execute(Command::insert(piece)).unwrap();
        }
        doc.select_level(Some(ground));
        doc
    }

    /// The storey on show lists its own pieces, with the room they stand in;
    /// the whole home lists every storey's.
    #[test]
    fn lists_the_storey_or_the_whole_home() {
        let doc = home();
        let here = rows(doc.home(), false);
        assert_eq!(here.len(), 1);
        assert_eq!(here[0].room.as_deref(), Some("Sala"));
        assert_eq!(here[0].level_name, "Térreo");
        assert!((here[0].angle - 270.0).abs() < 1e-9, "angles read 0–360");
        let all = rows(doc.home(), true);
        assert_eq!(all.len(), 2);
        assert_eq!(all[1].level_name, "Superior");
        assert_eq!(all[1].room, None, "no room upstairs");
    }

    /// The CSV has a header, decimal commas, the color as hex and a quoted
    /// name where the name holds the separator.
    #[test]
    fn writes_a_csv_a_spreadsheet_opens() {
        let doc = home();
        let csv = to_csv(&rows(doc.home(), false));
        let mut lines = csv.lines();
        assert!(
            lines
                .next()
                .unwrap()
                .starts_with("\u{feff}id;nome;catalogo;largura_cm")
        );
        let row = lines.next().unwrap();
        assert!(
            row.contains(
                ";\"Sofá; 3 lugares\";sofa;200;90,5;80;0;270;#ff0010;Térreo;Sala;Tok;;1999,90;;"
            ),
            "{row}"
        );
        assert_eq!(lines.next(), None);
    }

    /// A name a spreadsheet would run as a formula stays text, and a
    /// rounding that lands on -0 is written as 0.
    #[test]
    fn formulas_stay_text_and_minus_zero_is_zero() {
        let doc = home();
        let mut rows = rows(doc.home(), false);
        rows[0].name = "=HYPERLINK(\"http://x\")".into();
        rows[0].brand = Some("@marca".into());
        rows[0].elevation = -0.01;
        let csv = to_csv(&rows);
        assert!(csv.contains(";\"'=HYPERLINK(\"\"http://x\"\")\";"), "{csv}");
        assert!(csv.contains(";'@marca;"), "{csv}");
        assert!(csv.contains(";80;0;270;"), "{csv}");
        assert!(!csv.contains("-0"), "{csv}");
    }
}
