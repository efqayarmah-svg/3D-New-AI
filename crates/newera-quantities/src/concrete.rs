//! Screed and concrete: the floor bed of the rooms, and the concrete of the
//! slabs and the structure.
//!
//! A screed is laid over each room's floor inside its walls, less a stair's
//! void, so thick: from bags of ready mix by their consumption, or mixed on
//! site from cement and sand by volume, the dry volume a third more than the
//! wet one. A separating film goes under it, turned up the walls, an edge
//! strip round it, and a mesh in it when asked.
//!
//! Concrete is counted from what the plan holds: each storey's floor slab
//! as thick as the storey says, under its rooms and their walls, less
//! stair voids;
//! the columns and footings drawn; beams when asked (the catalog's beam is a
//! timber rafter as often as a concrete beam). The volume goes with the
//! materials to mix it on site for a common structural concrete and a
//! typical weight of steel for each kind of element.

use geo::{Area, BooleanOps, MultiPolygon};
use newera_core::{Home, LevelId, RoomId, floor_shapes, to_polygon};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::wallpaper::EstimateError;

/// How the screed is mixed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mix {
    /// Bags of ready dry mix.
    #[default]
    Bagged,
    /// Cement and sand mixed on site.
    Site,
}

/// The screed and what goes with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Screed {
    /// Thickness, cm.
    pub thickness: f64,
    pub mix: Mix,
    /// Ready mix a m² takes for every cm of thickness, kg.
    pub kg_per_cm: f64,
    /// A bag of ready mix, kg.
    pub bag_kg: f64,
    /// Parts of sand to one of cement, by volume.
    pub sand_parts: f64,
    /// A bag of cement, kg.
    pub cement_kg: f64,
    /// A reinforcing mesh in it.
    pub mesh: bool,
    /// Lost in mixing and laying, %.
    pub loss: f64,
}

impl Default for Screed {
    /// 5 cm of ready mix at 20 kg a m² a cm in 25 kg bags, or 1:3 cement
    /// and sand with 25 kg of cement a bag; no mesh; 5 % lost.
    fn default() -> Self {
        Self {
            thickness: 5.0,
            mix: Mix::Bagged,
            kg_per_cm: 20.0,
            bag_kg: 25.0,
            sand_parts: 3.0,
            cement_kg: 25.0,
            mesh: false,
            loss: 5.0,
        }
    }
}

impl Screed {
    /// The screed where `home` is: cement in 50 kg bags in Brazil.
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

/// One room's screed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RoomScreed {
    pub room: RoomId,
    /// m².
    pub area: f64,
    /// Round the room, m: the edge strip.
    pub perimeter: f64,
}

/// The screed for every room asked.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScreedEstimate {
    pub spec: Screed,
    pub rooms: Vec<RoomScreed>,
    pub area: f64,
    /// m³, the loss included.
    pub volume: f64,
    /// Ready mix: kg and bags.
    pub mix_kg: f64,
    pub bags: usize,
    /// On site: cement kg and bags, sand m³.
    pub cement_kg: f64,
    pub cement_bags: usize,
    pub sand: f64,
    /// Separating film under it, turned 10 cm up the walls, m².
    pub film: f64,
    /// Edge strip round every room, m.
    pub edge_strip: f64,
    /// Mesh, m², with 10 % for laps; 0 without.
    pub mesh: f64,
}

/// Dry volume of a mortar for each m³ laid.
const DRY: f64 = 1.33;
/// Cement, kg a m³ of its loose volume.
const CEMENT: f64 = 1440.0;

