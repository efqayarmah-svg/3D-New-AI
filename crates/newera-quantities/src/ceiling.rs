//! Stretch ceilings: the film a room takes and the parts that hold it.
//!
//! The film is welded from panels one roll wide, laid along the room; the
//! direction is chosen among the room's own walls so that it takes the
//! fewest panels, then the least film, then the shortest seams. A room no
//! wider than the roll is seamless. Round the walls runs the perimeter
//! profile, sold in bars and cut to each side, the short ends from the
//! offcuts of the long ones, with the masking insert along it, a fastener
//! every few centimetres and a piece at every inside and outside corner.
//! Every light on the ceiling needs a mounting platform fixed to the slab
//! before the film goes up — a ring for a spot, a square for a panel, a
//! hook plate for a pendant — and every pipe through it a bypass. The
//! ceiling hangs below the slab by at least what the profile needs, more
//! where recessed lights have to fit above the film.

use geo::{Area, BooleanOps, BoundingRect, Contains, LineString, MultiPolygon, Polygon};
use newera_core::{
    CeilingTriangle, Furniture, FurnitureId, Home, Point2, Room, RoomId, room_ceiling, stair_holes,
    to_polygon,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::faces::inner_outline;
use crate::wallpaper::EstimateError;

/// A film panel narrower than this is not welded on, cm: the last two bands
/// share the rest instead.
const MIN_BAND: f64 = 20.0;
/// Offcuts of profile shorter than this are thrown away, cm.
const KEEP: f64 = 10.0;
/// Room for a recessed spot's housing above the film, cm: the usual LED
/// downlight body with its spring clips.
const SPOT_DEPTH: f64 = 7.0;
/// Room for a recessed LED panel above the film, cm.
const PANEL_DEPTH: f64 = 6.0;
/// A light whose top is this close to the ceiling hangs from it, cm.
const AT_CEILING: f64 = 15.0;

/// The film and the profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct StretchCeiling {
    /// Widest film made in one piece, cm (3.2 m for most PVC film, up to
    /// 5 m and more for wide film and fabric).
    pub film_width: f64,
    /// Length of a bar of perimeter profile, cm.
    pub bar_length: f64,
    /// Least the film hangs below the slab, cm: what the profile needs.
    pub drop: f64,
    /// Fastener spacing along the profile, cm.
    pub fastener_spacing: f64,
}

impl Default for StretchCeiling {
    /// 3.2 m PVC film, 2.5 m bars, 5 cm below the slab, a fastener every
    /// 15 cm.
    fn default() -> Self {
        Self {
            film_width: 320.0,
            bar_length: 250.0,
            drop: 5.0,
            fastener_spacing: 15.0,
        }
    }
}

/// What is fixed to the slab before the film, for a light.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Platform {
    /// A ring for a recessed spot, of the spot's diameter, cm.
    Round { diameter: f64 },
    /// A square frame for a recessed panel, cm.
    Square { width: f64, depth: f64 },
    /// A plate with a hook or a bar for a pendant or a ceiling light.
    Hook,
}

/// A light on the ceiling and what it needs.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fixture {
    pub id: FurnitureId,
    pub name: String,
    pub platform: Platform,
}

/// One panel of film, cm.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Panel {
    pub width: f64,
    pub length: f64,
}

/// The ceiling of one room.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RoomCeiling {
    pub room: RoomId,
    /// Ceiling surface, m² (sloping ceilings measured on the slope).
    pub area: f64,
    /// Along the walls and round columns, m.
    pub perimeter: f64,
    /// Corners where two walls meet inside the room.
    pub inside_corners: usize,
    /// Corners standing into the room (a column, the end of an L).
    pub outside_corners: usize,
    /// Plan angle the panels run at, degrees (0 along the plan's x).
    pub angle: f64,
    pub panels: Vec<Panel>,
    /// Film the panels take, m².
    pub film: f64,
    /// Welded seams, m.
    pub seams: f64,
    pub fixtures: Vec<Fixture>,
    /// Pipes through the ceiling: each needs a bypass.
    pub pipes: Vec<FurnitureId>,
    /// How far below the slab the film hangs, cm.
    pub drop: f64,
    /// What sets the drop: `profile`, or the deepest recessed light.
    pub drop_for: &'static str,
    /// Lowest height of the finished ceiling above the floor, cm.
    pub height: f64,
    /// The slab above slopes.
    pub sloping: bool,
}

/// A piece of profile cut from a bar.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BarPiece {
    pub room: RoomId,
    /// Bar it comes from (0-based) and where on it it starts, cm.
    pub bar: usize,
    pub at: f64,
    pub length: f64,
}

/// The count for every room asked.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CeilingEstimate {
    pub spec: StretchCeiling,
    pub rooms: Vec<RoomCeiling>,
    /// Ceiling surface, m².
    pub area: f64,
    /// Film, m².
    pub film: f64,
    pub seams: f64,
    /// Profile and masking insert, m.
    pub perimeter: f64,
    /// Bars of profile to buy.
    pub bars: usize,
    /// Bars if no centimetre were lost.
    pub bars_at_least: usize,
    pub pieces: Vec<BarPiece>,
    pub fasteners: usize,
    pub inside_corners: usize,
    pub outside_corners: usize,
}

