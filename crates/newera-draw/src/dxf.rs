//! The plan as a DXF drawing for CAD: what the plan shows, in centimetres,
//! on named layers — walls, doors, windows, rooms,
//! dimensions, text, furniture and the electrical and plumbing projects —
//! so a drafter can freeze, recolour or plot each on its own.
//!
//! It is written as DXF R12 (AC1009): LINE, POLYLINE and TEXT entities and
//! a layer table, which every CAD program reads. R12 drawings carry no
//! unit: one drawing unit is one centimetre, and the header also writes
//! the later `$INSUNITS 5` (cm), which readers that know it honour and the
//! rest ignore. Plan `y` points down the screen and DXF `y` up, so `y` is
//! negated; text keeps its angle.

use std::fmt::Write as _;

use newera_core::{Discipline, ElementId, Home, OpeningKind, Point2};

use crate::scene::{Align, EM_TO_HEIGHT, Primitive, SceneOptions, Size, plan_scene};

/// The layers, with their color index (ACI).
pub const LAYERS: [(&str, u8); 11] = [
    ("WALLS", 7),
    ("WALLS-HATCH", 8),
    ("DOORS", 3),
    ("WINDOWS", 4),
    ("ROOMS", 2),
    ("DIMS", 5),
    ("TEXT", 7),
    ("FURNITURE", 9),
    ("ELECTRICAL", 1),
    ("PLUMBING", 140),
    ("LINES", 7),
];

/// Where a primitive of `owner` goes: the layer of what it depicts.
fn layer(home: &Home, owner: Option<ElementId>, primitive: &Primitive) -> &'static str {
    let by_discipline = |d: Option<Discipline>, fallback: &'static str| match d {
        Some(Discipline::Electrical) => "ELECTRICAL",
        Some(Discipline::Plumbing) => "PLUMBING",
        None => fallback,
    };
    match owner {
        Some(ElementId::Wall(_)) => match primitive {
            Primitive::Line {
                closed: false,
                points,
                ..
            } if points.len() == 2 => "WALLS-HATCH",
            _ => "WALLS",
        },
        Some(ElementId::Room(_)) => "ROOMS",
        Some(ElementId::Dimension(id)) => {
            by_discipline(home.dimension(id).and_then(|d| d.discipline), "DIMS")
        }
        Some(ElementId::Label(id)) => {
            by_discipline(home.label(id).and_then(|l| l.discipline), "TEXT")
        }
        Some(ElementId::Polyline(id)) => {
            by_discipline(home.polyline(id).and_then(|p| p.discipline), "LINES")
        }
        Some(ElementId::Furniture(id)) => match home.find_piece(id) {
            Some(piece) => match piece.opening.as_ref().map(|o| o.kind) {
                Some(OpeningKind::Window) => "WINDOWS",
                Some(OpeningKind::Door | OpeningKind::Passage) => "DOORS",
                None => by_discipline(piece.discipline, "FURNITURE"),
            },
            None => "FURNITURE",
        },
        _ => match primitive {
            Primitive::Text { .. } => "TEXT",
            _ => "LINES",
        },
    }
}

/// A number as DXF takes it: at most four decimals, no trailing zeros.
fn num(value: f64) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// Text for a DXF R12 string: ASCII as is, anything else as `\U+XXXX`.
fn ascii(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii() && !c.is_ascii_control() {
            out.push(c);
        } else if u32::from(c) > 0xFFFF {
            // `\U+` takes four hex digits: no emoji or rare ideograms in R12.
            out.push('?');
        } else if !c.is_control() {
            let _ = write!(out, "\\U+{:04X}", u32::from(c));
        }
    }
    out
}

/// Whether every coordinate of a primitive is a number a DXF can hold
/// (a degenerate piece can leave a NaN or an infinity in its symbol).
fn finite(primitive: &Primitive) -> bool {
    match primitive {
        Primitive::Line { points, .. } | Primitive::Fill { points, .. } => {
            points.iter().all(|p| p.x.is_finite() && p.y.is_finite())
        }
        Primitive::Text {
            position, angle, ..
        } => position.x.is_finite() && position.y.is_finite() && angle.is_finite(),
        Primitive::Image { .. } => true,
    }
}

