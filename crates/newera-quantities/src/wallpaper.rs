//! Wallpaper: how many rolls a room takes, and which piece comes out of
//! which roll.
//!
//! Each face is hung in strips one roll wide, from its start corner. A strip
//! is cut to the height of the wall it covers plus a trim allowance at each
//! end; where a window or a door takes the whole width of the strip, the
//! strip becomes the short pieces above and below it. Built-in joinery hides
//! the wall behind it, so nothing is hung there unless asked, nor on the
//! kitchen splashback between base and wall cabinets.
//!
//! A pattern has to meet its neighbour: every piece must start on the roll
//! where the pattern is at the phase its place on the wall asks for, and
//! with a drop match every other strip is shifted by the drop. The pieces
//! are then cut from the rolls longest first, each from the stretch of paper
//! that loses least getting to that phase — a fresh roll only when no
//! offcut will do. That is how a hanger does it: the full strips first, the
//! short pieces over doors and windows from what is left.

use newera_core::{Home, Point2, Room, RoomId, WallId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::faces::{Face, Hole, Skipped, room_faces};

/// Offcuts shorter than this are thrown away, cm.
const KEEP: f64 = 10.0;
/// A built-in piece ending this low is a base cabinet, cm.
const BASE_TOP: f64 = 110.0;
/// A built-in piece starting this high is a wall cabinet, cm.
const WALL_BOTTOM: f64 = 120.0;
/// Splashbacks taller than this are wall, not splashback, cm.
const APRON_MAX: f64 = 100.0;

/// The paper and how it is hung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Wallpaper {
    /// Roll width, cm.
    pub roll_width: f64,
    /// Roll length, cm.
    pub roll_length: f64,
    /// Pattern repeat along the roll, cm; 0 for a paper with no pattern to
    /// match (plain, or paper for painting).
    pub repeat: f64,
    /// How far the pattern is shifted from one strip to the next, cm: 0 for
    /// a straight match, half the repeat for a half-drop.
    pub drop: f64,
    /// Added at the top and at the bottom of every piece, cm.
    pub trim: f64,
    /// Lower edge of the paper above the floor, cm (above a dado panel).
    pub from: f64,
    /// Upper edge above the floor, cm; none for up to the ceiling.
    pub to: Option<f64>,
    /// Left bare under the ceiling, cm: a cornice, a stretch ceiling's
    /// profile.
    pub below_ceiling: f64,
    /// Hang paper behind built-in joinery too.
    pub behind_built_ins: bool,
    /// Hang paper on the splashback between base and wall cabinets too.
    pub splashback: bool,
    /// Rolls bought beyond what the cut needs (a spare from the same batch).
    pub spare: u32,
}

impl Default for Wallpaper {
    /// The common European roll, 0.53 × 10.05 m, with no pattern.
    fn default() -> Self {
        Self {
            roll_width: 53.0,
            roll_length: 1005.0,
            repeat: 0.0,
            drop: 0.0,
            trim: 5.0,
            from: 0.0,
            to: None,
            below_ceiling: 0.0,
            behind_built_ins: false,
            splashback: false,
            spare: 0,
        }
    }
}

impl Wallpaper {
    /// The usual roll where the home is: 0.52 × 10 m in Brazil, 0.53 × 10.05
    /// m elsewhere.
    pub fn local(home: &Home) -> Self {
        let brazil = home.compass.country.as_deref().is_some_and(|c| {
            c.eq_ignore_ascii_case("BR")
                || c.eq_ignore_ascii_case("Brasil")
                || c.eq_ignore_ascii_case("Brazil")
        });
        if brazil {
            Self {
                roll_width: 52.0,
                roll_length: 1000.0,
                ..Self::default()
            }
        } else {
            Self::default()
        }
    }
}

/// Whether a room is usually papered: not wet rooms, nor what is open to
/// the weather — bathrooms, lavatories, laundries, balconies, garages,
/// outdoors, plant rooms. Read from its declared use, or from its name.
pub fn usually_papered(room: &Room) -> bool {
    use newera_core::vocabulary::{Mention, mentions};
    let said = if room.usage.is_auto() {
        mentions(&room.name)
    } else {
        room.usage.mentions()
    };
    !said.any(&[
        Mention::Bathroom,
        Mention::Lavatory,
        Mention::Laundry,
        Mention::Balcony,
        Mention::Uncovered,
        Mention::Garage,
        Mention::Outdoor,
        Mention::Technical,
        Mention::Gourmet,
    ])
}

/// The cutting plan as CSV, one row a piece in roll order: roll, where on it
/// it starts and how long it is, the wall, the face (its number and its two
/// corners on the plan, the strip measured from the first) and the strip it
/// goes to, the heights it covers, and whether it comes from an offcut.
/// Centimetres.
pub fn cut_plan_csv(est: &Estimate) -> String {
    use std::fmt::Write as _;
    let mut pieces: Vec<&Piece> = est.pieces.iter().collect();
    pieces.sort_by(|a, b| a.roll.cmp(&b.roll).then(a.at.total_cmp(&b.at)));
    let mut out = String::from(
        "roll,at_cm,length_cm,room,wall,face,face_start_x_cm,face_start_y_cm,face_end_x_cm,face_end_y_cm,strip_from_cm,strip_to_cm,wall_from_cm,wall_to_cm,offcut\n",
    );
    for p in pieces {
        let s = &est.strips[p.strip];
        let f = &est.faces[s.face];
        let end = (
            f.start.x + f.dir.0 * f.length,
            f.start.y + f.dir.1 * f.length,
        );
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            p.roll + 1,
            p.at,
            p.length,
            s.room,
            s.wall,
            s.face + 1,
            round1(f.start.x),
            round1(f.start.y),
            round1(end.0),
            round1(end.1),
            round1(s.x[0]),
            round1(s.x[1]),
            p.z[0],
            p.z[1],
            if p.offcut { "yes" } else { "no" }
        );
    }
    out
}

/// One piece of paper cut from a roll.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Piece {
    /// Index into [`Estimate::strips`].
    pub strip: usize,
    /// Heights of wall it covers, cm, without the trim.
    pub z: [f64; 2],
    /// Length cut from the roll, trim included, cm.
    pub length: f64,
    /// Roll it comes from (0-based) and where on it it starts, cm.
    pub roll: usize,
    pub at: f64,
    /// Cut from what was left of a roll after another piece.
    pub offcut: bool,
}

/// One strip on a face.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Strip {
    pub room: RoomId,
    pub wall: WallId,
    /// Index into [`Estimate::faces`].
    pub face: usize,
    /// Its place along the face, cm from the face's start corner.
    pub x: [f64; 2],
}

