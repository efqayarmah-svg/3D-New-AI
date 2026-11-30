//! Roofs generated over an outline — the walls of a storey or a set of
//! rooms — of any convex shape or any shape with right angles: hip roofs
//! that slope on every side, gable roofs whose ends are walls, and shed
//! roofs that slope one way.
//!
//! A hip roof over a rectangle is the lowest of the four planes rising
//! from its sides. An outline with right angles is covered by its maximal
//! rectangles, and its roof is the highest of their hip roofs: over an L,
//! the two wings' roofs meet in a valley at the inner corner and a hip at
//! the outer one, as a builder would frame it. That is what a straight
//! skeleton gives for these outlines, found with nothing but half-planes
//! and polygon differences. Each face becomes a sloping panel (a pitched
//! solid cut to the face's outline), so walls fitted to the roof
//! ([`crate::fit_commands`]) follow it, and so do skylights.

use geo::{BooleanOps, Coord, LineString, MultiPolygon, Polygon};

use crate::command::Command;
use crate::document::Document;
use crate::elements::Room;
use crate::error::{CoreError, CoreResult};
use crate::furniture::{Furniture, SolidShape};
use crate::geometry::{Point2, signed_area};
use crate::home::Home;
use crate::ids::{ElementId, FurnitureId, LevelId};

/// Refused: an outline of fewer than three corners, or around no area.
pub const ROOF_NO_OUTLINE: &str = "a roof needs an outline of at least 3 corners around some area";
/// Refused: a gable over a convex outline without right angles.
pub const ROOF_GABLE_NEEDS_RIGHT_ANGLES: &str =
    "a gable roof needs an outline with right angles; use kind=hip or shed";
/// Refused: a hip or gable over an outline neither convex nor with right angles.
pub const ROOF_NEEDS_RIGHT_ANGLES: &str = "a hip or gable roof needs a convex outline or one with right angles; use kind=shed, or several roofs";
/// Refused: the overhang is wider than half a gap between two wings.
pub const ROOF_OVERHANG_CLOSES: &str =
    "the overhang closes a notch of the outline (its eaves would cross); use a smaller overhang";
/// Refused: the outline left no face (it should not happen).
pub const ROOF_NO_FACE: &str = "the outline left no roof face";
/// Refused: a skylight is not over any face.
pub const ROOF_SKYLIGHT_OFF: &str = "a skylight is not over the roof";

/// How a roof slopes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RoofKind {
    /// Slopes on every side, meeting at hips, ridges and valleys.
    #[default]
    Hip,
    /// Slopes on the long sides of each wing; the ends are walls.
    Gable,
    /// One slope, rising from the longest side.
    Shed,
}

impl RoofKind {
    /// Reads `hip`, `gable` or `shed`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "hip" => Some(Self::Hip),
            "gable" | "a-frame" => Some(Self::Gable),
            "shed" => Some(Self::Shed),
            _ => None,
        }
    }
}

/// A glazed opening in a roof: center on the plan, `w` along the eave and
/// `d` up the slope, cm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skylight {
    /// Center on the plan, cm.
    pub at: Point2,
    /// Size along the eave, cm.
    pub w: f64,
    /// Size up the slope, cm.
    pub d: f64,
}

/// What a generated roof looks like.
#[derive(Debug, Clone, PartialEq)]
pub struct RoofParams {
    /// Hip, gable or shed.
    pub kind: RoofKind,
    /// Slope, degrees.
    pub pitch: f64,
    /// How far the eaves (and a gable's rakes) reach past the outline, cm.
    pub overhang: f64,
    /// Panel thickness, cm.
    pub thickness: f64,
    /// Height of the roof's underside over the outline, above the storey floor, cm.
    pub eave: f64,
    /// Color of the panels, `[r, g, b]`.
    pub color: [u8; 3],
    /// Glazed openings, each cut into the face under it.
    pub skylights: Vec<Skylight>,
    /// The roof group's name.
    pub name: String,
}

impl Default for RoofParams {
    /// A 30° hip roof, 30 cm overhang, 12 cm thick, eaves at 250 cm.
    fn default() -> Self {
        Self {
            kind: RoofKind::Hip,
            pitch: 30.0,
            overhang: 30.0,
            thickness: 12.0,
            eave: crate::Wall::DEFAULT_HEIGHT,
            color: [150, 75, 55],
            skylights: Vec::new(),
            name: "Telhado".into(),
        }
    }
}

/// One plane face of a roof: its outline on the plan, the horizontal
/// direction it rises towards (unit), and the height of its underside at
/// `origin`. Height at `p`: `z + slope · (p − origin)·up`.
#[derive(Debug, Clone, PartialEq)]
pub struct RoofFace {
    /// The face on the plan, cm.
    pub outline: Vec<Point2>,
    /// The horizontal direction it rises towards, unit.
    pub up: (f64, f64),
    /// Where `z` is measured, on the plan.
    pub origin: Point2,
    /// Height of the underside at `origin`, cm above the storey floor.
    pub z: f64,
}

/// A plane `z = a·x + b·y + c`, with the direction it rises towards.
#[derive(Debug, Clone, Copy)]
struct Plane {
    a: f64,
    b: f64,
    c: f64,
    up: (f64, f64),
}

impl Plane {
    /// The plane rising at `slope` from the line through `origin`, at height
    /// `z` there, towards `up` (unit).
    fn rising(origin: Point2, up: (f64, f64), z: f64, slope: f64) -> Self {
        Self {
            a: slope * up.0,
            b: slope * up.1,
            c: z - slope * (origin.x * up.0 + origin.y * up.1),
            up,
        }
    }

    /// Whether two planes are the same.
    fn same(&self, other: &Self) -> bool {
        (self.a - other.a).abs() < 1e-9
            && (self.b - other.b).abs() < 1e-9
            && (self.c - other.c).abs() < 1e-6
    }
}

/// `p` turned by `(sin, cos)` around the origin.
fn turn(p: Point2, (sin, cos): (f64, f64)) -> Point2 {
    Point2::new(p.x * cos - p.y * sin, p.x * sin + p.y * cos)
}

