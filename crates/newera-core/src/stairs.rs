//! Stairs built from parameters: a straight flight, an L with a quarter
//! landing or winders, a U with a half landing, or a spiral around a column.
//!
//! A stair is a piece like any other — a box of `width × depth × height` cm —
//! and its [`Stair`] says how the steps fill that box. Everything else reads
//! the same [`StairLayout`]: the 3D model, the plan symbol, the hole it opens
//! in the floor above and the comfort figures the dialog shows. The climb
//! starts at the front of the box (`+y` in the piece's frame) and the last
//! step is flush with its top, the floor of the storey above.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::furniture::Furniture;
use crate::geometry::Point2;
use crate::home::Home;
use crate::ids::LevelId;

/// Highest comfortable riser, cm (NBR 9050 and most codes: 16 to 18).
pub const MAX_RISER: f64 = 18.0;

/// Blondel's step: twice the riser plus the going, cm (63 to 64 walks best).
pub const BLONDEL: f64 = 63.5;

/// The most risers a stair lays out, whatever its height.
pub const MOST_RISERS: u32 = 200;

/// Plan cut height for stairs, cm: steps above it are drawn dashed, past a
/// break line (NBR 6492 cuts a plan at about 1.5 m).
pub const STAIR_CUT: f64 = 150.0;

/// The shape of a flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum StairShape {
    /// One straight flight.
    #[default]
    Straight,
    /// Two flights at a right angle, a quarter landing (or winders) between.
    L,
    /// Two flights side by side, climbing opposite ways, a half landing between.
    U,
    /// Wedge steps around a central column.
    Spiral,
}

impl StairShape {
    /// Every shape, in the order the dialog lists them.
    pub const ALL: [Self; 4] = [Self::Straight, Self::L, Self::U, Self::Spiral];

    /// Its name on the wire (`straight`, `l`, `u`, `spiral`).
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Straight => "straight",
            Self::L => "l",
            Self::U => "u",
            Self::Spiral => "spiral",
        }
    }

    /// Reads a wire name (case-insensitive).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|s| s.key().eq_ignore_ascii_case(text.trim()))
    }

    /// Its catalog item: `stairs`, `stairs-l`, `stairs-u`, `stairs-spiral`.
    #[must_use]
    pub fn catalog(self) -> &'static str {
        match self {
            Self::Straight => "stairs",
            Self::L => "stairs-l",
            Self::U => "stairs-u",
            Self::Spiral => "stairs-spiral",
        }
    }
}

/// Parameters of a stair; its size and total rise are the piece's box.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Stair {
    /// Straight, L, U or spiral.
    pub shape: StairShape,
    /// Number of risers; 0 picks the fewest that keep each at most
    /// [`MAX_RISER`] cm.
    #[serde(skip_serializing_if = "is_zero_count")]
    pub risers: u32,
    /// Width of each flight of an L or a U, cm (a straight flight is as wide
    /// as the piece, a spiral's steps reach from the column to its edge).
    pub flight: f64,
    /// Turns left going up (default: right).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub left: bool,
    /// Depth of a U's half landing, cm (0: as deep as a flight is wide).
    #[serde(skip_serializing_if = "is_zero_length")]
    pub landing: f64,
    /// An L turns on three winders instead of a square landing.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub winders: bool,
    /// Diameter of a spiral's central column, cm.
    pub column: f64,
    /// How far a spiral turns from the first step to the last, degrees.
    pub sweep: f64,
    /// A handrail on the outer side.
    pub handrail: bool,
}

/// Serde skip test for an automatic riser count.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero_count(value: &u32) -> bool {
    *value == 0
}

/// Serde skip test for an automatic length.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero_length(value: &f64) -> bool {
    *value == 0.0
}

impl Default for Stair {
    /// A straight flight 90 cm wide with a handrail.
    fn default() -> Self {
        Self {
            shape: StairShape::Straight,
            risers: 0,
            flight: 90.0,
            left: false,
            landing: 0.0,
            winders: false,
            column: 16.0,
            sweep: 360.0,
            handrail: true,
        }
    }
}

/// One step: its tread outline in the piece's local plan frame (cm, origin
/// at the center, `+y` the front), the edge it is climbed onto (its
/// nosing), and the height of the tread above the bottom of the piece.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// The tread on the plan, cm in the piece's frame.
    pub outline: Vec<Point2>,
    /// The edge it is climbed onto, inner end first for a turning stair
    /// laid out to the left.
    pub nosing: [Point2; 2],
    /// Height of the tread above the bottom of the piece, cm.
    pub top: f64,
}

/// Where the steps of a stair go, in the piece's local plan frame.
#[derive(Debug, Clone, PartialEq)]
pub struct StairLayout {
    /// Bottom to top; the last is flush with the top of the piece.
    pub steps: Vec<Step>,
    /// The walking line, from the first step to the last.
    pub walk: Vec<Point2>,
    /// What the stair covers on the plan: the hole it opens in the floor above.
    pub outline: Vec<Point2>,
    /// The handrail's line on the outer side, with the tread height under
    /// each point (empty without one).
    pub rail: Vec<(Point2, f64)>,
    /// Height of each riser, cm.
    pub riser: f64,
    /// Going along the walking line, cm (the shortest of the flights).
    pub going: f64,
    /// Going of the straight flights alone, cm: what [`Stair::fit`] sizes
    /// the box by (winders walk shorter, and count only in `going`).
    pub flight_going: f64,
}