/// The face list as given back: where it is and how much paper it takes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FaceSummary {
    pub room: RoomId,
    pub wall: WallId,
    pub side: f64,
    /// Unit direction from the room into the wall, on the plan.
    pub outward: (f64, f64),
    /// The face's start corner on the plan, where its strips are measured
    /// from.
    pub start: Point2,
    /// Unit direction along the face, from `start`.
    pub dir: (f64, f64),
    pub length: f64,
    /// Wall papered, m².
    pub area: f64,
    pub strips: usize,
    pub holes: Vec<Hole>,
}

/// The whole count.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Estimate {
    pub spec: Wallpaper,
    /// Rolls to buy, the spare included.
    pub rolls: usize,
    /// Rolls the cut needs at the least, if every centimetre could be used
    /// (no pattern, no waste): how good the cut is.
    pub rolls_at_least: usize,
    /// Wall covered, m².
    pub area: f64,
    /// Paper bought, m².
    pub paper: f64,
    /// Share of the paper bought that is thrown away, 0..1.
    pub waste: f64,
    pub faces: Vec<FaceSummary>,
    pub strips: Vec<Strip>,
    pub pieces: Vec<Piece>,
    /// Faces that could not be measured.
    pub skipped: Vec<Skipped>,
}

/// Why there is nothing to count.
#[derive(Debug, Clone, PartialEq)]
pub enum EstimateError {
    /// A room id that is not in the home.
    NoRoom(RoomId),
    /// A roll size or repeat that makes no sense.
    Spec(&'static str),
    /// A piece longer than a roll.
    TooTall { length: f64, roll: f64 },
    /// A piece that fits a roll, but not once it starts where the pattern
    /// lines up, `at` cm into a fresh roll.
    PastPhase { length: f64, at: f64, roll: f64 },
}

impl std::fmt::Display for EstimateError {
    /// The error in words, for a reply.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoRoom(id) => write!(f, "no room {id}"),
            Self::Spec(why) => f.write_str(why),
            Self::TooTall { length, roll } => write!(
                f,
                "a strip of {length:.0} cm does not fit in a roll of {roll:.0} cm"
            ),
            Self::PastPhase { length, at, roll } => write!(
                f,
                "a strip of {length:.0} cm cut where the pattern lines up, {at:.0} cm into the roll, does not fit in a roll of {roll:.0} cm"
            ),
        }
    }
}

impl std::error::Error for EstimateError {}

/// Counts the paper for the faces of `rooms`, all hung with the same paper
/// so that offcuts from one room serve another. `walls`, when not empty,
/// keeps only those walls (an accent wall in another paper). A room named
/// twice is counted once.
pub fn estimate(
    home: &Home,
    rooms: &[RoomId],
    walls: &[WallId],
    spec: &Wallpaper,
) -> Result<Estimate, EstimateError> {
    check(spec)?;
    let mut faces: Vec<Face> = Vec::new();
    let mut skipped = Vec::new();
    let mut seen: Vec<RoomId> = Vec::new();
    for id in rooms {
        if seen.contains(id) {
            continue;
        }
        seen.push(*id);
        let room: &Room = home
            .rooms
            .iter()
            .find(|r| r.id == *id)
            .ok_or(EstimateError::NoRoom(*id))?;
        let (found, skip) = room_faces(home, room);
        faces.extend(
            found
                .into_iter()
                .filter(|f| walls.is_empty() || walls.contains(&f.wall)),
        );
        skipped.extend(
            skip.into_iter()
                .filter(|s| walls.is_empty() || walls.contains(&s.wall)),
        );
    }
    estimate_faces(&faces, skipped, spec)
}

/// The count for faces already measured.
pub fn estimate_faces(
    faces: &[Face],
    skipped: Vec<Skipped>,
    spec: &Wallpaper,
) -> Result<Estimate, EstimateError> {
    check(spec)?;
    // The pattern lines up round each room from its highest ceiling.
    let top_of = |room: RoomId| {
        faces
            .iter()
            .filter(|f| f.room == room)
            .flat_map(|f| f.ceiling.iter().map(|p| p.1))
            .fold(0.0, f64::max)
    };
    let mut strips = Vec::new();
    let mut wanted: Vec<(usize, [f64; 2], f64, f64)> = Vec::new(); // strip, z, length, phase
    let mut summaries = Vec::new();
    let mut counter: Vec<(RoomId, usize)> = Vec::new();
    for (fi, face) in faces.iter().enumerate() {
        let reference = top_of(face.room);
        let holes = hiding(face, spec);
        let first = strips.len();
        for x in strip_places(face.length, spec.roll_width) {
            let index = if let Some((_, n)) = counter.iter_mut().find(|(r, _)| *r == face.room) {
                *n += 1;
                *n - 1
            } else {
                counter.push((face.room, 1));
                0
            };
            let si = strips.len();
            strips.push(Strip {
                room: face.room,
                wall: face.wall,
                face: fi,
                x,
            });
            let top = band_top(face, spec, x);
            let local = |a: f64, b: f64| band_top(face, spec, [a, b]);
            for z in needed(&holes, x, [spec.from, top], &local) {
                let length = z[1] - z[0] + 2.0 * spec.trim;
                let phase = if spec.repeat > 0.0 {
                    (reference - (z[1] + spec.trim) + index as f64 * spec.drop)
                        .rem_euclid(spec.repeat)
                } else {
                    0.0
                };
                wanted.push((si, z, length, phase));
            }
        }
        summaries.push(FaceSummary {
            room: face.room,
            wall: face.wall,
            side: face.side,
            outward: face.outward,
            start: face.start,
            dir: face.dir,
            length: face.length,
            area: net_area(face, &holes, spec) / 10_000.0,
            strips: strips.len() - first,
            holes: face.holes.clone(),
        });
    }
    let pieces = cut(&wanted, spec)?;
    let used = pieces.iter().map(|p| p.roll + 1).max().unwrap_or(0);
    let total: f64 = wanted.iter().map(|w| w.2).sum();
    let at_least = (total / spec.roll_length - 1e-9).ceil().max(0.0) as usize;
    let rolls = usize::try_from(spec.spare)
        .ok()
        .and_then(|spare| used.checked_add(spare))
        .ok_or(EstimateError::Spec("spare: too many rolls"))?;
    let area: f64 = summaries.iter().map(|s| s.area).sum();
    let paper = rolls as f64 * spec.roll_width * spec.roll_length / 10_000.0;
    let bought = used as f64 * spec.roll_width * spec.roll_length / 10_000.0;
    Ok(Estimate {
        spec: spec.clone(),
        rolls,
        rolls_at_least: at_least,
        area: round2(area),
        paper: round2(paper),
        waste: if bought > 0.0 {
            round2((1.0 - area / bought).max(0.0))
        } else {
            0.0
        },
        faces: summaries,
        strips,
        pieces,
        skipped,
    })
}