/// Group code and value pairs, one per line each.
struct Writer(String);

impl Writer {
    /// One group: its code and value.
    fn pair(&mut self, code: u16, value: &str) {
        let _ = write!(self.0, "{code:>3}\n{value}\n");
    }

    /// A point's x and y (and z 0) under codes `base`, `base + 10`, `base + 20`.
    fn point(&mut self, base: u16, p: Point2) {
        self.pair(base, &num(p.x));
        self.pair(base + 10, &num(-p.y));
        self.pair(base + 20, "0");
    }

    /// A LINE, or a POLYLINE with its VERTEX list.
    fn polyline(&mut self, layer: &str, points: &[Point2], closed: bool) {
        match points {
            [] | [_] => {}
            [a, b] if !closed => {
                self.pair(0, "LINE");
                self.pair(8, layer);
                self.point(10, *a);
                self.point(11, *b);
            }
            _ => {
                self.pair(0, "POLYLINE");
                self.pair(8, layer);
                self.pair(66, "1");
                self.point(10, Point2::new(0.0, 0.0));
                self.pair(70, if closed { "1" } else { "0" });
                for p in points {
                    self.pair(0, "VERTEX");
                    self.pair(8, layer);
                    self.point(10, *p);
                }
                self.pair(0, "SEQEND");
                self.pair(8, layer);
            }
        }
    }

    /// A TEXT, one per line of `text`, aligned as the plan aligns it.
    fn text(&mut self, layer: &str, text: &str, at: Point2, height: f64, angle: f64, align: Align) {
        let lines: Vec<&str> = text.lines().collect();
        #[allow(clippy::cast_precision_loss)]
        let count = lines.len() as f64;
        let (sin, cos) = angle.to_radians().sin_cos();
        let horizontal = match align.horizontal() {
            h if h < 0.25 => "0",
            h if h > 0.75 => "2",
            _ => "1",
        };
        // Baseline: the last line sits on the anchor; centred: the block
        // is centred on it.
        let vertical = if align.is_baseline() { "0" } else { "2" };
        for (i, line) in lines.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let k = i as f64;
            let down = if align.is_baseline() {
                (k - (count - 1.0)) * height * 1.4
            } else {
                (k - (count - 1.0) / 2.0) * height * 1.4
            };
            // Down the plan is +y; turned with the text.
            let p = Point2::new(at.x - sin * down, at.y + cos * down);
            self.pair(0, "TEXT");
            self.pair(8, layer);
            self.point(10, p);
            self.pair(40, &num(height));
            self.pair(1, &ascii(line));
            self.pair(50, &num(-angle));
            self.pair(72, horizontal);
            self.point(11, p);
            self.pair(73, vertical);
        }
    }
}