/// Whether a room usually gets a stretch ceiling: any room under a roof.
pub fn usually_ceiled(room: &Room) -> bool {
    use newera_core::vocabulary::{Mention, mentions};
    let said = if room.usage.is_auto() {
        mentions(&room.name)
    } else {
        room.usage.mentions()
    };
    !said.any(&[Mention::Outdoor, Mention::Uncovered])
}

/// Counts the stretch ceilings of `rooms`, the profile cut from one stock
/// of bars so that the offcuts of one room serve another.
pub fn ceilings(
    home: &Home,
    rooms: &[RoomId],
    spec: &StretchCeiling,
) -> Result<CeilingEstimate, EstimateError> {
    if !(50.0..=1000.0).contains(&spec.film_width) {
        return Err(EstimateError::Spec("film_width must be 50 to 1000 cm"));
    }
    if !(50.0..=600.0).contains(&spec.bar_length) {
        return Err(EstimateError::Spec("bar_length must be 50 to 600 cm"));
    }
    if !(0.0..=100.0).contains(&spec.drop) || !(5.0..=100.0).contains(&spec.fastener_spacing) {
        return Err(EstimateError::Spec(
            "drop must be 0 to 100 cm and fastener_spacing 5 to 100 cm",
        ));
    }
    let mut out = Vec::new();
    let mut sides: Vec<(RoomId, f64)> = Vec::new();
    let mut fasteners = 0;
    let mut seen: Vec<RoomId> = Vec::new();
    for id in rooms {
        // A room named twice is counted once.
        if seen.contains(id) {
            continue;
        }
        seen.push(*id);
        let room = home
            .rooms
            .iter()
            .find(|r| r.id == *id)
            .ok_or(EstimateError::NoRoom(*id))?;
        let shapes = under_slab(home, room);
        let rings: Vec<(Vec<Point2>, bool)> = shapes
            .iter()
            .flat_map(|p| {
                std::iter::once((ring(p.exterior()), false))
                    .chain(p.interiors().iter().map(|r| (ring(r), true)))
            })
            .collect();
        let tris = room_ceiling(home, room);
        let (slope, low, sloping) = slab(home, room, &tris);
        let at = |p: Point2| slab_at(&tris, p).unwrap_or(low);
        let (mut inside_corners, mut outside_corners) = (0, 0);
        let mut perimeter = 0.0;
        for (pts, hole) in &rings {
            let (i, o) = corners(pts, *hole);
            inside_corners += i;
            outside_corners += o;
            for k in 0..pts.len() {
                let len = on_slab(pts[k], pts[(k + 1) % pts.len()], &at);
                if len >= 1.0 {
                    perimeter += len;
                    sides.push((room.id, len));
                    fasteners += (len / spec.fastener_spacing).ceil() as usize + 1;
                }
            }
        }
        let plan: f64 = shapes.iter().map(Area::unsigned_area).sum();
        let (angle, panels, seams) = layout(&shapes, spec.film_width, &planes(&tris));
        let film: f64 = panels.iter().map(|p| p.width * p.length).sum();
        let (fixtures, pipes, deepest) = on_ceiling(home, room, &shapes, &at);
        let (drop, drop_for) = if deepest > spec.drop {
            (deepest, "recessed light")
        } else {
            (spec.drop, "profile")
        };
        // A pipe needs a bypass only where it goes through the film.
        let pipes = pipes
            .into_iter()
            .filter(|(_, p, (lo, hi))| {
                let film = at(*p) - drop;
                *lo < film && *hi > film
            })
            .map(|(id, ..)| id)
            .collect();
        out.push(RoomCeiling {
            room: room.id,
            area: round2(plan * slope / 10_000.0),
            perimeter: round2(perimeter / 100.0),
            inside_corners,
            outside_corners,
            angle: (angle * 10.0).round() / 10.0,
            panels,
            film: round2(film / 10_000.0),
            seams: round2(seams / 100.0),
            fixtures,
            pipes,
            drop,
            drop_for,
            height: (low - drop).max(0.0),
            sloping,
        });
    }
    let (pieces, bars) = cut_bars(&sides, spec.bar_length);
    let total: f64 = sides.iter().map(|s| s.1).sum();
    Ok(CeilingEstimate {
        spec: spec.clone(),
        area: round2(out.iter().map(|r| r.area).sum()),
        film: round2(out.iter().map(|r| r.film).sum()),
        seams: round2(out.iter().map(|r| r.seams).sum()),
        perimeter: round2(total / 100.0),
        inside_corners: out.iter().map(|r| r.inside_corners).sum(),
        outside_corners: out.iter().map(|r| r.outside_corners).sum(),
        rooms: out,
        bars,
        bars_at_least: (total / spec.bar_length - 1e-9).ceil().max(0.0) as usize,
        pieces,
        fasteners,
    })
}

/// Rounded to the hundredth.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// The ceiling's surface over the room, cm²: inside the walls, less a
/// stair's void, measured on the slope.
pub(crate) fn ceiling_area(home: &Home, room: &Room) -> f64 {
    let plan: f64 = under_slab(home, room).iter().map(Area::unsigned_area).sum();
    let tris = room_ceiling(home, room);
    let (slope, _, _) = slab(home, room, &tris);
    plan * slope
}