/// Rounded to the hundredth.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Refuses a roll, repeat or allowance that makes no sense.
fn check(spec: &Wallpaper) -> Result<(), EstimateError> {
    if !(spec.roll_width >= 10.0 && spec.roll_width <= 500.0) {
        return Err(EstimateError::Spec("roll_width must be 10 to 500 cm"));
    }
    if !(spec.roll_length >= 100.0 && spec.roll_length <= 100_000.0) {
        return Err(EstimateError::Spec("roll_length must be 100 to 100000 cm"));
    }
    if !(spec.repeat >= 0.0 && spec.repeat < spec.roll_length) {
        return Err(EstimateError::Spec(
            "repeat must be 0 (no pattern) or shorter than a roll",
        ));
    }
    if !(0.0..=50.0).contains(&spec.trim) || !spec.drop.is_finite() || spec.from < 0.0 {
        return Err(EstimateError::Spec(
            "trim must be 0 to 50 cm and from at least 0",
        ));
    }
    if !(spec.below_ceiling.is_finite() && spec.below_ceiling >= 0.0) {
        return Err(EstimateError::Spec("below_ceiling must be at least 0 cm"));
    }
    Ok(())
}

/// Where the strips of a face go: one roll wide from the start corner, the
/// last one narrower. No strip is wider than the roll: a sliver at the end
/// is a strip of its own.
fn strip_places(length: f64, width: f64) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = Vec::new();
    let mut x = 0.0;
    while x < length - 0.05 {
        let end = (x + width).min(length);
        out.push([x, end]);
        x = end;
    }
    out
}

/// Top of the paper over a strip, cm.
fn band_top(face: &Face, spec: &Wallpaper, x: [f64; 2]) -> f64 {
    let ceiling = face.ceiling_max(x[0], x[1]) - spec.below_ceiling;
    spec.to.map_or(ceiling, |to| to.min(ceiling))
}

/// The rectangles of the face that take no paper: openings always, built-in
/// joinery unless asked, and the splashback between base and wall cabinets.
fn hiding(face: &Face, spec: &Wallpaper) -> Vec<([f64; 2], [f64; 2])> {
    let mut out: Vec<([f64; 2], [f64; 2])> = face
        .holes
        .iter()
        .filter(|h| h.kind.is_opening() || !spec.behind_built_ins)
        .map(|h| (h.x, h.z))
        .collect();
    // The splashback is the tiles' whether or not the wall behind the
    // cabinets is papered.
    if !spec.splashback {
        let built: Vec<&Hole> = face.holes.iter().filter(|h| !h.kind.is_opening()).collect();
        for base in built.iter().filter(|h| h.z[1] <= BASE_TOP) {
            for upper in built.iter().filter(|h| h.z[0] >= WALL_BOTTOM) {
                let x = [base.x[0].max(upper.x[0]), base.x[1].min(upper.x[1])];
                if x[1] - x[0] > 0.5 && upper.z[0] - base.z[1] <= APRON_MAX {
                    out.push((x, [base.z[1], upper.z[0]]));
                }
            }
        }
    }
    out
}

