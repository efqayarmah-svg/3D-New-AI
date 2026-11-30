//! The faces of a room's walls as flat strips of surface: how long each one
//! is from corner to corner, how high the ceiling is along it, and what sits
//! in it or against it — doors, windows and built-in joinery.
//!
//! The room's outline gives the faces: each edge of it that runs along a
//! wall face is the stretch of that face the room sees, measured between the
//! room's own corners (the inside lengths a tape measure gives, not the
//! centerline). Stretches of an edge with no wall behind them, an opening
//! between two rooms, are left out.

use geo::{Area, BooleanOps, Contains, MultiPolygon, Polygon};
use newera_core::{
    CeilingTriangle, Furniture, FurnitureId, Home, OpeningKind, Point2, Room, RoomId, RunBlock,
    RunObstacle, Wall, WallId, room_ceiling, to_polygon, wall_run,
};
use serde::Serialize;

/// A room edge closer than this to a wall face lies on it, cm.
const ON_FACE: f64 = 3.0;
/// Gaps up to this between two walls along one room edge are a corner or a
/// joint, not an opening, cm (the thickest wall there is) — between two
/// walls only where their footprints meet across it.
const JOINT: f64 = 45.0;
/// How far in front of a face a built-in piece may stand and still cover
/// it, cm.
const AGAINST: f64 = 8.0;

/// What takes a piece of a face away.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum HoleKind {
    Door {
        id: FurnitureId,
    },
    Window {
        id: FurnitureId,
    },
    /// An open passage, without a leaf.
    Passage {
        id: FurnitureId,
    },
    /// Joinery or a fitted cabinet standing against the face.
    BuiltIn {
        id: FurnitureId,
        name: String,
    },
}

impl HoleKind {
    /// The element that makes the hole.
    pub fn id(&self) -> FurnitureId {
        match self {
            Self::Door { id }
            | Self::Window { id }
            | Self::Passage { id }
            | Self::BuiltIn { id, .. } => *id,
        }
    }

    /// True for a door, a window or a passage.
    pub fn is_opening(&self) -> bool {
        !matches!(self, Self::BuiltIn { .. })
    }
}

/// A rectangle of the face, in the face's own frame: `x` cm from the face's
/// start corner, `z` cm above the floor.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hole {
    pub x: [f64; 2],
    pub z: [f64; 2],
    #[serde(flatten)]
    pub kind: HoleKind,
}

/// One wall face as a room sees it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Face {
    pub room: RoomId,
    pub wall: WallId,
    /// `1.0` for the wall's left face (start → end), `-1.0` for the right.
    pub side: f64,
    /// Corner to corner, cm.
    pub length: f64,
    /// The face's start corner on the plan.
    pub start: Point2,
    /// Unit direction along the face, from `start`.
    pub dir: (f64, f64),
    /// Unit direction from the room into the wall.
    pub outward: (f64, f64),
    /// Ceiling height above the floor at `x` cm, sampled every few cm:
    /// `(x, height)` pairs, sorted, covering `0..=length`.
    pub ceiling: Vec<(f64, f64)>,
    pub holes: Vec<Hole>,
}

impl Face {
    /// Ceiling height at `x`, cm, interpolated between samples.
    pub fn ceiling_at(&self, x: f64) -> f64 {
        let s = &self.ceiling;
        match s.iter().position(|&(sx, _)| sx >= x) {
            None => s.last().map_or(0.0, |p| p.1),
            Some(0) => s[0].1,
            Some(i) => {
                let ((x0, h0), (x1, h1)) = (s[i - 1], s[i]);
                if x1 - x0 < 1e-9 {
                    h1
                } else {
                    h0 + (h1 - h0) * (x - x0) / (x1 - x0)
                }
            }
        }
    }

    /// Highest ceiling between `a` and `b`, cm.
    pub fn ceiling_max(&self, a: f64, b: f64) -> f64 {
        self.ceiling
            .iter()
            .filter(|(x, _)| (a..=b).contains(x))
            .map(|p| p.1)
            .fold(self.ceiling_at(a).max(self.ceiling_at(b)), f64::max)
    }

