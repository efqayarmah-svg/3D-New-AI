//! Door trim: the casings round each door and the jamb extensions that
//! line its reveal where the wall is deeper than the frame.
//!
//! A door frame is made for a wall of a certain depth; in a deeper wall the
//! rest of the reveal is lined with extension boards ripped to the width it
//! lacks: two legs as high as the opening and a head as wide. Each side of
//! the wall with a room drawn on it gets a casing: two legs and a head,
//! mitred at the top corners (or the head laid across the legs), standing
//! off the frame's edge by a small reveal. Casings and extensions come in
//! lengths, and the pieces are cut longest first, the heads from the
//! offcuts of the legs. A doorway with no door can be trimmed the same way
//! when asked.

use newera_core::{FurnitureId, Home, RoomId, WallId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::faces::{HoleKind, room_faces};
use crate::stock::cut;
use crate::wallpaper::EstimateError;

/// The trim and the frame it goes round.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct DoorTrim {
    /// Width of a casing, cm.
    pub casing_width: f64,
    /// Length a casing is sold in, cm.
    pub casing_length: f64,
    /// How far the casing stands back from the frame's edge, cm.
    pub reveal: f64,
    /// Casing heads mitred into the legs at 45° (else laid across them).
    pub mitred: bool,
    /// Depth of the door frame, cm: the wall beyond it is lined with
    /// extensions.
    pub frame_depth: f64,
    /// Widths extension boards are sold in, cm, narrowest first.
    pub extension_widths: Vec<f64>,
    /// Length an extension board is sold in, cm.
    pub extension_length: f64,
    /// What a saw cut takes, cm.
    pub kerf: f64,
    /// Trim doorways with no door too.
    pub passages: bool,
}

impl Default for DoorTrim {
    /// 7 cm casings in 2.2 m lengths standing 0.5 cm off a 7 cm frame,
    /// mitred; extensions 10, 15 and 20 cm wide in 2.2 m lengths.
    fn default() -> Self {
        Self {
            casing_width: 7.0,
            casing_length: 220.0,
            reveal: 0.5,
            mitred: true,
            frame_depth: 7.0,
            extension_widths: vec![10.0, 15.0, 20.0],
            extension_length: 220.0,
            kerf: 0.3,
            passages: false,
        }
    }
}

/// The extensions of one door.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Extension {
    /// What the frame leaves of the wall, cm.
    pub need: f64,
    /// Board width it is ripped from, cm.
    pub board: f64,
    /// Boards side by side where no board is wide enough.
    pub across: usize,
    /// Legs and head, each `across` times, cm.
    pub pieces: Vec<f64>,
}

/// One door and its trim.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DoorCount {
    pub id: FurnitureId,
    pub name: String,
    pub wall: WallId,
    /// The rooms on either side of it that are drawn.
    pub rooms: Vec<RoomId>,
    /// Opening, cm.
    pub width: f64,
    pub height: f64,
    pub wall_thickness: f64,
    /// A doorway with no door.
    pub passage: bool,
    /// Sides with a casing: one per room drawn on it.
    pub sides: usize,
    /// Casing legs and heads, cm.
    pub casing: Vec<f64>,
    pub extension: Option<Extension>,
}

/// A piece cut from a length.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrimPiece {
    pub door: FurnitureId,
    /// Length it comes from (0-based) and where on it it starts, cm.
    pub bar: usize,
    pub at: f64,
    pub length: f64,
}

/// Lengths of one kind of trim to buy.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stock {
    /// Board width for extensions, cm; none for casings.
    pub width: Option<f64>,
    /// Length as sold, cm.
    pub length: f64,
    pub count: usize,
    pub pieces: Vec<TrimPiece>,
}

/// The count for every door of the rooms asked.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrimEstimate {
    pub spec: DoorTrim,
    pub doors: Vec<DoorCount>,
    pub casings: Stock,
    /// One stock per board width.
    pub extensions: Vec<Stock>,
    /// Pieces longer than the stock they would be cut from: `(door, cm)`.
    pub too_long: Vec<(FurnitureId, f64)>,
}

