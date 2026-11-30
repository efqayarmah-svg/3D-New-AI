//! Skirting: the boards along the foot of the walls and what joins them.
//!
//! The skirting follows the room's outline inside its walls, wall by wall,
//! and stops where something stands in its way: a door — at the edge of its
//! casing, or at the jamb when there is no casing —, built-in joinery on the
//! floor, or a side of the room with no wall. A doorway with no door in it
//! is not a stop: the skirting turns into it and runs round its reveal.
//! Every straight stretch between two corners or stops is one run of
//! boards; one longer than a board is joined, and the joints go where
//! furniture standing against the wall will hide them whenever that costs
//! no extra joint.
//!
//! Two systems are counted. Fitted skirting (most plastic and MDF ranges)
//! is cut square and pushed into moulded parts: an inside corner, an
//! outside corner, a connector at each joint and an end cap where a run
//! stops. Mitred skirting (wood, plaster, polyurethane) has no parts: the
//! corners are cut at 45° and glued, so an outside corner takes the
//! board's thickness more stock at each side.

use geo::{Contains, LineString};
use newera_core::{FurnitureId, Home, Point2, Room, RoomId, WallId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ceiling::BarPiece;
use crate::faces::{
    Face, HoleKind, Skipped, inner_outline, is_built_in, join_collinear, pieces_against, room_faces,
};
use crate::wallpaper::EstimateError;

/// Offcuts shorter than this are thrown away, cm.
const KEEP: f64 = 10.0;
/// A joint goes at least this far inside what hides it, cm: a connector is
/// a few centimetres wide.
const MARGIN: f64 = 3.0;

/// Pieces other than joinery that stand on the floor against the wall for
/// good: the skirting stops at them.
const FIXED: [&str; 6] = [
    "dishwasher",
    "oven",
    "bathtub",
    "shower",
    "stairs",
    "kitchen-island",
];

/// Pieces that cover the wall for wallpaper but stand in front of the
/// skirting: a wardrobe is set against the wall after the skirting.
const LOOSE: [&str; 1] = ["wardrobe"];

/// Furniture that stands against the wall closed down to the floor, or
/// near it, and so hides a joint behind it; the skirting runs on behind.
/// Tables, desks and chairs on legs hide nothing.
const HIDES: [&str; 18] = [
    "sofa-3",
    "sofa-2",
    "sofa-l",
    "armchair",
    "bookcase",
    "sideboard",
    "dresser",
    "tv-stand",
    "bed-double",
    "bed-queen",
    "bed-king",
    "bed-single",
    "nightstand",
    "fridge",
    "stove",
    "washer",
    "dryer",
    "wardrobe",
];

/// Whether a joint behind `piece` is out of sight.
fn hides(piece: &newera_core::Furniture) -> bool {
    piece.properties.get("joinery:kind").map(String::as_str) == Some("sofa")
        || HIDES.contains(&piece.catalog.as_str())
        || piece.catalog.starts_with("radiator-")
        || piece.catalog.starts_with("convector-")
}

/// How the boards are joined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum System {
    /// Cut square and pushed into inside and outside corners, connectors
    /// and end caps.
    #[default]
    Fitted,
    /// Corners cut at 45° and glued; no parts.
    Mitred,
}

/// The skirting and how it is fixed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Skirting {
    pub system: System,
    /// Length of a board as sold, cm (220, 240, 250, 300… by range).
    pub bar_length: f64,
    /// Height of the board, cm: an opening or a built-in that comes lower
    /// stops it.
    pub height: f64,
    /// Thickness of the board, cm: what a mitred outside corner adds.
    pub depth: f64,
    /// Width of a door's casing on each side, cm: the skirting stops
    /// against it. 0 when it runs to the jamb.
    pub casing: f64,
    /// What a saw cut takes, cm.
    pub kerf: f64,
    /// Fitted: a clip or a screw every so many cm (0: glued, none).
    pub fastener_spacing: f64,
    /// Mitred: metres of board one cartridge of adhesive fixes (0: none).
    pub tube_m: f64,
    /// Run the skirting behind built-in joinery too.
    pub behind_built_ins: bool,
}

impl Default for Skirting {
    /// Fitted 2.5 m boards 8 cm high and 2 cm thick, 7 cm door casings, a
    /// clip every 50 cm, a cartridge of adhesive for 10 m.
    fn default() -> Self {
        Self {
            system: System::Fitted,
            bar_length: 250.0,
            height: 8.0,
            depth: 2.0,
            casing: 7.0,
            kerf: 0.3,
            fastener_spacing: 50.0,
            tube_m: 10.0,
            behind_built_ins: false,
        }
    }
}