/// The ring without repeated or collinear points, counter-clockwise
/// (positive signed area).
fn clean(points: &[Point2]) -> Vec<Point2> {
    let mut ring: Vec<Point2> = Vec::new();
    for &q in points {
        if ring
            .last()
            .is_none_or(|last: &Point2| last.distance(q) > 0.5)
        {
            ring.push(q);
        }
    }
    while ring.len() > 2 && ring[0].distance(ring[ring.len() - 1]) <= 0.5 {
        ring.pop();
    }
    loop {
        let n = ring.len();
        if n < 3 {
            break;
        }
        let straight = (0..n).find(|&i| {
            let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let cross = (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
            cross.abs() <= 0.5 * a.distance(c).max(1.0)
        });
        match straight {
            Some(i) => {
                ring.remove(i);
            }
            None => break,
        }
    }
    if signed_area(&ring) < 0.0 {
        ring.reverse();
    }
    ring
}

/// Unit normal pointing into a counter-clockwise ring from edge `a`→`b`.
fn inward(a: Point2, b: Point2) -> (f64, f64) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = dx.hypot(dy).max(1e-12);
    (-dy / len, dx / len)
}

/// A counter-clockwise ring pushed out by `by` cm on every side (mitred).
fn offset(ring: &[Point2], by: f64) -> Vec<Point2> {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (prev, here, next) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let (n1, n2) = (inward(prev, here), inward(here, next));
            // Out along the bisector, far enough to keep both sides `by` away.
            let (bx, by_) = (n1.0 + n2.0, n1.1 + n2.1);
            let dot = 1.0 + n1.0 * n2.0 + n1.1 * n2.1;
            if dot.abs() < 1e-9 {
                return Point2::new(here.x - n1.0 * by, here.y - n1.1 * by);
            }
            let k = by / dot;
            Point2::new(here.x - bx * k, here.y - by_ * k)
        })
        .collect()
}

/// The ring pushed out by the overhang, refused when that closes a notch:
/// an overhang wider than half a gap between two wings would make the two
/// eaves cross.
fn outer(ring: &[Point2], overhang: f64) -> Result<Vec<Point2>, String> {
    let out = offset(ring, overhang);
    if simple(&out) {
        Ok(out)
    } else {
        Err(ROOF_OVERHANG_CLOSES.into())
    }
}

/// Whether a ring is simple and counter-clockwise: no two sides that are
/// not neighbours touch.
fn simple(ring: &[Point2]) -> bool {
    let n = ring.len();
    if n < 3 || signed_area(ring) <= 0.0 {
        return false;
    }
    let line = |i: usize| {
        geo::Line::new(
            Coord {
                x: ring[i].x,
                y: ring[i].y,
            },
            Coord {
                x: ring[(i + 1) % n].x,
                y: ring[(i + 1) % n].y,
            },
        )
    };
    (0..n).all(|i| {
        (i + 2..n)
            .filter(|&j| !(i == 0 && j == n - 1))
            .all(|j| !geo::Intersects::intersects(&line(i), &line(j)))
    })
}

/// Whether a counter-clockwise ring is convex.
fn convex(ring: &[Point2]) -> bool {
    let n = ring.len();
    (0..n).all(|i| {
        let (a, b, c) = (ring[i], ring[(i + 1) % n], ring[(i + 2) % n]);
        (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x) >= -1e-6
    })
}

/// Whether every side of a ring runs along x or y (within half a cm).
fn rectilinear(ring: &[Point2]) -> bool {
    let n = ring.len();
    (0..n).all(|i| {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        (a.x - b.x).abs() < 0.5 || (a.y - b.y).abs() < 0.5
    })
}

/// The ring as a geo polygon.
fn poly(ring: &[Point2]) -> Polygon<f64> {
    crate::geometry::to_polygon(ring)
}

/// A geo ring back as points, without the closing one.
fn points(line: &LineString<f64>) -> Vec<Point2> {
    let mut out: Vec<Point2> = line.coords().map(|c| Point2::new(c.x, c.y)).collect();
    if out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// Coordinates closer than this are one line of the grid, cm: a wall
/// drawn a few millimetres off does not split a wing into slivers.
const GRID_MERGE: f64 = 2.0;

/// The maximal rectangles inside a rectilinear ring: those that cannot
/// grow on any side without leaving it. Prefix sums over the grid of its
/// coordinates make each "is it all inside" an O(1) question.
fn maximal_rectangles(ring: &[Point2]) -> Vec<Vec<Point2>> {
    let mut xs: Vec<f64> = ring.iter().map(|q| q.x).collect();
    let mut ys: Vec<f64> = ring.iter().map(|q| q.y).collect();
    for v in [&mut xs, &mut ys] {
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < GRID_MERGE);
    }
    if xs.len() < 2 || ys.len() < 2 {
        return Vec::new();
    }
    let shape = poly(ring);
    let (nx, ny) = (xs.len() - 1, ys.len() - 1);
    // sum[i][j]: cells inside among those left of i and above j.
    let mut sum = vec![vec![0_usize; ny + 1]; nx + 1];
    for i in 0..nx {
        for j in 0..ny {
            let c = geo::Point::new(
                f64::midpoint(xs[i], xs[i + 1]),
                f64::midpoint(ys[j], ys[j + 1]),
            );
            let inside = usize::from(geo::Contains::contains(&shape, &c));
            sum[i + 1][j + 1] = inside + sum[i][j + 1] + sum[i + 1][j] - sum[i][j];
        }
    }
    let full = |i0: usize, i1: usize, j0: usize, j1: usize| {
        sum[i1][j1] + sum[i0][j0] - sum[i0][j1] - sum[i1][j0] == (i1 - i0) * (j1 - j0)
    };
    let mut out = Vec::new();
    for i0 in 0..nx {
        for i1 in i0 + 1..=nx {
            for j0 in 0..ny {
                for j1 in j0 + 1..=ny {
                    if !full(i0, i1, j0, j1) {
                        // Taller ones from the same top are not full either.
                        break;
                    }
                    let grows = (i0 > 0 && full(i0 - 1, i1, j0, j1))
                        || (i1 < nx && full(i0, i1 + 1, j0, j1))
                        || (j0 > 0 && full(i0, i1, j0 - 1, j1))
                        || (j1 < ny && full(i0, i1, j0, j1 + 1));
                    if !grows {
                        out.push(vec![
                            Point2::new(xs[i0], ys[j0]),
                            Point2::new(xs[i1], ys[j0]),
                            Point2::new(xs[i1], ys[j1]),
                            Point2::new(xs[i0], ys[j1]),
                        ]);
                    }
                }
            }
        }
    }
    out
}