/// The room's outline inside its walls, less the void of a stair climbing
/// through its ceiling to the storey above, as the 3D ceiling cuts it.
fn under_slab(home: &Home, room: &Room) -> Vec<Polygon<f64>> {
    let mut left = MultiPolygon::new(inner_outline(home, room));
    let floor = home.elevation_of(home.resolve_level(room.level));
    let above = home
        .sorted_levels()
        .into_iter()
        .find(|l| !l.is_reference() && l.elevation > floor + 1.0)
        .map(|l| l.id);
    if let Some(above) = above {
        for void in &stair_holes(home, Some(above)) {
            left = left.difference(&to_polygon(void));
        }
    }
    // A room whose slab is known only in part (a pitched roof over half of
    // it, no walls to slope the rest) gets film only where it is known.
    if !room.ceiling_flat && room.points.len() >= 3 {
        let tris = room_ceiling(home, room);
        let known: f64 = tris
            .iter()
            .map(|t| to_polygon(&t.points).unsigned_area())
            .sum();
        if !tris.is_empty() && known < to_polygon(&room.points).unsigned_area() * 0.999 {
            let surface = tris.iter().fold(MultiPolygon::new(Vec::new()), |all, t| {
                all.union(&to_polygon(&t.points))
            });
            left = left.intersection(&surface);
        }
    }
    left.0
        .into_iter()
        .filter(|p| p.unsigned_area() > 1.0)
        .collect()
}

/// One plane of the slab: its plan triangle and its slope.
#[derive(Debug, Clone, Copy)]
struct Plane {
    points: [Point2; 3],
    /// Rise per cm along x and along y.
    gx: f64,
    gy: f64,
}

impl Plane {
    /// How much longer a run in the plan direction `(c, s)` is on it.
    fn stretch(&self, (c, s): (f64, f64)) -> f64 {
        (1.0 + (self.gx * c + self.gy * s).powi(2)).sqrt()
    }
}

/// The slab's planes with their slopes.
fn planes(tris: &[CeilingTriangle]) -> Vec<Plane> {
    tris.iter()
        .filter_map(|t| {
            let [a, b, c] = t.points;
            let [ha, hb, hc] = t.heights;
            let u = (b.x - a.x, b.y - a.y, hb - ha);
            let v = (c.x - a.x, c.y - a.y, hc - ha);
            let n = (
                u.1 * v.2 - u.2 * v.1,
                u.2 * v.0 - u.0 * v.2,
                u.0 * v.1 - u.1 * v.0,
            );
            (n.2.abs() > 1e-9).then(|| Plane {
                points: t.points,
                gx: -n.0 / n.2,
                gy: -n.1 / n.2,
            })
        })
        .collect()
}

/// Length from `a` to `b` along the slab, whose height `slab` gives: the
/// profile on a rising side is longer than its plan. Measured in steps of
/// at most 10 cm, so a side crossing a ridge follows both pitches.
fn on_slab(a: Point2, b: Point2, slab: &dyn Fn(Point2) -> f64) -> f64 {
    let plan = a.distance(b);
    let steps = (plan / 10.0).ceil().max(1.0) as usize;
    let point = |k: usize| {
        let t = k as f64 / steps as f64;
        Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
    };
    (0..steps)
        .map(|k| {
            let (p, q) = (point(k), point(k + 1));
            p.distance(q).hypot(slab(q) - slab(p))
        })
        .sum()
}

/// Height of the slab above `p`, cm, from the triangle under it.
fn slab_at(tris: &[CeilingTriangle], p: Point2) -> Option<f64> {
    tris.iter()
        .find(|t| {
            let [a, b, c] = t.points;
            let side = |x: Point2, y: Point2| (y.x - x.x) * (p.y - x.y) - (y.y - x.y) * (p.x - x.x);
            let (d0, d1, d2) = (side(a, b), side(b, c), side(c, a));
            let tol = 1e-6;
            (d0 >= -tol && d1 >= -tol && d2 >= -tol) || (d0 <= tol && d1 <= tol && d2 <= tol)
        })
        .map(|t| t.height_at(p))
}

/// A ring's points, the closing one dropped and straight runs joined.
fn ring(line: &LineString<f64>) -> Vec<Point2> {
    let mut pts: Vec<Point2> = line.0.iter().map(|c| Point2::new(c.x, c.y)).collect();
    if pts.len() > 1 && pts[0].distance(pts[pts.len() - 1]) < 1e-6 {
        pts.pop();
    }
    crate::faces::join_collinear(pts)
}