/// Counts the screed of `rooms`.
pub fn screed(
    home: &Home,
    rooms: &[RoomId],
    spec: &Screed,
) -> Result<ScreedEstimate, EstimateError> {
    if !(1.0..=20.0).contains(&spec.thickness)
        || !(5.0..=40.0).contains(&spec.kg_per_cm)
        || !(1.0..=100.0).contains(&spec.bag_kg)
        || !(1.0..=8.0).contains(&spec.sand_parts)
        || !(1.0..=100.0).contains(&spec.cement_kg)
        || !(0.0..=50.0).contains(&spec.loss)
    {
        return Err(EstimateError::Spec(
            "thickness must be 1 to 20 cm, kg_per_cm 5 to 40, bags 1 to 100 kg, sand_parts 1 to 8, loss 0 to 50 %",
        ));
    }
    let mut out: Vec<RoomScreed> = Vec::new();
    for id in rooms {
        if out.iter().any(|r| r.room == *id) {
            continue;
        }
        let room = home
            .rooms
            .iter()
            .find(|r| r.id == *id)
            .ok_or(EstimateError::NoRoom(*id))?;
        let mut floor = MultiPolygon::new(crate::faces::inner_outline(home, room));
        for void in newera_core::stair_holes(home, home.resolve_level(room.level)) {
            floor = floor.difference(&to_polygon(&void));
        }
        let perimeter: f64 = floor
            .iter()
            .flat_map(|p| std::iter::once(p.exterior()).chain(p.interiors()))
            .flat_map(geo::LineString::lines)
            .map(|l| (l.end.x - l.start.x).hypot(l.end.y - l.start.y))
            .sum();
        out.push(RoomScreed {
            room: room.id,
            area: round2(floor.unsigned_area() / 10_000.0),
            perimeter: round2(perimeter / 100.0),
        });
    }
    let area: f64 = out.iter().map(|r| r.area).sum();
    let perimeter: f64 = out.iter().map(|r| r.perimeter).sum();
    let loss = 1.0 + spec.loss / 100.0;
    let volume = area * spec.thickness / 100.0 * loss;
    let mix_kg = area * spec.thickness * spec.kg_per_cm * loss;
    let dry = volume * DRY;
    let cement_kg = dry / (1.0 + spec.sand_parts) * CEMENT;
    let sand = dry * spec.sand_parts / (1.0 + spec.sand_parts);
    let up = |v: f64| (v - 1e-9).ceil().max(0.0) as usize;
    Ok(ScreedEstimate {
        spec: spec.clone(),
        area: round2(area),
        volume: round3(volume),
        mix_kg: mix_kg.ceil(),
        bags: up(mix_kg / spec.bag_kg),
        cement_kg: cement_kg.ceil(),
        cement_bags: up(cement_kg / spec.cement_kg),
        sand: round2(sand),
        film: round2(area * 1.1 + perimeter * 0.1),
        edge_strip: round2(perimeter),
        mesh: if spec.mesh { round2(area * 1.1) } else { 0.0 },
        rooms: out,
    })
}

/// Concrete and what is in it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Concrete {
    /// Each storey's floor slab.
    pub slabs: bool,
    /// The columns and footings drawn.
    pub structure: bool,
    /// The beams drawn, when they are concrete.
    pub beams: bool,
    /// Lost in pouring, %.
    pub loss: f64,
    /// A bag of cement, kg.
    pub cement_kg: f64,
}

impl Default for Concrete {
    /// Slabs, columns and footings, not beams; 5 % lost; 25 kg cement bags.
    fn default() -> Self {
        Self {
            slabs: true,
            structure: true,
            beams: false,
            loss: 5.0,
            cement_kg: 25.0,
        }
    }
}

impl Concrete {
    /// The concrete where `home` is: cement in 50 kg bags in Brazil.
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

/// What a part of the concrete is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Element {
    Slab,
    Column,
    Beam,
    Footing,
}

impl Element {
    /// Steel a m³ of it usually takes, kg.
    pub fn steel(self) -> f64 {
        match self {
            Self::Slab => 80.0,
            Self::Column => 150.0,
            Self::Beam => 130.0,
            Self::Footing => 70.0,
        }
    }
}

/// One part of the concrete.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pour {
    pub element: Element,
    /// The storey of a slab.
    pub level: Option<LevelId>,
    /// How many: slabs one a storey, the pieces drawn.
    pub count: usize,
    /// m³, without the loss.
    pub volume: f64,
}