/// Counts the trim of every door of `rooms`, each door once.
pub fn door_trim(
    home: &Home,
    rooms: &[RoomId],
    spec: &DoorTrim,
) -> Result<TrimEstimate, EstimateError> {
    check(spec)?;
    for id in rooms {
        if !home.rooms.iter().any(|r| r.id == *id) {
            return Err(EstimateError::NoRoom(*id));
        }
    }
    // Every room that sees each door: its sides.
    let mut seen: Vec<Seen> = Vec::new();
    for room in &home.rooms {
        let (faces, _) = room_faces(home, room);
        for face in &faces {
            let thickness = home.wall(face.wall).map_or(0.0, |w| w.thickness);
            for hole in &face.holes {
                let (id, passage) = match hole.kind {
                    HoleKind::Door { id } => (id, false),
                    HoleKind::Passage { id } if spec.passages => (id, true),
                    _ => continue,
                };
                if let Some(s) = seen.iter_mut().find(|s| s.id == id) {
                    if !s.rooms.contains(&room.id) {
                        s.rooms.push(room.id);
                    }
                    if !s.sides.contains(&face.side) {
                        s.sides.push(face.side);
                    }
                } else {
                    // The opening's own size: a face may see only part
                    // of it, where a wall meets the room's edge.
                    let (width, height) = find(home, id)
                        .map_or((hole.x[1] - hole.x[0], hole.z[1] - hole.z[0]), |p| {
                            (p.width, p.height)
                        });
                    seen.push(Seen {
                        id,
                        wall: face.wall,
                        rooms: vec![room.id],
                        sides: vec![face.side],
                        width,
                        height,
                        thickness,
                        passage,
                    });
                }
            }
        }
    }
    let mut doors = Vec::new();
    for s in seen
        .into_iter()
        .filter(|s| s.rooms.iter().any(|r| rooms.contains(r)))
    {
        doors.push(door(home, s, spec));
    }
    doors.sort_by_key(|d| d.id);
    let mut too_long = Vec::new();
    let casing_pieces: Vec<(FurnitureId, f64)> = doors
        .iter()
        .flat_map(|d| d.casing.iter().map(move |l| (d.id, *l)))
        .collect();
    let casings = stock(
        &casing_pieces,
        None,
        spec.casing_length,
        spec.kerf,
        &mut too_long,
    );
    let mut widths: Vec<f64> = doors
        .iter()
        .filter_map(|d| d.extension.as_ref().map(|e| e.board))
        .collect();
    widths.sort_by(f64::total_cmp);
    widths.dedup();
    let extensions = widths
        .into_iter()
        .map(|w| {
            let pieces: Vec<(FurnitureId, f64)> = doors
                .iter()
                .filter_map(|d| d.extension.as_ref().map(|e| (d.id, e)))
                .filter(|(_, e)| (e.board - w).abs() < 1e-9)
                .flat_map(|(id, e)| e.pieces.iter().map(move |l| (id, *l)))
                .collect();
            stock(
                &pieces,
                Some(w),
                spec.extension_length,
                spec.kerf,
                &mut too_long,
            )
        })
        .collect();
    Ok(TrimEstimate {
        spec: spec.clone(),
        doors,
        casings,
        extensions,
        too_long,
    })
}

/// A door as the rooms see it.
struct Seen {
    id: FurnitureId,
    wall: WallId,
    rooms: Vec<RoomId>,
    /// The faces of the wall it is seen from: a room wrapping round the end
    /// of a partition sees both.
    sides: Vec<f64>,
    width: f64,
    height: f64,
    thickness: f64,
    passage: bool,
}

/// Refuses sizes no trim has.
fn check(spec: &DoorTrim) -> Result<(), EstimateError> {
    let lengths = (50.0..=600.0).contains(&spec.casing_length)
        && (50.0..=600.0).contains(&spec.extension_length);
    if !lengths {
        return Err(EstimateError::Spec(
            "casing_length and extension_length must be 50 to 600 cm",
        ));
    }
    if !(1.0..=30.0).contains(&spec.casing_width)
        || !(0.0..=5.0).contains(&spec.reveal)
        || !(0.0..=60.0).contains(&spec.frame_depth)
        || !(0.0..=2.0).contains(&spec.kerf)
    {
        return Err(EstimateError::Spec(
            "casing_width must be 1 to 30 cm, reveal 0 to 5, frame_depth 0 to 60, kerf 0 to 2",
        ));
    }
    if spec.extension_widths.is_empty()
        || spec
            .extension_widths
            .iter()
            .any(|w| !(1.0..=100.0).contains(w))
    {
        return Err(EstimateError::Spec(
            "extension_widths must list widths of 1 to 100 cm",
        ));
    }
    Ok(())
}