impl StairLayout {
    /// Blondel's step, `2·riser + going`, cm.
    #[must_use]
    pub fn blondel(&self) -> f64 {
        2.0 * self.riser + self.going
    }

    /// Whether the steps walk comfortably: a riser of at most 18.5 cm, a
    /// going of at least 25 cm and Blondel's step within 60 to 66 cm.
    #[must_use]
    pub fn comfortable(&self) -> bool {
        self.riser <= MAX_RISER + 0.5
            && self.going >= 25.0
            && (60.0..=66.0).contains(&self.blondel())
    }
}

/// Risers of a flight climbing `height` cm: the fewest that keep each at
/// most [`MAX_RISER`] cm, and at least 2.
#[must_use]
pub fn stair_risers(height: f64) -> u32 {
    // At least 2, and a count any height a plan can hold fits in.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = (height / MAX_RISER).ceil().clamp(2.0, f64::from(u32::MAX)) as u32;
    n
}

/// The going that walks best after a riser of `riser` cm, by Blondel's
/// rule (`2R + G ≈ 63.5`), kept between 25 and 32 cm.
#[must_use]
pub fn blondel_going(riser: f64) -> f64 {
    (BLONDEL - 2.0 * riser).clamp(25.0, 32.0)
}

/// How high a stair on storey `level` climbs: to the floor of the next
/// storey up, or the storey's height plus a 12 cm slab when none is above.
#[must_use]
pub fn stair_rise(home: &Home, level: Option<LevelId>) -> f64 {
    let level = home.resolve_level(level);
    let base = home.elevation_of(level);
    let above = home
        .levels
        .iter()
        .filter(|l| !l.is_reference() && l.elevation > base + 1.0)
        .map(|l| l.elevation)
        .min_by(f64::total_cmp);
    above.map_or_else(
        || {
            level
                .and_then(|id| home.level(id))
                .map_or(crate::Wall::DEFAULT_HEIGHT, |l| l.height)
                + 12.0
        },
        |floor| floor - base,
    )
}

/// A point of the local frame.
fn p(x: f64, y: f64) -> Point2 {
    Point2::new(x, y)
}

/// A rectangle `x0..x1 × y0..y1` as a ring.
fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point2> {
    vec![p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)]
}

/// Splits `total` steps between flights of `lengths` cm, in proportion and
/// at least one each.
fn share(total: u32, lengths: [f64; 2]) -> [u32; 2] {
    let total = total.max(2);
    let sum = (lengths[0] + lengths[1]).max(1e-9);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let first = (f64::from(total) * lengths[0] / sum)
        .round()
        .clamp(1.0, f64::from(total - 1)) as u32;
    [first, total - first]
}

impl Stair {
    /// The stair of a catalog item: the shape its id names.
    #[must_use]
    pub fn for_catalog(id: &str) -> Self {
        let shape = StairShape::ALL
            .into_iter()
            .rev()
            .find(|s| id.starts_with(s.catalog()))
            .unwrap_or_default();
        let mut stair = Self {
            shape,
            ..Self::default()
        };
        if shape == StairShape::Spiral {
            // 70 cm steps around the column, turning as far as a 2.8 m
            // storey needs for a 22 cm going on the walking line.
            stair.flight = 70.0;
            stair.fit(280.0, 22.0);
        }
        stair
    }

    /// Risers for a total rise of `height` cm: the fixed count, or the
    /// fewest comfortable ones; never fewer than the shape needs.
    #[must_use]
    pub fn riser_count(&self, height: f64) -> u32 {
        let least = match self.shape {
            StairShape::L if self.winders => 5,
            StairShape::L | StairShape::U => 3,
            StairShape::Straight | StairShape::Spiral => 2,
        };
        let n = if self.risers > 0 {
            self.risers
        } else {
            stair_risers(height)
        };
        // A piece tens of metres tall must not lay out thousands of steps.
        n.clamp(least, MOST_RISERS)
    }

    /// Steps taken by the turn of an L or a U: the landing, or three winders.
    fn turn_steps(&self) -> u32 {
        match self.shape {
            StairShape::L if self.winders => 3,
            StairShape::L | StairShape::U => 1,
            StairShape::Straight | StairShape::Spiral => 0,
        }
    }

    /// Flight width of an L or U in a `w × d` box: never more than the box allows.
    /// The same width [`Self::fit`] sizes the box by, so a fitted box
    /// lays out with the going asked; a box resized by hand keeps at least
    /// a centimetre for each flight.
    fn flight_in(&self, w: f64, d: f64) -> f64 {
        let most = match self.shape {
            StairShape::U => w / 2.0,
            _ => w.min(d) - 1.0,
        };
        self.flight.max(30.0).min(most).max(1.0)
    }