/// What one end of a run meets.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum End {
    /// A corner where two walls meet inside the room.
    Inside,
    /// A corner standing into the room.
    Outside,
    /// Turns into the reveal of a doorway with no door: an outside corner.
    Reveal { id: FurnitureId },
    /// A reveal's end at a room's skirting: the corner is the room's.
    Room,
    /// A door's casing, or its jamb.
    Door { id: FurnitureId },
    /// Something fixed on the floor against the wall: built-in joinery or
    /// kitchen units down to the floor, a built-in appliance, a bathtub or a
    /// shower tray, a stair.
    Fixed { id: FurnitureId },
    /// A side of the room with no wall: the skirting goes on in the next
    /// room, or ends.
    Open,
}

impl End {
    /// True where a mitred board is cut at 45° with its face the longer.
    fn outside(self) -> bool {
        matches!(self, Self::Outside | Self::Reveal { .. } | Self::Room)
    }

    /// True where a fitted run takes an end cap.
    pub fn capped(self) -> bool {
        matches!(self, Self::Door { .. } | Self::Fixed { .. })
    }
}

/// A joint between two boards of a run.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Joint {
    /// Along the run from its start, cm.
    pub at: f64,
    /// Behind furniture standing against the wall.
    pub hidden: bool,
}

/// One straight run of skirting.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Run {
    pub room: RoomId,
    pub wall: Option<WallId>,
    /// From where to where on the plan; looking at the wall from the room,
    /// `start` is the left end.
    pub start: Point2,
    pub end: Point2,
    /// Along the wall, cm.
    pub length: f64,
    /// Board it takes, cm: the length, plus the mitres of outside corners.
    pub need: f64,
    /// What the left and the right end meet.
    pub ends: [End; 2],
    pub joints: Vec<Joint>,
    /// Round the reveal of a doorway with no door.
    pub reveal: bool,
}

/// One room's skirting.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RoomSkirting {
    pub room: RoomId,
    /// m.
    pub length: f64,
    pub inside_corners: usize,
    pub outside_corners: usize,
    /// Runs stopping against a door's casing or jamb.
    pub doors: usize,
    /// Ends against built-ins.
    pub built_ins: usize,
    pub joints: usize,
    pub hidden_joints: usize,
}

/// The count for every room asked.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SkirtingEstimate {
    pub spec: Skirting,
    pub rooms: Vec<RoomSkirting>,
    pub runs: Vec<Run>,
    /// Skirting on the walls, m.
    pub length: f64,
    /// Boards to buy.
    pub bars: usize,
    /// Boards if no centimetre were lost.
    pub bars_at_least: usize,
    pub pieces: Vec<BarPiece>,
    pub inside_corners: usize,
    pub outside_corners: usize,
    /// Joints: a connector each for fitted skirting.
    pub connectors: usize,
    pub hidden_joints: usize,
    /// End caps for fitted skirting, `[left, right]` as seen from the room.
    pub caps: [usize; 2],
    /// Fitted: clips or screws.
    pub fasteners: usize,
    /// Mitred: cartridges of adhesive.
    pub tubes: usize,
    pub skipped: Vec<Skipped>,
}

/// Whether a room usually gets skirting: dry rooms under a roof, as for
/// wallpaper (a tiled bathroom has none, or a row of tiles).
pub fn usually_skirted(room: &Room) -> bool {
    crate::wallpaper::usually_papered(room)
}

/// A stop along an edge: `[t0, t1]` cm and what it is.
type Stop = (f64, f64, End);