/// Pieces a strip over `x` needs between heights `band`: whatever height
/// shows wall anywhere across the strip's width. `top` is the top of the
/// paper over a stretch of the strip: under a sloping ceiling, what is above
/// it there shows no wall.
fn needed(
    holes: &[([f64; 2], [f64; 2])],
    x: [f64; 2],
    band: [f64; 2],
    top: &dyn Fn(f64, f64) -> f64,
) -> Vec<[f64; 2]> {
    if band[1] - band[0] < 1.0 {
        return Vec::new();
    }
    let mut cuts = vec![x[0], x[1]];
    for (hx, _) in holes {
        for e in hx {
            if *e > x[0] && *e < x[1] {
                cuts.push(*e);
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    // Heights hidden across the whole width: what every slice hides.
    let mut hidden: Option<Vec<[f64; 2]>> = None;
    for pair in cuts.windows(2) {
        let mid = f64::midpoint(pair[0], pair[1]);
        let mut covered: Vec<[f64; 2]> = holes
            .iter()
            .filter(|(hx, _)| hx[0] <= mid && mid <= hx[1])
            .map(|(_, z)| *z)
            .collect();
        // Above the ceiling over this slice there is no wall to cover.
        covered.push([top(pair[0], pair[1]), band[1]]);
        let here = union(
            covered
                .into_iter()
                .map(|z| [z[0].max(band[0]), z[1].min(band[1])])
                .filter(|z| z[1] > z[0])
                .collect(),
        );
        hidden = Some(match hidden {
            None => here,
            Some(prev) => intersect(&prev, &here),
        });
    }
    let mut out = Vec::new();
    let mut z = band[0];
    for h in hidden.unwrap_or_default() {
        if h[0] - z >= 1.0 {
            out.push([z, h[0]]);
        }
        z = z.max(h[1]);
    }
    if band[1] - z >= 1.0 {
        out.push([z, band[1]]);
    }
    out
}

/// Overlapping intervals merged, sorted.
fn union(mut v: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    v.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<[f64; 2]> = Vec::new();
    for r in v {
        match out.last_mut() {
            Some(last) if r[0] <= last[1] => last[1] = last[1].max(r[1]),
            _ => out.push(r),
        }
    }
    out
}

/// What two sets of intervals share.
fn intersect(a: &[[f64; 2]], b: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for x in a {
        for y in b {
            let r = [x[0].max(y[0]), x[1].min(y[1])];
            if r[1] > r[0] {
                out.push(r);
            }
        }
    }
    out
}

/// Wall papered on a face, cm²: the band less what hides it.
fn net_area(face: &Face, holes: &[([f64; 2], [f64; 2])], spec: &Wallpaper) -> f64 {
    // Columns between every edge, each with its own band and hidden heights.
    let mut xs: Vec<f64> = vec![0.0, face.length];
    xs.extend(face.ceiling.iter().map(|p| p.0));
    for (hx, _) in holes {
        xs.extend(hx.iter().copied().filter(|e| *e > 0.0 && *e < face.length));
    }
    // Where a sloping ceiling crosses the top or the foot of the band, the
    // band's height bends: a column edge there keeps it straight between.
    for k in [spec.to, Some(spec.from)].into_iter().flatten() {
        for w in face.ceiling.windows(2) {
            let (h0, h1) = (w[0].1 - spec.below_ceiling, w[1].1 - spec.below_ceiling);
            if (h0 - k) * (h1 - k) < 0.0 {
                xs.push(w[0].0 + (k - h0) / (h1 - h0) * (w[1].0 - w[0].0));
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    xs.windows(2)
        .map(|w| {
            // Exact for a straight ceiling over the column: the visible
            // height is linear in x, so its midpoint is its mean.
            let mid = f64::midpoint(w[0], w[1]);
            let ceiling = face.ceiling_at(mid) - spec.below_ceiling;
            let top = spec.to.map_or(ceiling, |t| t.min(ceiling));
            let hidden = union(
                holes
                    .iter()
                    .filter(|(hx, _)| hx[0] <= mid && mid <= hx[1])
                    .map(|(_, z)| [z[0].max(spec.from), z[1].min(top)])
                    .filter(|z| z[1] > z[0])
                    .collect(),
            );
            // What shows between them, as the cut plan sees it: a sliver
            // under a centimetre takes no piece and counts no paper.
            let mut shown = 0.0;
            let mut z = spec.from;
            for h in hidden.iter().chain(std::iter::once(&[top, top])) {
                if h[0] - z >= 1.0 {
                    shown += h[0] - z;
                }
                z = z.max(h[1]);
            }
            shown * (w[1] - w[0])
        })
        .sum()
}

/// A stretch of paper still on a roll.
#[derive(Debug, Clone, Copy)]
struct Free {
    roll: usize,
    start: f64,
    end: f64,
    /// Left over after another piece was cut from the roll.
    used: bool,
}

/// Cuts the pieces from rolls, longest first, each from the stretch that
/// loses least reaching the pattern's phase.
fn cut(
    wanted: &[(usize, [f64; 2], f64, f64)],
    spec: &Wallpaper,
) -> Result<Vec<Piece>, EstimateError> {
    let mut order: Vec<usize> = (0..wanted.len()).collect();
    order.sort_by(|a, b| wanted[*b].2.total_cmp(&wanted[*a].2).then(a.cmp(b)));
    let mut free: Vec<Free> = Vec::new();
    let mut rolls = 0;
    let mut placed: Vec<Option<Piece>> = vec![None; wanted.len()];
    let align = |start: f64, phase: f64| {
        if spec.repeat > 0.0 {
            start + (phase - start).rem_euclid(spec.repeat)
        } else {
            start
        }
    };
    for i in order {
        let (strip, z, length, phase) = wanted[i];
        if length > spec.roll_length {
            return Err(EstimateError::TooTall {
                length,
                roll: spec.roll_length,
            });
        }
        // (index, at, lost, tail)
        let best = free
            .iter()
            .enumerate()
            .filter_map(|(k, f)| {
                let at = align(f.start, phase);
                let tail = f.end - (at + length);
                (tail >= -1e-6).then(|| {
                    let head = at - f.start;
                    let lost = if head < KEEP { head } else { 0.0 }
                        + if tail < KEEP { tail.max(0.0) } else { 0.0 };
                    (k, at, lost, tail)
                })
            })
            .min_by(|a, b| a.2.total_cmp(&b.2).then(a.3.total_cmp(&b.3)));
        let (k, at) = if let Some((k, at, ..)) = best {
            (k, at)
        } else {
            let at = align(0.0, phase);
            if at + length > spec.roll_length + 1e-6 {
                return Err(EstimateError::PastPhase {
                    length,
                    at,
                    roll: spec.roll_length,
                });
            }
            free.push(Free {
                roll: rolls,
                start: 0.0,
                end: spec.roll_length,
                used: false,
            });
            rolls += 1;
            (free.len() - 1, at)
        };
        let f = free.remove(k);
        if at - f.start >= KEEP {
            free.push(Free {
                end: at,
                used: true,
                ..f
            });
        }
        if f.end - (at + length) >= KEEP {
            free.push(Free {
                start: at + length,
                used: true,
                ..f
            });
        }
        // Start and end rounded alike, so that pieces cut end to end still
        // meet once written down.
        let (start, end) = (round1(at), round1(at + length));
        placed[i] = Some(Piece {
            strip,
            z: [round1(z[0]), round1(z[1])],
            length: round1(end - start),
            roll: f.roll,
            at: start,
            offcut: f.used,
        });
    }
    Ok(placed.into_iter().flatten().collect())
}

/// Rounded to the tenth.
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the figures compared are exact by construction
mod tests {
    use super::*;
    use crate::faces::HoleKind;
    use newera_core::{Furniture, FurnitureId, Opening, OpeningKind, Point2, Wall};

    /// A wall 15 cm thick and 270 cm high between two centerline points.
    fn wall(id: u64, a: (f64, f64), b: (f64, f64)) -> Wall {
        let mut w = Wall::new(WallId(id), Point2::new(a.0, a.1), Point2::new(b.0, b.1));
        w.thickness = 15.0;
        w.height = 270.0;
        w
    }

    /// A 400 × 300 cm room inside four 15 cm walls, ceiling at 270 cm.
    fn room() -> Home {
        let mut home = Home::default();
        home.wall_height = 270.0;
        home.walls = vec![
            wall(1, (0.0, 0.0), (415.0, 0.0)),
            wall(2, (415.0, 0.0), (415.0, 315.0)),
            wall(3, (415.0, 315.0), (0.0, 315.0)),
            wall(4, (0.0, 315.0), (0.0, 0.0)),
        ];
        home.rooms = vec![Room::new(
            RoomId(10),
            "Quarto",
            vec![
                Point2::new(7.5, 7.5),
                Point2::new(407.5, 7.5),
                Point2::new(407.5, 307.5),
                Point2::new(7.5, 307.5),
            ],
        )];
        home
    }

    /// A door or window centered at `x` cm along the wall on y = 0.
    fn opening(id: u64, kind: OpeningKind, x: f64, width: f64, z: [f64; 2]) -> Furniture {
        Furniture {
            id: FurnitureId(id),
            catalog: if kind == OpeningKind::Door {
                "door"
            } else {
                "window"
            }
            .into(),
            position: Point2::new(x, 0.0),
            width,
            depth: 15.0,
            elevation: z[0],
            height: z[1] - z[0],
            opening: Some(Opening {
                kind,
                ..Opening::default()
            }),
            ..Furniture::default()
        }
    }

    /// The count for the whole room.
    fn count(home: &Home, spec: &Wallpaper) -> Estimate {
        estimate(home, &[RoomId(10)], &[], spec).unwrap()
    }

    /// Each face is measured between the room's inside corners, with its ceiling and its compass side.
    #[test]
    fn the_faces_are_the_inside_lengths_corner_to_corner() {
        let home = room();
        let (faces, skipped) = room_faces(&home, &home.rooms[0]);
        let mut lengths: Vec<(WallId, f64)> =
            faces.iter().map(|f| (f.wall, f.length.round())).collect();
        lengths.sort_by_key(|l| l.0);
        assert_eq!(
            lengths,
            [
                (WallId(1), 400.0),
                (WallId(2), 300.0),
                (WallId(3), 400.0),
                (WallId(4), 300.0)
            ]
        );
        assert!(skipped.is_empty());
        // Plan up is north by default: wall 1 (y = 0) is the north wall.
        let north = faces.iter().find(|f| f.wall == WallId(1)).unwrap();
        assert!(north.bearing(&home.compass).abs() < 1e-6);
        let east = faces.iter().find(|f| f.wall == WallId(2)).unwrap();
        assert!((east.bearing(&home.compass) - 90.0).abs() < 1e-6);
        assert!(
            faces
                .iter()
                .all(|f| (f.ceiling_at(10.0) - 270.0).abs() < 1e-6)
        );
    }

    /// With no pattern, a roll gives three 280 cm strips.
    #[test]
    fn an_open_passage_is_a_passage_not_a_window() {
        let mut home = room();
        home.furniture
            .push(opening(22, OpeningKind::Passage, 200.0, 90.0, [0.0, 210.0]));
        let (faces, _) = room_faces(&home, &home.rooms[0]);
        let north = faces.iter().find(|f| f.wall == WallId(1)).unwrap();
        assert_eq!(
            north.holes.iter().map(|h| &h.kind).collect::<Vec<_>>(),
            [&HoleKind::Passage {
                id: FurnitureId(22)
            }]
        );
        assert!(north.holes[0].kind.is_opening());
    }

    #[test]
    fn a_thin_panel_flat_on_the_wall_covers_it() {
        // A 1 cm panel, 100 cm wide and full height, on the north face
        // (y = 7.5).
        let mut home = room();
        home.furniture.push(Furniture {
            id: FurnitureId(23),
            catalog: "panel".into(),
            name: "Painel".into(),
            position: Point2::new(207.5, 8.0),
            width: 100.0,
            depth: 1.0,
            height: 270.0,
            ..Furniture::default()
        });
        let (faces, _) = room_faces(&home, &home.rooms[0]);
        let north = faces.iter().find(|f| f.wall == WallId(1)).unwrap();
        assert_eq!(north.holes.len(), 1, "{:?}", north.holes);
        let hole = &north.holes[0];
        assert_eq!(hole.kind.id(), FurnitureId(23));
        assert!((hole.x[1] - hole.x[0] - 100.0).abs() < 0.5, "{hole:?}");
        assert!((hole.z[1] - 270.0).abs() < 1e-6, "{hole:?}");
        // Furniture standing off the wall still does not count.
        home.furniture[0].position.y = 30.0;
        let (faces, _) = room_faces(&home, &home.rooms[0]);
        let north = faces.iter().find(|f| f.wall == WallId(1)).unwrap();
        assert!(north.holes.is_empty(), "{:?}", north.holes);
    }

    #[test]
    fn two_thin_panels_of_a_group_leave_the_wall_between_them_bare() {
        // A slatted group: two 53 cm panels 1 cm thick on the north face,
        // 53 cm apart.
        let mut home = room();
        let panel = |id: u64, x: f64| Furniture {
            id: FurnitureId(id),
            catalog: "panel".into(),
            position: Point2::new(x, 8.0),
            width: 53.0,
            depth: 1.0,
            height: 270.0,
            ..Furniture::default()
        };
        let mut group = Furniture {
            id: FurnitureId(30),
            name: "Ripado".into(),
            position: Point2::new(137.0, 8.0),
            width: 159.0,
            depth: 1.0,
            height: 270.0,
            children: vec![panel(31, 84.0), panel(32, 190.0)],
            ..Furniture::default()
        };
        group
            .properties
            .insert("joinery:kind".into(), "slats".into());
        home.furniture.push(group);
        let (faces, _) = room_faces(&home, &home.rooms[0]);
        let north = faces.iter().find(|f| f.wall == WallId(1)).unwrap();
        let widths: Vec<f64> = north
            .holes
            .iter()
            .map(|h| (h.x[1] - h.x[0]).round())
            .collect();
        assert_eq!(widths, [53.0, 53.0], "{:?}", north.holes);
    }

    #[test]
    fn a_wall_stopping_short_of_the_corner_leaves_the_end_open() {
        // Wall 1 starts 45 cm along: 37.5 cm of the room's north edge has
        // no wall, within JOINT but with nothing behind it.
        let mut home = room();
        home.walls[0].start = Point2::new(45.0, 0.0);
        let (faces, _) = room_faces(&home, &home.rooms[0]);
        let north = faces.iter().find(|f| f.wall == WallId(1)).unwrap();
        assert!((north.length - 362.5).abs() < 0.5, "{}", north.length);
    }

    #[test]
    fn a_group_s_parts_above_one_another_and_flat_beside_are_each_a_hole() {
        // One fitted group: a base cabinet 0..90, a wall cabinet 150..220
        // over it, and a 1 cm panel flat on the wall beside them.
        let mut home = room();
        let part = |id: u64, x: f64, w: f64, d: f64, z: [f64; 2]| Furniture {
            id: FurnitureId(id),
            catalog: "box".into(),
            position: Point2::new(x, 7.5 + d / 2.0),
            width: w,
            depth: d,
            elevation: z[0],
            height: z[1] - z[0],
            ..Furniture::default()
        };
        let mut group = Furniture {
            id: FurnitureId(40),
            name: "Cozinha".into(),
            position: Point2::new(160.0, 37.5),
            width: 240.0,
            depth: 60.0,
            height: 220.0,
            children: vec![
                part(41, 100.0, 100.0, 60.0, [0.0, 90.0]),
                part(42, 100.0, 100.0, 35.0, [150.0, 220.0]),
                part(43, 230.0, 50.0, 1.0, [0.0, 270.0]),
            ],
            ..Furniture::default()
        };
        group
            .properties
            .insert("joinery:kind".into(), "cabinet".into());
        home.furniture.push(group);
        let (faces, _) = room_faces(&home, &home.rooms[0]);
        let north = faces.iter().find(|f| f.wall == WallId(1)).unwrap();
        let mut zs: Vec<[f64; 2]> = north.holes.iter().map(|h| h.z).collect();
        zs.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        assert_eq!(
            zs,
            [[0.0, 90.0], [0.0, 270.0], [150.0, 220.0]],
            "{:?}",
            north.holes
        );
    }

    #[test]
    fn parts_side_by_side_keep_their_own_heights() {
        // One group: a base 0..90 at 50..156 cm along the wall and, touching
        // it, a wall cabinet 150..220 at 156..262.
        let mut home = room();
        let part = |id: u64, x0: f64, x1: f64, d: f64, z: [f64; 2]| Furniture {
            id: FurnitureId(id),
            catalog: "box".into(),
            position: Point2::new(7.5 + f64::midpoint(x0, x1), 7.5 + d / 2.0),
            width: x1 - x0,
            depth: d,
            elevation: z[0],
            height: z[1] - z[0],
            ..Furniture::default()
        };
        let mut group = Furniture {
            id: FurnitureId(50),
            name: "Cozinha".into(),
            position: Point2::new(7.5 + 156.0, 37.5),
            width: 212.0,
            depth: 60.0,
            height: 220.0,
            children: vec![
                part(51, 50.0, 156.0, 60.0, [0.0, 90.0]),
                part(52, 156.0, 262.0, 35.0, [150.0, 220.0]),
            ],
            ..Furniture::default()
        };
        group
            .properties
            .insert("joinery:kind".into(), "cabinet".into());
        home.furniture.push(group);
        let (faces, _) = room_faces(&home, &home.rooms[0]);
        let north = faces.iter().find(|f| f.wall == WallId(1)).unwrap();
        let mut holes: Vec<([i64; 2], [i64; 2])> = north
            .holes
            .iter()
            .map(|h| (h.x.map(|v| v.round() as i64), h.z.map(|v| v.round() as i64)))
            .collect();
        holes.sort_unstable();
        assert_eq!(
            holes,
            [([50, 156], [0, 90]), ([156, 262], [150, 220])],
            "{:?}",
            north.holes
        );
    }

    #[test]
    fn a_plain_paper_takes_three_strips_a_roll() {
        // 8 + 6 + 8 + 6 strips of 270 + 2 × 5 cm; three come out of 10.05 m.
        let est = count(&room(), &Wallpaper::default());
        assert_eq!(est.strips.len(), 28);
        assert!(est.pieces.iter().all(|p| (p.length - 280.0).abs() < 1e-6));
        assert_eq!(est.rolls, 10);
        assert_eq!(est.rolls_at_least, 8);
        assert!((est.area - 14.0 * 2.7).abs() < 0.01, "{}", est.area);
    }

    /// A strip wholly over a window becomes the pieces below and above it, cut from offcuts.
    #[test]
    fn a_strip_over_a_window_becomes_pieces_cut_from_offcuts() {
        let mut home = room();
        // 140..260 along the face (wall x 147.5..267.5): the strip at
        // 159..212 lies wholly over it.
        home.furniture.push(opening(
            20,
            OpeningKind::Window,
            207.5,
            120.0,
            [90.0, 230.0],
        ));
        let est = count(&home, &Wallpaper::default());
        let mut short: Vec<f64> = est
            .pieces
            .iter()
            .filter(|p| p.length < 280.0)
            .map(|p| p.length)
            .collect();
        short.sort_by(f64::total_cmp);
        assert_eq!(
            short,
            [50.0, 100.0],
            "below 0..90 and above 230..270, trimmed"
        );
        assert!(
            est.pieces
                .iter()
                .filter(|p| p.length < 280.0)
                .all(|p| p.offcut)
        );
        // 27 full strips, three a roll; the short pieces fit in what is left.
        assert_eq!(est.rolls, 9);
        let window = 1.2 * 1.4;
        assert!(
            (est.area - (14.0 * 2.7 - window)).abs() < 0.01,
            "{}",
            est.area
        );
    }

    /// Only a strip wholly over a door is shortened to the piece above it.
    #[test]
    fn a_door_hides_the_strips_it_spans_and_no_more() {
        let mut home = room();
        // Face 140..220: the strip at 159..212 is wholly over the door.
        home.furniture
            .push(opening(21, OpeningKind::Door, 187.5, 80.0, [0.0, 210.0]));
        let est = count(&home, &Wallpaper::default());
        let over: Vec<&Piece> = est.pieces.iter().filter(|p| p.length < 280.0).collect();
        assert_eq!(over.len(), 1, "only the piece above the door");
        assert_eq!(over[0].z, [210.0, 270.0]);
    }

    /// Every piece starts on the roll at its pattern phase, shifted every other strip for a half-drop.
    #[test]
    fn a_pattern_is_cut_at_its_phase() {
        let spec = Wallpaper {
            repeat: 64.0,
            ..Wallpaper::default()
        };
        let est = count(&room(), &spec);
        // Every full strip starts where the roll is at (270 - 275) mod 64 = 59.
        for p in &est.pieces {
            assert!((p.at.rem_euclid(64.0) - 59.0).abs() < 0.11, "{p:?}");
        }
        // 59 + 280 → 339, next phase at 379, then 699 + 280 = 979: still three.
        assert_eq!(est.rolls, 10);
        let drop = Wallpaper {
            repeat: 64.0,
            drop: 32.0,
            ..Wallpaper::default()
        };
        let est = count(&room(), &drop);
        let phases: Vec<f64> = est
            .pieces
            .iter()
            .filter(|p| p.strip < 2)
            .map(|p| (p.at.rem_euclid(64.0) * 10.0).round() / 10.0)
            .collect();
        assert_eq!(
            phases,
            [59.0, 27.0],
            "every other strip is shifted half a repeat"
        );
    }

    /// A long repeat leaves room for fewer strips per roll.
    #[test]
    fn a_large_repeat_costs_rolls() {
        // A 120 cm repeat: 280 cm pieces start every 360 cm, so a roll
        // holds two of them instead of three.
        let spec = Wallpaper {
            repeat: 120.0,
            ..Wallpaper::default()
        };
        let est = count(&room(), &spec);
        assert_eq!(est.rolls, 14);
        assert!(est.waste > 0.3);
    }

    /// Built-in cabinets hide the wall and the splashback, unless asked otherwise.
    #[test]
    fn built_ins_save_the_wall_behind_and_the_splashback() {
        let mut home = room();
        let mut cabinet = |id: u64, x: f64, z: [f64; 2]| {
            let mut f = Furniture {
                id: FurnitureId(id),
                catalog: "box".into(),
                name: "Armário".into(),
                position: Point2::new(x, 7.5 + 30.0),
                width: 106.0,
                depth: 60.0,
                elevation: z[0],
                height: z[1] - z[0],
                ..Furniture::default()
            };
            f.properties.insert("joinery:kind".into(), "cabinet".into());
            home.furniture.push(f);
        };
        // Base 0..90 and wall cabinets 150..220 over face 106..212.
        cabinet(30, 7.5 + 159.0, [0.0, 90.0]);
        cabinet(31, 7.5 + 159.0, [150.0, 220.0]);
        let est = count(&home, &Wallpaper::default());
        let face0: Vec<&Piece> = est
            .pieces
            .iter()
            .filter(|p| {
                let strip = &est.strips[p.strip];
                strip.wall == WallId(1) && strip.x[0] > 100.0 && strip.x[1] < 215.0
            })
            .collect();
        assert_eq!(face0.len(), 2, "{face0:?}");
        assert!(
            face0.iter().all(|p| p.z == [220.0, 270.0]),
            "only above the wall cabinets"
        );
        // Behind the cabinets, but the splashback between them stays the
        // tiles'.
        let with = Wallpaper {
            behind_built_ins: true,
            ..Wallpaper::default()
        };
        let est = count(&home, &with);
        let over: Vec<&Piece> = est
            .pieces
            .iter()
            .filter(|p| {
                let strip = &est.strips[p.strip];
                strip.wall == WallId(1) && strip.x[0] > 100.0 && strip.x[1] < 215.0
            })
            .collect();
        assert!(
            over.iter().any(|p| p.z == [0.0, 90.0]),
            "behind the base: {over:?}"
        );
        assert!(
            !over.iter().any(|p| p.z[0] < 120.0 && p.z[1] > 120.0),
            "{over:?}"
        );
        let all = Wallpaper {
            behind_built_ins: true,
            splashback: true,
            ..Wallpaper::default()
        };
        assert_eq!(
            count(&home, &all)
                .pieces
                .iter()
                .filter(|p| p.length < 280.0)
                .count(),
            0
        );
        let splash = Wallpaper {
            splashback: true,
            ..Wallpaper::default()
        };
        let est = count(&home, &splash);
        assert!(
            est.pieces.iter().any(|p| p.z == [90.0, 150.0]),
            "the splashback when asked"
        );
    }

    /// A band above a dado and a bare strip under the ceiling shorten every strip.
    #[test]
    fn a_sliver_takes_no_paper_and_a_slope_is_cut_where_it_crosses_the_band() {
        // 0.8 cm under the ceiling: nothing to cut, nothing counted.
        let spec = Wallpaper {
            from: 269.2,
            ..Wallpaper::default()
        };
        let est = count(&room(), &spec);
        assert_eq!((est.rolls, est.area), (0, 0.0));
        // A wall rising from 230 to 270 over its 300 cm, papered to 250:
        // the band is the ceiling up to where it crosses 250, then 250.
        let mut home = room();
        home.walls[1].height = 230.0;
        home.walls[1].height_at_end = Some(270.0);
        home.walls[0].height = 230.0;
        home.walls[2].height = 270.0;
        home.rooms[0].ceiling_flat = false;
        let spec = Wallpaper {
            to: Some(250.0),
            ..Wallpaper::default()
        };
        let faces = room_faces(&home, &home.rooms[0]).0;
        let east = faces.iter().find(|f| f.wall == WallId(2)).unwrap();
        let area = net_area(east, &[], &spec);
        // Exactly: under the cap the ceiling's average, above it 250.
        let exact: f64 = (0..3000)
            .map(|k| {
                let x = (f64::from(k) + 0.5) / 10.0;
                east.ceiling_at(x).min(250.0) * 0.1
            })
            .sum();
        assert!((area - exact).abs() < 1.0, "{area} vs {exact}");
    }

    #[test]
    fn a_band_and_a_cornice_shorten_every_strip() {
        let spec = Wallpaper {
            from: 90.0,
            below_ceiling: 5.0,
            ..Wallpaper::default()
        };
        let est = count(&room(), &spec);
        assert!(est.pieces.iter().all(|p| p.z == [90.0, 265.0]));
        // 185 cm pieces: five a roll.
        assert_eq!(est.rolls, 6);
    }

    /// One wall can be counted alone, and a spare roll is added.
    #[test]
    fn one_wall_alone_and_a_spare() {
        let spec = Wallpaper {
            spare: 1,
            ..Wallpaper::default()
        };
        let est = estimate(&room(), &[RoomId(10)], &[WallId(1)], &spec).unwrap();
        assert_eq!(est.strips.len(), 8);
        assert_eq!(est.rolls, 3 + 1);
    }

    /// A room drawn on the walls' centerlines is measured inside them.
    #[test]
    fn a_room_drawn_on_the_centerlines_is_measured_inside_the_walls() {
        let mut home = room();
        home.rooms[0].points = vec![
            Point2::new(0.0, 0.0),
            Point2::new(415.0, 0.0),
            Point2::new(415.0, 315.0),
            Point2::new(0.0, 315.0),
        ];
        let (faces, _) = room_faces(&home, &home.rooms[0]);
        let mut lengths: Vec<f64> = faces.iter().map(|f| f.length.round()).collect();
        lengths.sort_by(f64::total_cmp);
        assert_eq!(lengths, [300.0, 300.0, 400.0, 400.0]);
        assert_eq!(count(&home, &Wallpaper::default()).rolls, 10);
    }

    /// Under a sloping ceiling each strip has its own height.
    #[test]
    fn a_sloping_ceiling_cuts_each_strip_to_its_own_height() {
        let mut home = room();
        // Walls 2 and 4 slope from 270 down to 210 at the far side.
        home.walls[1].height_at_end = Some(210.0);
        home.walls[3].height = 210.0;
        home.walls[3].height_at_end = Some(270.0);
        home.walls[2].height = 210.0;
        home.rooms[0].ceiling_flat = false;
        let est = count(&home, &Wallpaper::default());
        let lengths: Vec<f64> = est
            .pieces
            .iter()
            .filter(|p| est.strips[p.strip].wall == WallId(2))
            .map(|p| p.length)
            .collect();
        assert_eq!(lengths.len(), 6);
        assert!(
            lengths.iter().any(|l| *l > 270.0) && lengths.iter().any(|l| *l < 230.0),
            "{lengths:?}"
        );
    }

    /// Wet rooms are left out by default, and the CSV lists the pieces roll by roll.
    #[test]
    fn wet_rooms_are_not_papered_and_the_plan_is_written_roll_by_roll() {
        let mut bath = Room::new(RoomId(1), "Banheiro social", vec![]);
        assert!(!usually_papered(&bath));
        bath.name = "Quarto".into();
        assert!(usually_papered(&bath));
        bath.usage = newera_core::RoomUse::Laundry;
        assert!(!usually_papered(&bath));
        let est = count(&room(), &Wallpaper::default());
        let csv = cut_plan_csv(&est);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 1 + est.pieces.len());
        assert!(lines[1].starts_with("1,0,280,r10,w"), "{}", lines[1]);
    }

    /// A roll of no width and an unknown room are refused.
    #[test]
    fn a_room_named_twice_is_counted_once() {
        let home = room();
        let once = count(&home, &Wallpaper::default());
        let twice = estimate(&home, &[RoomId(10), RoomId(10)], &[], &Wallpaper::default()).unwrap();
        assert_eq!(twice.faces.len(), once.faces.len());
        assert_eq!(twice.rolls, once.rolls);
        assert_eq!(twice.area, once.area);
    }

    #[test]
    fn no_strip_is_wider_than_the_roll() {
        assert_eq!(strip_places(56.0, 53.0), [[0.0, 53.0], [53.0, 56.0]]);
        assert_eq!(strip_places(53.0, 53.0), [[0.0, 53.0]]);
    }

    #[test]
    fn a_pattern_cut_has_to_fit_the_roll_from_its_phase() {
        // 280 cm pieces start at phase 59 and end at 339 cm: past a 3 m roll.
        let short = Wallpaper {
            roll_length: 300.0,
            repeat: 64.0,
            ..Wallpaper::default()
        };
        assert!(matches!(
            estimate(&room(), &[RoomId(10)], &[], &short),
            Err(EstimateError::PastPhase { .. })
        ));
        // Plain paper starts them at 0: they fit.
        let plain = Wallpaper {
            roll_length: 300.0,
            ..Wallpaper::default()
        };
        assert!(estimate(&room(), &[RoomId(10)], &[], &plain).is_ok());
    }

    #[test]
    fn a_piece_from_the_head_of_a_used_roll_is_an_offcut() {
        let spec = Wallpaper {
            repeat: 64.0,
            ..Wallpaper::default()
        };
        // The first piece starts at 59 and leaves 0..59; the second fits there.
        let wanted: [(usize, [f64; 2], f64, f64); 2] =
            [(0, [0.0, 270.0], 280.0, 59.0), (1, [0.0, 30.0], 40.0, 0.0)];
        let pieces = cut(&wanted, &spec).unwrap();
        assert!(!pieces[0].offcut, "the first cut of a fresh roll");
        assert_eq!((pieces[1].roll, pieces[1].at), (0, 0.0));
        assert!(pieces[1].offcut, "{pieces:?}");
    }

    #[test]
    fn pieces_cut_end_to_end_still_meet_once_rounded() {
        let spec = Wallpaper {
            roll_length: 400.0,
            trim: 0.0,
            ..Wallpaper::default()
        };
        let wanted: [(usize, [f64; 2], f64, f64); 3] = [(0, [0.0, 100.06], 100.06, 0.0); 3];
        let mut pieces = cut(&wanted, &spec).unwrap();
        pieces.sort_by(|a, b| a.at.total_cmp(&b.at));
        assert!(pieces.iter().all(|p| p.roll == 0));
        for pair in pieces.windows(2) {
            assert!(
                pair[0].at + pair[0].length <= pair[1].at + 1e-9,
                "{pieces:?}"
            );
        }
    }

    #[test]
    fn under_a_sloping_ceiling_a_strip_is_cut_to_the_wall_it_shows() {
        // The ceiling is at 240 over the left of the strip and at 300 over
        // its right, where a window hides 240..300: the piece stops at 240.
        let face = Face {
            room: RoomId(1),
            wall: WallId(1),
            side: 1.0,
            length: 53.0,
            start: Point2::new(0.0, 0.0),
            dir: (1.0, 0.0),
            outward: (0.0, -1.0),
            ceiling: vec![(0.0, 240.0), (26.0, 240.0), (27.0, 300.0), (53.0, 300.0)],
            holes: vec![Hole {
                x: [26.0, 53.0],
                z: [240.0, 300.0],
                kind: crate::faces::HoleKind::Window { id: FurnitureId(1) },
            }],
        };
        let spec = Wallpaper {
            roll_length: 260.0,
            ..Wallpaper::default()
        };
        let est = estimate_faces(&[face], Vec::new(), &spec).unwrap();
        assert_eq!(est.pieces.len(), 1);
        assert_eq!(est.pieces[0].z, [0.0, 240.0]);
    }

    #[test]
    fn an_open_gap_between_two_walls_takes_no_paper() {
        // The north wall in two, with 40 cm open between them.
        let mut home = room();
        home.walls[0] = wall(1, (0.0, 0.0), (200.0, 0.0));
        home.walls.push(wall(5, (240.0, 0.0), (415.0, 0.0)));
        let (faces, _) = room_faces(&home, &home.rooms[0]);
        let north: f64 = faces
            .iter()
            .filter(|f| f.wall == WallId(1) || f.wall == WallId(5))
            .map(|f| f.length)
            .sum();
        assert!((north - 360.0).abs() < 0.5, "{north}");
    }

    #[test]
    fn a_cove_hides_only_the_wall_its_strips_cover() {
        // A cove group as high as the ceiling, its strip at 250..270 against
        // the north wall.
        let mut home = room();
        let strip = Furniture {
            id: FurnitureId(41),
            catalog: "box".into(),
            position: Point2::new(207.5, 11.5),
            width: 100.0,
            depth: 8.0,
            elevation: 250.0,
            height: 20.0,
            ..Furniture::default()
        };
        let mut cove = Furniture {
            id: FurnitureId(40),
            catalog: "group".into(),
            position: Point2::new(207.5, 11.5),
            width: 100.0,
            depth: 8.0,
            elevation: 0.0,
            height: 270.0,
            children: vec![strip],
            ..Furniture::default()
        };
        cove.properties.insert("joinery:kind".into(), "cove".into());
        home.furniture.push(cove);
        let est = count(&home, &Wallpaper::default());
        let holes: Vec<&Hole> = est
            .faces
            .iter()
            .filter(|f| f.wall == WallId(1))
            .flat_map(|f| &f.holes)
            .collect();
        assert_eq!(holes.len(), 1, "{holes:?}");
        assert_eq!(holes[0].z, [250.0, 270.0]);
    }

    #[test]
    fn nonsense_is_refused() {
        let spec = Wallpaper {
            roll_width: 0.0,
            ..Wallpaper::default()
        };
        assert!(estimate(&room(), &[RoomId(10)], &[], &spec).is_err());
        let negative = Wallpaper {
            below_ceiling: -10.0,
            ..Wallpaper::default()
        };
        assert!(estimate(&room(), &[RoomId(10)], &[], &negative).is_err());
        assert!(matches!(
            estimate(&room(), &[RoomId(99)], &[], &Wallpaper::default()),
            Err(EstimateError::NoRoom(_))
        ));
    }
}