    /// The box (`[width, depth]`, cm) that gives each step `going` cm for a
    /// total rise of `height` cm; a spiral sets its sweep to match.
    pub fn fit(&mut self, height: f64, going: f64) -> [f64; 2] {
        let n = self.riser_count(height);
        let going = going.max(1.0);
        let b = self.flight.max(30.0);
        match self.shape {
            StairShape::Straight => [b, f64::from(n) * going],
            StairShape::L => {
                let rest = n - self.turn_steps();
                let first = rest.div_ceil(2);
                [
                    f64::from(rest - first) * going + b,
                    f64::from(first) * going + b,
                ]
            }
            StairShape::U => {
                let rest = n - self.turn_steps();
                let landing = if self.landing > 0.0 { self.landing } else { b };
                [
                    2.0 * b + 10.0,
                    f64::from(rest.div_ceil(2)) * going + landing,
                ]
            }
            StairShape::Spiral => {
                let radius = b + self.column / 2.0;
                let walk = f64::midpoint(radius, self.column / 2.0);
                self.sweep = (f64::from(n) * going / walk)
                    .to_degrees()
                    .clamp(90.0, 720.0);
                [2.0 * radius, 2.0 * radius]
            }
        }
    }

    /// The steps of this stair in a `w × d × h` box, in its local frame.
    #[must_use]
    pub fn layout(&self, w: f64, d: f64, h: f64) -> StairLayout {
        let n = self.riser_count(h);
        let riser = h / f64::from(n);
        let mut layout = match self.shape {
            StairShape::Straight => straight(n, w, d),
            StairShape::L => self.l_shape(n, w, d),
            StairShape::U => self.u_shape(n, w, d),
            StairShape::Spiral => self.spiral(n, w, d),
        };
        for (k, step) in layout.steps.iter_mut().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let k = k as f64;
            step.top = riser * (k + 1.0);
        }
        layout.riser = riser;
        // Right turns are left turns seen in a mirror.
        if !self.left && self.shape != StairShape::Straight {
            let flip = |q: &mut Point2| q.x = -q.x;
            for step in &mut layout.steps {
                step.outline.iter_mut().for_each(flip);
                step.outline.reverse();
                step.nosing.iter_mut().for_each(flip);
                step.nosing.swap(0, 1);
            }
            layout.walk.iter_mut().for_each(flip);
            layout.outline.iter_mut().for_each(flip);
            layout.outline.reverse();
            layout.rail.iter_mut().for_each(|(q, _)| flip(q));
        }
        if self.handrail {
            layout.rail = rail_heights(&layout);
        } else {
            layout.rail.clear();
        }
        layout
    }

    /// An L: up the side of the box, a quarter turn in the far corner (a
    /// landing or three winders), then across the back. Laid out turning left.
    fn l_shape(&self, n: u32, w: f64, d: f64) -> StairLayout {
        let (hw, hd) = (w / 2.0, d / 2.0);
        let b = self.flight_in(w, d);
        let turn = self.turn_steps();
        let [n1, n2] = share(n - turn, [d - b, w - b]);
        let (g1, g2) = ((d - b) / f64::from(n1), (w - b) / f64::from(n2));
        let mut steps = Vec::new();
        let x0 = hw - b;
        for k in 0..n1 {
            let y = hd - f64::from(k) * g1;
            steps.push(step(rect(x0, y - g1, hw, y), [p(x0, y), p(hw, y)]));
        }
        let (inner, y_in) = (p(x0, -hd + b), -hd + b);
        if self.winders {
            // Rays from the inner corner at 30° and 60° split the square.
            let t = b * (30.0_f64).to_radians().tan();
            let a = p(hw, y_in - t);
            let c = p(x0 + t, -hd);
            steps.push(step(vec![inner, p(hw, y_in), a], [inner, p(hw, y_in)]));
            steps.push(step(vec![inner, a, p(hw, -hd), c], [inner, a]));
            steps.push(step(vec![inner, c, p(x0, -hd)], [inner, c]));
        } else {
            steps.push(step(rect(x0, -hd, hw, y_in), [inner, p(hw, y_in)]));
        }
        for k in 0..n2 {
            let x = x0 - f64::from(k) * g2;
            steps.push(step(rect(x - g2, -hd, x, y_in), [p(x, y_in), p(x, -hd)]));
        }
        let mid = b / 2.0;
        let walk = vec![p(hw - mid, hd), p(hw - mid, -hd + mid), p(-hw, -hd + mid)];
        // Winders are walked on the walking line too: their going there
        // (nosing to nosing along it) counts, the narrowest first.
        let mut going = g1.min(g2);
        if self.winders {
            let at: Vec<Option<f64>> = (n1..n1 + 4)
                .map(|k| {
                    steps
                        .get(k as usize)
                        .and_then(|s| along_walk(&walk, s.nosing))
                })
                .collect();
            for pair in at.windows(2) {
                if let [Some(a), Some(b)] = pair {
                    going = going.min(b - a);
                }
            }
        }
        StairLayout {
            steps,
            walk,
            outline: vec![
                p(x0, hd),
                p(x0, y_in),
                p(-hw, y_in),
                p(-hw, -hd),
                p(hw, -hd),
                p(hw, hd),
            ]
            .into_iter()
            .rev()
            .collect(),
            rail: vec![(p(hw, hd), 0.0), (p(hw, -hd), 0.0), (p(-hw, -hd), 0.0)],
            riser: 0.0,
            going,
            flight_going: g1.min(g2),
        }
    }

    /// A U: up the right side, a half landing across the back, then back
    /// down the left side to the front. Laid out turning left.
    fn u_shape(&self, n: u32, w: f64, d: f64) -> StairLayout {
        let (hw, hd) = (w / 2.0, d / 2.0);
        let b = self.flight_in(w, d);
        let landing = if self.landing > 0.0 { self.landing } else { b }
            .min(d * 0.8)
            .max(f64::EPSILON.min(d * 0.5));
        let rest = n - self.turn_steps();
        let n1 = rest.div_ceil(2);
        let n2 = (rest - n1).max(1);
        let run = d - landing;
        let (g1, g2) = (run / f64::from(n1), run / f64::from(n2));
        let y_l = -hd + landing;
        let mut steps = Vec::new();
        for k in 0..n1 {
            let y = hd - f64::from(k) * g1;
            steps.push(step(rect(hw - b, y - g1, hw, y), [p(hw - b, y), p(hw, y)]));
        }
        steps.push(step(rect(-hw, -hd, hw, y_l), [p(hw - b, y_l), p(hw, y_l)]));
        for k in 0..n2 {
            let y = y_l + f64::from(k) * g2;
            steps.push(step(
                rect(-hw, y, -hw + b, y + g2),
                [p(-hw + b, y), p(-hw, y)],
            ));
        }
        let mid = b / 2.0;
        StairLayout {
            steps,
            walk: vec![
                p(hw - mid, hd),
                p(hw - mid, -hd + landing / 2.0),
                p(-hw + mid, -hd + landing / 2.0),
                p(-hw + mid, hd),
            ],
            outline: rect(-hw, -hd, hw, hd),
            rail: vec![
                (p(hw, hd), 0.0),
                (p(hw, -hd), 0.0),
                (p(-hw, -hd), 0.0),
                (p(-hw, hd), 0.0),
            ],
            riser: 0.0,
            going: g1.min(g2),
            flight_going: g1.min(g2),
        }
    }

    /// A spiral: wedges around a central column, starting at the front and
    /// turning `sweep` degrees. Laid out turning left: the angle falls, which
    /// is counter-clockwise on the screen, whose `y` points down.
    fn spiral(&self, n: u32, w: f64, d: f64) -> StairLayout {
        let (rx, ry) = (w / 2.0, d / 2.0);
        let inner = (self.column / 2.0 / rx.min(ry).max(1.0)).clamp(0.02, 0.45);
        let at = |r: f64, a: f64| p(r * rx * a.cos(), r * ry * a.sin());
        let start = std::f64::consts::FRAC_PI_2;
        let sweep = self.sweep.clamp(30.0, 720.0).to_radians();
        let each = sweep / f64::from(n);
        let angle = |k: f64| start - k * each;
        // Through every quarter of the circle it passes, so the treads reach
        // the box exactly where the circle touches it.
        let arc = |r: f64, a0: f64, a1: f64| -> Vec<Point2> {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let parts = ((a1 - a0).abs() / 0.2).ceil().max(1.0) as u32;
            let mut angles: Vec<f64> = (0..=parts)
                .map(|i| a0 + (a1 - a0) * f64::from(i) / f64::from(parts))
                .collect();
            let quarter = std::f64::consts::FRAC_PI_2;
            let (lo, hi) = (a0.min(a1), a0.max(a1));
            let mut q = (lo / quarter).ceil() * quarter;
            while q < hi {
                angles.push(q);
                q += quarter;
            }
            angles.sort_by(f64::total_cmp);
            angles.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
            if a1 < a0 {
                angles.reverse();
            }
            angles.into_iter().map(|a| at(r, a)).collect()
        };
        let steps = (0..n)
            .map(|k| {
                let (a0, a1) = (angle(f64::from(k)), angle(f64::from(k + 1)));
                let mut outline = arc(1.0, a0, a1);
                outline.extend(arc(inner, a1, a0));
                step(outline, [at(inner, a0), at(1.0, a0)])
            })
            .collect();
        let walk_r = f64::midpoint(1.0, inner);
        let ring_parts = 48;
        let outline = (0..ring_parts)
            .map(|i| {
                at(
                    1.0,
                    std::f64::consts::TAU * f64::from(i) / f64::from(ring_parts),
                )
            })
            .collect();
        StairLayout {
            steps,
            walk: arc(walk_r, angle(0.0), angle(f64::from(n))),
            outline,
            rail: arc(1.0, angle(0.0), angle(f64::from(n)))
                .into_iter()
                .map(|q| (q, 0.0))
                .collect(),
            riser: 0.0,
            going: each * walk_r * rx.min(ry),
            flight_going: each * walk_r * rx.min(ry),
        }
    }
}