/// Counts the skirting of `rooms`, the boards cut from one stock so that the
/// offcuts of one room serve another.
pub fn skirting(
    home: &Home,
    rooms: &[RoomId],
    spec: &Skirting,
) -> Result<SkirtingEstimate, EstimateError> {
    check(spec)?;
    let mut ids: Vec<RoomId> = Vec::new();
    for id in rooms {
        // A room named twice is counted once.
        if !ids.contains(id) {
            ids.push(*id);
        }
    }
    let mut counted: Vec<(&Room, Vec<Face>, Vec<Skipped>)> = Vec::new();
    for id in &ids {
        let room = home
            .rooms
            .iter()
            .find(|r| r.id == *id)
            .ok_or(EstimateError::NoRoom(*id))?;
        let (faces, skipped) = room_faces(home, room);
        counted.push((room, faces, skipped));
    }
    // Who runs the skirting round a doorway's reveal: the first room counted
    // that sees it; and whether a counted room meets it on the other side.
    let mut passages: Vec<(FurnitureId, RoomId, usize)> = Vec::new();
    for (room, faces, _) in &counted {
        for hole in faces.iter().flat_map(|f| &f.holes) {
            if let HoleKind::Passage { id } = hole.kind {
                match passages.iter_mut().find(|p| p.0 == id) {
                    Some(p) => p.2 += 1,
                    None => passages.push((id, room.id, 1)),
                }
            }
        }
    }
    let mut runs = Vec::new();
    let mut skipped = Vec::new();
    for (room, faces, room_skipped) in &counted {
        skipped.extend(room_skipped.iter().cloned());
        runs.extend(room_runs(home, room, faces, spec, &passages));
    }
    let rooms = ids
        .iter()
        .map(|id| room_total(*id, runs.iter().filter(|r| r.room == *id)))
        .collect::<Vec<_>>();
    let mut pieces_needed: Vec<(RoomId, f64)> = Vec::new();
    for run in &runs {
        let mut from = 0.0;
        for cut in run
            .joints
            .iter()
            .map(|j| j.at + start_allowance(run, spec))
            .chain(std::iter::once(run.need))
        {
            pieces_needed.push((run.room, cut - from));
            from = cut;
        }
    }
    let (pieces, bars) = cut_bars(&pieces_needed, spec.bar_length, spec.kerf);
    let total: f64 = runs.iter().map(|r| r.length).sum();
    let need: f64 = runs.iter().map(|r| r.need).sum();
    let mut caps = [0, 0];
    for run in &runs {
        for (k, end) in run.ends.iter().enumerate() {
            if end.capped() {
                caps[k] += 1;
            }
        }
    }
    let fasteners = if spec.system == System::Fitted && spec.fastener_spacing > 0.0 {
        runs.iter()
            .map(|r| (r.length / spec.fastener_spacing - 1e-9).ceil().max(0.0) as usize + 1)
            .sum()
    } else {
        0
    };
    let tubes = if spec.system == System::Mitred && spec.tube_m > 0.0 && total > 0.0 {
        (total / 100.0 / spec.tube_m - 1e-9).ceil() as usize
    } else {
        0
    };
    Ok(SkirtingEstimate {
        spec: spec.clone(),
        length: round2(total / 100.0),
        bars,
        bars_at_least: (need / spec.bar_length - 1e-9).ceil().max(0.0) as usize,
        pieces,
        inside_corners: rooms.iter().map(|r| r.inside_corners).sum(),
        outside_corners: rooms.iter().map(|r| r.outside_corners).sum(),
        connectors: rooms.iter().map(|r| r.joints).sum(),
        hidden_joints: rooms.iter().map(|r| r.hidden_joints).sum(),
        caps,
        fasteners,
        tubes,
        rooms,
        runs,
        skipped,
    })
}

/// Refuses sizes no skirting has.
fn check(spec: &Skirting) -> Result<(), EstimateError> {
    if !(50.0..=600.0).contains(&spec.bar_length) {
        return Err(EstimateError::Spec("bar_length must be 50 to 600 cm"));
    }
    if !(1.0..=40.0).contains(&spec.height) || !(0.0..=10.0).contains(&spec.depth) {
        return Err(EstimateError::Spec(
            "height must be 1 to 40 cm and depth 0 to 10 cm",
        ));
    }
    if !(0.0..=40.0).contains(&spec.casing) || !(0.0..=2.0).contains(&spec.kerf) {
        return Err(EstimateError::Spec(
            "casing must be 0 to 40 cm and kerf 0 to 2 cm",
        ));
    }
    let spacing = spec.fastener_spacing;
    if !(spacing == 0.0 || (10.0..=300.0).contains(&spacing))
        || !(0.0..=100.0).contains(&spec.tube_m)
    {
        return Err(EstimateError::Spec(
            "fastener_spacing must be 0 or 10 to 300 cm and tube_m 0 to 100",
        ));
    }
    Ok(())
}

/// Rounded to the hundredth.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Board a mitred run takes before its left end's wall, cm.
fn start_allowance(run: &Run, spec: &Skirting) -> f64 {
    if spec.system == System::Mitred && run.ends[0].outside() {
        spec.depth
    } else {
        0.0
    }
}

/// The totals of one room's runs.
fn room_total<'a>(room: RoomId, runs: impl Iterator<Item = &'a Run>) -> RoomSkirting {
    let (mut length, mut inside, mut outside, mut reveals) = (0.0, 0, 0, 0);
    let (mut doors, mut built_ins, mut joints, mut hidden) = (0, 0, 0, 0);
    for run in runs {
        length += run.length;
        joints += run.joints.len();
        hidden += run.joints.iter().filter(|j| j.hidden).count();
        for end in run.ends {
            match end {
                End::Inside => inside += 1,
                End::Outside => outside += 1,
                End::Reveal { .. } => reveals += 1,
                End::Door { .. } => doors += 1,
                End::Fixed { .. } => built_ins += 1,
                End::Room | End::Open => {}
            }
        }
    }
    RoomSkirting {
        room,
        length: round2(length / 100.0),
        // Each corner is the end of two runs; the turn into a reveal is the
        // room's alone.
        inside_corners: inside / 2,
        outside_corners: outside / 2 + reveals,
        doors,
        built_ins,
        joints,
        hidden_joints: hidden,
    }
}