/// Inside and outside corners of a ring, as the room sees them: on its
/// outline a corner turning with the outline is inside, one turning against
/// it stands into the room; round a column every corner stands into it.
fn corners(pts: &[Point2], hole: bool) -> (usize, usize) {
    let n = pts.len();
    if n < 3 {
        return (0, 0);
    }
    let signed: f64 = (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    let (mut inside, mut outside) = (0, 0);
    for i in 0..n {
        let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
        let turn = (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
        let with_outline = turn * signed > 0.0;
        if with_outline == hole {
            outside += 1;
        } else {
            inside += 1;
        }
    }
    (inside, outside)
}

/// The panels: along each of the room's wall directions in turn, the one
/// with the fewest panels, then the least film, then the shortest seams,
/// all measured on the slab. Gives the angle, the panels and the seams'
/// length, cm.
fn layout(shapes: &[Polygon<f64>], film_width: f64, planes: &[Plane]) -> (f64, Vec<Panel>, f64) {
    let mut directions: Vec<f64> = Vec::new();
    for poly in shapes {
        for w in poly.exterior().0.windows(2) {
            let (dx, dy) = (w[1].x - w[0].x, w[1].y - w[0].y);
            if dx.hypot(dy) < 20.0 {
                continue;
            }
            let a = dy.atan2(dx).to_degrees().rem_euclid(180.0);
            if !directions.iter().any(|d| {
                let diff = (d - a).abs();
                diff.min(180.0 - diff) < 0.5
            }) {
                directions.push(a);
            }
        }
    }
    if directions.is_empty() {
        directions.push(0.0);
    }
    directions
        .into_iter()
        .map(|angle| {
            let (panels, seams) = panels_along(shapes, angle, film_width, planes);
            (angle, panels, seams)
        })
        .min_by(|a, b| {
            let film = |p: &[Panel]| p.iter().map(|x| x.width * x.length).sum::<f64>();
            a.1.len()
                .cmp(&b.1.len())
                .then(film(&a.1).total_cmp(&film(&b.1)))
                .then(a.2.total_cmp(&b.2))
        })
        .unwrap_or((0.0, Vec::new(), 0.0))
}

/// Panels running at `angle`, each a band one roll wide across the room,
/// as long as the room is within the band; and the seams between them. In
/// plan, cm, unrounded: what is cut is measured, not what is shown.
fn panels_along(
    shapes: &[Polygon<f64>],
    angle: f64,
    film_width: f64,
    planes: &[Plane],
) -> (Vec<Panel>, f64) {
    let (s, c) = angle.to_radians().sin_cos();
    // How much longer the slab is than its plan along and across the
    // panels over the band `lo..hi`: the steepest plane the band crosses, 1
    // where it is flat.
    let factor = |lo: f64, hi: f64, dir: (f64, f64)| {
        planes
            .iter()
            .filter(|p| {
                let bs = p.points.map(|q| -q.x * s + q.y * c);
                let (b0, b1) = (
                    bs.iter().copied().fold(f64::MAX, f64::min),
                    bs.iter().copied().fold(f64::MIN, f64::max),
                );
                b1 > lo + 1e-6 && b0 < hi - 1e-6
            })
            .map(|p| p.stretch(dir))
            .fold(1.0, f64::max)
    };
    let along = (c, s);
    let across = (-s, c);
    // Frame: a along the panels, b across.
    let to_frame = |x: f64, y: f64| (x * c + y * s, -x * s + y * c);
    let from_frame = |a: f64, b: f64| (a * c - b * s, a * s + b * c);
    let mut panels = Vec::new();
    let mut seams = 0.0;
    for poly in shapes {
        let pts: Vec<(f64, f64)> = poly
            .exterior()
            .0
            .iter()
            .map(|p| to_frame(p.x, p.y))
            .collect();
        let (a0, a1) = pts
            .iter()
            .fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.0), r.1.max(p.0)));
        let (b0, b1) = pts
            .iter()
            .fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.1), r.1.max(p.1)));
        let band = |lo: f64, hi: f64| {
            let corners = [
                (a0 - 10.0, lo),
                (a1 + 10.0, lo),
                (a1 + 10.0, hi),
                (a0 - 10.0, hi),
            ];
            Polygon::new(
                LineString::from(
                    corners
                        .iter()
                        .chain(std::iter::once(&corners[0]))
                        .map(|&(a, b)| from_frame(a, b))
                        .collect::<Vec<_>>(),
                ),
                vec![],
            )
        };
        // What of the room lies in a band: each separate piece's length
        // along the panels and width across them. Two arms of a U are two
        // pieces, each its own panel.
        let pieces_in = |lo: f64, hi: f64| -> Vec<(f64, f64)> {
            poly.intersection(&band(lo, hi))
                .iter()
                .filter_map(|piece| {
                    piece.bounding_rect()?;
                    let ext: Vec<(f64, f64)> = piece
                        .exterior()
                        .0
                        .iter()
                        .map(|p| to_frame(p.x, p.y))
                        .collect();
                    let span = |f: fn(&(f64, f64)) -> f64| {
                        let lo = ext.iter().map(f).fold(f64::MAX, f64::min);
                        let hi = ext.iter().map(f).fold(f64::MIN, f64::max);
                        hi - lo
                    };
                    Some((span(|p| p.0), span(|p| p.1)))
                })
                .collect()
        };
        let mut b = b0;
        while b < b1 - 1e-6 {
            // On a slope the film spans less of the plan than its width:
            // as much as the steepest plane under the band lets it.
            let k = factor(b, b + film_width, across);
            let mut top = (b + film_width / k).min(b1);
            // A last band too narrow to weld is not left over: the last two
            // share what is left.
            // — when each half still fits the film on its own slope.
            if b1 - top > 1e-6 && b1 - top < MIN_BAND {
                let mid = f64::midpoint(b, b1);
                let fits =
                    |lo: f64, hi: f64| (hi - lo) * factor(lo, hi, across) <= film_width + 1e-6;
                if fits(b, mid) && fits(mid, b1) {
                    top = mid;
                }
            }
            let (ka, kw) = (factor(b, top, along), factor(b, top, across));
            for (length, width) in pieces_in(b, top) {
                if length > 1e-6 && width > 1e-6 {
                    panels.push(Panel {
                        width: (width * kw).min(film_width),
                        length: length * ka,
                    });
                }
            }
            if top < b1 - 1e-6 {
                seams += pieces_in(top - 0.5, top + 0.5)
                    .iter()
                    .map(|p| p.0)
                    .sum::<f64>()
                    * ka;
            }
            b = top;
        }
    }
    (panels, seams)
}

