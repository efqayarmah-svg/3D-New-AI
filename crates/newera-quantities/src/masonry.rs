//! Masonry: the bricks or blocks the walls take, their mortar and the
//! lintels over the openings.
//!
//! Every wall of brick or block is counted along its centerline, as high as
//! it stands (a sloping wall by its mean height), less the doors, windows
//! and doorways in it. A wall with no construction set is taken as ceramic
//! brick as thick as its core, its plaster set aside. The units are the
//! wall's area over each unit's face with its joint; the mortar fills the
//! joints through the wall's core, bought in bags of ready mortar or mixed
//! from cement and sand. Over every opening goes a lintel, and under every
//! window a sill beam, running past it on both sides. Walls of drywall,
//! concrete, glass or wood are not laid; their area is given apart.

use newera_core::{FurnitureId, Home, WallFamily, WallId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::concrete::Mix;
use crate::wallpaper::EstimateError;

/// A brick or block, cm: as long and high as its face, as thick as the
/// wall's core.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Unit {
    /// The wall construction it builds (`newera_core::WALL_TYPES` id).
    pub id: &'static str,
    pub length: f64,
    pub height: f64,
    pub thickness: f64,
}

/// The units of the masonry constructions: Brazilian ceramic bricks (9, 14
/// and 19 cm) and concrete blocks (14 and 19 cm).
pub const UNITS: [Unit; 5] = [
    Unit {
        id: "tijolo-9",
        length: 19.0,
        height: 19.0,
        thickness: 9.0,
    },
    Unit {
        id: "tijolo-14",
        length: 29.0,
        height: 19.0,
        thickness: 14.0,
    },
    Unit {
        id: "tijolo-19",
        length: 29.0,
        height: 19.0,
        thickness: 19.0,
    },
    Unit {
        id: "bloco-concreto-14",
        length: 39.0,
        height: 19.0,
        thickness: 14.0,
    },
    Unit {
        id: "bloco-concreto-19",
        length: 39.0,
        height: 19.0,
        thickness: 19.0,
    },
];

/// The masonry and its mortar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Masonry {
    /// Joint, cm.
    pub joint: f64,
    /// Plaster on both sides together, cm: a wall with no construction set
    /// is brick as thick as the rest.
    pub plaster: f64,
    /// Units broken or cut, %.
    pub loss: f64,
    pub mix: Mix,
    /// A bag of ready mortar, kg.
    pub bag_kg: f64,
    /// Parts of sand to one of cement, by volume.
    pub sand_parts: f64,
    /// A bag of cement, kg.
    pub cement_kg: f64,
    /// Lintels and sill beams run past the opening on each side, cm.
    pub bearing: f64,
}

impl Default for Masonry {
    /// 1 cm joints, 5 cm of plaster, 5 % lost; ready mortar in 20 kg bags
    /// or 1:6 cement and sand with 25 kg cement bags; lintels 30 cm past
    /// each side.
    fn default() -> Self {
        Self {
            joint: 1.0,
            plaster: 5.0,
            loss: 5.0,
            mix: Mix::Bagged,
            bag_kg: 20.0,
            sand_parts: 6.0,
            cement_kg: 25.0,
            bearing: 30.0,
        }
    }
}

impl Masonry {
    /// The masonry where `home` is: cement in 50 kg bags in Brazil.
    pub fn local(home: &Home) -> Self {
        if crate::faces::in_brazil(home) {
            Self {
                cement_kg: 50.0,
                ..Self::default()
            }
        } else {
            Self::default()
        }
    }
}

/// One wall laid.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WallCount {
    pub wall: WallId,
    pub unit: Unit,
    /// The unit was chosen by the wall's thickness, the wall having no
    /// construction set.
    pub guessed: bool,
    /// Along the centerline, m; mean height, cm.
    pub length: f64,
    pub height: f64,
    /// m²: the wall, its openings, what is laid.
    pub gross: f64,
    pub openings: f64,
    pub area: f64,
    /// Units, the loss included.
    pub units: usize,
    /// Mortar, m³.
    pub mortar: f64,
}