    /// Which way the wall stands from the room, clockwise from geographic
    /// north in degrees (0 north, 90 east), by the home's compass.
    pub fn bearing(&self, compass: &newera_core::Compass) -> f64 {
        bearing(self.outward, compass)
    }

    /// The point on the plan `x` cm along the face.
    pub fn at(&self, x: f64) -> Point2 {
        Point2::new(self.start.x + self.dir.0 * x, self.start.y + self.dir.1 * x)
    }
}

/// Whether the home is in Brazil, by its compass's country: what is sold
/// there comes in its own packs.
pub(crate) fn in_brazil(home: &Home) -> bool {
    home.compass.country.as_deref().is_some_and(|c| {
        c.eq_ignore_ascii_case("BR")
            || c.eq_ignore_ascii_case("Brasil")
            || c.eq_ignore_ascii_case("Brazil")
    })
}

/// A plan direction as a bearing, clockwise from geographic north in
/// degrees. The plan's y grows downwards and north is `north_degrees`
/// clockwise from the plan's up.
pub fn bearing(dir: (f64, f64), compass: &newera_core::Compass) -> f64 {
    let t = compass.north_degrees.to_radians();
    let north = (t.sin(), -t.cos());
    let east = (t.cos(), t.sin());
    let n = dir.0 * north.0 + dir.1 * north.1;
    let e = dir.0 * east.0 + dir.1 * east.1;
    e.atan2(n).to_degrees().rem_euclid(360.0)
}

/// What a face could not be read from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Skipped {
    pub room: RoomId,
    pub wall: WallId,
    /// Why, in the words of the drawing.
    pub why: &'static str,
}

/// The wall faces of `room`, going round its outline, and the walls along it
/// that could not be measured (arcs).
pub fn room_faces(home: &Home, room: &Room) -> (Vec<Face>, Vec<Skipped>) {
    let view = home.level_view(room.level);
    let ceiling = room_ceiling(home, room);
    let fallback = home
        .resolve_level(room.level)
        .and_then(|id| home.level(id))
        .map_or(home.wall_height, |l| l.height);
    let mut faces = Vec::new();
    let mut skipped = Vec::new();
    let outlines = view.wall_outlines();
    for (p, q, inward) in inner_edges(room, &outlines) {
        let len = p.distance(q);
        let dir = ((q.x - p.x) / len, (q.y - p.y) / len);
        let mut spans: Vec<(f64, f64, &Wall, f64)> = Vec::new();
        for w in &view.walls {
            let Some((t0, t1, side)) = along_face(w, p, dir, len) else {
                continue;
            };
            if w.is_arc() {
                if !skipped.iter().any(|s: &Skipped| s.wall == w.id) {
                    skipped.push(Skipped {
                        room: room.id,
                        wall: w.id,
                        why: "curved wall",
                    });
                }
                continue;
            }
            spans.push((t0, t1, w, side));
        }
        if spans.is_empty() {
            // An edge along a curved wall is a chord of it, parallel to nothing.
            let out = Point2::new(
                f64::midpoint(p.x, q.x) - inward.0 * 2.0,
                f64::midpoint(p.y, q.y) - inward.1 * 2.0,
            );
            for (w, outline) in view.walls.iter().zip(&outlines) {
                if w.is_arc()
                    && outline.len() >= 3
                    && to_polygon(outline).contains(&geo::Point::new(out.x, out.y))
                    && !skipped.iter().any(|s: &Skipped| s.wall == w.id)
                {
                    skipped.push(Skipped {
                        room: room.id,
                        wall: w.id,
                        why: "curved wall",
                    });
                }
            }
        }
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Wall behind the edge `t` cm along it: a footprint just outside it.
        let walled = |t: f64| {
            let at = geo::Point::new(p.x + dir.0 * t - inward.0, p.y + dir.1 * t - inward.1);
            outlines
                .iter()
                .any(|o| o.len() >= 3 && to_polygon(o).contains(&at))
        };
        // Close corners and joints, split overlaps halfway; a gap with no
        // wall behind it is an opening and stays open.
        for k in 0..spans.len() {
            // To the edge's end only where a wall meets it there: a wall
            // stopping short of the corner leaves an open end.
            let start = spans[0].0;
            if k == 0 && start <= JOINT && (start <= 1.0 || walled(start / 2.0)) {
                spans[0].0 = 0.0;
            }
            let end = spans[k].1;
            if k + 1 == spans.len()
                && len - end <= JOINT
                && (len - end <= 1.0 || walled(f64::midpoint(end, len)))
            {
                spans[k].1 = len;
            }
            if k + 1 < spans.len() {
                let (end, next) = (spans[k].1, spans[k + 1].0);
                let mid = f64::midpoint(end, next);
                if next - end <= 1.0 || (next - end <= JOINT && walled(mid)) {
                    spans[k].1 = mid;
                    spans[k + 1].0 = mid;
                }
            }
        }
        for (t0, t1, w, side) in spans {
            if t1 - t0 < 1.0 {
                continue;
            }
            let start = Point2::new(p.x + dir.0 * t0, p.y + dir.1 * t0);
            let length = t1 - t0;
            let height = |x: f64| {
                let at = Point2::new(
                    start.x + dir.0 * x + inward.0 * 2.0,
                    start.y + dir.1 * x + inward.1 * 2.0,
                );
                ceiling_height(&ceiling, at).unwrap_or_else(|| wall_top(w, at, fallback))
            };
            let steps = (length / 20.0).ceil().max(1.0) as usize;
            let samples = (0..=steps)
                .map(|s| {
                    let x = length * s as f64 / steps as f64;
                    (x, height(x))
                })
                .collect();
            let mut face = Face {
                room: room.id,
                wall: w.id,
                side,
                length,
                start,
                dir,
                outward: (-inward.0, -inward.1),
                ceiling: samples,
                holes: Vec::new(),
            };
            face.holes = holes(home, w, side, &face);
            faces.push(face);
        }
    }
    (faces, skipped)
}