/// One edge of the room's outline inside the walls.
struct Edge {
    a: Point2,
    u: (f64, f64),
    len: f64,
    /// What stops the skirting along it.
    stops: Vec<Stop>,
    /// Stretches furniture against the wall hides.
    hide: Vec<(f64, f64)>,
    /// The walls along it, `[t0, t1]` and id.
    walls: Vec<(f64, f64, WallId)>,
}

impl Edge {
    /// The point `t` cm along the edge.
    fn at(&self, t: f64) -> Point2 {
        Point2::new(self.a.x + self.u.0 * t, self.a.y + self.u.1 * t)
    }

    /// The stretches with skirting, and what each end meets — `None` at the
    /// edge's own ends, before the corners are known.
    fn kept(&self) -> Vec<(f64, f64, Option<End>, Option<End>)> {
        let mut stops = self.stops.clone();
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut out = Vec::new();
        let (mut pos, mut before): (f64, Option<End>) = (0.0, None);
        for (t0, t1, end) in stops {
            if t0 > pos + 0.5 {
                out.push((pos, t0, before, Some(end)));
            }
            if t1 >= pos {
                pos = t1;
                before = Some(end);
            }
        }
        if self.len > pos + 0.5 {
            out.push((pos, self.len, before, None));
        }
        out
    }

    /// What stops the skirting at `t` (an edge's end), if anything.
    fn stop_at(&self, t: f64) -> Option<End> {
        self.stops
            .iter()
            .filter(|s| s.0 <= t + 0.5 && s.1 >= t - 0.5)
            .map(|s| s.2)
            .next()
    }
}

/// The room's rings of outline with the room on their left, as points.
fn rings(home: &Home, room: &Room) -> Vec<Vec<Point2>> {
    let mut out = Vec::new();
    for poly in inner_outline(home, room) {
        for ring in std::iter::once(poly.exterior()).chain(poly.interiors()) {
            let mut pts = points(ring);
            if pts.len() < 3 {
                continue;
            }
            // The left of the longest edge must look into the room.
            let n = pts.len();
            let k = (0..n)
                .max_by(|&i, &j| {
                    pts[i]
                        .distance(pts[(i + 1) % n])
                        .total_cmp(&pts[j].distance(pts[(j + 1) % n]))
                })
                .unwrap_or(0);
            let (p, q) = (pts[k], pts[(k + 1) % n]);
            let len = p.distance(q).max(1e-9);
            let probe = geo::Point::new(
                f64::midpoint(p.x, q.x) - (q.y - p.y) / len * 0.5,
                f64::midpoint(p.y, q.y) + (q.x - p.x) / len * 0.5,
            );
            if !poly.contains(&probe) {
                pts.reverse();
            }
            out.push(pts);
        }
    }
    out
}

/// A ring's points, the closing one dropped and straight runs joined.
fn points(line: &LineString<f64>) -> Vec<Point2> {
    let mut pts: Vec<Point2> = line.0.iter().map(|c| Point2::new(c.x, c.y)).collect();
    if pts.len() > 1 && pts[0].distance(pts[pts.len() - 1]) < 1e-6 {
        pts.pop();
    }
    join_collinear(pts)
}

/// The runs of one room.
fn room_runs(
    home: &Home,
    room: &Room,
    faces: &[Face],
    spec: &Skirting,
    passages: &[(FurnitureId, RoomId, usize)],
) -> Vec<Run> {
    let mut runs = Vec::new();
    for pts in rings(home, room) {
        let n = pts.len();
        let edges: Vec<Edge> = (0..n)
            .map(|i| edge(home, pts[i], pts[(i + 1) % n], faces, spec))
            .collect();
        let kept: Vec<_> = edges.iter().map(Edge::kept).collect();
        for (i, e) in edges.iter().enumerate() {
            let prev = (i + n - 1) % n;
            let next = (i + 1) % n;
            for &(t0, t1, left, right) in &kept[i] {
                let left = left.unwrap_or_else(|| {
                    corner(&edges[prev], e, &kept[prev], &kept[i])
                        .or_else(|| edges[prev].stop_at(edges[prev].len))
                        .unwrap_or(End::Open)
                });
                let right = right.unwrap_or_else(|| {
                    corner(e, &edges[next], &kept[i], &kept[next])
                        .or_else(|| edges[next].stop_at(0.0))
                        .unwrap_or(End::Open)
                });
                let mid = f64::midpoint(t0, t1);
                let wall = e
                    .walls
                    .iter()
                    .find(|w| w.0 <= mid && mid <= w.1)
                    .map(|w| w.2);
                let hide: Vec<(f64, f64)> = e
                    .hide
                    .iter()
                    .filter_map(|&(h0, h1)| {
                        let (h0, h1) = (h0.max(t0) - t0, h1.min(t1) - t0);
                        (h1 > h0).then_some((h0, h1))
                    })
                    .collect();
                runs.push(run(
                    room.id,
                    wall,
                    (e.at(t0), e.at(t1)),
                    [left, right],
                    &hide,
                    false,
                    spec,
                ));
            }
        }
    }
    // Round the reveals of the doorways this room runs.
    for face in faces {
        let thickness = home.wall(face.wall).map_or(0.0, |w| w.thickness);
        for hole in &face.holes {
            let HoleKind::Passage { id } = hole.kind else {
                continue;
            };
            let Some(&(_, owner, seen)) = passages.iter().find(|p| p.0 == id) else {
                continue;
            };
            if owner != room.id || hole.z[0] >= spec.height || thickness < 1.0 {
                continue;
            }
            let far = if seen > 1 { End::Room } else { End::Open };
            for x in [hole.x[0], hole.x[1]] {
                let a = face.at(x);
                let b = Point2::new(
                    a.x + face.outward.0 * thickness,
                    a.y + face.outward.1 * thickness,
                );
                runs.push(run(
                    room.id,
                    Some(face.wall),
                    (a, b),
                    [End::Room, far],
                    &[],
                    true,
                    spec,
                ));
            }
        }
    }
    runs
}