/// A lintel or a sill beam.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Lintel {
    pub opening: FurnitureId,
    pub wall: WallId,
    /// Under a window rather than over an opening.
    pub sill: bool,
    /// cm.
    pub length: f64,
}

/// The masonry of the home.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MasonryEstimate {
    pub spec: Masonry,
    pub walls: Vec<WallCount>,
    /// By unit: `(unit, m², units)`.
    pub by_unit: Vec<(Unit, f64, usize)>,
    /// Mortar, m³ with the loss; ready mortar kg and bags; on site cement kg
    /// and bags and sand m³.
    pub mortar: f64,
    pub mortar_kg: f64,
    pub bags: usize,
    pub cement_kg: f64,
    pub cement_bags: usize,
    pub sand: f64,
    pub lintels: Vec<Lintel>,
    /// Lintels and sill beams, m.
    pub lintel_length: f64,
    /// Walls not laid, by construction family: `(family, m²)`.
    pub other: Vec<(&'static str, f64)>,
}

/// Ready mortar, kg a m³.
const MORTAR_KG: f64 = 1700.0;
/// Dry volume of a mortar for each m³ laid.
const DRY: f64 = 1.33;
/// Cement, kg a m³ of its loose volume.
const CEMENT: f64 = 1440.0;

/// The brick a wall with no construction set is taken for, by its core.
fn by_thickness(thickness: f64, plaster: f64) -> Unit {
    let core = thickness - plaster;
    let brick = |id| {
        UNITS
            .iter()
            .copied()
            .find(|u| u.id == id)
            .unwrap_or(UNITS[0])
    };
    if core <= 11.5 {
        brick("tijolo-9")
    } else if core <= 16.5 {
        brick("tijolo-14")
    } else {
        brick("tijolo-19")
    }
}