/// How much the slab slopes (surface over plan), its lowest height over the
/// room and whether it slopes at all.
fn slab(home: &Home, room: &Room, tris: &[CeilingTriangle]) -> (f64, f64, bool) {
    let fallback = home
        .resolve_level(room.level)
        .and_then(|id| home.level(id))
        .map_or(home.wall_height, |l| l.height);
    if tris.is_empty() {
        return (1.0, fallback, false);
    }
    let (mut plan, mut surface) = (0.0, 0.0);
    let mut low = f64::MAX;
    let mut high = f64::MIN;
    for t in tris {
        let p: Vec<[f64; 3]> = (0..3)
            .map(|i| [t.points[i].x, t.points[i].y, t.heights[i]])
            .collect();
        let u = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
        let v = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
        let cross = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        surface += (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt() / 2.0;
        plan += cross[2].abs() / 2.0;
        for h in t.heights {
            low = low.min(h);
            high = high.max(h);
        }
    }
    let slope = if plan > 0.0 { surface / plan } else { 1.0 };
    (slope, low, high - low > 1.0)
}

/// The lights on the ceiling of the room, the pipes in it with where they
/// stand and the heights they span, and the room the deepest recessed light
/// needs above the film, cm. `slab` gives the slab's height at a point.
#[allow(clippy::type_complexity)]
fn on_ceiling(
    home: &Home,
    room: &Room,
    shapes: &[Polygon<f64>],
    slab: &dyn Fn(Point2) -> f64,
) -> (Vec<Fixture>, Vec<(FurnitureId, Point2, (f64, f64))>, f64) {
    let view = home.level_view(room.level);
    let inside = |p: Point2| {
        shapes
            .iter()
            .any(|s| s.contains(&geo::Point::new(p.x, p.y)))
    };
    let mut fixtures = Vec::new();
    let mut pipes = Vec::new();
    let mut deepest: f64 = 0.0;
    for top in &view.furniture {
        for piece in top.visible_leaves() {
            if !inside(piece.position) {
                continue;
            }
            if piece.catalog == "vent-pipe" {
                pipes.push((piece.id, piece.position, piece.height_range()));
                continue;
            }
            let Some((platform, depth)) = platform(piece, slab(piece.position)) else {
                continue;
            };
            deepest = deepest.max(depth);
            fixtures.push(Fixture {
                id: piece.id,
                name: piece.name.clone(),
                platform,
            });
        }
    }
    (fixtures, pipes, deepest)
}

/// What a light on the ceiling needs fixed to the slab, and how deep it is
/// above the film; `None` for what is not a light on the ceiling.
fn platform(piece: &Furniture, ceiling: f64) -> Option<(Platform, f64)> {
    match piece.catalog.as_str() {
        "downlight" => Some((
            Platform::Round {
                diameter: piece.width.round(),
            },
            SPOT_DEPTH,
        )),
        "led-panel" => Some((
            Platform::Square {
                width: piece.width.round(),
                depth: piece.depth.round(),
            },
            PANEL_DEPTH,
        )),
        "pendant" | "light-ceiling" => Some((Platform::Hook, 0.0)),
        "led-strip" => None,
        _ if piece.light.is_some() && piece.height_range().1 >= ceiling - AT_CEILING => {
            Some((Platform::Hook, 0.0))
        }
        _ => None,
    }
}

/// Cuts every side from bars: whole bars for what a bar cannot span, then
/// the rest longest first from the offcut that fits best, a new bar only
/// when none does. Gives the pieces and the bars used.
fn cut_bars(sides: &[(RoomId, f64)], bar: f64) -> (Vec<BarPiece>, usize) {
    let mut pieces = Vec::new();
    let mut bars = 0;
    let mut rest: Vec<(RoomId, f64)> = Vec::new();
    for &(room, len) in sides {
        let whole = (len / bar - 1e-9).floor() as usize;
        for _ in 0..whole {
            pieces.push(BarPiece {
                room,
                bar: bars,
                at: 0.0,
                length: bar,
            });
            bars += 1;
        }
        let left = len - whole as f64 * bar;
        // Even a few millimetres over a bar take a piece of another one.
        if left > 1e-3 {
            rest.push((room, left));
        }
    }
    rest.sort_by(|a, b| b.1.total_cmp(&a.1));
    // (bar, start of what is left on it)
    let mut free: Vec<(usize, f64)> = Vec::new();
    for (room, len) in rest {
        let fit = free
            .iter()
            .enumerate()
            .filter(|(_, f)| bar - f.1 >= len - 1e-6)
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
        pieces.push(BarPiece {
            room,
            bar: index,
            // Rounded at both ends, so pieces cut end to end still meet.
            at: (at * 10.0).round() / 10.0,
            length: (((at + len) * 10.0).round() - (at * 10.0).round()) / 10.0,
        });
        if bar - (at + len) >= KEEP {
            free[k].1 = at + len;
        } else {
            free.remove(k);
        }
    }
    (pieces, bars)
}

#[cfg(test)]
mod tests {
    use super::*;
    use newera_core::{Wall, WallId};

    /// A room inside four 15 cm walls, `w` × `d` cm inside, 270 cm high.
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

    /// The count for the test room with the default film and profile.
    fn count(home: &Home) -> CeilingEstimate {
        ceilings(home, &[RoomId(10)], &StretchCeiling::default()).unwrap()
    }

    /// A room narrower than the film takes one seamless panel.
    #[test]
    fn a_room_narrower_than_the_film_is_one_seamless_panel() {
        let est = count(&room(400.0, 300.0));
        let r = &est.rooms[0];
        assert_eq!(r.area, 12.0);
        assert_eq!(r.perimeter, 14.0);
        assert_eq!(
            r.panels,
            [Panel {
                width: 300.0,
                length: 400.0
            }]
        );
        assert_eq!(r.seams, 0.0);
        assert_eq!((r.inside_corners, r.outside_corners), (4, 0));
        assert_eq!(r.drop, 5.0);
        assert_eq!(r.height, 265.0);
    }

    /// The profile is cut from bars, the short ends from offcuts.
    #[test]
    fn the_profile_is_cut_from_bars_and_the_ends_from_offcuts() {
        // 400 → 250 + 150, 300 → 250 + 50: four whole bars, and the ends
        // 150, 150, 50, 50 fit in two more.
        let est = count(&room(400.0, 300.0));
        assert_eq!(est.bars, 6);
        assert_eq!(est.bars_at_least, 6);
        let total: f64 = est.pieces.iter().map(|p| p.length).sum();
        assert!((total - 1400.0).abs() < 0.5);
        // 400 / 15 → 27 + 1, 300 / 15 → 20 + 1, twice.
        assert_eq!(est.fasteners, 2 * (28 + 21));
    }

    /// A room wider than the film is welded along the shorter seam.
    #[test]
    fn a_wide_room_is_welded_with_the_shortest_seam() {
        // 600 × 450: two panels either way; across the 600 the seam is 450
        // long, across the 450 it is 600.
        let est = count(&room(600.0, 450.0));
        let r = &est.rooms[0];
        assert_eq!(r.panels.len(), 2);
        assert_eq!(r.seams, 4.5);
        assert!((r.angle - 90.0).abs() < 0.1, "panels along y: {}", r.angle);
        assert_eq!(r.film, 27.0);
    }

    /// Lights get platforms, pipes bypasses, and spots lower the ceiling.
    #[test]
    fn lights_need_platforms_and_spots_a_deeper_drop() {
        let mut home = room(400.0, 300.0);
        let light = |id: u64, catalog: &str, x: f64, size: [f64; 3], z: f64| Furniture {
            id: FurnitureId(id),
            catalog: catalog.into(),
            name: catalog.into(),
            position: Point2::new(x, 150.0),
            width: size[0],
            depth: size[1],
            height: size[2],
            elevation: z,
            ..Furniture::default()
        };
        home.furniture
            .push(light(20, "downlight", 100.0, [10.0, 10.0, 3.0], 267.0));
        home.furniture
            .push(light(21, "downlight", 300.0, [10.0, 10.0, 3.0], 267.0));
        home.furniture
            .push(light(22, "pendant", 200.0, [35.0, 35.0, 90.0], 180.0));
        // One pipe rises to the slab, the other stops at the skirting.
        home.furniture
            .push(light(23, "vent-pipe", 380.0, [10.0, 10.0, 270.0], 0.0));
        home.furniture
            .push(light(25, "vent-pipe", 30.0, [10.0, 10.0, 10.0], 0.0));
        home.furniture
            .push(light(24, "sofa-3", 200.0, [200.0, 90.0, 80.0], 0.0));
        let r = count(&home).rooms.remove(0);
        let rings = r
            .fixtures
            .iter()
            .filter(|f| f.platform == Platform::Round { diameter: 10.0 })
            .count();
        assert_eq!(rings, 2);
        assert!(r.fixtures.iter().any(|f| f.platform == Platform::Hook));
        assert_eq!(r.fixtures.len(), 3, "the sofa is not on the ceiling");
        assert_eq!(r.pipes, [FurnitureId(23)], "only the pipe through the film");
        assert_eq!((r.drop, r.drop_for), (SPOT_DEPTH, "recessed light"));
        assert_eq!(r.height, 263.0);
    }

    /// An L-shaped room has five inside corners and one outside.
    #[test]
    fn an_l_shaped_room_has_an_outside_corner() {
        let mut home = Home::default();
        home.wall_height = 270.0;
        let p = Point2::new;
        let outline = [
            p(0.0, 0.0),
            p(600.0, 0.0),
            p(600.0, 300.0),
            p(300.0, 300.0),
            p(300.0, 500.0),
            p(0.0, 500.0),
        ];
        for k in 0..outline.len() {
            let mut wall = Wall::new(
                WallId(k as u64 + 1),
                outline[k],
                outline[(k + 1) % outline.len()],
            );
            wall.thickness = 10.0;
            home.walls.push(wall);
        }
        home.rooms
            .push(Room::new(RoomId(10), "Sala", outline.to_vec()));
        let r = count(&home).rooms.remove(0);
        assert_eq!((r.inside_corners, r.outside_corners), (5, 1));
        // 590 × 490 less the 300 × 200 notch, inside the walls.
        assert!(
            (r.area - (5.9 * 4.9 - 3.0 * 2.0)).abs() < 0.05,
            "{}",
            r.area
        );
    }

    /// Outdoor rooms get no ceiling by default; a film too narrow is refused.
    #[test]
    fn a_room_named_twice_is_counted_once() {
        let home = room(400.0, 300.0);
        let est = ceilings(&home, &[RoomId(10), RoomId(10)], &StretchCeiling::default()).unwrap();
        assert_eq!(est.rooms.len(), 1);
        assert_eq!((est.area, est.bars), (12.0, 6));
    }

    #[test]
    fn a_stair_to_the_storey_above_leaves_its_void_open() {
        use newera_core::{Level, LevelId};
        let mut home = room(400.0, 300.0);
        home.levels = vec![
            Level {
                id: LevelId(1),
                elevation: 0.0,
                height: 270.0,
                ..Default::default()
            },
            Level {
                id: LevelId(2),
                elevation: 282.0,
                height: 270.0,
                ..Default::default()
            },
        ];
        // 100 × 200 inside the 400 × 300 room (inside x 7.5..407.5).
        home.furniture.push(Furniture {
            id: FurnitureId(30),
            catalog: "stairs".into(),
            name: "Escada".into(),
            position: Point2::new(300.0, 157.5),
            width: 100.0,
            depth: 200.0,
            height: 282.0,
            ..Furniture::default()
        });
        let r = count(&home).rooms.remove(0);
        assert!((r.area - 10.0).abs() < 0.01, "{}", r.area);
        assert!(r.film < 12.0 + 1e-9);
        // The profile runs round the void too.
        assert!((r.perimeter - 20.0).abs() < 0.01, "{}", r.perimeter);
    }

    /// The room of [`room`] with its slab rising from 270 cm over the wall at
    /// y = 0 to 270 + `rise` over the wall at the far side.
    fn sloping(w: f64, d: f64, rise: f64) -> Home {
        let mut home = room(w, d);
        let high = 270.0 + rise;
        home.walls[1].height_at_end = Some(high);
        home.walls[2].height = high;
        home.walls[3].height = high;
        home.walls[3].height_at_end = Some(270.0);
        home.rooms[0].ceiling_flat = false;
        home
    }

    #[test]
    fn panels_are_measured_on_the_slope() {
        // 300 cm across in plan is about 370 on the slab: no 3.2 m panel
        // spans it, so two are welded whichever way they run.
        let r = count(&sloping(400.0, 300.0, 225.0)).rooms.remove(0);
        assert!(r.sloping);
        assert_eq!(r.panels.len(), 2, "{:?}", r.panels);
        assert!(r.panels.iter().all(|p| p.width <= 320.0 + 1e-6));
        assert!(r.seams > 0.0);
        assert!(r.film + 1e-9 >= r.area, "{} < {}", r.film, r.area);
        // Flat, the same room is one seamless panel.
        assert_eq!(count(&room(400.0, 300.0)).rooms[0].panels.len(), 1);
    }

    #[test]
    fn the_arms_of_a_u_are_panels_of_their_own() {
        // Arms 100 cm wide and 400 long either side of a 300 cm gap, joined
        // by a 100 cm base: the first 320 cm band crosses both arms apart.
        let p = |x: f64, y: f64| geo::Coord { x, y };
        let u = Polygon::new(
            LineString::from(vec![
                p(0.0, 0.0),
                p(100.0, 0.0),
                p(100.0, 400.0),
                p(400.0, 400.0),
                p(400.0, 0.0),
                p(500.0, 0.0),
                p(500.0, 500.0),
                p(0.0, 500.0),
                p(0.0, 0.0),
            ]),
            vec![],
        );
        // Panels along x: the band 0..320 across y crosses both arms apart,
        // two panels 100 long; the band 320..500 is one, the arms' ends and
        // the base.
        let (panels, _) = panels_along(std::slice::from_ref(&u), 0.0, 320.0, &[]);
        let arms = panels
            .iter()
            .filter(|q| (q.length - 100.0).abs() < 1e-6 && (q.width - 320.0).abs() < 1e-6)
            .count();
        assert_eq!(arms, 2, "{panels:?}");
        assert_eq!(panels.len(), 3, "{panels:?}");
    }

    #[test]
    fn no_band_is_left_too_narrow_to_weld() {
        // 320.4 cm across 320 cm film: not 320 + 0.4, two of 160.2.
        let r = count(&room(700.0, 320.4)).rooms.remove(0);
        assert_eq!(r.panels.len(), 2, "{:?}", r.panels);
        assert!(r.panels.iter().all(|p| (p.width - 160.2).abs() < 0.01));
        // Exactly 320 is still one.
        assert_eq!(count(&room(700.0, 320.0)).rooms[0].panels.len(), 1);
    }

    #[test]
    fn a_shared_band_still_fits_the_film_on_its_slope() {
        // 50 cm film over a slab stretching 4 times across: 12.5 cm of plan
        // a band. Of 32 cm, after the first band 19.5 cm are left, under the
        // weldable width; but halves of 16 cm would take 64 cm of film each,
        // so the bands stay as they are.
        let p = |x: f64, y: f64| geo::Coord { x, y };
        let rect = Polygon::new(
            LineString::from(vec![
                p(0.0, 0.0),
                p(300.0, 0.0),
                p(300.0, 32.0),
                p(0.0, 32.0),
                p(0.0, 0.0),
            ]),
            vec![],
        );
        let q = Point2::new;
        let gy = 15.0_f64.sqrt();
        let planes = [
            Plane {
                points: [q(0.0, 0.0), q(300.0, 0.0), q(300.0, 32.0)],
                gx: 0.0,
                gy,
            },
            Plane {
                points: [q(0.0, 0.0), q(300.0, 32.0), q(0.0, 32.0)],
                gx: 0.0,
                gy,
            },
        ];
        let (panels, _) = panels_along(std::slice::from_ref(&rect), 0.0, 50.0, &planes);
        assert!(panels.iter().all(|p| p.width <= 50.0 + 1e-6), "{panels:?}");
    }

    #[test]
    fn profile_pieces_cut_end_to_end_meet() {
        let sides = [(RoomId(1), 80.06), (RoomId(1), 80.06), (RoomId(1), 80.06)];
        let (pieces, bars) = cut_bars(&sides, 250.0);
        assert_eq!(bars, 1);
        for w in pieces.windows(2) {
            assert!((w[0].at + w[0].length - w[1].at).abs() < 1e-9, "{pieces:?}");
        }
    }

    #[test]
    fn a_band_is_as_wide_as_the_steepest_slab_under_it_allows() {
        // 700 × 300: flat on the left half, rising 2 cm a cm across (a
        // stretch of 2.24) on the right. Panels along x: a band across y
        // takes 320 / 2.24 cm of plan, whatever the flat half allows.
        let p = |x: f64, y: f64| geo::Coord { x, y };
        let rect = Polygon::new(
            LineString::from(vec![
                p(0.0, 0.0),
                p(700.0, 0.0),
                p(700.0, 300.0),
                p(0.0, 300.0),
                p(0.0, 0.0),
            ]),
            vec![],
        );
        let q = Point2::new;
        let plane = |points: [Point2; 3], gy: f64| Plane {
            points,
            gx: 0.0,
            gy,
        };
        let planes = [
            plane([q(0.0, 0.0), q(350.0, 0.0), q(350.0, 300.0)], 0.0),
            plane([q(0.0, 0.0), q(350.0, 300.0), q(0.0, 300.0)], 0.0),
            plane([q(350.0, 0.0), q(700.0, 0.0), q(700.0, 300.0)], 2.0),
            plane([q(350.0, 0.0), q(700.0, 300.0), q(350.0, 300.0)], 2.0),
        ];
        let (panels, _) = panels_along(std::slice::from_ref(&rect), 0.0, 320.0, &planes);
        assert!(panels.iter().all(|p| p.width <= 320.0 + 1e-6), "{panels:?}");
        assert_eq!(panels.len(), 3, "{panels:?}");
    }

    #[test]
    fn the_profile_is_measured_on_the_slope() {
        // Two flat 400 cm sides; two rising 300 cm sides, 214 cm higher at
        // the far end: about 369 cm each on the slab.
        let r = count(&sloping(400.0, 300.0, 225.0)).rooms.remove(0);
        assert!((r.perimeter - 15.37).abs() < 0.05, "{}", r.perimeter);
        assert_eq!(count(&room(400.0, 300.0)).rooms[0].perimeter, 14.0);
    }

    #[test]
    fn a_light_is_on_the_ceiling_by_the_slab_above_it() {
        let mut home = sloping(400.0, 300.0, 120.0);
        let lamp = |id: u64, y: f64, elevation: f64| Furniture {
            id: FurnitureId(id),
            catalog: "wall-lamp".into(),
            name: "Arandela".into(),
            position: Point2::new(200.0, y),
            width: 20.0,
            depth: 15.0,
            height: 20.0,
            elevation,
            light: Some(
                serde_json::from_value(serde_json::json!({"power": 1.0, "sources": []})).unwrap(),
            ),
            ..Furniture::default()
        };
        // The slab is about 274 over the first lamp and 381 over the
        // second: both tops are within 15 cm of the room's lowest slab, only
        // the first of the slab above it.
        home.furniture.push(lamp(40, 12.0, 255.0));
        home.furniture.push(lamp(41, 300.0, 250.0));
        let r = count(&home).rooms.remove(0);
        let ids: Vec<FurnitureId> = r.fixtures.iter().map(|f| f.id).collect();
        assert_eq!(
            ids,
            [FurnitureId(40)],
            "a wall lamp under the high side is no hook"
        );
    }

    #[test]
    fn panels_keep_their_measured_size() {
        let spec = StretchCeiling {
            film_width: 320.6,
            ..StretchCeiling::default()
        };
        let r = ceilings(&room(700.0, 320.6), &[RoomId(10)], &spec)
            .unwrap()
            .rooms
            .remove(0);
        assert_eq!(r.panels.len(), 1);
        let p = &r.panels[0];
        assert!(p.width <= 320.6 + 1e-9 && p.width > 320.59, "{p:?}");
        assert!((p.length - 700.0).abs() < 1e-6, "{p:?}");
    }

    #[test]
    fn a_few_millimetres_over_a_bar_take_another_piece() {
        // Four sides of 250.4: four whole bars and four 4 mm ends, from a
        // fifth; sides of exactly 250 take a bar each.
        let est = count(&room(250.4, 250.4));
        assert_eq!((est.bars, est.bars_at_least), (5, 5));
        let total: f64 = est.pieces.iter().map(|p| p.length).sum();
        assert!((total - 1001.6).abs() < 0.5, "{total}");
        let est = count(&room(250.0, 250.0));
        assert_eq!((est.bars, est.bars_at_least), (4, 4));
    }

    #[test]
    fn outdoor_rooms_get_none_and_nonsense_is_refused() {
        assert!(!usually_ceiled(&Room::new(RoomId(1), "Quintal", vec![])));
        assert!(usually_ceiled(&Room::new(RoomId(1), "Banheiro", vec![])));
        let spec = StretchCeiling {
            film_width: 10.0,
            ..StretchCeiling::default()
        };
        assert!(ceilings(&room(400.0, 300.0), &[RoomId(10)], &spec).is_err());
    }
}