/// How far along the walking line `walk` it crosses the nosing `n`, cm;
/// `None` when it does not.
fn along_walk(walk: &[Point2], n: [Point2; 2]) -> Option<f64> {
    let mut done = 0.0;
    for pair in walk.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let (ex, ey) = (n[1].x - n[0].x, n[1].y - n[0].y);
        let den = dx * ey - dy * ex;
        if den.abs() > 1e-12 {
            let (wx, wy) = (n[0].x - a.x, n[0].y - a.y);
            let t = (wx * ey - wy * ex) / den;
            let u = (wx * dy - wy * dx) / den;
            if (0.0..=1.0).contains(&t) && (-1e-9..=1.0 + 1e-9).contains(&u) {
                return Some(done + t * a.distance(b));
            }
        }
        done += a.distance(b);
    }
    None
}

/// A step at height 0 (heights are set once the whole flight is laid out).
fn step(outline: Vec<Point2>, nosing: [Point2; 2]) -> Step {
    Step {
        outline,
        nosing,
        top: 0.0,
    }
}

/// A straight flight: `n` equal steps from the front of the box to the back.
fn straight(n: u32, w: f64, d: f64) -> StairLayout {
    let (hw, hd) = (w / 2.0, d / 2.0);
    let g = d / f64::from(n);
    let steps = (0..n)
        .map(|k| {
            let y = hd - f64::from(k) * g;
            step(rect(-hw, y - g, hw, y), [p(-hw, y), p(hw, y)])
        })
        .collect();
    StairLayout {
        steps,
        walk: vec![p(0.0, hd), p(0.0, -hd)],
        outline: rect(-hw, -hd, hw, hd),
        rail: vec![(p(hw, hd), 0.0), (p(hw, -hd), 0.0)],
        riser: 0.0,
        going: g,
        flight_going: g,
    }
}

