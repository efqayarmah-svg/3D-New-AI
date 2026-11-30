//! Paint: the walls and ceilings of the rooms, and the cans it comes in.
//!
//! A wall is painted from the floor (or a height asked) to its ceiling,
//! following a slope, less its doors, windows and doorways and the
//! built-in joinery against it; a window's reveal is painted on the room's
//! side of its frame, a doorway's all through. A ceiling is the room's
//! inside under the slab, measured on the slope, less a stair's void.
//! Wet rooms' walls are left to their tiles unless named. Each coat takes
//! its litres by the paint's coverage, a coat of primer first when asked,
//! and the litres are bought in the cans sold, the mix that wastes least.

use newera_core::{Home, Room, RoomId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::faces::{HoleKind, room_faces};
use crate::wallpaper::EstimateError;

/// One paint and how it goes on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Coat {
    /// Coats.
    pub coats: u32,
    /// m² one litre covers in one coat.
    pub coverage: f64,
}

impl Default for Coat {
    /// Two coats at 10 m² a litre.
    fn default() -> Self {
        Self {
            coats: 2,
            coverage: 10.0,
        }
    }
}

/// What is painted and with what.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Paint {
    /// Paint the walls, with `wall` paint.
    pub walls: bool,
    pub wall: Coat,
    /// Paint the ceilings, with `ceiling` paint.
    pub ceilings: bool,
    pub ceiling: Coat,
    /// A coat of primer under both, at its coverage (m² a litre); 0 for
    /// none.
    pub primer: f64,
    /// Walls painted from this height up, cm (above a skirting or a dado).
    pub from: f64,
    /// Paint the window reveals and doorways.
    pub reveals: bool,
    /// Paint behind built-in joinery too.
    pub behind_built_ins: bool,
    /// Paint lost to rollers, trays and touch-ups, %.
    pub loss: f64,
    /// Cans sold, litres.
    pub cans: Vec<f64>,
}

impl Default for Paint {
    /// Walls and ceilings in two coats at 10 m² a litre, primed at 10 m²
    /// a litre, from the floor, reveals included, 5 % lost; cans of 10, 5,
    /// 2.5 and 1 litres.
    fn default() -> Self {
        Self {
            walls: true,
            wall: Coat::default(),
            ceilings: true,
            ceiling: Coat::default(),
            primer: 10.0,
            from: 0.0,
            reveals: true,
            behind_built_ins: false,
            loss: 5.0,
            cans: vec![10.0, 5.0, 2.5, 1.0],
        }
    }
}

impl Paint {
    /// The paint where `home` is: in Brazil the 18 l lata, the 3.6 l galão
    /// and the 0.9 l quarto.
    pub fn local(home: &Home) -> Self {
        let brazil = home.compass.country.as_deref().is_some_and(|c| {
            c.eq_ignore_ascii_case("BR")
                || c.eq_ignore_ascii_case("Brasil")
                || c.eq_ignore_ascii_case("Brazil")
        });
        if brazil {
            Self {
                cans: vec![18.0, 3.6, 0.9],
                ..Self::default()
            }
        } else {
            Self::default()
        }
    }
}

/// One room's surfaces, m².
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RoomPaint {
    pub room: RoomId,
    pub walls: f64,
    pub reveals: f64,
    pub ceiling: f64,
}

/// Litres of one paint and the cans they come in.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Litres {
    /// m² it goes on.
    pub area: f64,
    /// Litres needed, the loss included.
    pub litres: f64,
    /// Cans by size, `(litres, count)`, largest first.
    pub cans: Vec<(f64, usize)>,
}

/// The count for every room asked.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PaintEstimate {
    pub spec: Paint,
    pub rooms: Vec<RoomPaint>,
    /// Wall paint (walls and reveals), ceiling paint, primer.
    pub wall: Option<Litres>,
    pub ceiling: Option<Litres>,
    pub primer: Option<Litres>,
}

/// Whether a room is usually painted: any room under a roof (a bathroom
/// its ceiling only, its walls being tiled).
pub fn usually_painted(room: &Room) -> bool {
    crate::ceiling::usually_ceiled(room)
}