/// The corner between edge `a` and the next edge `b`, when the skirting
/// reaches it on both: inside where the outline turns into the room.
fn corner(
    a: &Edge,
    b: &Edge,
    kept_a: &[(f64, f64, Option<End>, Option<End>)],
    kept_b: &[(f64, f64, Option<End>, Option<End>)],
) -> Option<End> {
    let a_reaches = kept_a.last().is_some_and(|k| k.1 >= a.len - 0.5);
    let b_reaches = kept_b.first().is_some_and(|k| k.0 <= 0.5);
    if !(a_reaches && b_reaches) {
        return None;
    }
    let turn = a.u.0 * b.u.1 - a.u.1 * b.u.0;
    Some(if turn > 0.0 {
        End::Inside
    } else {
        End::Outside
    })
}

/// The edge from `a` to `b` with what stops and hides the skirting on it,
/// from the faces lying along it.
fn edge(home: &Home, a: Point2, b: Point2, faces: &[Face], spec: &Skirting) -> Edge {
    let len = a.distance(b).max(1e-9);
    let u = ((b.x - a.x) / len, (b.y - a.y) / len);
    let mut e = Edge {
        a,
        u,
        len,
        stops: Vec::new(),
        hide: Vec::new(),
        walls: Vec::new(),
    };
    for f in faces {
        let cross = f.dir.0 * u.1 - f.dir.1 * u.0;
        let off = (f.start.x - a.x) * -u.1 + (f.start.y - a.y) * u.0;
        if cross.abs() > 1e-3 || off.abs() > 0.5 {
            continue;
        }
        let along = if f.dir.0 * u.0 + f.dir.1 * u.1 > 0.0 {
            1.0
        } else {
            -1.0
        };
        let t_start = (f.start.x - a.x) * u.0 + (f.start.y - a.y) * u.1;
        let to_t = |x: f64| {
            let t = t_start + along * x;
            t.clamp(0.0, len)
        };
        let span = |x0: f64, x1: f64| {
            let (p, q) = (to_t(x0), to_t(x1));
            (p.min(q), p.max(q))
        };
        let (w0, w1) = span(0.0, f.length);
        if w1 - w0 < 0.5 {
            continue;
        }
        e.walls.push((w0, w1, f.wall));
        for hole in &f.holes {
            if hole.z[0] >= spec.height {
                continue;
            }
            let (x0, x1, end) = match hole.kind {
                HoleKind::Door { id } | HoleKind::Window { id } => (
                    hole.x[0] - spec.casing,
                    hole.x[1] + spec.casing,
                    End::Door { id },
                ),
                HoleKind::Passage { id } => (hole.x[0], hole.x[1], End::Reveal { id }),
                HoleKind::BuiltIn { id, .. } => {
                    let loose = home
                        .furniture
                        .iter()
                        .find(|p| p.id == id)
                        .is_some_and(|p| LOOSE.contains(&p.catalog.as_str()));
                    if spec.behind_built_ins || loose {
                        continue;
                    }
                    (hole.x[0], hole.x[1], End::Fixed { id })
                }
            };
            let (t0, t1) = span(x0, x1);
            if t1 > t0 {
                e.stops.push((t0, t1, end));
            }
        }
        // Fixed pieces other than joinery stop it too; built-ins come with
        // the face's holes, their parts' heights measured.
        let low = spec.height;
        let fixed = move |p: &newera_core::Furniture| {
            !is_built_in(p) && p.elevation < low && FIXED.contains(&p.catalog.as_str())
        };
        for (x, piece) in pieces_against(home, f, &fixed) {
            let (t0, t1) = span(x[0], x[1]);
            e.stops.push((t0, t1, End::Fixed { id: piece.id }));
        }
        let hides = move |p: &newera_core::Furniture| p.elevation < low && hides(p);
        for (x, _) in pieces_against(home, f, &hides) {
            e.hide.push(span(x[0], x[1]));
        }
    }
    // No wall: no skirting.
    e.walls.sort_by(|p, q| p.0.total_cmp(&q.0));
    let mut pos = 0.0;
    let mut open = Vec::new();
    for &(w0, w1, _) in &e.walls {
        if w0 > pos + 0.5 {
            open.push((pos, w0, End::Open));
        }
        pos = f64::max(pos, w1);
    }
    if len > pos + 0.5 {
        open.push((pos, len, End::Open));
    }
    e.stops.extend(open);
    e
}