/// The concrete of the home.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConcreteEstimate {
    pub spec: Concrete,
    pub pours: Vec<Pour>,
    /// m³, the loss included.
    pub volume: f64,
    /// To mix it on site (1:2:3, about `25 MPa`): cement kg and bags, sand and
    /// gravel m³, water l.
    pub cement_kg: f64,
    pub cement_bags: usize,
    pub sand: f64,
    pub gravel: f64,
    pub water: f64,
    /// Steel, kg, by the usual weight for each element.
    pub steel: f64,
}

/// A m³ of 1:2:3 concrete: cement kg, sand and gravel m³, water l.
const PER_M3: (f64, f64, f64, f64) = (350.0, 0.5, 0.7, 180.0);

/// Counts the concrete of the home.
pub fn concrete(home: &Home, spec: &Concrete) -> Result<ConcreteEstimate, EstimateError> {
    if !(0.0..=50.0).contains(&spec.loss) || !(1.0..=100.0).contains(&spec.cement_kg) {
        return Err(EstimateError::Spec(
            "loss must be 0 to 50 % and cement_kg 1 to 100",
        ));
    }
    let mut pours = Vec::new();
    if spec.slabs {
        // A home with no storeys drawn is one, of the usual slab.
        let single = [(None, newera_core::Level::DEFAULT_FLOOR_THICKNESS)];
        let storeys: Vec<(Option<LevelId>, f64)> = if home.levels.is_empty() {
            single.to_vec()
        } else {
            home.sorted_levels()
                .into_iter()
                .filter(|l| !l.is_reference())
                .map(|l| (Some(l.id), l.floor_thickness))
                .collect()
        };
        for (level, thickness) in storeys {
            if thickness <= 0.0 {
                continue;
            }
            let shapes = floor_shapes(home, level);
            let area: f64 = shapes
                .iter()
                .flat_map(|f| &f.triangles)
                .map(|t| {
                    ((t[1].x - t[0].x) * (t[2].y - t[0].y) - (t[2].x - t[0].x) * (t[1].y - t[0].y))
                        .abs()
                        / 2.0
                })
                .sum();
            if area > 0.0 {
                pours.push(Pour {
                    element: Element::Slab,
                    level,
                    count: 1,
                    volume: round3(area * thickness / 1e6),
                });
            }
        }
    }
    let mut add = |element: Element, volume: f64| match pours
        .iter_mut()
        .find(|p| p.element == element && p.level.is_none())
    {
        Some(p) => {
            p.count += 1;
            p.volume = round3(p.volume + volume);
        }
        None => pours.push(Pour {
            element,
            level: None,
            count: 1,
            volume: round3(volume),
        }),
    };
    for top in &home.furniture {
        for piece in top.visible_leaves() {
            let box_volume = piece.width * piece.depth * piece.height / 1e6;
            match piece.catalog.as_str() {
                "column" if spec.structure => add(Element::Column, box_volume),
                "column-round" if spec.structure => add(
                    Element::Column,
                    std::f64::consts::PI * (piece.width / 2.0) * (piece.depth / 2.0) * piece.height
                        / 1e6,
                ),
                "footing" if spec.structure => add(Element::Footing, box_volume),
                "beam" if spec.beams => add(Element::Beam, box_volume),
                _ => {}
            }
        }
    }
    let raw: f64 = pours.iter().map(|p| p.volume).sum();
    let volume = raw * (1.0 + spec.loss / 100.0);
    let steel: f64 = pours.iter().map(|p| p.volume * p.element.steel()).sum();
    let cement_kg = volume * PER_M3.0;
    Ok(ConcreteEstimate {
        spec: spec.clone(),
        pours,
        volume: round3(volume),
        cement_kg: cement_kg.ceil(),
        cement_bags: (cement_kg / spec.cement_kg - 1e-9).ceil().max(0.0) as usize,
        sand: round2(volume * PER_M3.1),
        gravel: round2(volume * PER_M3.2),
        water: (volume * PER_M3.3).ceil(),
        steel: steel.ceil(),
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
    use newera_core::{Furniture, FurnitureId, Level, Point2, Room, Wall, WallId};

    /// A 400 × 300 room inside 15 cm walls, drawn on the walls' centerlines,
    /// on a ground storey with a 12 cm slab.
    fn home() -> Home {
        let mut home = Home::default();
        home.wall_height = 270.0;
        home.levels = vec![Level {
            id: LevelId(1),
            elevation: 0.0,
            height: 270.0,
            floor_thickness: 12.0,
            ..Default::default()
        }];
        let corners = [(0.0, 0.0), (415.0, 0.0), (415.0, 315.0), (0.0, 315.0)];
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            let mut wall = Wall::new(
                WallId(k as u64 + 1),
                Point2::new(a.0, a.1),
                Point2::new(b.0, b.1),
            );
            wall.thickness = 15.0;
            home.walls.push(wall);
        }
        home.rooms.push(Room::new(
            RoomId(10),
            "Sala",
            corners.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
        ));
        home
    }

    #[test]
    fn a_screed_from_bags_or_from_cement_and_sand() {
        let est = screed(&home(), &[RoomId(10)], &Screed::default()).unwrap();
        // 12 m² inside the walls, 14 m round; 5 cm with 5 % lost.
        assert_eq!((est.area, est.edge_strip), (12.0, 14.0));
        assert_eq!(est.volume, 0.63);
        // 12 × 5 × 20 × 1.05 = 1260 kg: 51 bags of 25 kg.
        assert_eq!((est.mix_kg, est.bags), (1260.0, 51));
        // 0.63 × 1.33 dry, a quarter cement: 301.7 kg, 13 bags; 0.63 m³ sand.
        assert_eq!((est.cement_kg, est.cement_bags), (302.0, 13));
        assert_eq!(est.sand, 0.63);
        // Film: 12 × 1.1 + 14 × 0.1.
        assert_eq!(est.film, 14.6);
        assert_eq!(est.mesh, 0.0);
    }

    #[test]
    fn the_slab_columns_and_footings_and_beams_when_asked() {
        let mut home = home();
        let piece = |id: u64, catalog: &str, size: [f64; 3]| Furniture {
            id: FurnitureId(id),
            catalog: catalog.into(),
            position: Point2::new(50.0, 50.0),
            width: size[0],
            depth: size[1],
            height: size[2],
            ..Furniture::default()
        };
        home.furniture
            .push(piece(20, "column", [30.0, 30.0, 250.0]));
        home.furniture
            .push(piece(21, "column", [30.0, 30.0, 250.0]));
        home.furniture
            .push(piece(22, "footing", [60.0, 60.0, 50.0]));
        home.furniture.push(piece(23, "beam", [15.0, 400.0, 40.0]));
        let est = concrete(&home, &Concrete::default()).unwrap();
        // The slab under the room and its walls to their outer faces,
        // 430 × 330 × 12 cm.
        let slab = est
            .pours
            .iter()
            .find(|p| p.element == Element::Slab)
            .unwrap();
        assert_eq!(slab.volume, 1.703);
        let columns = est
            .pours
            .iter()
            .find(|p| p.element == Element::Column)
            .unwrap();
        assert_eq!((columns.count, columns.volume), (2, 0.45));
        assert!(!est.pours.iter().any(|p| p.element == Element::Beam));
        // 1.703 + 0.45 + 0.18 = 2.333 m³, 5 % more.
        assert_eq!(est.volume, 2.45);
        // 350 kg a m³: 858 kg, 35 bags of 25 kg.
        assert_eq!(est.cement_bags, 35);
        let with = Concrete {
            beams: true,
            ..Concrete::default()
        };
        let est = concrete(&home, &with).unwrap();
        assert!(
            est.pours
                .iter()
                .any(|p| p.element == Element::Beam && p.volume == 0.24)
        );
    }

    #[test]
    fn nonsense_is_refused() {
        let spec = Screed {
            thickness: 0.0,
            ..Screed::default()
        };
        assert!(screed(&home(), &[RoomId(10)], &spec).is_err());
        assert!(screed(&home(), &[RoomId(9)], &Screed::default()).is_err());
        let spec = Concrete {
            loss: 99.0,
            ..Concrete::default()
        };
        assert!(concrete(&home(), &spec).is_err());
    }
}