/// Counts the paint for `rooms`.
pub fn paint(home: &Home, rooms: &[RoomId], spec: &Paint) -> Result<PaintEstimate, EstimateError> {
    check(spec)?;
    let mut out = Vec::new();
    let mut doorways: Vec<newera_core::FurnitureId> = Vec::new();
    for id in rooms {
        if out.iter().any(|r: &RoomPaint| r.room == *id) {
            continue;
        }
        let room = home
            .rooms
            .iter()
            .find(|r| r.id == *id)
            .ok_or(EstimateError::NoRoom(*id))?;
        // A bathroom's or a laundry's walls are tiled, not painted.
        // Walls tiled floor to ceiling by default (a bathroom, a laundry)
        // take no paint; a garage that tiles only its floor does.
        let tiled = crate::tiles::walls_for(room) == crate::tiles::Walls::Full;
        let (mut walls, mut reveals) = (0.0, 0.0);
        if spec.walls && !tiled {
            let (faces, _) = room_faces(home, room);
            for face in &faces {
                walls += face_area(home, face, spec);
                let depth = home.wall(face.wall).map_or(0.0, |w| w.thickness);
                if !spec.reveals {
                    continue;
                }
                for hole in &face.holes {
                    let (w, h) = (hole.x[1] - hole.x[0], hole.z[1] - hole.z[0]);
                    match hole.kind {
                        // The room's half of the reveal, round three sides
                        // (the sill is not painted).
                        HoleKind::Window { .. } => reveals += (2.0 * h + w) * depth / 2.0,
                        // A doorway all through, once for the rooms.
                        HoleKind::Passage { id } if !doorways.contains(&id) => {
                            doorways.push(id);
                            reveals += (2.0 * h + w) * depth;
                        }
                        _ => {}
                    }
                }
            }
        }
        let ceiling = if spec.ceilings {
            crate::ceiling::ceiling_area(home, room)
        } else {
            0.0
        };
        out.push(RoomPaint {
            room: room.id,
            walls: round2(walls / 10_000.0),
            reveals: round2(reveals / 10_000.0),
            ceiling: round2(ceiling / 10_000.0),
        });
    }
    let wall_area: f64 = out.iter().map(|r| r.walls + r.reveals).sum();
    let ceiling_area: f64 = out.iter().map(|r| r.ceiling).sum();
    let loss = 1.0 + spec.loss / 100.0;
    let litres = |area: f64, coat: &Coat| area * f64::from(coat.coats) / coat.coverage * loss;
    let wall = (spec.walls && wall_area > 0.0)
        .then(|| buy(wall_area, litres(wall_area, &spec.wall), &spec.cans));
    let ceiling = (spec.ceilings && ceiling_area > 0.0).then(|| {
        buy(
            ceiling_area,
            litres(ceiling_area, &spec.ceiling),
            &spec.cans,
        )
    });
    let primed = wall_area + ceiling_area;
    let primer = (spec.primer > 0.0 && primed > 0.0)
        .then(|| buy(primed, primed / spec.primer * loss, &spec.cans));
    Ok(PaintEstimate {
        spec: spec.clone(),
        rooms: out,
        wall,
        ceiling,
        primer,
    })
}

/// Refuses what no paint has.
fn check(spec: &Paint) -> Result<(), EstimateError> {
    for c in [&spec.wall, &spec.ceiling] {
        if !(1..=6).contains(&c.coats) || !(1.0..=30.0).contains(&c.coverage) {
            return Err(EstimateError::Spec(
                "coats must be 1 to 6 and coverage 1 to 30 m² a litre",
            ));
        }
    }
    // Primer 0 is none; any other coverage as for paint.
    if !(spec.primer == 0.0 || (1.0..=30.0).contains(&spec.primer))
        || !(0.0..=300.0).contains(&spec.from)
        || !(0.0..=50.0).contains(&spec.loss)
    {
        return Err(EstimateError::Spec(
            "primer must be 0 (none) or 1 to 30 m² a litre, from 0 to 300 cm and loss 0 to 50 %",
        ));
    }
    // Cans are counted by the hundredth of a litre: a size must be one.
    let whole_cl = |c: &f64| ((c * 100.0).round() - c * 100.0).abs() < 1e-6;
    if spec.cans.is_empty()
        || spec
            .cans
            .iter()
            .any(|c| !(0.1..=50.0).contains(c) || !whole_cl(c))
    {
        return Err(EstimateError::Spec(
            "cans must list sizes of 0.1 to 50 litres, to the hundredth",
        ));
    }
    Ok(())
}

/// Rounded to the hundredth.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// The face painted, cm²: from `spec.from` to the ceiling along it, less
/// its openings and, unless asked, the built-ins against it. A wardrobe is
/// set against a painted wall, not fitted to a bare one.
fn face_area(home: &Home, face: &crate::faces::Face, spec: &Paint) -> f64 {
    let loose = |kind: &HoleKind| {
        let id = kind.id();
        home.furniture
            .iter()
            .any(|f| f.id == id && crate::skirting::LOOSE.contains(&f.catalog.as_str()))
    };
    let from = spec.from;
    let band = |h: f64| (h - from).max(0.0);
    let gross: f64 = face
        .ceiling
        .windows(2)
        .map(|w| (w[1].0 - w[0].0) * f64::midpoint(band(w[0].1), band(w[1].1)))
        .sum();
    let holes: f64 = face
        .holes
        .iter()
        .filter(|h| h.kind.is_opening() || !(spec.behind_built_ins || loose(&h.kind)))
        .map(|h| {
            let mid = f64::midpoint(h.x[0], h.x[1]);
            let top = h.z[1].min(face.ceiling_at(mid));
            (h.x[1] - h.x[0]) * (top - h.z[0].max(from)).max(0.0)
        })
        .sum();
    (gross - holes).max(0.0)
}