/// The part of a convex ring where `a·x + b·y + c ≤ 0` (Sutherland–Hodgman).
fn clip(ring: &[Point2], (a, b, c): (f64, f64, f64)) -> Vec<Point2> {
    let f = |q: Point2| a * q.x + b * q.y + c;
    let n = ring.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (p, q) = (ring[i], ring[(i + 1) % n]);
        let (fp, fq) = (f(p), f(q));
        if fp <= 0.0 {
            out.push(p);
        }
        if (fp < 0.0 && fq > 0.0) || (fp > 0.0 && fq < 0.0) {
            let t = fp / (fp - fq);
            out.push(Point2::new(p.x + (q.x - p.x) * t, p.y + (q.y - p.y) * t));
        }
    }
    out
}

/// A piece of the cover and the planes its roof is the lowest of.
struct Piece {
    ring: Vec<Point2>,
    planes: Vec<Plane>,
}

/// Whether the side `a`–`b` lies on the outline all along (within half a
/// centimetre): a gable end there is an outer wall, not a step in the roof.
fn on_outline(a: Point2, b: Point2, outline: &[Point2]) -> bool {
    let n = outline.len();
    (0..=8).all(|k| {
        let t = f64::from(k) / 8.0;
        let q = Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        (0..n).any(|i| q.distance_to_segment(outline[i], outline[(i + 1) % n]) < 0.5)
    })
}

/// The planes of a piece: rising from every side (hip); or for a gable,
/// from the two sides along its ridge, its ends standing as gables where
/// they are outer walls and sloping (a hipped end) where they stop inside
/// the building, so a wing never leaves a step in the roof. The ridge
/// takes the direction that leaves more ends on the outline, then the
/// longer sides, then the first longest side.
fn piece_planes(
    ring: &[Point2],
    kind: RoofKind,
    z: f64,
    slope: f64,
    outline: &[Point2],
) -> Vec<Plane> {
    let n = ring.len();
    let side = |i: usize| (ring[i % n], ring[(i + 1) % n]);
    let plane = |(a, b): (Point2, Point2)| Plane::rising(a, inward(a, b), z, slope);
    if kind != RoofKind::Gable || n != 4 {
        return (0..n).map(|i| plane(side(i))).collect();
    }
    let ends_on = |p: usize| {
        [p + 1, p + 3]
            .iter()
            .filter(|&&i| {
                let (a, b) = side(i);
                on_outline(a, b, outline)
            })
            .count()
    };
    let length = |p: usize| {
        let (a, b) = side(p);
        a.distance(b)
    };
    let first_longest = usize::from(length(1) > length(0) + 0.5);
    let ridge = [0, 1]
        .into_iter()
        .max_by(|&p, &q| {
            ends_on(p)
                .cmp(&ends_on(q))
                .then_with(|| {
                    let (lp, lq) = (length(p), length(q));
                    if (lp - lq).abs() <= 0.5 {
                        std::cmp::Ordering::Equal
                    } else {
                        lp.total_cmp(&lq)
                    }
                })
                .then_with(|| (p == first_longest).cmp(&(q == first_longest)))
        })
        .unwrap_or(first_longest);
    let mut planes = vec![plane(side(ridge)), plane(side(ridge + 2))];
    for end in [ridge + 1, ridge + 3] {
        let (a, b) = side(end);
        if !on_outline(a, b, outline) {
            planes.push(plane((a, b)));
        }
    }
    planes
}

/// The faces of a roof over `outline` (plan cm, the line the eaves are
/// measured from): every plane face on the plan with its slope, the
/// overhang included.
///
/// # Errors
/// An outline with fewer than three corners or no area; a hip or gable
/// over an outline neither convex nor with right angles; a gable over a
/// convex outline without right angles.
pub fn roof_faces(outline: &[Point2], params: &RoofParams) -> Result<Vec<RoofFace>, String> {
    let ring = clean(outline);
    if ring.len() < 3 || signed_area(&ring) < 100.0 {
        return Err(ROOF_NO_OUTLINE.into());
    }
    let slope = params.pitch.clamp(1.0, 85.0).to_radians().tan();
    let overhang = params.overhang.max(0.0);
    // The planes start at the eave height over the outline itself and drop
    // over the overhang.
    let z = params.eave - overhang * slope;
    if params.kind == RoofKind::Shed {
        let n = ring.len();
        let (a, b) = (0..n)
            .map(|i| (ring[i], ring[(i + 1) % n]))
            .reduce(|best, side| {
                // The first of equally long sides.
                if side.0.distance(side.1) > best.0.distance(best.1) + 1e-9 {
                    side
                } else {
                    best
                }
            })
            .unwrap_or((ring[0], ring[1]));
        let up = inward(a, b);
        let origin = Point2::new(a.x - up.0 * overhang, a.y - up.1 * overhang);
        return Ok(vec![RoofFace {
            outline: outer(&ring, overhang)?,
            up,
            origin,
            z,
        }]);
    }
    // Work with the longest side along x, so an outline with right angles
    // turned on the plan has its sides along the axes.
    let n = ring.len();
    let (a, b) = (0..n)
        .map(|i| (ring[i], ring[(i + 1) % n]))
        .max_by(|(a, b), (c, d)| a.distance(*b).total_cmp(&c.distance(*d)))
        .unwrap_or((ring[0], ring[1]));
    let angle = (b.y - a.y).atan2(b.x - a.x);
    let (back, forth) = ((-angle).sin_cos(), angle.sin_cos());
    let local: Vec<Point2> = outer(&ring, overhang)?
        .into_iter()
        .map(|q| turn(q, back))
        .collect();
    let pieces: Vec<Vec<Point2>> = if rectilinear(&local) {
        maximal_rectangles(&local)
    } else if convex(&local) && params.kind == RoofKind::Hip {
        vec![local.clone()]
    } else if convex(&local) {
        return Err(ROOF_GABLE_NEEDS_RIGHT_ANGLES.into());
    } else {
        return Err(ROOF_NEEDS_RIGHT_ANGLES.into());
    };
    let pieces: Vec<Piece> = pieces
        .into_iter()
        .map(|r| Piece {
            planes: piece_planes(&r, params.kind, z, slope, &local),
            ring: r,
        })
        .collect();
    let mut faces = Vec::new();
    for (pi, piece) in pieces.iter().enumerate() {
        for (ei, plane) in piece.planes.iter().enumerate() {
            // Where this plane is the lowest of its piece.
            let mut region = piece.ring.clone();
            for (oi, other) in piece.planes.iter().enumerate() {
                if oi != ei && region.len() >= 3 {
                    region = clip(
                        &region,
                        (plane.a - other.a, plane.b - other.b, plane.c - other.c),
                    );
                }
            }
            if region.len() < 3 || signed_area(&region).abs() < 1.0 {
                continue;
            }
            // Less where another piece's roof is higher (or the same plane,
            // owned by the first piece that has it).
            let mut shown = MultiPolygon::new(vec![poly(&region)]);
            for (qi, other) in pieces.iter().enumerate() {
                if qi == pi {
                    continue;
                }
                let mut above = other.ring.clone();
                for q in &other.planes {
                    if above.len() < 3 {
                        break;
                    }
                    if q.same(plane) {
                        if qi > pi {
                            above.clear();
                        }
                        continue;
                    }
                    // Keep where q > plane: (plane − q) < 0.
                    above = clip(&above, (plane.a - q.a, plane.b - q.b, plane.c - q.c));
                }
                if above.len() >= 3 && signed_area(&above).abs() > 1e-6 {
                    shown = shown.difference(&MultiPolygon::new(vec![poly(&above)]));
                }
            }
            for part in shown.0 {
                let ring = points(part.exterior());
                if ring.len() < 3 || signed_area(&ring).abs() < 1.0 {
                    continue;
                }
                faces.push(RoofFace {
                    outline: ring.into_iter().map(|q| turn(q, forth)).collect(),
                    up: {
                        let u = turn(Point2::new(plane.up.0, plane.up.1), forth);
                        (u.x, u.y)
                    },
                    // Height at the plan origin of the turned frame.
                    origin: Point2::new(0.0, 0.0),
                    z: plane.c,
                });
            }
        }
    }
    if faces.is_empty() {
        return Err(ROOF_NO_FACE.into());
    }
    Ok(faces)
}