/// The floor of a room inside its walls: the room's outline less the
/// walls' outlines, slivers left outside the walls dropped. What a floor or a
/// ceiling covers.
pub fn inner_outline(home: &Home, room: &Room) -> Vec<Polygon<f64>> {
    inner_shape(room, &home.level_view(room.level).wall_outlines())
}

/// [`inner_outline`] with the storey's wall outlines already at hand.
fn inner_shape(room: &Room, outlines: &[Vec<Point2>]) -> Vec<Polygon<f64>> {
    if room.points.len() < 3 {
        return Vec::new();
    }
    let shape = to_polygon(&room.points);
    let walls = MultiPolygon::new(
        outlines
            .iter()
            .filter(|o| o.len() >= 3)
            .map(|o| to_polygon(o))
            .collect(),
    );
    let total = shape.unsigned_area().max(1.0);
    shape
        .difference(&walls)
        .into_iter()
        .filter(|poly| {
            let area = poly.unsigned_area();
            area >= 2000.0 || area >= total * 0.05
        })
        .collect()
}

/// The room's outline less the walls: the edges of what is left run along
/// the wall faces the room sees, whether the room was drawn on the walls'
/// centerlines or on their faces. Each edge comes with the unit direction
/// pointing into the room. Collinear edges in a row are joined.
fn inner_edges(room: &Room, outlines: &[Vec<Point2>]) -> Vec<(Point2, Point2, (f64, f64))> {
    let mut out = Vec::new();
    for poly in &inner_shape(room, outlines) {
        for ring in std::iter::once(poly.exterior()).chain(poly.interiors()) {
            let mut pts: Vec<Point2> = ring.0.iter().map(|c| Point2::new(c.x, c.y)).collect();
            if pts.len() > 1 && pts[0].distance(pts[pts.len() - 1]) < 1e-6 {
                pts.pop();
            }
            let pts = join_collinear(pts);
            let n = pts.len();
            for i in 0..n {
                let (p, q) = (pts[i], pts[(i + 1) % n]);
                let len = p.distance(q);
                if len < 1.0 {
                    continue;
                }
                let dir = ((q.x - p.x) / len, (q.y - p.y) / len);
                let left = (-dir.1, dir.0);
                let mid = Point2::new(f64::midpoint(p.x, q.x), f64::midpoint(p.y, q.y));
                let probe = geo::Point::new(mid.x + left.0 * 0.5, mid.y + left.1 * 0.5);
                let inward = if poly.contains(&probe) {
                    left
                } else {
                    (dir.1, -dir.0)
                };
                out.push((p, q, inward));
            }
        }
    }
    out
}