/// The handrail's points with the tread height under each: the outer edge
/// sampled every few cm, each sample over the step it stands on.
fn rail_heights(layout: &StairLayout) -> Vec<(Point2, f64)> {
    let mut out: Vec<(Point2, f64)> = Vec::new();
    for pair in layout.rail.windows(2) {
        let (a, b) = (pair[0].0, pair[1].0);
        let length = a.distance(b);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let parts = (length / 10.0).ceil().max(1.0) as u32;
        for i in 0..=parts {
            let t = f64::from(i) / f64::from(parts);
            let q = p(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            if out.last().is_some_and(|(last, _)| last.distance(q) < 1e-6) {
                continue;
            }
            // The step whose tread comes nearest the point.
            let top = layout
                .steps
                .iter()
                .min_by(|s, u| distance_to(&s.outline, q).total_cmp(&distance_to(&u.outline, q)))
                .map_or(0.0, |s| s.top);
            out.push((q, top));
        }
    }
    out
}

/// Distance from `q` to a polygon (0 inside).
fn distance_to(ring: &[Point2], q: Point2) -> f64 {
    if geo::Contains::contains(
        &crate::geometry::to_polygon(ring),
        &geo::Point::new(q.x, q.y),
    ) {
        return 0.0;
    }
    let n = ring.len();
    (0..n)
        .map(|i| segment_distance(q, ring[i], ring[(i + 1) % n]))
        .fold(f64::INFINITY, f64::min)
}

/// Distance from `q` to the segment `a`–`b`.
fn segment_distance(q: Point2, a: Point2, b: Point2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    let t = if len2 < 1e-12 {
        0.0
    } else {
        (((q.x - a.x) * dx + (q.y - a.y) * dy) / len2).clamp(0.0, 1.0)
    };
    q.distance(p(a.x + dx * t, a.y + dy * t))
}

impl Furniture {
    /// The parameters of a stair built from the catalog (`stairs…`): its own,
    /// or the defaults of its catalog item. `None` for anything else,
    /// including flights built by hand with the role `stair`.
    #[must_use]
    pub fn stair_spec(&self) -> Option<Stair> {
        if !self.catalog.starts_with("stairs") {
            return None;
        }
        Some(
            self.stair
                .clone()
                .unwrap_or_else(|| Stair::for_catalog(&self.catalog)),
        )
    }

    /// Gives a catalog stair the parameters `stair`, and its box the size
    /// that makes each step `going` cm deep (default: Blondel's going for
    /// its riser) for its height; the catalog id follows the shape. A
    /// straight flight keeps its width as the flight's. Nothing happens to
    /// a piece that is not a catalog stair.
    pub fn refit_stair(&mut self, mut stair: Stair, going: Option<f64>) {
        if !self.catalog.starts_with("stairs") {
            return;
        }
        // A straight flight is as wide as its box: one resized by hand keeps
        // that width, unless the call gives another.
        let current = self.stair_spec();
        if stair.shape == StairShape::Straight
            && current.is_some_and(|c| {
                c.shape == StairShape::Straight && (c.flight - stair.flight).abs() < 1e-9
            })
        {
            stair.flight = self.width;
        }
        let n = stair.riser_count(self.height);
        let going = going.unwrap_or_else(|| blondel_going(self.height / f64::from(n)));
        let [w, d] = stair.fit(self.height, going);
        self.width = w;
        self.depth = d;
        self.catalog = stair.shape.catalog().into();
        self.stair = Some(stair);
    }

    /// Its steps, when it is a stair built from the catalog.
    #[must_use]
    pub fn stair_layout(&self) -> Option<StairLayout> {
        self.stair_spec()
            .map(|s| s.layout(self.width, self.depth, self.height))
    }

    /// What a stair covers on the plan, the hole it opens in the floor
    /// above: the outline of its steps, or its box for one built by hand.
    #[must_use]
    pub fn stair_outline(&self) -> Vec<Point2> {
        self.stair_layout().map_or_else(
            || self.footprint().to_vec(),
            |layout| {
                layout
                    .outline
                    .iter()
                    .map(|q| self.to_plan((q.x, q.y)))
                    .collect()
            },
        )
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::float_cmp)]

    use super::*;
    use crate::geometry::signed_area;

    /// Sum of the tread areas, cm².
    fn tread_area(layout: &StairLayout) -> f64 {
        layout
            .steps
            .iter()
            .map(|s| signed_area(&s.outline).abs())
            .sum()
    }

    /// The riser count follows the rise: as few as keep each at most 18 cm,
    /// and Blondel's going after the riser it gives.
    #[test]
    fn risers_follow_the_rise_and_the_going_follows_blondel() {
        assert_eq!(stair_risers(280.0), 16);
        assert_eq!(stair_risers(131.0), 8);
        assert_eq!(stair_risers(10.0), 2);
        let stair = Stair::default();
        assert_eq!(stair.riser_count(292.0), 17);
        assert!((blondel_going(17.5) - 28.5).abs() < 1e-9);
        assert_eq!(blondel_going(5.0), 32.0, "clamped");
        let fixed = Stair {
            risers: 20,
            ..Stair::default()
        };
        assert_eq!(fixed.riser_count(292.0), 20);
        let winders = Stair {
            shape: StairShape::L,
            winders: true,
            risers: 2,
            ..Stair::default()
        };
        assert_eq!(
            winders.riser_count(40.0),
            5,
            "two flights and three winders"
        );
    }

    /// A straight flight fills its box with equal steps, the last flush
    /// with the top, and fits the box to the going asked.
    #[test]
    fn a_straight_flight_fills_its_box() {
        let mut stair = Stair::default();
        let [w, d] = stair.fit(280.0, 28.0);
        assert_eq!([w, d], [90.0, 16.0 * 28.0]);
        let layout = stair.layout(w, d, 280.0);
        assert_eq!(layout.steps.len(), 16);
        assert!((layout.riser - 17.5).abs() < 1e-9);
        assert!((layout.going - 28.0).abs() < 1e-9);
        assert!((layout.blondel() - 63.0).abs() < 1e-9);
        assert!(layout.comfortable());
        assert_eq!(layout.steps.last().unwrap().top, 280.0);
        assert!((tread_area(&layout) - w * d).abs() < 1e-6);
        // The first nosing is at the front of the box.
        assert!(
            layout.steps[0]
                .nosing
                .iter()
                .all(|q| (q.y - d / 2.0).abs() < 1e-9)
        );
    }

    /// An L puts its quarter landing in the far corner on the side it turns
    /// to, and its outline is an L, not the box.
    #[test]
    fn an_l_turns_on_a_landing_in_the_far_corner() {
        let mut stair = Stair {
            shape: StairShape::L,
            left: true,
            ..Stair::default()
        };
        let [w, d] = stair.fit(280.0, 28.0);
        // 16 risers: one landing, 8 + 7 steps.
        assert_eq!([w, d], [7.0 * 28.0 + 90.0, 8.0 * 28.0 + 90.0]);
        let layout = stair.layout(w, d, 280.0);
        assert_eq!(layout.steps.len(), 16);
        let landing = &layout.steps[8];
        assert!((signed_area(&landing.outline).abs() - 90.0 * 90.0).abs() < 1e-6);
        // Turning left, the first flight climbs the right side (+x) and the
        // landing sits at the back right.
        let (cx, cy) = centroid(&landing.outline);
        assert!(cx > 0.0 && cy < 0.0, "{cx} {cy}");
        let area = signed_area(&layout.outline).abs();
        assert!((area - tread_area(&layout)).abs() < 1e-6, "{area}");
        assert!(area < w * d - 1.0);
        // Turning right mirrors it.
        let right = Stair {
            left: false,
            ..stair
        }
        .layout(w, d, 280.0);
        let (rx, _) = centroid(&right.steps[8].outline);
        assert!((rx + cx).abs() < 1e-9);
        assert!(signed_area(&right.outline).abs() > 0.0);
    }

    /// Winders split the corner of an L in three wedges at 30° and 60°.
    #[test]
    fn winders_split_the_corner_in_three() {
        let stair = Stair {
            shape: StairShape::L,
            winders: true,
            left: true,
            ..Stair::default()
        };
        let layout = stair.layout(300.0, 330.0, 280.0);
        assert_eq!(layout.steps.len(), 16);
        // The corner square: the back right 90 × 90 cm, turning left.
        let corner: Vec<&Step> = layout
            .steps
            .iter()
            .filter(|s| {
                let (x, y) = centroid(&s.outline);
                x > 150.0 - 90.0 && y < -165.0 + 90.0
            })
            .collect();
        assert_eq!(corner.len(), 3, "three winders");
        assert_eq!(corner.iter().filter(|s| s.outline.len() == 3).count(), 2);
        let area: f64 = corner.iter().map(|s| signed_area(&s.outline).abs()).sum();
        assert!((area - 90.0 * 90.0).abs() < 1e-6, "{area}");
        // Each wedge rises one step above the last.
        let tops: Vec<f64> = layout.steps.iter().map(|s| s.top).collect();
        assert!(tops.windows(2).all(|t| t[1] > t[0]));
    }

    /// Winders count in the going: a narrow flight turning on winders has
    /// a short going on the walking line inside the turn, and is not
    /// comfortable however good its straight steps are; a landing does not
    /// count.
    #[test]
    fn winders_are_measured_on_the_walking_line() {
        let mut stair = Stair {
            shape: StairShape::L,
            winders: true,
            risers: 16,
            flight: 40.0,
            left: true,
            ..Stair::default()
        };
        let [w, d] = stair.fit(280.0, 28.0);
        let layout = stair.layout(w, d, 280.0);
        assert!(layout.going < 15.0, "{}", layout.going);
        assert!(!layout.comfortable());
        let landing = Stair {
            winders: false,
            ..stair
        };
        let [w, d] = landing.clone().fit(280.0, 28.0);
        assert!((landing.layout(w, d, 280.0).going - 28.0).abs() < 1e-6);
    }

    /// A U climbs one side, turns on a landing as wide as the box and comes
    /// back down the other side to the front.
    #[test]
    fn a_u_turns_on_a_half_landing_across_the_back() {
        let mut stair = Stair {
            shape: StairShape::U,
            ..Stair::default()
        };
        let [w, d] = stair.fit(280.0, 28.0);
        assert_eq!([w, d], [190.0, 8.0 * 28.0 + 90.0]);
        let layout = stair.layout(w, d, 280.0);
        assert_eq!(layout.steps.len(), 16);
        let landing = &layout.steps[8];
        assert!((signed_area(&landing.outline).abs() - w * 90.0).abs() < 1e-6);
        let last = layout.steps.last().unwrap();
        let (x_first, _) = centroid(&layout.steps[0].outline);
        let (x_last, y_last) = centroid(&last.outline);
        assert!(x_first * x_last < 0.0, "the flights are on opposite sides");
        assert!(y_last > 0.0, "the top is back at the front");
        // Turning right starts on the left side.
        assert!(x_first < 0.0);
        assert_eq!(signed_area(&layout.outline).abs(), w * d);
    }

    /// A spiral turns its sweep in equal wedges around the column, from the
    /// front, and its outline is round.
    #[test]
    fn a_spiral_turns_in_equal_wedges() {
        let mut stair = Stair {
            shape: StairShape::Spiral,
            flight: 70.0,
            column: 16.0,
            left: true,
            ..Stair::default()
        };
        let [w, d] = stair.fit(280.0, 22.0);
        assert_eq!([w, d], [156.0, 156.0]);
        let walk = f64::midpoint(78.0, 8.0);
        assert!((stair.sweep - (16.0 * 22.0 / walk).to_degrees()).abs() < 1e-9);
        let layout = stair.layout(w, d, 280.0);
        assert_eq!(layout.steps.len(), 16);
        let each = stair.sweep / 16.0;
        for s in &layout.steps {
            let [a, b] = s.nosing;
            let angle = (b.y - a.y).atan2(b.x - a.x).to_degrees();
            // Every nosing is a radius.
            let from_center = b.y.atan2(b.x).to_degrees();
            assert!((angle - from_center).abs() < 1e-6, "{angle} {from_center}");
        }
        let first = layout.steps[0].nosing[1];
        assert!(first.x.abs() < 1e-9 && first.y > 0.0, "starts at the front");
        let second = layout.steps[1].nosing[1];
        let turned = first.y.atan2(first.x).to_degrees() - second.y.atan2(second.x).to_degrees();
        assert!((turned - each).abs() < 1e-6, "{turned} {each}");
        let area = signed_area(&layout.outline).abs();
        assert!((area - std::f64::consts::PI * 78.0 * 78.0).abs() < 0.02 * area);
        assert!((layout.going - each.to_radians() * walk).abs() < 1e-6);
    }

    /// The handrail runs along the outer side, each point over the step
    /// under it, rising with the flight.
    #[test]
    fn the_handrail_rises_with_the_steps() {
        let stair = Stair {
            shape: StairShape::L,
            ..Stair::default()
        };
        let layout = stair.layout(286.0, 314.0, 280.0);
        assert!(layout.rail.len() > 10);
        assert!(layout.rail.windows(2).all(|r| r[1].1 >= r[0].1));
        assert!(layout.rail.first().unwrap().1 < 20.0);
        assert!(layout.rail.last().unwrap().1 > 260.0);
        let without = Stair {
            handrail: false,
            ..stair
        };
        assert!(without.layout(286.0, 314.0, 280.0).rail.is_empty());
    }

    /// Refitting gives the box the going asked, turns the catalog id with the
    /// shape and leaves other pieces alone.
    #[test]
    fn refitting_sizes_the_box_for_the_going() {
        let mut piece = Furniture {
            catalog: "stairs".into(),
            width: 100.0,
            depth: 300.0,
            height: 280.0,
            ..Furniture::default()
        };
        piece.refit_stair(Stair::default(), None);
        // 16 risers of 17.5 cm: Blondel's going is 28.5 cm.
        assert_eq!([piece.width, piece.depth], [100.0, 16.0 * 28.5]);
        let u = Stair {
            shape: StairShape::U,
            ..Stair::default()
        };
        piece.refit_stair(u, Some(27.0));
        assert_eq!(piece.catalog, "stairs-u");
        assert_eq!([piece.width, piece.depth], [190.0, 8.0 * 27.0 + 90.0]);
        let mut other = Furniture::default();
        other.refit_stair(Stair::default(), None);
        assert!(other.stair.is_none());
    }

    /// A box squeezed to a centimetre lays out without panicking, whatever
    /// the shape.
    #[test]
    fn a_tiny_box_still_lays_out() {
        for shape in StairShape::ALL {
            let stair = Stair {
                shape,
                ..Stair::default()
            };
            for (w, d) in [(1.0, 1.0), (300.0, 1.0), (1.0, 300.0), (0.5, 0.5)] {
                let layout = stair.layout(w, d, 280.0);
                assert!(!layout.steps.is_empty(), "{shape:?} {w}×{d}");
            }
        }
    }

    /// A straight flight takes the width its spec gives; only one already
    /// straight keeps the width of its box, and an L turned straight keeps
    /// its flight, not the L's box.
    #[test]
    fn a_straight_flight_takes_the_width_asked() {
        let mut piece = Furniture {
            catalog: "stairs".into(),
            width: 90.0,
            depth: 300.0,
            height: 280.0,
            ..Furniture::default()
        };
        let wide = Stair {
            flight: 120.0,
            ..Stair::default()
        };
        piece.refit_stair(wide, None);
        assert_eq!(piece.width, 120.0);
        // Resized by hand, then refitted with its own spec: keeps 150.
        piece.width = 150.0;
        piece.refit_stair(piece.stair_spec().unwrap(), None);
        assert_eq!(piece.width, 150.0);
        let mut l = Furniture {
            catalog: "stairs-l".into(),
            width: 286.0,
            depth: 314.0,
            height: 280.0,
            ..Furniture::default()
        };
        let straight = Stair {
            shape: StairShape::Straight,
            ..l.stair_spec().unwrap()
        };
        l.refit_stair(straight, None);
        assert_eq!(l.width, 90.0);
    }

    /// The box `fit` sizes lays out with the going asked, even for a wide
    /// flight on few steps.
    #[test]
    fn a_fitted_box_gives_the_going_asked() {
        for (shape, winders) in [
            (StairShape::L, true),
            (StairShape::L, false),
            (StairShape::U, false),
        ] {
            let mut stair = Stair {
                shape,
                winders,
                risers: 5,
                flight: 200.0,
                ..Stair::default()
            };
            let [w, d] = stair.fit(90.0, 25.0);
            let layout = stair.layout(w, d, 90.0);
            assert!(
                (layout.going - 25.0).abs() < 1e-6,
                "{shape:?} {winders}: {}",
                layout.going
            );
        }
    }

    /// The hole of an L stair upstairs is its L outline in plan coordinates.
    #[test]
    fn the_hole_follows_the_steps() {
        let mut piece = Furniture {
            catalog: "stairs-l".into(),
            width: 300.0,
            depth: 300.0,
            height: 280.0,
            ..Furniture::default()
        };
        assert_eq!(piece.stair_spec().unwrap().shape, StairShape::L);
        let hole = piece.stair_outline();
        assert_eq!(hole.len(), 6);
        assert!(signed_area(&hole).abs() < 300.0 * 300.0 - 1.0);
        piece.catalog = "box".into();
        assert!(piece.stair_spec().is_none());
        piece
            .properties
            .insert(Furniture::ROLE_KEY.into(), "stair".into());
        assert_eq!(piece.stair_outline().len(), 4, "built by hand: its box");
    }

    /// Centroid of a ring's vertices.
    fn centroid(ring: &[Point2]) -> (f64, f64) {
        #[allow(clippy::cast_precision_loss)]
        let n = ring.len() as f64;
        ring.iter()
            .fold((0.0, 0.0), |(x, y), q| (x + q.x / n, y + q.y / n))
    }
}