/// Height of a face's underside at `p`, for a roof of slope `slope`.
fn face_height(face: &RoofFace, slope: f64, p: Point2) -> f64 {
    face.z + slope * ((p.x - face.origin.x) * face.up.0 + (p.y - face.origin.y) * face.up.1)
}

/// A sloping panel `t` cm thick whose underside covers `ring` on `face`.
fn panel(id: FurnitureId, ring: &[Point2], face: &RoofFace, slope: f64, t: f64) -> Furniture {
    let up = face.up;
    let cos = 1.0 / slope.hypot(1.0);
    // The piece's depth axis runs up the slope, its width axis across.
    let across = (up.1, -up.0);
    let along = |q: Point2| q.x * across.0 + q.y * across.1;
    let rise = |q: Point2| (q.x * up.0 + q.y * up.1) / cos;
    let (x0, x1, y0, y1) = ring.iter().fold(
        (f64::MAX, f64::MIN, f64::MAX, f64::MIN),
        |(a, b, c, d), q| {
            (
                a.min(along(*q)),
                b.max(along(*q)),
                c.min(rise(*q)),
                d.max(rise(*q)),
            )
        },
    );
    let (xm, ym) = (f64::midpoint(x0, x1), f64::midpoint(y0, y1));
    let center = Point2::new(
        across.0 * xm + up.0 * ym * cos,
        across.1 * xm + up.1 * ym * cos,
    );
    // The middle of the slab, half a thickness above its underside.
    let mid = face_height(face, slope, center) + t / 2.0 / cos;
    Furniture {
        id,
        catalog: "box".into(),
        name: "Água do telhado".into(),
        position: center,
        angle: (-up.0).atan2(up.1).to_degrees(),
        pitch: -slope.atan().to_degrees(),
        width: (x1 - x0).max(0.1),
        depth: (y1 - y0).max(0.1),
        height: t,
        elevation: mid - t / 2.0,
        shape: Some(SolidShape::Outline(
            ring.iter()
                .map(|q| [along(*q) - xm, rise(*q) - ym])
                .collect(),
        )),
        ..Furniture::default()
    }
}

/// A rectangle on the plan around `at`: `half.0` along `across`, `half.1`
/// along `up`.
fn oriented(at: Point2, across: (f64, f64), up: (f64, f64), half: (f64, f64)) -> Polygon<f64> {
    let corner = |s: f64, u: f64| Coord {
        x: at.x + across.0 * half.0 * s + up.0 * half.1 * u,
        y: at.y + across.1 * half.0 * s + up.1 * half.1 * u,
    };
    Polygon::new(
        LineString::new(vec![
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
            corner(-1.0, -1.0),
        ]),
        vec![],
    )
}