/// Drops the vertices that sit on a straight line between their neighbours.
pub(crate) fn join_collinear(mut pts: Vec<Point2>) -> Vec<Point2> {
    let mut changed = true;
    while changed && pts.len() > 3 {
        changed = false;
        let n = pts.len();
        for i in 0..n {
            let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (ab, bc) = (a.distance(b), b.distance(c));
            let cross = (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
            let dot = (b.x - a.x) * (c.x - b.x) + (b.y - a.y) * (c.y - b.y);
            if ab < 0.05 || bc < 0.05 || (cross.abs() <= 0.002 * ab * bc && dot > 0.0) {
                pts.remove(i);
                changed = true;
                break;
            }
        }
    }
    pts
}

/// Where the room edge from `p` along `dir` (`len` cm) runs on a face of `w`:
/// the stretch `t0..t1` of the edge and the face's side.
fn along_face(w: &Wall, p: Point2, dir: (f64, f64), len: f64) -> Option<(f64, f64, f64)> {
    let wl = w.start.distance(w.end);
    if wl < 1.0 {
        return None;
    }
    let u = ((w.end.x - w.start.x) / wl, (w.end.y - w.start.y) / wl);
    if (u.0 * dir.1 - u.1 * dir.0).abs() > 0.02 {
        return None;
    }
    let q = Point2::new(p.x + dir.0 * len, p.y + dir.1 * len);
    let frame = |pt: Point2| {
        let (dx, dy) = (pt.x - w.start.x, pt.y - w.start.y);
        (dx * u.0 + dy * u.1, -dx * u.1 + dy * u.0)
    };
    let ((ap, bp), (aq, bq)) = (frame(p), frame(q));
    let half = w.thickness / 2.0;
    let side = if (bp - half).abs() <= ON_FACE && (bq - half).abs() <= ON_FACE {
        1.0
    } else if (bp + half).abs() <= ON_FACE && (bq + half).abs() <= ON_FACE {
        -1.0
    } else {
        return None;
    };
    // The wall's extent along the edge, in edge parameters.
    let along = u.0 * dir.0 + u.1 * dir.1; // ±1
    let to_t = |a: f64| (a - ap) * along;
    let (t0, t1) = {
        let (x, y) = (to_t(0.0), to_t(wl));
        (x.min(y).max(0.0), x.max(y).min(len))
    };
    let _ = aq;
    (t1 - t0 > 1.0).then_some((t0, t1, side))
}

/// Height of a room's declared ceiling over `at`, if it has one there.
fn ceiling_height(ceiling: &[CeilingTriangle], at: Point2) -> Option<f64> {
    ceiling
        .iter()
        .find(|t| inside(&t.points, at))
        .map(|t| t.height_at(at))
}

/// Point in triangle, edges included.
fn inside(t: &[Point2; 3], p: Point2) -> bool {
    let cross = |a: Point2, b: Point2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    let (d1, d2, d3) = (cross(t[0], t[1]), cross(t[1], t[2]), cross(t[2], t[0]));
    let eps = 1e-6;
    let neg = d1 < -eps || d2 < -eps || d3 < -eps;
    let pos = d1 > eps || d2 > eps || d3 > eps;
    !(neg && pos)
}

/// The wall's own top over `at`, for a room with no ceiling drawn.
fn wall_top(w: &Wall, at: Point2, fallback: f64) -> f64 {
    let base = if w.height > 0.0 { w.height } else { fallback };
    match w.height_at_end {
        Some(end) => {
            let wl = w.start.distance(w.end).max(1e-9);
            let t = (((at.x - w.start.x) * (w.end.x - w.start.x)
                + (at.y - w.start.y) * (w.end.y - w.start.y))
                / (wl * wl))
                .clamp(0.0, 1.0);
            base + (end - base) * t
        }
        None => base,
    }
}

/// Fitted pieces that cover the wall behind them: joinery builds except
/// sofas, and the catalog's fitted cabinets and wall panels.
pub fn is_built_in(piece: &Furniture) -> bool {
    if let Some(kind) = piece.properties.get("joinery:kind") {
        return kind != "sofa";
    }
    matches!(
        piece.catalog.as_str(),
        "wardrobe" | "base-cabinet" | "wall-cabinet" | "basin-cabinet" | "sink-counter" | "panel"
    )
}

/// A piece anywhere in the home, groups included.
fn find(home: &Home, id: FurnitureId) -> Option<&Furniture> {
    /// Depth-first search for `id` among `list` and its groups.
    fn walk(list: &[Furniture], id: FurnitureId) -> Option<&Furniture> {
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

/// Top-level pieces standing against `face` that `keep` picks, as the
/// stretch `[x0, x1]` of the face they cover and the piece.
pub fn pieces_against<'a>(
    home: &'a Home,
    face: &Face,
    keep: &dyn Fn(&Furniture) -> bool,
) -> Vec<([f64; 2], &'a Furniture)> {
    let Some(w) = home.walls.iter().find(|w| w.id == face.wall) else {
        return Vec::new();
    };
    let Some(run) = wall_run(home, w.id, face.side, AGAINST, (0.0, 100_000.0), &|f| {
        f.opening.is_some() || !keep(f)
    }) else {
        return Vec::new();
    };
    let wl = w.start.distance(w.end).max(1e-9);
    let u = ((w.end.x - w.start.x) / wl, (w.end.y - w.start.y) / wl);
    let along = u.0 * face.dir.0 + u.1 * face.dir.1;
    let a0 = (face.start.x - w.start.x) * u.0 + (face.start.y - w.start.y) * u.1;
    let to_x = |a: f64| (a - a0) * along;
    let mut out: Vec<([f64; 2], &Furniture)> = Vec::new();
    for o in &run.obstacles {
        let RunBlock::Piece { id, .. } = &o.block else {
            continue;
        };
        let Some(piece) = home.furniture.iter().find(|f| f.id == *id) else {
            continue;
        };
        let (a, b) = (to_x(o.from), to_x(o.to));
        let x = [a.min(b).max(0.0), a.max(b).min(face.length)];
        if x[1] - x[0] >= 0.5 && !out.iter().any(|(_, p)| p.id == piece.id) {
            out.push((x, piece));
        }
    }
    out
}

/// Doors, windows and built-ins on the face, in its frame.
fn holes(home: &Home, w: &Wall, side: f64, face: &Face) -> Vec<Hole> {
    let Some(run) = wall_run(home, w.id, side, AGAINST, (0.0, 100_000.0), &|f| {
        f.opening.is_none() && !is_built_in(f)
    }) else {
        return Vec::new();
    };
    let wl = w.start.distance(w.end).max(1e-9);
    let u = ((w.end.x - w.start.x) / wl, (w.end.y - w.start.y) / wl);
    let along = u.0 * face.dir.0 + u.1 * face.dir.1;
    let a0 = (face.start.x - w.start.x) * u.0 + (face.start.y - w.start.y) * u.1;
    let to_x = |a: f64| (a - a0) * along;
    let mut obstacles = run.obstacles;
    obstacles.extend(flush(home, w, side, &obstacles));
    let mut out = Vec::new();
    for o in &obstacles {
        let (kind, piece) = match &o.block {
            RunBlock::Opening { id, .. } => {
                let Some(piece) = find(home, *id) else {
                    continue;
                };
                // Only openings in this wall, not doors swinging past it.
                let (dx, dy) = (piece.position.x - w.start.x, piece.position.y - w.start.y);
                if (-dx * u.1 + dy * u.0).abs() > w.thickness / 2.0 + 2.0 {
                    continue;
                }
                let kind = match piece.opening.as_ref().map(|o| o.kind) {
                    Some(OpeningKind::Door) => HoleKind::Door { id: *id },
                    Some(OpeningKind::Passage) => HoleKind::Passage { id: *id },
                    _ => HoleKind::Window { id: *id },
                };
                (kind, piece)
            }
            RunBlock::Piece { id, .. } => {
                let Some(piece) = find(home, *id) else {
                    continue;
                };
                if !is_built_in(piece) {
                    continue;
                }
                (
                    HoleKind::BuiltIn {
                        id: *id,
                        name: piece.name.clone(),
                    },
                    piece,
                )
            }
            RunBlock::Wall(_) => continue,
        };
        let (x0, x1) = {
            let (a, b) = (to_x(o.from), to_x(o.to));
            (a.min(b).max(0.0), a.max(b).min(face.length))
        };
        if x1 - x0 < 0.5 {
            continue;
        }
        // A group covers the wall only where its solid parts do: a cove is as
        // high as the ceiling, its strips only under it. Along the wall it is
        // cut where its parts start and end, so parts side by side keep
        // their own heights; one above another with wall between them, a
        // hole each.
        let spans: Vec<Covered> = if kind.is_opening() {
            vec![((o.from, o.to), vec![piece.height_range()])]
        } else {
            let mut cuts = vec![o.from, o.to];
            cuts.extend(
                part_edges(piece, w)
                    .into_iter()
                    .filter(|a| *a > o.from + 0.5 && *a < o.to - 0.5),
            );
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|a, b| (*a - *b).abs() < 0.5);
            let mut spans: Vec<Covered> = Vec::new();
            for c in cuts.windows(2) {
                let mut ranges = covering(piece, w, side, c[0], c[1]);
                if ranges.is_empty() {
                    ranges = vec![piece.height_range()];
                }
                match spans.last_mut() {
                    Some(last) if last.1 == ranges => last.0.1 = c[1],
                    _ => spans.push(((c[0], c[1]), ranges)),
                }
            }
            spans
        };
        for ((from, to), ranges) in spans {
            let (x0, x1) = {
                let (a, b) = (to_x(from), to_x(to));
                (a.min(b).max(x0), a.max(b).min(x1))
            };
            if x1 - x0 < 0.5 {
                continue;
            }
            for (lo, hi) in ranges {
                let z = [lo.max(0.0), hi];
                if out.iter().any(|h: &Hole| {
                    h.kind.id() == kind.id()
                        && (h.x[0] - x0).abs() < 1e-6
                        && (h.x[1] - x1).abs() < 1e-6
                        && (h.z[0] - z[0]).abs() < 1e-6
                }) {
                    continue;
                }
                out.push(Hole {
                    x: [x0, x1],
                    z,
                    kind: kind.clone(),
                });
            }
        }
    }
    out.sort_by(|a, b| a.x[0].total_cmp(&b.x[0]));
    out
}

/// Built-ins `wall_run` cannot see: it looks from 1 cm off the face so that
/// the wall's own outline never counts, and so misses a panel thinner than
/// that fitted flat to the wall. Their stretches along the wall, cm, for
/// those `found` does not already have.
fn flush(home: &Home, w: &Wall, side: f64, found: &[RunObstacle]) -> Vec<RunObstacle> {
    let wl = w.start.distance(w.end);
    if wl < 1.0 {
        return Vec::new();
    }
    let u = ((w.end.x - w.start.x) / wl, (w.end.y - w.start.y) / wl);
    let n = (-u.1 * side, u.0 * side);
    let face = w.thickness / 2.0;
    let mut out = Vec::new();
    for top in &home.level_view(w.level).furniture {
        if top.opening.is_some() || !is_built_in(top) {
            continue;
        }
        // What `wall_run` found of this group already; its other parts may
        // still be flat on the wall beyond.
        let seen: Vec<(f64, f64)> = found
            .iter()
            .filter(|o| matches!(&o.block, RunBlock::Piece { id, .. } if *id == top.id))
            .map(|o| (o.from, o.to))
            .collect();
        // Each solid part its own stretch, merged only where they touch:
        // two panels with a gap between them leave the gap bare.
        let mut spans: Vec<(f64, f64)> = Vec::new();
        for leaf in top.visible_leaves() {
            if leaf.opening.is_some() || leaf.height <= 2.0 {
                continue;
            }
            let (mut a0, mut a1, mut b0, mut b1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
            for c in leaf.projected_footprint() {
                let (dx, dy) = (c.x - w.start.x, c.y - w.start.y);
                let (a, b) = (dx * u.0 + dy * u.1, dx * n.0 + dy * n.1);
                (a0, a1) = (a0.min(a), a1.max(a));
                (b0, b1) = (b0.min(b), b1.max(b));
            }
            if b0 <= face + AGAINST && b1 > face + 0.1 && a1 > 0.5 && a0 < wl - 0.5 {
                spans.push((a0.max(0.0), a1.min(wl)));
            }
        }
        spans.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut merged: Vec<(f64, f64)> = Vec::new();
        for (from, to) in spans {
            match merged.last_mut() {
                Some(last) if from <= last.1 + 0.5 => last.1 = last.1.max(to),
                _ => merged.push((from, to)),
            }
        }
        for (from, to) in merged.into_iter().flat_map(|span| less(span, &seen)) {
            if to - from > 0.5 {
                out.push(RunObstacle {
                    from,
                    to,
                    block: RunBlock::Piece {
                        id: top.id,
                        catalog: top.catalog.clone(),
                    },
                });
            }
        }
    }
    out
}

/// `span` less every stretch of `cut`.
fn less(span: (f64, f64), cut: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = vec![span];
    for &(c0, c1) in cut {
        out = out
            .into_iter()
            .flat_map(|(a, b)| {
                if c1 <= a || c0 >= b {
                    vec![(a, b)]
                } else {
                    [(a, c0), (c1, b)]
                        .into_iter()
                        .filter(|(x, y)| y - x > 0.5)
                        .collect()
                }
            })
            .collect();
    }
    out
}

/// A stretch along the wall, cm, and the heights covered over it.
type Covered = ((f64, f64), Vec<(f64, f64)>);

/// Where the solid parts of `piece` start and end along `w`, cm from its
/// start.
fn part_edges(piece: &Furniture, w: &Wall) -> Vec<f64> {
    let wl = w.start.distance(w.end).max(1e-9);
    let u = ((w.end.x - w.start.x) / wl, (w.end.y - w.start.y) / wl);
    let mut out = Vec::new();
    for leaf in piece.visible_leaves() {
        if leaf.opening.is_some() || leaf.height <= 2.0 {
            continue;
        }
        let along: Vec<f64> = leaf
            .projected_footprint()
            .iter()
            .map(|c| (c.x - w.start.x) * u.0 + (c.y - w.start.y) * u.1)
            .collect();
        out.push(along.iter().copied().fold(f64::MAX, f64::min));
        out.push(along.iter().copied().fold(f64::MIN, f64::max));
    }
    out
}

/// Heights the solid parts of `piece` cover against the face `side` of `w`
/// between `from` and `to` cm along the wall, merged only where they touch
/// (a base and a wall cabinet leave the wall between them); none if no part
/// stands there.
fn covering(piece: &Furniture, w: &Wall, side: f64, from: f64, to: f64) -> Vec<(f64, f64)> {
    let wl = w.start.distance(w.end).max(1e-9);
    let u = ((w.end.x - w.start.x) / wl, (w.end.y - w.start.y) / wl);
    let n = (-u.1 * side, u.0 * side);
    let face = w.thickness / 2.0;
    let mut ranges: Vec<(f64, f64)> = Vec::new();
    for leaf in piece.visible_leaves() {
        if leaf.opening.is_some() || leaf.height <= 2.0 {
            continue;
        }
        let (mut a0, mut a1, mut b0, mut b1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for c in leaf.projected_footprint() {
            let (dx, dy) = (c.x - w.start.x, c.y - w.start.y);
            let (a, b) = (dx * u.0 + dy * u.1, dx * n.0 + dy * n.1);
            (a0, a1) = (a0.min(a), a1.max(a));
            (b0, b1) = (b0.min(b), b1.max(b));
        }
        let along = a1 - from > 0.25 && to - a0 > 0.25;
        let against = b0 <= face + AGAINST && b1 > face + 0.1;
        if !(along && against) {
            continue;
        }
        ranges.push(leaf.height_range());
    }
    ranges.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (lo, hi) in ranges {
        match merged.last_mut() {
            Some(last) if lo <= last.1 + 1.0 => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}