/// A run with its joints placed.
fn run(
    room: RoomId,
    wall: Option<WallId>,
    (start, end): (Point2, Point2),
    ends: [End; 2],
    hide: &[(f64, f64)],
    reveal: bool,
    spec: &Skirting,
) -> Run {
    let length = start.distance(end);
    let mitred = spec.system == System::Mitred;
    let allow = |e: End| {
        if mitred && e.outside() {
            spec.depth
        } else {
            0.0
        }
    };
    let (before, after) = (allow(ends[0]), allow(ends[1]));
    let need = length + before + after;
    let shifted: Vec<(f64, f64)> = hide.iter().map(|h| (h.0 + before, h.1 + before)).collect();
    // A joint goes on the wall, not in a mitre's allowance: every board
    // covers some of it.
    let wall_span = (before + 1.0, before + length - 1.0);
    let joints = joints(need, spec.bar_length, &shifted, wall_span)
        .into_iter()
        .map(|(at, hidden)| Joint {
            at: (at - before).clamp(0.0, length),
            hidden,
        })
        .collect();
    Run {
        room,
        wall,
        start,
        end,
        length,
        need,
        ends,
        joints,
        reveal,
    }
}

/// Where to join the boards of a run `need` cm long: as few joints as
/// boards of `bar` cm allow, each as far along as it can go `within` the
/// wall, inside a `hide` stretch when one is in reach without adding a
/// joint. Gives each
/// joint's place and whether it is hidden.
fn joints(need: f64, bar: f64, hide: &[(f64, f64)], within: (f64, f64)) -> Vec<(f64, bool)> {
    let more = |x: f64| ((x / bar - 1e-9).ceil().max(1.0) as usize) - 1;
    let total = more(need);
    let mut out = Vec::new();
    let mut s = 0.0;
    while need - s > bar + 1e-9 && out.len() < total {
        // Joints still to place after this one, and how far back this one
        // may go without needing another.
        let after = (total - out.len() - 1) as f64;
        let lo = (need - (after + 1.0) * bar).max(s + 1.0).max(within.0);
        let hi = (s + bar).min(within.1).max(lo);
        let hidden = hide
            .iter()
            .filter_map(|&(a, b)| {
                let (a, b) = ((a + MARGIN).max(lo), (b - MARGIN).min(hi));
                (a <= b).then_some(b)
            })
            .fold(None, |best: Option<f64>, b| {
                Some(best.map_or(b, |x| x.max(b)))
            });
        let at = hidden.unwrap_or(hi);
        out.push((at, hidden.is_some()));
        s = at;
    }
    out
}

/// Cuts the pieces from boards, longest first, each from the offcut that
/// fits it best and a new board only when none does. Gives the pieces and
/// the boards used.
fn cut_bars(pieces: &[(RoomId, f64)], bar: f64, kerf: f64) -> (Vec<BarPiece>, usize) {
    let mut order: Vec<&(RoomId, f64)> = pieces.iter().filter(|p| p.1 > 1e-3).collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));
    // (board, where what is left on it starts)
    let mut free: Vec<(usize, f64)> = Vec::new();
    let mut out = Vec::new();
    let mut bars = 0;
    for &&(room, len) in &order {
        // A whole board needs no cut.
        let takes = |at: f64| {
            if at < 1e-9 && len >= bar - 1e-6 {
                len
            } else {
                len + kerf
            }
        };
        let fit = free
            .iter()
            .enumerate()
            .filter(|(_, f)| bar - f.1 >= takes(f.1) - 1e-6)
            .min_by(|a, b| (bar - a.1.1).total_cmp(&(bar - b.1.1)))
            .map(|(k, _)| k);
        let k = if let Some(k) = fit {
            k
        } else {
            free.push((bars, 0.0));
            bars += 1;
            free.len() - 1
        };
        let (index, at) = free[k];
        out.push(BarPiece {
            room,
            bar: index,
            at: (at * 10.0).round() / 10.0,
            length: (len * 10.0).round() / 10.0,
        });
        let used = at + takes(at);
        if bar - used >= KEEP {
            free[k].1 = used;
        } else {
            free.remove(k);
        }
    }
    (out, bars)
}

#[cfg(test)]
mod tests {
    use super::*;
    use newera_core::{Furniture, Opening, OpeningKind, Wall};