/// The roof over `outline` as one group of panels (and skylights), on
/// storey `level`, taking its ids from `next_id`.
///
/// # Errors
/// See [`roof_faces`]; also a skylight that is on no face.
pub fn roof_group(
    outline: &[Point2],
    params: &RoofParams,
    level: Option<LevelId>,
    next_id: &mut dyn FnMut() -> FurnitureId,
) -> Result<Furniture, String> {
    let faces = roof_faces(outline, params)?;
    let slope = params.pitch.clamp(1.0, 85.0).to_radians().tan();
    let cos = 1.0 / slope.hypot(1.0);
    let t = params.thickness.max(1.0);
    let mut parts: Vec<(Vec<Point2>, usize, bool)> = faces
        .iter()
        .enumerate()
        .map(|(i, f)| (f.outline.clone(), i, false))
        .collect();
    for sky in &params.skylights {
        // The face it is on, by the face's whole outline (its edges count):
        // an earlier skylight may have split it already.
        let at = geo::Point::new(sky.at.x, sky.at.y);
        let fi = faces
            .iter()
            .position(|f| geo::Intersects::intersects(&poly(&f.outline), &at))
            .ok_or(ROOF_SKYLIGHT_OFF)?;
        let face = &faces[fi];
        let across = (face.up.1, -face.up.0);
        let half = (sky.w.max(1.0) / 2.0, sky.d.max(1.0) / 2.0 * cos);
        let big = 1e5;
        let side = |s: f64| {
            let c = Point2::new(
                sky.at.x + across.0 * s * (half.0 + big),
                sky.at.y + across.1 * s * (half.0 + big),
            );
            oriented(c, across, face.up, (big, big))
        };
        let end = |s: f64| {
            let c = Point2::new(
                sky.at.x + face.up.0 * s * (half.1 + big),
                sky.at.y + face.up.1 * s * (half.1 + big),
            );
            oriented(c, across, face.up, (half.0, big))
        };
        let hole = MultiPolygon::new(vec![oriented(sky.at, across, face.up, half)]);
        // Every opaque piece of that face the opening reaches is cut.
        let (hit, kept): (Vec<_>, Vec<_>) = parts.into_iter().partition(|(ring, f, glass)| {
            *f == fi
                && !glass
                && !MultiPolygon::new(vec![poly(ring)])
                    .intersection(&hole)
                    .0
                    .is_empty()
        });
        parts = kept;
        for (ring, _, _) in hit {
            let shape = MultiPolygon::new(vec![poly(&ring)]);
            for (cut, glass) in [
                (MultiPolygon::new(vec![side(-1.0)]), false),
                (MultiPolygon::new(vec![side(1.0)]), false),
                (MultiPolygon::new(vec![end(-1.0)]), false),
                (MultiPolygon::new(vec![end(1.0)]), false),
                (hole.clone(), true),
            ] {
                for part in shape.intersection(&cut).0 {
                    let r = points(part.exterior());
                    if r.len() >= 3 && signed_area(&r).abs() > 1.0 {
                        parts.push((r, fi, glass));
                    }
                }
            }
        }
    }
    let mut children = Vec::new();
    for (ring, fi, glass) in &parts {
        let thickness = if *glass { (t * 0.3).max(1.0) } else { t };
        let mut piece = panel(next_id(), ring, &faces[*fi], slope, thickness);
        piece.level = level;
        if *glass {
            piece.name = "Claraboia".into();
            piece.color = Some([168, 206, 226]);
            piece.opacity = Some(0.35);
        } else {
            piece.color = Some(params.color);
        }
        children.push(piece);
    }
    let all: Vec<Point2> = faces.iter().flat_map(|f| f.outline.clone()).collect();
    let (lo, hi) = all.iter().fold(
        (
            Point2::new(f64::MAX, f64::MAX),
            Point2::new(f64::MIN, f64::MIN),
        ),
        |(lo, hi), q| {
            (
                Point2::new(lo.x.min(q.x), lo.y.min(q.y)),
                Point2::new(hi.x.max(q.x), hi.y.max(q.y)),
            )
        },
    );
    let (bottom, top) = children.iter().fold((f64::MAX, f64::MIN), |(b, t), c| {
        let (lo, hi) = c.height_range();
        (b.min(lo), t.max(hi))
    });
    Ok(Furniture {
        id: next_id(),
        catalog: "group".into(),
        name: params.name.clone(),
        position: Point2::new(f64::midpoint(lo.x, hi.x), f64::midpoint(lo.y, hi.y)),
        width: (hi.x - lo.x).max(1.0),
        depth: (hi.y - lo.y).max(1.0),
        elevation: bottom,
        height: (top - bottom).max(1.0),
        level,
        children,
        ..Furniture::default()
    })
}

/// The largest ring of a union of polygons, cleaned.
fn largest(shapes: impl IntoIterator<Item = Vec<Point2>>) -> Option<Vec<Point2>> {
    let union = shapes
        .into_iter()
        .filter(|r| r.len() >= 3)
        .fold(MultiPolygon::new(vec![]), |acc, r| {
            acc.union(&MultiPolygon::new(vec![poly(&r)]))
        });
    union
        .0
        .iter()
        .map(|p| clean(&points(p.exterior())))
        .filter(|r| r.len() >= 3)
        .max_by(|a, b| signed_area(a).total_cmp(&signed_area(b)))
}

/// The outer face of the walls of storey `level`: where a roof over them
/// has its eaves.
#[must_use]
pub fn walls_outline(home: &Home, level: Option<LevelId>) -> Option<Vec<Point2>> {
    // Joined as the plan of that storey joins them, not with the walls of
    // the storeys above and below.
    let view = home.level_view(home.resolve_level(level));
    let level = view.resolve_level(level);
    largest(
        view.walls
            .iter()
            .zip(view.wall_outlines())
            .filter(|(w, _)| view.resolve_level(w.level) == level)
            .map(|(_, o)| o),
    )
}

/// The outline of some rooms together.
#[must_use]
pub fn rooms_outline(rooms: &[&Room]) -> Option<Vec<Point2>> {
    largest(rooms.iter().map(|r| r.points.clone()))
}

/// The commands that put a roof over `outline` on the current storey and,
/// when `fit`, make the storey's walls follow it, with the roof's id.
/// `base` is the home they will run on — `doc`'s, or a [`Command::preview`]
/// of it with what the same batch creates first; the ids are taken from
/// `doc`, and nothing changes until the commands are executed.
///
/// # Errors
/// See [`roof_group`].
pub fn roof_commands(
    doc: &mut Document,
    base: &Home,
    outline: &[Point2],
    params: &RoofParams,
    fit: bool,
) -> CoreResult<(FurnitureId, Vec<Command>)> {
    let level = base.current_level();
    let mut home = base.clone();
    let roof = roof_group(outline, params, level, &mut || home.new_furniture_id())
        .map_err(CoreError::InvalidGeometry)?;
    for _ in 0..roof.flatten().len() {
        doc.new_furniture_id();
    }
    let id = roof.id;
    home.furniture.push(roof.clone());
    let mut commands = vec![Command::insert(roof)];
    if fit {
        let walls: Vec<ElementId> = home
            .walls
            .iter()
            .filter(|w| home.resolve_level(w.level) == level)
            .map(|w| ElementId::Wall(w.id))
            .collect();
        let mut fresh = home.clone();
        let fitted = crate::fit_commands(&home, &walls, crate::ROOF_FIT_ABOVE, &mut || {
            fresh.new_wall_id()
        });
        let inserted = fitted
            .iter()
            .filter(|c| matches!(c, Command::Insert { .. }))
            .count();
        for _ in 0..inserted {
            doc.new_wall_id();
        }
        commands.extend(fitted);
    }
    Ok((id, commands))
}