/// The cans for `litres`: the mix that covers it with least left over,
/// fewer cans on a tie.
fn buy(area: f64, litres: f64, sizes: &[f64]) -> Litres {
    let mut sizes = sizes.to_vec();
    sizes.sort_by(|a, b| b.total_cmp(a));
    let big = sizes[0];
    // The whole mix is searched; only past a thousand litres are the
    // largest cans set aside first, a thousand litres being far more than
    // any mix could save.
    let whole = ((litres - 1000.0) / big).floor().max(0.0) as usize;
    let rest = litres - whole as f64 * big;
    // The mix with least left over, then fewest cans: the fewest cans that
    // make each amount, by hundredths of a litre (sizes are whole ones).
    let cl = |l: f64| (l * 100.0).round() as usize;
    let steps: Vec<usize> = sizes.iter().map(|s| cl(*s).max(1)).collect();
    let target = (rest * 100.0 - 1e-6).ceil().max(0.0) as usize;
    let top = target + steps.iter().copied().max().unwrap_or(1);
    // (cans, last size used) for each amount; usize::MAX where none makes it.
    let mut fewest = vec![(usize::MAX, usize::MAX); top + 1];
    fewest[0] = (0, usize::MAX);
    for amount in 1..=top {
        for (k, step) in steps.iter().enumerate() {
            if *step <= amount && fewest[amount - step].0 != usize::MAX {
                let n = fewest[amount - step].0 + 1;
                if n < fewest[amount].0 {
                    fewest[amount] = (n, k);
                }
            }
        }
    }
    let mut counts = vec![0usize; sizes.len()];
    if target > 0
        && let Some(mut amount) = (target..=top).find(|a| fewest[*a].0 != usize::MAX)
    {
        while amount > 0 {
            let k = fewest[amount].1;
            counts[k] += 1;
            amount -= steps[k];
        }
    }
    let mut cans: Vec<(f64, usize)> = Vec::new();
    for (i, s) in sizes.iter().enumerate() {
        let n = counts[i] + if i == 0 { whole } else { 0 };
        if n > 0 {
            cans.push((*s, n));
        }
    }
    Litres {
        area: round2(area),
        litres: (litres * 10.0).ceil() / 10.0,
        cans,
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the figures compared are exact by construction
mod tests {
    use super::*;
    use newera_core::{Furniture, FurnitureId, Opening, OpeningKind, Point2, Wall, WallId};

    /// A 400 × 300 room inside 20 cm walls 270 cm high.
    fn room(name: &str) -> Home {
        let mut home = Home::default();
        home.wall_height = 270.0;
        let corners = [(0.0, 0.0), (420.0, 0.0), (420.0, 320.0), (0.0, 320.0)];
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            let mut wall = Wall::new(
                WallId(k as u64 + 1),
                Point2::new(a.0, a.1),
                Point2::new(b.0, b.1),
            );
            wall.thickness = 20.0;
            wall.height = 270.0;
            home.walls.push(wall);
        }
        home.rooms.push(Room::new(
            RoomId(10),
            name,
            corners.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
        ));
        home
    }

    /// An opening `w` × `h`, `z` up, centered 200 cm along wall 1.
    fn opening(id: u64, kind: OpeningKind, w: f64, h: f64, z: f64) -> Furniture {
        Furniture {
            id: FurnitureId(id),
            catalog: "window".into(),
            position: Point2::new(210.0, 0.0),
            width: w,
            depth: 20.0,
            height: h,
            elevation: z,
            opening: Some(Opening {
                kind,
                ..Opening::default()
            }),
            ..Furniture::default()
        }
    }

    fn count(home: &Home, spec: &Paint) -> PaintEstimate {
        paint(home, &[RoomId(10)], spec).unwrap()
    }

    #[test]
    fn walls_and_ceiling_of_a_plain_room() {
        let est = count(&room("Quarto"), &Paint::default());
        let r = &est.rooms[0];
        // 14 m round, 2.7 m high; 12 m² of ceiling.
        assert_eq!((r.walls, r.reveals, r.ceiling), (37.8, 0.0, 12.0));
        // Two coats at 10 m²/l, 5 % lost: 7.94 l of wall paint, a 5 l can
        // and three of 1 l (8 l; 5 + 2.5 + 1 would leave more over).
        let wall = est.wall.unwrap();
        assert_eq!(wall.litres, 8.0);
        assert_eq!(wall.cans, [(5.0, 1), (1.0, 3)]);
        // 2.52 l: three 1 l cans rather than 2.5 + 1.
        let ceiling = est.ceiling.unwrap();
        assert_eq!(ceiling.litres, 2.6);
        assert_eq!(ceiling.cans, [(1.0, 3)]);
        // Primer: 49.8 m² at 10 m²/l.
        assert_eq!(est.primer.unwrap().litres, 5.3);
    }

    #[test]
    fn openings_come_off_and_reveals_go_on() {
        let mut home = room("Quarto");
        home.furniture
            .push(opening(20, OpeningKind::Window, 120.0, 110.0, 90.0));
        let est = count(&home, &Paint::default());
        let r = &est.rooms[0];
        assert!((r.walls - (37.8 - 1.32)).abs() < 1e-9, "{}", r.walls);
        // (2 × 110 + 120) × 10 cm, the room's half of the 20 cm wall.
        assert_eq!(r.reveals, 0.34);
        // From 10 cm up, above a skirting.
        let spec = Paint {
            from: 10.0,
            reveals: false,
            ..Paint::default()
        };
        let r = count(&home, &spec).rooms.remove(0);
        assert!((r.walls - (14.0 * 2.6 - 1.32)).abs() < 1e-9, "{}", r.walls);
        assert_eq!(r.reveals, 0.0);
    }

    #[test]
    fn a_wardrobe_stands_on_paint_built_ins_save_it() {
        let mut home = room("Quarto");
        let against = |id: u64, catalog: &str| Furniture {
            id: FurnitureId(id),
            catalog: catalog.into(),
            position: Point2::new(110.0, 40.0),
            width: 100.0,
            depth: 60.0,
            height: 220.0,
            ..Furniture::default()
        };
        home.furniture.push(against(30, "wardrobe"));
        assert_eq!(count(&home, &Paint::default()).rooms[0].walls, 37.8);
        home.furniture[0] = against(31, "base-cabinet");
        home.furniture[0].height = 90.0;
        let walls = count(&home, &Paint::default()).rooms[0].walls;
        assert!((walls - (37.8 - 0.9)).abs() < 1e-9, "{walls}");
    }

    #[test]
    fn a_bathroom_paints_its_ceiling_only_and_brazil_sells_latas() {
        let mut home = room("Banheiro");
        let est = count(&home, &Paint::default());
        assert_eq!((est.rooms[0].walls, est.rooms[0].ceiling), (0.0, 12.0));
        assert!(est.wall.is_none());
        home.compass.country = Some("BR".into());
        let spec = Paint::local(&home);
        assert_eq!(spec.cans, [18.0, 3.6, 0.9]);
        // 25.2 l of something: one lata and two galões (25.2), not a lata
        // and nine quartos.
        let l = buy(100.0, 25.2, &spec.cans);
        assert_eq!(l.cans, [(18.0, 1), (3.6, 2)]);
    }

    #[test]
    fn the_whole_mix_is_searched_by_the_hundredth() {
        let sizes = [10.0, 5.0, 2.5, 1.0];
        // 11.5 l: 5 + 2.5 + 4 × 1 exactly, not 10 + 1 + 1.
        assert_eq!(buy(1.0, 11.5, &sizes).cans, [(5.0, 1), (2.5, 1), (1.0, 4)]);
        // 2.15 l from 5 l and 1.06 l cans: three of 1.06 (3.18 l), two
        // would hold only 2.12.
        assert_eq!(buy(1.0, 2.15, &[5.0, 1.06]).cans, [(1.06, 3)]);
        // A garage tiles its floor only: its walls are painted.
        let est = count(&room("Garagem"), &Paint::default());
        assert_eq!(est.rooms[0].walls, 37.8);
    }

    #[test]
    fn nonsense_is_refused() {
        let home = room("Quarto");
        for spec in [
            Paint {
                cans: vec![],
                ..Paint::default()
            },
            Paint {
                cans: vec![1.005],
                ..Paint::default()
            },
            Paint {
                primer: 1e-300,
                ..Paint::default()
            },
        ] {
            assert!(paint(&home, &[RoomId(10)], &spec).is_err(), "{spec:?}");
        }
        assert!(paint(&home, &[RoomId(9)], &Paint::default()).is_err());
    }
}