/// The casings and extensions of one door.
fn door(home: &Home, s: Seen, spec: &DoorTrim) -> DoorCount {
    let name = find(home, s.id).map(|p| p.name.clone()).unwrap_or_default();
    let sides = s.sides.len().clamp(1, 2);
    let (w, h, c, r) = (s.width, s.height, spec.casing_width, spec.reveal);
    // Mitred, a leg runs to the top of the head; laid across, to its foot.
    let leg = if spec.mitred { h + r + c } else { h + r };
    let head = w + 2.0 * (r + c);
    let mut casing = Vec::new();
    for _ in 0..sides {
        casing.extend([leg, leg, head]);
    }
    let need = s.thickness - spec.frame_depth;
    let extension = (need >= 0.5).then(|| {
        let mut widths = spec.extension_widths.clone();
        widths.sort_by(f64::total_cmp);
        let widest = *widths.last().unwrap_or(&need);
        let (board, across) = widths.iter().find(|b| **b >= need - 1e-6).map_or_else(
            || (widest, (need / widest - 1e-9).ceil() as usize),
            |b| (*b, 1),
        );
        let mut pieces = Vec::new();
        for _ in 0..across {
            pieces.extend([h, h, w]);
        }
        Extension {
            need,
            board,
            across,
            pieces,
        }
    });
    DoorCount {
        id: s.id,
        name,
        wall: s.wall,
        rooms: s.rooms,
        width: w,
        height: h,
        wall_thickness: s.thickness,
        passage: s.passage,
        sides,
        casing,
        extension,
    }
}

/// A piece anywhere in the home, groups included.
fn find(home: &Home, id: FurnitureId) -> Option<&newera_core::Furniture> {
    fn walk(list: &[newera_core::Furniture], id: FurnitureId) -> Option<&newera_core::Furniture> {
        list.iter().find_map(|f| {
            if f.id == id {
                Some(f)
            } else {
                walk(&f.children, id)
            }
        })
    }
    walk(&home.furniture, id)
}