/// Puts a roof over `outline` on the current storey and, when `fit`, makes
/// the storey's walls follow it — one undo step. Returns the roof's id.
///
/// # Errors
/// See [`roof_group`].
pub fn generate_roof(
    doc: &mut Document,
    outline: &[Point2],
    params: &RoofParams,
    fit: bool,
) -> CoreResult<FurnitureId> {
    let base = doc.home().clone();
    let (id, commands) = roof_commands(doc, &base, outline, params, fit)?;
    doc.execute(Command::Batch { commands })?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Corners as points.
    fn ring(c: &[(f64, f64)]) -> Vec<Point2> {
        c.iter().map(|&(x, y)| Point2::new(x, y)).collect()
    }

    /// Highest face over `p`: what the roof is there.
    fn height(faces: &[RoofFace], slope: f64, p: Point2) -> Option<f64> {
        faces
            .iter()
            .filter(|f| geo::Intersects::intersects(&poly(&f.outline), &geo::Point::new(p.x, p.y)))
            .map(|f| face_height(f, slope, p))
            .reduce(f64::max)
    }

    /// Plain parameters: 45°, no overhang, eaves at 0.
    fn plain(kind: RoofKind) -> RoofParams {
        RoofParams {
            kind,
            pitch: 45.0,
            overhang: 0.0,
            eave: 0.0,
            ..RoofParams::default()
        }
    }

    /// A rectangle's hip roof: two trapezoids and two triangles, a ridge
    /// along the middle at half the short side, every face rising inward.
    #[test]
    fn a_rectangle_gets_four_hips() {
        let faces = roof_faces(
            &ring(&[(0.0, 0.0), (1000.0, 0.0), (1000.0, 600.0), (0.0, 600.0)]),
            &plain(RoofKind::Hip),
        )
        .unwrap();
        assert_eq!(faces.len(), 4);
        let mut corners: Vec<usize> = faces.iter().map(|f| clean(&f.outline).len()).collect();
        corners.sort_unstable();
        assert_eq!(corners, [3, 3, 4, 4]);
        let area: f64 = faces.iter().map(|f| signed_area(&f.outline).abs()).sum();
        assert!((area - 600_000.0).abs() < 1.0);
        // The ridge: 300 high along y = 300, from x = 300 to 700.
        for x in [300.0, 500.0, 700.0] {
            let h = height(&faces, 1.0, Point2::new(x, 300.0)).unwrap();
            assert!((h - 300.0).abs() < 1e-6, "{x}: {h}");
        }
        // The hip from the corner: as high as far from both sides.
        let h = height(&faces, 1.0, Point2::new(100.0, 100.0)).unwrap();
        assert!((h - 100.0).abs() < 1e-6);
        let h = height(&faces, 1.0, Point2::new(150.0, 100.0)).unwrap();
        assert!((h - 100.0).abs() < 1e-6, "{h}");
    }

    /// An L of two 400-wide wings: a hip at the outer corner, a valley from
    /// the inner one, both ridges at 200, and eaves at 0 all round.
    #[test]
    fn an_l_meets_in_a_valley() {
        let l = ring(&[
            (0.0, 0.0),
            (1000.0, 0.0),
            (1000.0, 400.0),
            (400.0, 400.0),
            (400.0, 1000.0),
            (0.0, 1000.0),
        ]);
        let faces = roof_faces(&l, &plain(RoofKind::Hip)).unwrap();
        let area: f64 = faces.iter().map(|f| signed_area(&f.outline).abs()).sum();
        assert!(
            (area - 640_000.0).abs() < 1.0,
            "faces cover the L once: {area}"
        );
        let h = |x: f64, y: f64| height(&faces, 1.0, Point2::new(x, y)).unwrap();
        // Ridges along both wings.
        assert!((h(700.0, 200.0) - 200.0).abs() < 1e-6);
        assert!((h(200.0, 700.0) - 200.0).abs() < 1e-6);
        // On the valley from the inner corner (400, 400) to (200, 200).
        assert!((h(350.0, 350.0) - 50.0).abs() < 1e-6, "{}", h(350.0, 350.0));
        assert!((h(300.0, 300.0) - 100.0).abs() < 1e-6);
        // Under the outer hip, as far from both outer sides.
        assert!((h(100.0, 100.0) - 100.0).abs() < 1e-6);
        // Eaves stay at 0 along the inner sides too.
        assert!(h(700.0, 399.0) < 1.0 + 1e-6);
        assert!(h(399.0, 700.0) < 1.0 + 1e-6);
    }

    /// A U of three wings: ridges in all three, valleys at both inner corners.
    #[test]
    fn a_u_has_three_ridges() {
        let u = ring(&[
            (0.0, 0.0),
            (1000.0, 0.0),
            (1000.0, 800.0),
            (700.0, 800.0),
            (700.0, 300.0),
            (300.0, 300.0),
            (300.0, 800.0),
            (0.0, 800.0),
        ]);
        let faces = roof_faces(&u, &plain(RoofKind::Hip)).unwrap();
        let area: f64 = faces.iter().map(|f| signed_area(&f.outline).abs()).sum();
        assert!((area - (800_000.0 - 200_000.0)).abs() < 1.0, "{area}");
        let h = |x: f64, y: f64| height(&faces, 1.0, Point2::new(x, y)).unwrap();
        assert!((h(150.0, 600.0) - 150.0).abs() < 1e-6);
        assert!((h(850.0, 600.0) - 150.0).abs() < 1e-6);
        assert!((h(500.0, 150.0) - 150.0).abs() < 1e-6);
        // Valleys from the inner corners.
        assert!((h(650.0, 250.0) - 50.0).abs() < 1e-6, "{}", h(650.0, 250.0));
        assert!((h(350.0, 250.0) - 50.0).abs() < 1e-6);
    }

    /// A gable over a rectangle slopes on the long sides only: its ends are
    /// vertical, high in the middle.
    #[test]
    fn a_gable_slopes_on_the_long_sides() {
        let faces = roof_faces(
            &ring(&[(0.0, 0.0), (1000.0, 0.0), (1000.0, 600.0), (0.0, 600.0)]),
            &plain(RoofKind::Gable),
        )
        .unwrap();
        assert_eq!(faces.len(), 2);
        let h = height(&faces, 1.0, Point2::new(1.0, 300.0)).unwrap();
        assert!(
            (h - 300.0).abs() < 1e-6,
            "the gable end is at the ridge height"
        );
    }

    /// A gable over a square slopes on two sides, not four: the ridge
    /// follows the first longest side.
    #[test]
    fn a_square_gable_is_not_a_pyramid() {
        let square = ring(&[(0.0, 0.0), (600.0, 0.0), (600.0, 600.0), (0.0, 600.0)]);
        let faces = roof_faces(&square, &plain(RoofKind::Gable)).unwrap();
        assert_eq!(faces.len(), 2);
        let (u, v) = (faces[0].up, faces[1].up);
        assert!(
            (u.0 + v.0).abs() < 1e-9 && (u.1 + v.1).abs() < 1e-9,
            "two opposite slopes"
        );
    }

    /// An outline with many steps — a staircase of 12 treads, 26 distinct
    /// coordinates — is roofed at once, and coordinates a few millimetres
    /// apart count as one.
    #[test]
    fn a_stepped_outline_is_roofed_quickly() {
        let mut pts = vec![(0.0, 0.0)];
        for k in 0..12 {
            let k = f64::from(k);
            pts.push((100.0 * (k + 1.0), 100.0 * k));
            pts.push((100.0 * (k + 1.0), 100.0 * (k + 1.0)));
        }
        pts.push((0.0, 1200.0));
        let started = std::time::Instant::now();
        let faces = roof_faces(&ring(&pts), &plain(RoofKind::Hip)).unwrap();
        assert!(started.elapsed().as_secs_f64() < 5.0);
        assert!(!faces.is_empty());
        let near = ring(&[
            (0.0, 0.0),
            (600.0, 0.0),
            (600.0, 400.0),
            (600.3, 400.0),
            (600.3, 401.0),
            (0.0, 401.0),
        ]);
        assert_eq!(maximal_rectangles(&clean(&near)).len(), 1);
    }

    /// The walls of a storey are joined as its own plan joins them: a wall
    /// upstairs crossing the corner does not change the outline downstairs.
    #[test]
    fn the_outline_is_the_storeys_own() {
        let mut doc = Document::default();
        let walls = |doc: &mut Document, c: &[(f64, f64)], level: Option<LevelId>| {
            let commands = (0..c.len())
                .map(|i| {
                    let (a, b) = (c[i], c[(i + 1) % c.len()]);
                    let mut wall = crate::Wall::new(
                        doc.new_wall_id(),
                        Point2::new(a.0, a.1),
                        Point2::new(b.0, b.1),
                    );
                    wall.level = level;
                    Command::insert(wall)
                })
                .collect();
            doc.execute(Command::Batch { commands }).unwrap();
        };
        let ground = [(0.0, 0.0), (800.0, 0.0), (800.0, 500.0), (0.0, 500.0)];
        walls(&mut doc, &ground, None);
        let alone = signed_area(&walls_outline(doc.home(), None).unwrap());
        let up = crate::ops::add_level(&mut doc, Some("Superior".into()), None).unwrap();
        walls(
            &mut doc,
            &[
                (-100.0, -100.0),
                (300.0, -100.0),
                (300.0, 300.0),
                (-100.0, 300.0),
            ],
            Some(up),
        );
        let base = doc.home().base_level();
        let below = signed_area(&walls_outline(doc.home(), base).unwrap());
        assert!((below - alone).abs() < 1.0, "{below} {alone}");
    }

    /// Two skylights on one face, the second across the strip the first
    /// cut: both get their whole glass, and the opaque panels around them
    /// cover the rest of the face exactly once.
    #[test]
    fn skylights_cut_every_piece_they_reach() {
        let params = RoofParams {
            kind: RoofKind::Shed,
            pitch: 30.0,
            overhang: 0.0,
            skylights: vec![
                Skylight {
                    at: Point2::new(500.0, 200.0),
                    w: 80.0,
                    d: 100.0,
                },
                Skylight {
                    at: Point2::new(450.0, 400.0),
                    w: 80.0,
                    d: 100.0,
                },
            ],
            ..RoofParams::default()
        };
        let square = ring(&[(0.0, 0.0), (1000.0, 0.0), (1000.0, 600.0), (0.0, 600.0)]);
        let mut next = 0;
        let roof = roof_group(&square, &params, None, &mut || {
            next += 1;
            FurnitureId(next)
        })
        .unwrap();
        // Outline areas in each panel's own frame: up the slope, true size.
        let area = |glass: bool| -> f64 {
            roof.children
                .iter()
                .filter(|c| (c.name == "Claraboia") == glass)
                .map(|c| match &c.shape {
                    Some(SolidShape::Outline(p)) => {
                        let ring: Vec<Point2> = p.iter().map(|q| Point2::new(q[0], q[1])).collect();
                        signed_area(&ring).abs()
                    }
                    _ => 0.0,
                })
                .sum()
        };
        assert!(
            (area(true) - 2.0 * 80.0 * 100.0).abs() < 1.0,
            "{}",
            area(true)
        );
        let slope_len = 600.0 / 30.0_f64.to_radians().cos();
        assert!((area(true) + area(false) - 1000.0 * slope_len).abs() < 1.0);
    }

    /// An overhang wider than half the notch of a U would make its eaves
    /// cross: refused, while a wider notch is roofed.
    #[test]
    fn an_overhang_that_closes_a_notch_is_refused() {
        let u = |gap: f64| {
            let (a, b) = (500.0 - gap / 2.0, 500.0 + gap / 2.0);
            ring(&[
                (0.0, 0.0),
                (1000.0, 0.0),
                (1000.0, 800.0),
                (b, 800.0),
                (b, 300.0),
                (a, 300.0),
                (a, 800.0),
                (0.0, 800.0),
            ])
        };
        let params = |kind| RoofParams {
            kind,
            overhang: 30.0,
            ..RoofParams::default()
        };
        for kind in [RoofKind::Shed, RoofKind::Hip, RoofKind::Gable] {
            let err = roof_faces(&u(40.0), &params(kind)).unwrap_err();
            assert_eq!(err, ROOF_OVERHANG_CLOSES);
            assert!(roof_faces(&u(100.0), &params(kind)).is_ok(), "{kind:?}");
        }
    }

    /// A stepped building — a 1000 × 300 wing and a 700 × 600 one from the
    /// same corner — gabled: each wing's ridge runs so its gable ends are
    /// outer walls, so the roof has no step at x = 700.
    #[test]
    fn gable_wings_meet_without_a_step() {
        let stepped = ring(&[
            (0.0, 0.0),
            (1000.0, 0.0),
            (1000.0, 300.0),
            (700.0, 300.0),
            (700.0, 600.0),
            (0.0, 600.0),
        ]);
        let faces = roof_faces(&stepped, &plain(RoofKind::Gable)).unwrap();
        let h = |x: f64, y: f64| height(&faces, 1.0, Point2::new(x, y)).unwrap();
        for y in [50.0, 150.0, 250.0] {
            assert!(
                (h(699.0, y) - h(701.0, y)).abs() < 3.0,
                "{y}: {} {}",
                h(699.0, y),
                h(701.0, y)
            );
        }
        // The deep wing's gable ends are its outer walls at y = 0 and 600.
        assert!((h(350.0, 599.0) - 350.0).abs() < 2.0, "{}", h(350.0, 599.0));
        // An L keeps both gable ends.
        let l = ring(&[
            (0.0, 0.0),
            (1000.0, 0.0),
            (1000.0, 400.0),
            (400.0, 400.0),
            (400.0, 1000.0),
            (0.0, 1000.0),
        ]);
        let faces = roof_faces(&l, &plain(RoofKind::Gable)).unwrap();
        let h = |x: f64, y: f64| height(&faces, 1.0, Point2::new(x, y)).unwrap();
        assert!((h(999.0, 200.0) - 200.0).abs() < 2.0, "{}", h(999.0, 200.0));
        assert!((h(200.0, 999.0) - 200.0).abs() < 2.0);
    }

    /// A shed rises from the longest side; overhang drops its eave below
    /// the eave height by the slope, so over the outline it is exact.
    #[test]
    fn a_shed_rises_from_the_longest_side() {
        let params = RoofParams {
            kind: RoofKind::Shed,
            pitch: 45.0,
            overhang: 50.0,
            eave: 250.0,
            ..RoofParams::default()
        };
        let faces = roof_faces(
            &ring(&[(0.0, 0.0), (1000.0, 0.0), (1000.0, 600.0), (0.0, 600.0)]),
            &params,
        )
        .unwrap();
        assert_eq!(faces.len(), 1);
        let h = |x: f64, y: f64| face_height(&faces[0], 1.0, Point2::new(x, y));
        assert!((h(500.0, 0.0) - 250.0).abs() < 1e-6);
        assert!((h(500.0, 600.0) - 850.0).abs() < 1e-6);
        assert!((h(500.0, -50.0) - 200.0).abs() < 1e-6);
    }

    /// Shapes the method cannot roof are refused with what to do instead.
    #[test]
    fn a_skewed_notch_is_refused() {
        let odd = ring(&[
            (0.0, 0.0),
            (1000.0, 0.0),
            (1000.0, 600.0),
            (500.0, 300.0),
            (0.0, 600.0),
        ]);
        assert!(
            roof_faces(&odd, &plain(RoofKind::Hip))
                .unwrap_err()
                .contains("shed")
        );
        assert!(roof_faces(&odd, &plain(RoofKind::Shed)).is_ok());
        let triangle = ring(&[(0.0, 0.0), (600.0, 0.0), (300.0, 500.0)]);
        assert_eq!(
            roof_faces(&triangle, &plain(RoofKind::Hip)).unwrap().len(),
            3
        );
        assert!(roof_faces(&ring(&[(0.0, 0.0), (1.0, 0.0)]), &plain(RoofKind::Hip)).is_err());
    }

    /// The panels lie on their faces: the roof height read back from the
    /// pieces is the face height, a skylight cuts a glass pane in, and the
    /// walls under a generated roof follow it.
    #[test]
    fn panels_lie_on_the_faces_and_walls_follow() {
        let mut doc = Document::default();
        let corners = [(0.0, 0.0), (800.0, 0.0), (800.0, 500.0), (0.0, 500.0)];
        let mut commands = Vec::new();
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let wall = crate::Wall::new(
                doc.new_wall_id(),
                Point2::new(a.0, a.1),
                Point2::new(b.0, b.1),
            );
            commands.push(Command::insert(wall));
        }
        doc.execute(Command::Batch { commands }).unwrap();
        let outline = walls_outline(doc.home(), None).unwrap();
        assert_eq!(outline.len(), 4);
        let area = signed_area(&outline);
        assert!(area > 800.0 * 500.0, "the outer face of the walls: {area}");
        let params = RoofParams {
            kind: RoofKind::Gable,
            pitch: 30.0,
            skylights: vec![Skylight {
                at: Point2::new(400.0, 120.0),
                w: 80.0,
                d: 100.0,
            }],
            ..RoofParams::default()
        };
        let id = generate_roof(&mut doc, &outline, &params, true).unwrap();
        let home = doc.home();
        let roof = home.furniture.iter().find(|f| f.id == id).unwrap();
        assert!(roof.children.iter().any(|c| c.name == "Claraboia"));
        let slope = 30.0_f64.to_radians().tan();
        // At the middle of the long side the underside is at the eave
        // height plus the slope over half the wall's thickness or so.
        let low = outline.iter().map(|q| q.y).fold(f64::MAX, f64::min);
        let h = crate::roof_height_at(home, Point2::new(200.0, 200.0), 5.0).unwrap();
        let expected = 250.0 + slope * (200.0 - low);
        assert!((h - expected).abs() < 1.0, "{h} {expected}");
        // The gable walls now peak under the ridge.
        let peak = home
            .walls
            .iter()
            .map(|w| w.height.max(w.height_at_end.unwrap_or(0.0)))
            .fold(0.0, f64::max);
        assert!(peak > 250.0 + slope * 240.0, "{peak}");
        doc.undo().unwrap();
        assert!(doc.home().furniture.is_empty());
        assert!(doc.home().walls.iter().all(|w| w.height_at_end.is_none()));
    }
}