/// Counts the masonry of every wall of the home.
pub fn masonry(home: &Home, spec: &Masonry) -> Result<MasonryEstimate, EstimateError> {
    if !(0.0..=3.0).contains(&spec.joint)
        || !(0.0..=10.0).contains(&spec.plaster)
        || !(0.0..=50.0).contains(&spec.loss)
        || !(1.0..=100.0).contains(&spec.bag_kg)
        || !(1.0..=10.0).contains(&spec.sand_parts)
        || !(1.0..=100.0).contains(&spec.cement_kg)
        || !(0.0..=100.0).contains(&spec.bearing)
    {
        return Err(EstimateError::Spec(
            "joint must be 0 to 3 cm, plaster 0 to 10, loss 0 to 50 %, bags 1 to 100 kg, sand_parts 1 to 10, bearing 0 to 100 cm",
        ));
    }
    let mut walls = Vec::new();
    let mut lintels = Vec::new();
    let mut other: Vec<(&'static str, f64)> = Vec::new();
    for w in &home.walls {
        if w.is_arc() {
            continue;
        }
        let length = w.start.distance(w.end);
        if length < 1.0 {
            continue;
        }
        let height = f64::midpoint(w.height, w.height_at_end.unwrap_or(w.height));
        let construction = w.wall_type.as_deref().and_then(newera_core::wall_type);
        let (unit, guessed) = match construction {
            Some(t) if t.family == WallFamily::Masonry => (
                UNITS
                    .iter()
                    .copied()
                    .find(|u| u.id == t.id)
                    .unwrap_or_else(|| by_thickness(t.thickness, spec.plaster)),
                false,
            ),
            Some(t) => {
                let family = match t.family {
                    WallFamily::Drywall => "drywall",
                    WallFamily::Concrete => "concrete",
                    WallFamily::Glass => "glass",
                    WallFamily::Wood => "wood",
                    WallFamily::Masonry => "masonry",
                };
                let area = length * height / 10_000.0;
                match other.iter_mut().find(|o| o.0 == family) {
                    Some(o) => o.1 += area,
                    None => other.push((family, area)),
                }
                continue;
            }
            None => (by_thickness(w.thickness, spec.plaster), true),
        };
        // The doors, windows and doorways in it.
        let u = (
            (w.end.x - w.start.x) / length,
            (w.end.y - w.start.y) / length,
        );
        let mut openings = 0.0;
        for top in &home.furniture {
            for piece in top.visible_leaves() {
                let Some(opening) = &piece.opening else {
                    continue;
                };
                if home.resolve_level(piece.level) != home.resolve_level(w.level) {
                    continue;
                }
                let (dx, dy) = (piece.position.x - w.start.x, piece.position.y - w.start.y);
                let along = dx * u.0 + dy * u.1;
                let across = -dx * u.1 + dy * u.0;
                if across.abs() > w.thickness / 2.0 + 2.0 || !(-1.0..=length + 1.0).contains(&along)
                {
                    continue;
                }
                let (z0, z1) = piece.height_range();
                let z1 = z1.min(height);
                let (a0, a1) = (
                    (along - piece.width / 2.0).max(0.0),
                    (along + piece.width / 2.0).min(length),
                );
                if z1 > z0 && a1 > a0 {
                    openings += (a1 - a0) * (z1 - z0.max(0.0));
                }
                let span = piece.width + 2.0 * spec.bearing;
                lintels.push(Lintel {
                    opening: piece.id,
                    wall: w.id,
                    sill: false,
                    length: span,
                });
                if opening.kind == newera_core::OpeningKind::Window && z0 > 1.0 {
                    lintels.push(Lintel {
                        opening: piece.id,
                        wall: w.id,
                        sill: true,
                        length: span,
                    });
                }
            }
        }
        let gross = length * height;
        let area = (gross - openings).max(0.0);
        let face = (unit.length + spec.joint) * (unit.height + spec.joint);
        let per_cm2 = 1.0 / face;
        let units = (area * per_cm2 * (1.0 + spec.loss / 100.0) - 1e-9)
            .ceil()
            .max(0.0) as usize;
        // The joints' share of the face, through the core.
        let joints = 1.0 - unit.length * unit.height / face;
        let mortar = area * joints * unit.thickness / 1e6;
        walls.push(WallCount {
            wall: w.id,
            unit,
            guessed,
            length: round2(length / 100.0),
            height: round2(height),
            gross: round2(gross / 10_000.0),
            openings: round2(openings / 10_000.0),
            area: round2(area / 10_000.0),
            units,
            mortar: round3(mortar),
        });
    }
    let mut by_unit: Vec<(Unit, f64, usize)> = Vec::new();
    for w in &walls {
        match by_unit.iter_mut().find(|b| b.0.id == w.unit.id) {
            Some(b) => {
                b.1 = round2(b.1 + w.area);
                b.2 += w.units;
            }
            None => by_unit.push((w.unit, w.area, w.units)),
        }
    }
    let loss = 1.0 + spec.loss / 100.0;
    let mortar: f64 = walls.iter().map(|w| w.mortar).sum::<f64>() * loss;
    let mortar_kg = mortar * MORTAR_KG;
    let dry = mortar * DRY;
    let cement_kg = dry / (1.0 + spec.sand_parts) * CEMENT;
    let up = |v: f64| (v - 1e-9).ceil().max(0.0) as usize;
    for o in &mut other {
        o.1 = round2(o.1);
    }
    Ok(MasonryEstimate {
        spec: spec.clone(),
        by_unit,
        mortar: round3(mortar),
        mortar_kg: mortar_kg.ceil(),
        bags: up(mortar_kg / spec.bag_kg),
        cement_kg: cement_kg.ceil(),
        cement_bags: up(cement_kg / spec.cement_kg),
        sand: round2(dry * spec.sand_parts / (1.0 + spec.sand_parts)),
        lintel_length: round2(lintels.iter().map(|l| l.length).sum::<f64>() / 100.0),
        lintels,
        other,
        walls,
    })
}

/// Rounded to the hundredth.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Rounded to the thousandth.
fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the figures compared are exact by construction
mod tests {
    use super::*;
    use newera_core::{Furniture, Opening, OpeningKind, Point2, Wall};

    /// A 400 cm wall, 270 cm high, 14 cm thick, of `kind`.
    fn wall(kind: Option<&str>) -> Home {
        let mut home = Home::default();
        let mut w = Wall::new(WallId(1), Point2::new(0.0, 0.0), Point2::new(400.0, 0.0));
        w.thickness = 14.0;
        w.height = 270.0;
        w.wall_type = kind.map(str::to_owned);
        home.walls.push(w);
        home
    }

    #[test]
    fn a_brick_wall_its_units_and_mortar() {
        let est = masonry(&wall(Some("tijolo-9")), &Masonry::default()).unwrap();
        let w = &est.walls[0];
        assert_eq!((w.unit.id, w.guessed), ("tijolo-9", false));
        assert_eq!((w.gross, w.area), (10.8, 10.8));
        // 25 bricks a m² (20 × 20 cm with the joint), 5 % more: 283.5 → 284.
        assert_eq!(w.units, 284);
        // Joints: 1 − 361/400 of the face, through 9 cm: 0.0948 m³.
        assert_eq!(w.mortar, 0.095);
        assert_eq!(est.by_unit[0].2, 284);
    }

    #[test]
    fn openings_come_off_and_get_lintels_and_sills() {
        let mut home = wall(Some("bloco-concreto-14"));
        let opening = |id: u64, kind, x: f64, w: f64, z: [f64; 2]| Furniture {
            id: FurnitureId(id),
            catalog: "window".into(),
            position: Point2::new(x, 0.0),
            width: w,
            depth: 14.0,
            elevation: z[0],
            height: z[1] - z[0],
            opening: Some(Opening {
                kind,
                ..Opening::default()
            }),
            ..Furniture::default()
        };
        home.furniture
            .push(opening(20, OpeningKind::Door, 80.0, 80.0, [0.0, 210.0]));
        home.furniture.push(opening(
            21,
            OpeningKind::Window,
            280.0,
            120.0,
            [100.0, 210.0],
        ));
        let est = masonry(&home, &Masonry::default()).unwrap();
        let w = &est.walls[0];
        // 80 × 210 and 120 × 110.
        assert_eq!((w.openings, w.area), (3.0, 7.8));
        // 40 × 20 cm a block: 12.5 a m², 97.5 × 1.05 → 103.
        assert_eq!(w.units, 103);
        // A lintel over each, a sill under the window, 30 cm past each side.
        assert_eq!(est.lintels.len(), 3);
        assert_eq!(est.lintel_length, (140.0 + 180.0 + 180.0) / 100.0);
    }

    #[test]
    fn an_untyped_wall_is_brick_by_its_core_and_drywall_is_set_apart() {
        // 14 cm less 5 of plaster: a 9 cm brick.
        let est = masonry(&wall(None), &Masonry::default()).unwrap();
        assert_eq!(
            (est.walls[0].unit.id, est.walls[0].guessed),
            ("tijolo-9", true)
        );
        let mut home = wall(None);
        home.walls[0].thickness = 24.0;
        let est = masonry(&home, &Masonry::default()).unwrap();
        assert_eq!(est.walls[0].unit.id, "tijolo-19");
        let est = masonry(&wall(Some("drywall-95")), &Masonry::default()).unwrap();
        assert!(est.walls.is_empty());
        assert_eq!(est.other, [("drywall", 10.8)]);
        let spec = Masonry {
            joint: 9.0,
            ..Masonry::default()
        };
        assert!(masonry(&wall(None), &spec).is_err());
    }
}