    /// A room `w` × `d` cm inside four 15 cm walls; the inside starts at
    /// (7.5, 7.5) and wall 1 runs along y = 0.
    fn room(w: f64, d: f64) -> Home {
        let mut home = Home::default();
        home.wall_height = 270.0;
        let (x1, y1) = (w + 15.0, d + 15.0);
        let corners = [(0.0, 0.0), (x1, 0.0), (x1, y1), (0.0, y1)];
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            let mut wall = Wall::new(
                WallId(k as u64 + 1),
                Point2::new(a.0, a.1),
                Point2::new(b.0, b.1),
            );
            wall.thickness = 15.0;
            wall.height = 270.0;
            home.walls.push(wall);
        }
        home.rooms.push(Room::new(
            RoomId(10),
            "Sala",
            corners.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
        ));
        home
    }

    /// An opening `width` wide centered `x` cm along wall 1.
    fn opening(id: u64, kind: OpeningKind, x: f64, width: f64) -> Furniture {
        Furniture {
            id: FurnitureId(id),
            catalog: match kind {
                OpeningKind::Door => "door",
                OpeningKind::Passage => "passage",
                OpeningKind::Window => "window",
            }
            .into(),
            position: Point2::new(x, 0.0),
            width,
            depth: 15.0,
            height: 210.0,
            opening: Some(Opening {
                kind,
                ..Opening::default()
            }),
            ..Furniture::default()
        }
    }

    /// A piece `w` × `d` standing on the floor against wall 1, its left
    /// end `x` cm along the wall.
    fn against(id: u64, catalog: &str, x: f64, w: f64, d: f64) -> Furniture {
        Furniture {
            id: FurnitureId(id),
            catalog: catalog.into(),
            name: catalog.into(),
            position: Point2::new(x + w / 2.0, 7.5 + d / 2.0),
            width: w,
            depth: d,
            height: 80.0,
            ..Furniture::default()
        }
    }

    fn count(home: &Home, spec: &Skirting) -> SkirtingEstimate {
        skirting(home, &[RoomId(10)], spec).unwrap()
    }

    #[test]
    fn a_plain_room_has_four_inside_corners_and_its_boards_cut() {
        let est = count(&room(400.0, 300.0), &Skirting::default());
        assert_eq!(est.length, 14.0);
        assert_eq!(est.runs.len(), 4);
        assert_eq!((est.inside_corners, est.outside_corners), (4, 0));
        assert_eq!(est.caps, [0, 0]);
        // 400 → 250 + 150 and 300 → 250 + 50, twice: four whole boards, the
        // two 150s from two more, the 50s from their offcuts.
        assert_eq!(est.connectors, 4);
        assert_eq!((est.bars, est.bars_at_least), (6, 6));
        // 400 / 50 + 1 and 300 / 50 + 1, twice.
        assert_eq!(est.fasteners, 2 * (9 + 7));
        assert_eq!(est.tubes, 0);
    }

    #[test]
    fn a_door_stops_it_at_its_casing_with_two_end_caps() {
        let mut home = room(400.0, 300.0);
        home.furniture
            .push(opening(20, OpeningKind::Door, 200.0, 80.0));
        let est = count(&home, &Skirting::default());
        // 80 cm of door and 7 cm of casing each side.
        assert!((est.length - (14.0 - 0.94)).abs() < 0.005, "{}", est.length);
        assert_eq!(est.caps, [1, 1]);
        assert_eq!(est.rooms[0].doors, 2);
        assert_eq!(est.inside_corners, 4);
        // No casing: to the jamb.
        let spec = Skirting {
            casing: 0.0,
            ..Skirting::default()
        };
        assert!((count(&home, &spec).length - 13.2).abs() < 0.005);
    }

    #[test]
    fn a_doorway_without_a_door_gets_its_reveal_skirted() {
        let mut home = room(400.0, 300.0);
        home.furniture
            .push(opening(21, OpeningKind::Passage, 200.0, 90.0));
        let est = count(&home, &Skirting::default());
        // 90 cm of doorway less, both sides of the 15 cm reveal more.
        assert!(
            (est.length - (14.0 - 0.9 + 0.3)).abs() < 0.005,
            "{}",
            est.length
        );
        let reveals: Vec<&Run> = est.runs.iter().filter(|r| r.reveal).collect();
        assert_eq!(reveals.len(), 2);
        assert!(reveals.iter().all(|r| (r.length - 15.0).abs() < 1e-6));
        // Turning into the reveal is an outside corner each side; no caps.
        assert_eq!((est.inside_corners, est.outside_corners), (4, 2));
        assert_eq!(est.caps, [0, 0]);
    }

    #[test]
    fn mitred_skirting_takes_more_at_outside_corners_and_adhesive() {
        let mut home = room(400.0, 300.0);
        home.furniture
            .push(opening(21, OpeningKind::Passage, 200.0, 90.0));
        let spec = Skirting {
            system: System::Mitred,
            ..Skirting::default()
        };
        let est = count(&home, &spec);
        let extra: f64 = est.runs.iter().map(|r| r.need - r.length).sum();
        // The two runs turning into the reveal and the reveal runs' corners
        // with them: four mitres of 2 cm. The far side of the reveal, in a
        // room not counted, is left open.
        assert!((extra - 8.0).abs() < 1e-6, "{extra}");
        assert_eq!(est.fasteners, 0);
        assert_eq!(est.tubes, 2, "13.4 m at 10 m a cartridge");
    }

    #[test]
    fn joints_go_behind_a_sofa_and_not_behind_a_desk() {
        // 600 cm of wall: two joints. A sofa from 320 to 520 cm along it
        // takes one of them.
        let mut home = room(600.0, 300.0);
        home.furniture
            .push(against(30, "sofa-3", 7.5 + 320.0, 200.0, 90.0));
        let est = count(&home, &Skirting::default());
        let north: Vec<&Run> = est
            .runs
            .iter()
            .filter(|r| r.wall == Some(WallId(1)))
            .collect();
        assert_eq!(north.len(), 1);
        let run = north[0];
        assert_eq!(run.joints.len(), 2);
        let hidden: Vec<&Joint> = run.joints.iter().filter(|j| j.hidden).collect();
        assert_eq!(hidden.len(), 1, "{:?}", run.joints);
        let t = hidden[0].at / run.length;
        let x = run.start.x + (run.end.x - run.start.x) * t;
        assert!((7.5 + 320.0..=7.5 + 520.0).contains(&x), "{x}");
        assert_eq!(est.caps, [0, 0], "a sofa does not stop the skirting");
        // A desk on legs hides nothing.
        home.furniture[0].catalog = "desk".into();
        let est = count(&home, &Skirting::default());
        assert_eq!(est.hidden_joints, 0);
    }

    #[test]
    fn fixed_pieces_stop_it_and_loose_ones_do_not() {
        let mut home = room(400.0, 300.0);
        home.furniture
            .push(against(40, "base-cabinet", 7.5 + 100.0, 120.0, 60.0));
        home.furniture
            .push(against(41, "dishwasher", 7.5 + 220.0, 60.0, 60.0));
        home.furniture
            .push(against(42, "bookcase", 7.5 + 300.0, 80.0, 30.0));
        let est = count(&home, &Skirting::default());
        // The cabinet and the dishwasher side by side: 180 cm without, one
        // cap at each side; the bookcase stands in front of it.
        assert!((est.length - (14.0 - 1.8)).abs() < 0.005, "{}", est.length);
        assert_eq!(est.caps, [1, 1]);
        assert_eq!(est.rooms[0].built_ins, 2);
        // Asked to, it runs behind the built-in but not the dishwasher.
        let spec = Skirting {
            behind_built_ins: true,
            ..Skirting::default()
        };
        assert!((count(&home, &spec).length - (14.0 - 0.6)).abs() < 0.005);
        // A wardrobe stands in front of it and hides a joint.
        home.furniture.clear();
        home.furniture
            .push(against(44, "wardrobe", 7.5 + 100.0, 180.0, 60.0));
        let est = count(&home, &Skirting::default());
        assert_eq!(est.length, 14.0);
        assert_eq!(est.caps, [0, 0]);
        assert_eq!(est.hidden_joints, 1, "the north wall's joint");
        // A wall cabinet hangs above it.
        home.furniture.clear();
        let mut high = against(43, "wall-cabinet", 7.5 + 100.0, 120.0, 35.0);
        high.elevation = 150.0;
        home.furniture.push(high);
        assert_eq!(count(&home, &Skirting::default()).length, 14.0);
    }

    #[test]
    fn a_joint_stays_on_the_wall_not_in_a_mitre() {
        // 249 cm of wall and a 2 cm mitre: 251 cm of board from 250 cm
        // boards. The joint at 248 cm leaves 248 and 3 cm, both on the wall,
        // not 249 and a 2 cm piece of mitre alone.
        let j = joints(251.0, 250.0, &[], (1.0, 248.0));
        assert_eq!(j, [(248.0, false)]);
        assert!(joints(240.0, 250.0, &[], (1.0, 239.0)).is_empty());
    }

    #[test]
    fn a_room_twice_once_and_nonsense_refused() {
        let home = room(400.0, 300.0);
        let est = skirting(&home, &[RoomId(10), RoomId(10)], &Skirting::default()).unwrap();
        assert_eq!(est.length, 14.0);
        let spec = Skirting {
            bar_length: 20.0,
            ..Skirting::default()
        };
        assert!(skirting(&home, &[RoomId(10)], &spec).is_err());
        assert!(skirting(&home, &[RoomId(99)], &Skirting::default()).is_err());
        assert!(!usually_skirted(&Room::new(RoomId(1), "Banheiro", vec![])));
        assert!(usually_skirted(&Room::new(RoomId(1), "Quarto", vec![])));
    }
}