/// The lengths `pieces` are cut from; the ones too long go to `too_long`.
fn stock(
    pieces: &[(FurnitureId, f64)],
    width: Option<f64>,
    length: f64,
    kerf: f64,
    too_long: &mut Vec<(FurnitureId, f64)>,
) -> Stock {
    for &(id, l) in pieces {
        if l > length + 1e-6 {
            too_long.push((id, (l * 10.0).round() / 10.0));
        }
    }
    let (cuts, count) = cut(pieces, length, kerf);
    Stock {
        width,
        length,
        count,
        pieces: cuts
            .into_iter()
            .map(|c| TrimPiece {
                door: c.owner,
                bar: c.bar,
                at: c.at,
                length: c.length,
            })
            .collect(),
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the figures compared are exact by construction
mod tests {
    use super::*;
    use newera_core::{Furniture, Opening, OpeningKind, Point2, Room, Wall};

    /// Two rooms side by side, 300 × 300 cm each inside 15 cm walls, the
    /// partition `partition` cm thick at x = 315.
    fn flat(partition: f64) -> Home {
        let mut home = Home::default();
        home.wall_height = 270.0;
        let p = Point2::new;
        let outline = [p(0.0, 0.0), p(630.0, 0.0), p(630.0, 315.0), p(0.0, 315.0)];
        for k in 0..4 {
            let mut w = Wall::new(WallId(k as u64 + 1), outline[k], outline[(k + 1) % 4]);
            w.thickness = 15.0;
            home.walls.push(w);
        }
        let mut w = Wall::new(WallId(5), p(315.0, 0.0), p(315.0, 315.0));
        w.thickness = partition;
        home.walls.push(w);
        for (id, x0, x1) in [(10, 0.0, 315.0), (11, 315.0, 630.0)] {
            home.rooms.push(Room::new(
                RoomId(id),
                "Quarto",
                vec![p(x0, 0.0), p(x1, 0.0), p(x1, 315.0), p(x0, 315.0)],
            ));
        }
        home
    }

    /// A door `w` × 210 in wall 5 (the partition) or in wall 1 (outside).
    fn door(id: u64, kind: OpeningKind, at: Point2, angle: f64, w: f64) -> Furniture {
        Furniture {
            id: FurnitureId(id),
            catalog: "door".into(),
            name: "Porta".into(),
            position: at,
            angle,
            width: w,
            depth: 10.0,
            height: 210.0,
            opening: Some(Opening {
                kind,
                ..Opening::default()
            }),
            ..Furniture::default()
        }
    }

    #[test]
    fn an_inside_door_gets_casings_both_sides_and_extensions() {
        // A 20 cm partition: 13 cm left past the 7 cm frame, a 15 cm board.
        let mut home = flat(20.0);
        home.furniture.push(door(
            20,
            OpeningKind::Door,
            Point2::new(315.0, 150.0),
            90.0,
            80.0,
        ));
        let est = door_trim(&home, &[RoomId(10)], &DoorTrim::default()).unwrap();
        assert_eq!(est.doors.len(), 1);
        let d = &est.doors[0];
        assert_eq!(d.sides, 2, "a room each side");
        assert_eq!((d.width, d.height), (80.0, 210.0));
        // Legs 210 + 0.5 + 7, heads 80 + 2 × 7.5.
        assert_eq!(d.casing.len(), 6);
        assert!(d.casing.contains(&217.5) && d.casing.contains(&95.0));
        // Four legs take four lengths, too little left of each for a head;
        // the two heads share a fifth.
        assert_eq!(est.casings.count, 5);
        let ext = d.extension.as_ref().unwrap();
        assert_eq!((ext.need, ext.board, ext.across), (13.0, 15.0, 1));
        assert_eq!(est.extensions.len(), 1);
        // Two legs, less than 10 cm left of each: the head takes a third.
        assert_eq!(est.extensions[0].count, 3);
        assert!(est.too_long.is_empty());
    }

    #[test]
    fn a_door_at_a_corner_is_sized_whole_and_a_room_round_a_partition_end_cases_both_sides() {
        // An 80 cm door centered 30 cm along the partition: the room's face
        // starts at 7.5, so it sees only 62.5 cm of it.
        let mut home = flat(20.0);
        home.furniture.push(door(
            24,
            OpeningKind::Door,
            Point2::new(315.0, 30.0),
            90.0,
            80.0,
        ));
        let est = door_trim(&home, &[RoomId(10)], &DoorTrim::default()).unwrap();
        assert_eq!((est.doors[0].width, est.doors[0].height), (80.0, 210.0));
        // One room round a partition with a free end: both faces of the
        // partition are its, and the door through it is cased both sides.
        let mut home = Home::default();
        home.wall_height = 270.0;
        let p = Point2::new;
        let outline = [p(0.0, 0.0), p(600.0, 0.0), p(600.0, 315.0), p(0.0, 315.0)];
        for k in 0..4 {
            let mut w = Wall::new(WallId(k as u64 + 1), outline[k], outline[(k + 1) % 4]);
            w.thickness = 15.0;
            home.walls.push(w);
        }
        let mut w = Wall::new(WallId(5), p(300.0, 0.0), p(300.0, 200.0));
        w.thickness = 10.0;
        home.walls.push(w);
        home.rooms
            .push(Room::new(RoomId(10), "Sala", outline.to_vec()));
        home.furniture.push(door(
            25,
            OpeningKind::Door,
            Point2::new(300.0, 100.0),
            90.0,
            80.0,
        ));
        let est = door_trim(&home, &[RoomId(10)], &DoorTrim::default()).unwrap();
        assert_eq!(est.doors[0].sides, 2, "{:?}", est.doors[0]);
    }

    #[test]
    fn an_outside_door_has_one_casing_and_a_thin_wall_no_extension() {
        let mut home = flat(10.0);
        home.walls[0].thickness = 7.0;
        home.furniture.push(door(
            21,
            OpeningKind::Door,
            Point2::new(150.0, 0.0),
            0.0,
            90.0,
        ));
        let est = door_trim(&home, &[RoomId(10)], &DoorTrim::default()).unwrap();
        let d = &est.doors[0];
        assert_eq!(d.sides, 1);
        assert!(d.extension.is_none());
        assert!(est.extensions.is_empty());
        // The other room does not see it: counting it alone finds no door.
        let est = door_trim(&home, &[RoomId(11)], &DoorTrim::default()).unwrap();
        assert!(est.doors.is_empty());
    }

    #[test]
    fn a_wall_wider_than_any_board_takes_boards_side_by_side() {
        let mut home = flat(50.0);
        home.furniture.push(door(
            22,
            OpeningKind::Door,
            Point2::new(315.0, 150.0),
            90.0,
            80.0,
        ));
        let est = door_trim(&home, &[RoomId(10), RoomId(11)], &DoorTrim::default()).unwrap();
        assert_eq!(est.doors.len(), 1, "one door for both rooms");
        let ext = est.doors[0].extension.as_ref().unwrap();
        // 43 cm: three 20 cm boards.
        assert_eq!((ext.board, ext.across), (20.0, 3));
        assert_eq!(ext.pieces.len(), 9);
    }

    #[test]
    fn doorways_only_when_asked_and_tall_doors_said() {
        let mut home = flat(15.0);
        home.furniture.push(door(
            23,
            OpeningKind::Passage,
            Point2::new(315.0, 150.0),
            90.0,
            90.0,
        ));
        let est = door_trim(&home, &[RoomId(10)], &DoorTrim::default()).unwrap();
        assert!(est.doors.is_empty());
        let spec = DoorTrim {
            passages: true,
            casing_length: 210.0,
            ..DoorTrim::default()
        };
        let est = door_trim(&home, &[RoomId(10)], &spec).unwrap();
        assert!(est.doors[0].passage);
        // 217.5 cm legs do not come out of 210 cm lengths.
        assert_eq!(est.too_long.len(), 4);
        let spec = DoorTrim {
            extension_widths: vec![],
            ..DoorTrim::default()
        };
        assert!(door_trim(&home, &[RoomId(10)], &spec).is_err());
        assert!(door_trim(&home, &[RoomId(99)], &DoorTrim::default()).is_err());
    }
}