/// The plan of `home` (the storey to draw: a level view) as a DXF file.
#[must_use]
pub fn to_dxf(home: &Home, options: &SceneOptions) -> String {
    // Symbols, not pictures: a top view would leave its piece out.
    let options = SceneOptions {
        piece_images: None,
        ..options.clone()
    };
    let scene = plan_scene(home, &options);
    let (min, max) = scene
        .bounds()
        .unwrap_or((Point2::new(0.0, 0.0), Point2::new(1.0, 1.0)));
    let mut w = Writer(String::new());
    w.pair(0, "SECTION");
    w.pair(2, "HEADER");
    w.pair(9, "$ACADVER");
    w.pair(1, "AC1009");
    w.pair(9, "$INSUNITS");
    w.pair(70, "5");
    w.pair(9, "$MEASUREMENT");
    w.pair(70, "1");
    w.pair(9, "$EXTMIN");
    w.point(10, Point2::new(min.x, max.y));
    w.pair(9, "$EXTMAX");
    w.point(10, Point2::new(max.x, min.y));
    w.pair(0, "ENDSEC");
    w.pair(0, "SECTION");
    w.pair(2, "TABLES");
    w.pair(0, "TABLE");
    w.pair(2, "LTYPE");
    w.pair(70, "1");
    w.pair(0, "LTYPE");
    w.pair(2, "CONTINUOUS");
    w.pair(70, "0");
    w.pair(3, "Solid line");
    w.pair(72, "65");
    w.pair(73, "0");
    w.pair(40, "0");
    w.pair(0, "ENDTAB");
    w.pair(0, "TABLE");
    w.pair(2, "LAYER");
    w.pair(70, &LAYERS.len().to_string());
    for (name, color) in LAYERS {
        w.pair(0, "LAYER");
        w.pair(2, name);
        w.pair(70, "0");
        w.pair(62, &color.to_string());
        w.pair(6, "CONTINUOUS");
    }
    w.pair(0, "ENDTAB");
    w.pair(0, "ENDSEC");
    w.pair(0, "SECTION");
    w.pair(2, "ENTITIES");
    for item in scene.items.iter().filter(|item| finite(&item.primitive)) {
        let layer = layer(home, item.owner, &item.primitive);
        match &item.primitive {
            Primitive::Line { points, closed, .. } => w.polyline(layer, points, *closed),
            // Rooms are outlined by their own line; a fill of anything else
            // (a symbol's solid part) is its outline in a drawing.
            Primitive::Fill { points, .. } if layer != "ROOMS" && layer != "WALLS" => {
                w.polyline(layer, points, true);
            }
            Primitive::Text {
                text,
                position,
                size,
                angle,
                align,
                ..
            } => {
                let height = match size {
                    Size::Cm(h) => h / EM_TO_HEIGHT * 0.75,
                    Size::Px(px) => f64::from(*px),
                };
                w.text(layer, text, *position, height, *angle, *align);
            }
            Primitive::Fill { .. } | Primitive::Image { .. } => {}
        }
    }
    w.pair(0, "ENDSEC");
    w.pair(0, "EOF");
    w.0
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use newera_core::{Command, Dimension, Document, Label, Room, Wall};

    use super::*;

    /// The group pairs of a DXF, checked: every code a number, every value
    /// line present.
    fn pairs(dxf: &str) -> Vec<(u16, String)> {
        let lines: Vec<&str> = dxf.lines().collect();
        assert_eq!(lines.len() % 2, 0, "codes and values come in pairs");
        lines
            .chunks(2)
            .map(|c| (c[0].trim().parse().expect("a group code"), c[1].to_owned()))
            .collect()
    }

    /// Entities by layer, with their kinds, from the ENTITIES section,
    /// checking the sections are closed and the file ends with EOF.
    fn entities(dxf: &str) -> HashMap<String, Vec<String>> {
        let pairs = pairs(dxf);
        assert_eq!(pairs.last().unwrap(), &(0, "EOF".to_owned()));
        let opened = pairs.iter().filter(|p| p.1 == "SECTION").count();
        let closed = pairs.iter().filter(|p| p.1 == "ENDSEC").count();
        assert_eq!((opened, closed), (3, 3));
        let start = pairs
            .windows(2)
            .position(|w| w[0].1 == "SECTION" && w[1].1 == "ENTITIES")
            .unwrap();
        let mut out: HashMap<String, Vec<String>> = HashMap::new();
        let mut kind = String::new();
        for (code, value) in &pairs[start + 2..] {
            match code {
                0 => kind.clone_from(value),
                8 => out.entry(value.clone()).or_default().push(kind.clone()),
                10 | 20 | 11 | 21 | 40 | 50 => {
                    value.parse::<f64>().expect("a coordinate");
                }
                _ => {}
            }
        }
        out
    }

    /// A room with walls, a door, a window, a sofa, an outlet, a dimension
    /// and a label: each lands on its own layer, in centimetres, with the
    /// room's name as text and `y` turned up; furniture as its symbol even
    /// when the plan shows top views.
    #[test]
    fn the_plan_lands_on_named_layers() {
        let mut doc = Document::default();
        let mut commands = Vec::new();
        let corners = [(0.0, 0.0), (500.0, 0.0), (500.0, 400.0), (0.0, 400.0)];
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let wall = Wall::new(
                doc.new_wall_id(),
                Point2::new(a.0, a.1),
                Point2::new(b.0, b.1),
            );
            commands.push(Command::insert(wall));
        }
        let room = Room::new(
            doc.new_room_id(),
            "Sala de estar",
            corners.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
        );
        commands.push(Command::insert(room));
        for (cat, at) in [
            ("door", (250.0, 0.0)),
            ("window", (500.0, 200.0)),
            ("sofa-2", (250.0, 300.0)),
            ("outlet-low", (100.0, 395.0)),
        ] {
            let piece = newera_catalog::find(cat)
                .unwrap_or_else(|| panic!("{cat}"))
                .instantiate(doc.new_furniture_id(), Point2::new(at.0, at.1));
            commands.push(Command::insert(piece));
        }
        commands.push(Command::insert(Dimension {
            id: doc.new_dimension_id(),
            start: Point2::new(0.0, 0.0),
            end: Point2::new(500.0, 0.0),
            offset: 60.0,
            ..Dimension::default()
        }));
        commands.push(Command::insert(Label {
            id: doc.new_label_id(),
            text: "Norte".into(),
            position: Point2::new(250.0, -120.0),
            ..Label::default()
        }));
        doc.execute(Command::Batch { commands }).unwrap();
        // Top views on, as the editor and MCP draw the plan: the DXF still
        // gets each piece's symbol.
        let options = SceneOptions {
            piece_images: Some(crate::PieceImages(std::sync::Arc::new(|_| {
                Some("top.png".to_owned())
            }))),
            ..SceneOptions::default()
        };
        let dxf = to_dxf(doc.home(), &options);
        assert!(dxf.contains("$INSUNITS\n 70\n5\n"), "units are centimetres");
        let layers = entities(&dxf);
        for name in [
            "WALLS",
            "DOORS",
            "WINDOWS",
            "ROOMS",
            "DIMS",
            "TEXT",
            "FURNITURE",
            "ELECTRICAL",
        ] {
            assert!(layers.contains_key(name), "{name}: {:?}", layers.keys());
        }
        assert!(layers["WALLS"].iter().any(|k| k == "POLYLINE"));
        assert!(layers["ROOMS"].iter().any(|k| k == "TEXT"));
        assert!(layers["DIMS"].iter().any(|k| k == "TEXT"));
        assert!(layers["TEXT"].iter().any(|k| k == "TEXT"));
        // Every layer an entity uses is in the table.
        for name in layers.keys() {
            assert!(LAYERS.iter().any(|(n, _)| n == name), "{name}");
        }
        // The room's name, accent escaped, and the label above the plan
        // (plan y −120) at DXF y +120.
        assert!(dxf.contains("\n  1\nSala de estar\n"));
        let pairs = pairs(&dxf);
        let norte = pairs.iter().position(|p| p.1 == "Norte").unwrap();
        let y = pairs[..norte]
            .iter()
            .rev()
            .find(|p| p.0 == 20)
            .map(|p| p.1.parse::<f64>().unwrap())
            .unwrap();
        assert!(y > 100.0, "{y}");
        assert_eq!(ascii("Cozinha é"), "Cozinha \\U+00E9");
        assert_eq!(ascii("Sala 🏠"), "Sala ?", "four hex digits at most");
        let nan = Primitive::Line {
            points: vec![Point2::new(f64::NAN, 0.0), Point2::new(1.0, 1.0)],
            closed: false,
            color: crate::scene::Color::rgb(0, 0, 0),
            width: Size::Px(1.0),
        };
        assert!(!finite(&nan), "skipped, not written as NaN");
    }
}
