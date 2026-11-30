//! Tiles: how many a room's floor and walls take, with what is cut and from
//! what, and the adhesive, grout, spacers and waterproofing that go with
//! them.
//!
//! A surface is laid as a grid of tiles with their joints — straight, in a
//! running bond, or on the diagonal — squared to the room's longest wall,
//! and started from the centre or from a corner; `auto` takes whichever
//! needs fewer tiles. Every cell the surface fills is a whole tile; every
//! cell it only partly covers is a piece, cut from a fresh tile or from what
//! an earlier cut left (guillotine cuts, the saw's kerf between them). On
//! the diagonal two edge triangles come from one tile cut corner to corner.
//!
//! Floors leave out what stands on them for good — fitted joinery, a
//! bathtub — unless asked. Walls are tiled by what the room is: a bathroom
//! or a laundry floor to ceiling, a kitchen on the splashback, other rooms
//! not at all, unless told; never behind a bathtub below its rim unless
//! asked, where waterproofing does the job. Waterproofing covers the floor
//! of a wet room, a skirt up its walls, and the walls of the shower and the
//! bath up to the wet-zone height.

use geo::{Area, BooleanOps, BoundingRect, Coord, LineString, MultiPolygon, Polygon, Rect};
use newera_core::{Furniture, Home, Room, RoomId, WallId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::faces::{Face, inner_outline, is_built_in, pieces_against, room_faces};
use crate::wallpaper::EstimateError;

/// Saw kerf between two cuts of one tile, cm.
const KERF: f64 = 0.3;
/// Offcuts narrower than this are thrown away, cm.
const KEEP: f64 = 2.0;
/// Grout density, kg/dm³ (cement grout).
const GROUT_DENSITY: f64 = 1.6;
/// A built-in this low is a base cabinet; its top is the counter, cm.
const BASE_TOP: f64 = 110.0;
/// A splashback with no wall cabinets above goes this high over the
/// counter, cm.
const SPLASHBACK: f64 = 60.0;

/// How the tiles are laid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Bond {
    /// Joints in line both ways.
    Straight,
    /// Every other row shifted half a tile.
    Running,
    /// At 45° to the walls.
    Diagonal,
}

/// Where the grid starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    /// Whichever of the others takes fewer tiles.
    Auto,
    /// A tile centred on the surface.
    Center,
    /// Whole tiles from the surface's first corner.
    Corner,
}

/// One kind of tile and how it is laid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Layout {
    /// Tile [width, height] cm.
    pub tile: [f64; 2],
    /// Joint, mm.
    pub joint: f64,
    pub bond: Bond,
    pub start: Start,
    /// m² in a box; 0 for tiles sold one by one.
    pub box_m2: f64,
}

impl Default for Layout {
    /// 60 × 60 cm porcelain, 2 mm joints, straight, started where it saves.
    fn default() -> Self {
        Self {
            tile: [60.0, 60.0],
            joint: 2.0,
            bond: Bond::Straight,
            start: Start::Auto,
            box_m2: 0.0,
        }
    }
}

/// Which walls are tiled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Walls {
    /// By the room: wet rooms floor to ceiling, kitchens the splashback.
    Auto,
    /// Floor to ceiling.
    Full,
    /// Between the counter and the wall cabinets.
    Splashback,
    /// Floors only.
    None,
}

/// The whole job.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Tiles {
    /// The floor's tile; none for no floor.
    pub floor: Option<Layout>,
    /// The walls' tile.
    pub wall: Layout,
    pub walls: Walls,
    /// Walls tiled up to this height, cm; none for the ceiling.
    pub wall_to: Option<f64>,
    /// Tile thickness, mm: sets the grout's depth.
    pub thickness: f64,
    /// Tiles bought beyond the count for breakage, %.
    pub reserve: f64,
    /// Tile under and behind fitted joinery too.
    pub under_built_ins: bool,
    /// Tile under a bathtub and behind it below the rim too.
    pub behind_bath: bool,
    /// Count waterproofing for wet rooms.
    pub waterproofing: bool,
    /// Waterproofing up the walls of a wet room, cm.
    pub skirt: f64,
    /// Waterproofing up the walls of a shower or over a bath, cm.
    pub wet_zone: f64,
    /// Adhesive bag, kg.
    pub bag_kg: f64,
    /// Grout pack, kg.
    pub grout_kg: f64,
}

impl Default for Tiles {
    /// 60 × 60 cm floors and 60 × 30 cm walls with 2 mm joints, walls by the room, 5 % reserve, wet rooms waterproofed.
    fn default() -> Self {
        Self {
            floor: Some(Layout::default()),
            wall: Layout {
                tile: [60.0, 30.0],
                ..Layout::default()
            },
            walls: Walls::Auto,
            wall_to: None,
            thickness: 8.0,
            reserve: 5.0,
            under_built_ins: false,
            behind_bath: false,
            waterproofing: true,
            skirt: 20.0,
            wet_zone: 180.0,
            bag_kg: 25.0,
            grout_kg: 2.0,
        }
    }
}

impl Tiles {
    /// The usual packs where the home is: 20 kg adhesive and 5 kg grout in
    /// Brazil, 25 kg and 2 kg elsewhere.
    pub fn local(home: &Home) -> Self {
        let brazil = home.compass.country.as_deref().is_some_and(|c| {
            c.eq_ignore_ascii_case("BR")
                || c.eq_ignore_ascii_case("Brasil")
                || c.eq_ignore_ascii_case("Brazil")
        });
        if brazil {
            Self {
                bag_kg: 20.0,
                grout_kg: 5.0,
                ..Self::default()
            }
        } else {
            Self::default()
        }
    }
}

/// Which surface a count is for.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "on")]
pub enum Surface {
    Floor,
    Wall {
        wall: WallId,
        side: f64,
        /// Unit direction from the room into the wall, on the plan.
        outward: (f64, f64),
    },
}

/// One surface laid.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Laid {
    pub room: RoomId,
    pub surface: Surface,
    /// Covered, m².
    pub area: f64,
    pub whole: usize,
    /// Pieces cut to fit.
    pub cut: usize,
    /// The start the grid took.
    pub start: Start,
}

/// One kind of tile, all surfaces together.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Totals {
    /// Covered, m².
    pub area: f64,
    pub whole: usize,
    pub cut: usize,
    /// Tiles the laying takes: the whole ones and those the pieces are cut
    /// from, offcuts reused.
    pub tiles: usize,
    /// With the reserve.
    pub buy: usize,
    /// Boxes, when a box's m² is known.
    pub boxes: Option<usize>,
    /// Adhesive, kg.
    pub adhesive: f64,
    /// Grout, kg.
    pub grout: f64,
}

/// The count.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TileEstimate {
    pub spec: Tiles,
    pub laid: Vec<Laid>,
    pub floor: Option<Totals>,
    pub walls: Option<Totals>,
    /// Waterproofing, m².
    pub waterproofing: f64,
    pub adhesive_bags: usize,
    pub grout_packs: usize,
    /// About one spacer per tile laid.
    pub spacers: usize,
}

/// Whether a room usually gets tiles: wet rooms, kitchens, balconies,
/// garages and outdoor floors.
pub fn usually_tiled(room: &Room) -> bool {
    use newera_core::vocabulary::Mention;
    mentions(room).any(&[
        Mention::Bathroom,
        Mention::Lavatory,
        Mention::Laundry,
        Mention::Kitchen,
        Mention::Pantry,
        Mention::Gourmet,
        Mention::Balcony,
        Mention::Uncovered,
        Mention::Garage,
        Mention::Outdoor,
    ])
}

/// What the room is, by its declared use or its name.
fn mentions(room: &Room) -> newera_core::vocabulary::Mentions {
    if room.usage.is_auto() {
        newera_core::vocabulary::mentions(&room.name)
    } else {
        room.usage.mentions()
    }
}

/// What `Walls::Auto` means for a room.
pub(crate) fn walls_for(room: &Room) -> Walls {
    use newera_core::vocabulary::Mention;
    let m = mentions(room);
    if m.any(&[Mention::Bathroom, Mention::Lavatory, Mention::Laundry]) {
        Walls::Full
    } else if m.any(&[Mention::Kitchen, Mention::Pantry, Mention::Gourmet]) {
        Walls::Splashback
    } else {
        Walls::None
    }
}

/// A wet room: waterproofed under its tiles.
fn wet(room: &Room, home: &Home) -> bool {
    use newera_core::vocabulary::Mention;
    if mentions(room).any(&[Mention::Bathroom, Mention::Laundry]) {
        return true;
    }
    // A bath or a shower on the room's own storey, not one below it.
    let shapes = crate::faces::inner_outline(home, room);
    home.level_view(room.level).furniture.iter().any(|f| {
        bath_or_shower(f)
            && shapes
                .iter()
                .any(|p| geo::Contains::contains(p, &geo::Point::new(f.position.x, f.position.y)))
    })
}

/// A bathtub or a shower box: the wet zone of a bathroom.
fn bath_or_shower(f: &Furniture) -> bool {
    matches!(f.catalog.as_str(), "bathtub" | "shower")
}

/// Counts the tiles of `rooms`. Each kind of tile is cut from one stock, so
/// offcuts from one room serve another.
pub fn tiles(home: &Home, rooms: &[RoomId], spec: &Tiles) -> Result<TileEstimate, EstimateError> {
    for layout in spec.floor.iter().chain(std::iter::once(&spec.wall)) {
        if !(layout.tile[0] >= 1.0
            && layout.tile[1] >= 1.0
            && layout.tile[0] <= 300.0
            && layout.tile[1] <= 300.0)
        {
            return Err(EstimateError::Spec("tile sides must be 1 to 300 cm"));
        }
        if !(0.0..=20.0).contains(&layout.joint) || layout.box_m2 < 0.0 {
            return Err(EstimateError::Spec(
                "joint must be 0 to 20 mm and box_m2 at least 0",
            ));
        }
    }
    if !(0.0..=50.0).contains(&spec.reserve) || !(1.0..=30.0).contains(&spec.thickness) {
        return Err(EstimateError::Spec(
            "reserve must be 0 to 50 % and thickness 1 to 30 mm",
        ));
    }
    if !(spec.bag_kg > 0.0 && spec.grout_kg > 0.0) {
        return Err(EstimateError::Spec("bag_kg and grout_kg must be above 0"));
    }
    let mut laid = Vec::new();
    let mut floor_needs: Vec<Vec<Need>> = Vec::new();
    let mut wall_needs: Vec<Vec<Need>> = Vec::new();
    let mut waterproofing = 0.0;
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
        let shapes = inner_outline(home, room);
        // The floor there is: a stair's void has none to waterproof.
        let voids = stair_voids(home, room);
        let floor_area: f64 = if voids.is_empty() {
            shapes.iter().map(Area::unsigned_area).sum()
        } else {
            MultiPolygon::new(shapes.clone())
                .difference(&MultiPolygon::new(voids))
                .unsigned_area()
        };
        if let Some(layout) = &spec.floor {
            let region = floor_region(home, room, &shapes, spec);
            let angle = longest_wall(&shapes);
            let (needs, start) = lay_best(&region, angle, layout, false);
            laid.push(surface_count(
                room.id,
                Surface::Floor,
                &region,
                &needs,
                start,
            ));
            floor_needs.push(needs);
        }
        let mode = match spec.walls {
            Walls::Auto => walls_for(room),
            other => other,
        };
        let (faces, _) = room_faces(home, room);
        if mode != Walls::None {
            for face in &faces {
                let region = wall_region(home, face, mode, spec);
                if region.unsigned_area() < 1.0 {
                    continue;
                }
                let (needs, start) = lay_best(&region, 0.0, &spec.wall, true);
                laid.push(surface_count(
                    room.id,
                    Surface::Wall {
                        wall: face.wall,
                        side: face.side,
                        outward: face.outward,
                    },
                    &region,
                    &needs,
                    start,
                ));
                wall_needs.push(needs);
            }
        }
        if spec.waterproofing && wet(room, home) {
            let perimeter: f64 = faces.iter().map(|f| f.length).sum();
            let mut area = floor_area + perimeter * spec.skirt;
            for face in &faces {
                for (x, _) in pieces_against(home, face, &bath_or_shower) {
                    area += (x[1] - x[0]) * (spec.wet_zone - spec.skirt).max(0.0);
                }
            }
            waterproofing += area / 10_000.0;
        }
    }
    let floor = spec
        .floor
        .as_ref()
        .filter(|_| !floor_needs.is_empty())
        .map(|layout| totals(&floor_needs, layout, spec, &laid, true));
    let walls =
        (!wall_needs.is_empty()).then(|| totals(&wall_needs, &spec.wall, spec, &laid, false));
    let adhesive: f64 = floor.iter().chain(walls.iter()).map(|t| t.adhesive).sum();
    let grout: f64 = floor.iter().chain(walls.iter()).map(|t| t.grout).sum();
    let spacers = floor
        .iter()
        .chain(walls.iter())
        .map(|t| t.whole + t.cut)
        .sum();
    Ok(TileEstimate {
        spec: spec.clone(),
        laid,
        floor,
        walls,
        waterproofing: round2(waterproofing),
        adhesive_bags: (adhesive / spec.bag_kg - 1e-9).ceil().max(0.0) as usize,
        grout_packs: (grout / spec.grout_kg - 1e-9).ceil().max(0.0) as usize,
        spacers,
    })
}

/// Rounded to the hundredth.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// The voids of stairs climbing through the room's floor from the storey
/// below.
fn stair_voids(home: &Home, room: &Room) -> Vec<Polygon<f64>> {
    newera_core::stair_holes(home, home.resolve_level(room.level))
        .iter()
        .map(|v| newera_core::to_polygon(v))
        .collect()
}

/// The floor to tile: inside the walls, less what stands on it for good and
/// the void of a stair climbing to it from the storey below.
fn floor_region(
    home: &Home,
    room: &Room,
    shapes: &[Polygon<f64>],
    spec: &Tiles,
) -> MultiPolygon<f64> {
    let mut region = MultiPolygon::new(shapes.to_vec());
    let view = home.level_view(room.level);
    let mut out: Vec<Polygon<f64>> = Vec::new();
    for top in &view.furniture {
        if top.catalog == "bathtub" && !spec.behind_bath {
            out.push(newera_core::to_polygon(&top.footprint()));
        } else if is_built_in(top) && !spec.under_built_ins && top.catalog != "panel" {
            // Only the parts standing on the floor: a cove or a shadow gap
            // hangs at the ceiling, a wall cabinet above the counter.
            for leaf in top.visible_leaves() {
                if leaf.opening.is_none() && leaf.height > 2.0 && leaf.height_range().0 < 20.0 {
                    out.push(newera_core::to_polygon(&leaf.projected_footprint()));
                }
            }
        }
    }
    out.extend(stair_voids(home, room));
    if !out.is_empty() {
        region = region.difference(&union_all(out));
    }
    region
}

/// The wall to tile, in the face's frame (x along it, y up from the floor).
fn wall_region(home: &Home, face: &Face, mode: Walls, spec: &Tiles) -> MultiPolygon<f64> {
    let top = |x: f64| {
        let c = face.ceiling_at(x);
        spec.wall_to.map_or(c, |t| t.min(c))
    };
    // The band: floor to top, following a sloping ceiling.
    let steps = face.ceiling.len().max(2);
    let mut pts: Vec<(f64, f64)> = vec![(0.0, 0.0), (face.length, 0.0)];
    for k in (0..steps).rev() {
        let x = face.length * k as f64 / (steps - 1) as f64;
        pts.push((x, top(x)));
    }
    let mut band = MultiPolygon::new(vec![poly(&pts)]);
    if mode == Walls::Splashback {
        // Over each base cabinet, up to the wall cabinet above or 60 cm.
        let mut keep: Vec<Polygon<f64>> = Vec::new();
        let built: Vec<&crate::faces::Hole> =
            face.holes.iter().filter(|h| !h.kind.is_opening()).collect();
        for base in built.iter().filter(|h| h.z[1] <= BASE_TOP) {
            let uppers: Vec<&&crate::faces::Hole> = built
                .iter()
                .filter(|h| h.z[0] > base.z[1] && h.x[0] < base.x[1] && h.x[1] > base.x[0])
                .collect();
            // Split the counter where wall cabinets start and end: each
            // stretch up to the cabinet over it, or 60 cm where there is none.
            let mut xs = vec![base.x[0], base.x[1]];
            for u in &uppers {
                xs.extend(
                    u.x.iter()
                        .copied()
                        .filter(|x| *x > base.x[0] && *x < base.x[1]),
                );
            }
            xs.sort_by(f64::total_cmp);
            xs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
            for w in xs.windows(2) {
                let mid = f64::midpoint(w[0], w[1]);
                let upper = uppers
                    .iter()
                    .filter(|u| u.x[0] <= mid && mid <= u.x[1])
                    .map(|u| u.z[0])
                    .fold(f64::MAX, f64::min);
                let hi = if upper < f64::MAX {
                    upper
                } else {
                    base.z[1] + SPLASHBACK
                };
                keep.push(rect(w[0], base.z[1], w[1], hi));
            }
        }
        band = band.intersection(&union_all(keep));
    }
    let mut holes: Vec<Polygon<f64>> = Vec::new();
    for h in &face.holes {
        if h.kind.is_opening() || (!spec.under_built_ins && mode != Walls::Splashback) {
            holes.push(rect(h.x[0], h.z[0], h.x[1], h.z[1]));
        }
    }
    if !spec.behind_bath {
        for (x, bath) in pieces_against(home, face, &|f| f.catalog == "bathtub") {
            holes.push(rect(x[0], 0.0, x[1], bath.height_range().1));
        }
    }
    if holes.is_empty() {
        band
    } else {
        band.difference(&union_all(holes))
    }
}

/// The union of polygons that may overlap: as one `MultiPolygon` of
/// overlapping members, the even-odd rule would leave their overlap out.
fn union_all(polys: Vec<Polygon<f64>>) -> MultiPolygon<f64> {
    polys
        .into_iter()
        .fold(MultiPolygon::new(Vec::new()), |all, p| all.union(&p))
}

/// An axis-aligned rectangle.
fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Polygon<f64> {
    poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// A polygon through the points, closed.
fn poly(pts: &[(f64, f64)]) -> Polygon<f64> {
    let mut coords: Vec<Coord<f64>> = pts.iter().map(|&(x, y)| Coord { x, y }).collect();
    coords.push(coords[0]);
    Polygon::new(LineString::new(coords), vec![])
}

/// The direction of the longest wall, degrees: the floor's grid squares to it.
fn longest_wall(shapes: &[Polygon<f64>]) -> f64 {
    shapes
        .iter()
        .flat_map(|p| {
            p.exterior()
                .0
                .windows(2)
                .map(|w| (w[0], w[1]))
                .collect::<Vec<_>>()
        })
        .max_by(|a, b| {
            let l = |(p, q): &(Coord<f64>, Coord<f64>)| (q.x - p.x).hypot(q.y - p.y);
            l(a).total_cmp(&l(b))
        })
        .map_or(0.0, |(p, q)| (q.y - p.y).atan2(q.x - p.x).to_degrees())
}

/// A tile or a piece the laying needs.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Need {
    /// A whole tile.
    whole: bool,
    /// The piece's size in the tile's frame, cm.
    size: [f64; 2],
    /// A diagonal edge triangle: two come from one tile.
    half: bool,
}

/// Lays `region` (plan or face coordinates) with the grid turned `angle`
/// degrees, trying the starts `layout.start` allows and keeping the one
/// that takes fewest tiles. On a wall (`from_bottom`) the rows start whole
/// at the bottom of the band; only the columns move.
fn lay_best(
    region: &MultiPolygon<f64>,
    angle: f64,
    layout: &Layout,
    from_bottom: bool,
) -> (Vec<Need>, Start) {
    let starts: &[Start] = match layout.start {
        Start::Auto => &[Start::Center, Start::Corner],
        Start::Center => &[Start::Center],
        Start::Corner => &[Start::Corner],
    };
    starts
        .iter()
        .map(|&s| (lay(region, angle, layout, s, from_bottom), s))
        .min_by_key(|(needs, _)| {
            let (tiles, _) = pack(needs, layout);
            (tiles, needs.iter().filter(|n| !n.whole).count())
        })
        .unwrap_or((Vec::new(), layout.start))
}

/// The grid over `region`, every cell the region fills or touches.
fn lay(
    region: &MultiPolygon<f64>,
    angle: f64,
    layout: &Layout,
    start: Start,
    from_bottom: bool,
) -> Vec<Need> {
    let turn = if layout.bond == Bond::Diagonal {
        angle + 45.0
    } else {
        angle
    };
    let (s, c) = turn.to_radians().sin_cos();
    // Into the grid's frame.
    let to = |x: f64, y: f64| (x * c + y * s, -x * s + y * c);
    let framed: MultiPolygon<f64> = MultiPolygon::new(
        region
            .iter()
            .map(|p| {
                let ring = |l: &LineString<f64>| {
                    LineString::new(
                        l.0.iter()
                            .map(|q| {
                                let (a, b) = to(q.x, q.y);
                                Coord { x: a, y: b }
                            })
                            .collect(),
                    )
                };
                Polygon::new(ring(p.exterior()), p.interiors().iter().map(ring).collect())
            })
            .collect(),
    );
    let Some(bounds) = framed.bounding_rect() else {
        return Vec::new();
    };
    let [w, h] = layout.tile;
    let j = layout.joint / 10.0;
    let (pw, ph) = (w + j, h + j);
    let (a0, b0, a1, b1) = (
        bounds.min().x,
        bounds.min().y,
        bounds.max().x,
        bounds.max().y,
    );
    let origin = match start {
        Start::Center | Start::Auto => (
            f64::midpoint(a0, a1) - w / 2.0,
            f64::midpoint(b0, b1) - h / 2.0,
        ),
        Start::Corner => (a0, b0),
    };
    let origin = if from_bottom && layout.bond != Bond::Diagonal {
        (origin.0, b0)
    } else {
        origin
    };
    let tile_area = w * h;
    let edges = edges_of(&framed);
    let mut out = Vec::new();
    let first_row = ((b0 - origin.1) / ph).floor() as i64 - 1;
    let last_row = ((b1 - origin.1) / ph).ceil() as i64 + 1;
    for r in first_row..=last_row {
        let shift = if layout.bond == Bond::Running && r.rem_euclid(2) == 1 {
            pw / 2.0
        } else {
            0.0
        };
        let ox = origin.0 + shift;
        let first = ((a0 - ox) / pw).floor() as i64 - 1;
        let last = ((a1 - ox) / pw).ceil() as i64 + 1;
        let y = origin.1 + r as f64 * ph;
        for k in first..=last {
            let x = ox + k as f64 * pw;
            if x > a1 || x + w < a0 || y > b1 || y + h < b0 {
                continue;
            }
            // A cell no edge of the region crosses is all in or all out:
            // no need to clip it, which is most of the time a fine tile takes.
            if !edges
                .iter()
                .any(|&(p, q)| crosses(p, q, [x, y, x + w, y + h]))
            {
                if inside(&edges, (x + w / 2.0, y + h / 2.0)) {
                    out.push(Need {
                        whole: true,
                        size: [w, h],
                        half: false,
                    });
                }
                continue;
            }
            let cell = Rect::new(Coord { x, y }, Coord { x: x + w, y: y + h }).to_polygon();
            let piece = framed.intersection(&MultiPolygon::new(vec![cell]));
            let area = piece.unsigned_area();
            // Dust, not a piece: a millionth of the tile.
            if area < tile_area * 1e-6 {
                continue;
            }
            if area >= tile_area * (1.0 - 1e-4) {
                out.push(Need {
                    whole: true,
                    size: [w, h],
                    half: false,
                });
                continue;
            }
            let Some(bb) = piece.bounding_rect() else {
                continue;
            };
            let size = [bb.width().min(w), bb.height().min(h)];
            // Two edge pieces come from one tile cut along its diagonal only
            // when each lies within half of it, as the edge triangles of a
            // diagonal layout do; a small square in a corner does not.
            let half = layout.bond == Bond::Diagonal
                && area <= tile_area * (0.5 + 1e-4)
                && within_half(&piece, [x, y, w, h]);
            out.push(Need {
                whole: false,
                size,
                half,
            });
        }
    }
    out
}

/// A straight edge, from one point to another.
type Edge = ((f64, f64), (f64, f64));

/// The edges of every ring of `region`.
fn edges_of(region: &MultiPolygon<f64>) -> Vec<Edge> {
    let mut out = Vec::new();
    for p in region {
        for ring in std::iter::once(p.exterior()).chain(p.interiors()) {
            for l in ring.lines() {
                out.push(((l.start.x, l.start.y), (l.end.x, l.end.y)));
            }
        }
    }
    out
}

/// Whether the segment `p`–`q` passes through the inside of the rectangle
/// `[x0, y0, x1, y1]` (running along its border does not count).
fn crosses(p: (f64, f64), q: (f64, f64), [x0, y0, x1, y1]: [f64; 4]) -> bool {
    const EPS: f64 = 1e-6;
    let (x0, y0, x1, y1) = (x0 + EPS, y0 + EPS, x1 - EPS, y1 - EPS);
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (d, room) in [
        (-dx, p.0 - x0),
        (dx, x1 - p.0),
        (-dy, p.1 - y0),
        (dy, y1 - p.1),
    ] {
        if d.abs() < 1e-12 {
            if room < 0.0 {
                return false;
            }
        } else {
            let r = room / d;
            if d < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
            if t0 > t1 {
                return false;
            }
        }
    }
    t1 - t0 > 1e-12
}

/// Whether `pt` is inside the region the edges bound (even-odd).
fn inside(edges: &[Edge], pt: (f64, f64)) -> bool {
    let mut odd = false;
    for &(a, b) in edges {
        if (a.1 > pt.1) != (b.1 > pt.1) {
            let x = a.0 + (pt.1 - a.1) / (b.1 - a.1) * (b.0 - a.0);
            if x > pt.0 {
                odd = !odd;
            }
        }
    }
    odd
}

/// Whether `piece` lies within one half of the cell `[x, y, w, h]` cut
/// along a diagonal, clear of the saw's cut.
fn within_half(piece: &MultiPolygon<f64>, [x, y, w, h]: [f64; 4]) -> bool {
    // Each piece must keep half a kerf off the diagonal, as a share of the
    // cell: two exact halves do not come out of one tile once the saw cuts.
    let tol = KERF / 2.0 / w.min(h);
    let pts: Vec<(f64, f64)> = piece
        .iter()
        .flat_map(|p| p.exterior().0.iter())
        .map(|c| ((c.x - x) / w, (c.y - y) / h))
        .collect();
    let all = |f: &dyn Fn(f64, f64) -> bool| !pts.is_empty() && pts.iter().all(|&(u, v)| f(u, v));
    all(&|u, v| u + v <= 1.0 - tol)
        || all(&|u, v| u + v >= 1.0 + tol)
        || all(&|u, v| u + tol <= v)
        || all(&|u, v| u >= v + tol)
}

/// Tiles the needs take: the whole ones, the halves two to a tile, and the
/// other pieces cut largest first from the offcut they fit best, guillotine
/// style, a fresh tile only when none does.
fn pack(needs: &[Need], layout: &Layout) -> (usize, usize) {
    let [w, h] = layout.tile;
    let whole = needs.iter().filter(|n| n.whole).count();
    let halves = needs.iter().filter(|n| !n.whole && n.half).count();
    let mut pieces: Vec<[f64; 2]> = needs
        .iter()
        .filter(|n| !n.whole && !n.half)
        .map(|n| n.size)
        .collect();
    pieces.sort_by(|a, b| (b[0] * b[1]).total_cmp(&(a[0] * a[1])));
    let turnable = (w - h).abs() < 0.05;
    let mut free: Vec<[f64; 2]> = Vec::new();
    let mut opened = 0;
    for p in pieces {
        let fits = |r: &[f64; 2], q: [f64; 2]| q[0] <= r[0] + 1e-6 && q[1] <= r[1] + 1e-6;
        let pick = free
            .iter()
            .enumerate()
            .filter_map(|(k, r)| {
                if fits(r, p) {
                    Some((k, p))
                } else if turnable && fits(r, [p[1], p[0]]) {
                    Some((k, [p[1], p[0]]))
                } else {
                    None
                }
            })
            .min_by(|a, b| (free[a.0][0] * free[a.0][1]).total_cmp(&(free[b.0][0] * free[b.0][1])));
        let (r, q) = if let Some((k, q)) = pick {
            (free.remove(k), q)
        } else {
            opened += 1;
            ([w, h], p)
        };
        // Split what is left the way that keeps the larger offcut whole.
        let right_full = ([r[0] - q[0] - KERF, r[1]], [q[0], r[1] - q[1] - KERF]);
        let top_full = ([r[0] - q[0] - KERF, q[1]], [r[0], r[1] - q[1] - KERF]);
        let biggest = |(a, b): ([f64; 2], [f64; 2])| (a[0] * a[1]).max(b[0] * b[1]);
        let (a, b) = if biggest(right_full) >= biggest(top_full) {
            right_full
        } else {
            top_full
        };
        for rest in [a, b] {
            if rest[0] >= KEEP && rest[1] >= KEEP {
                free.push(rest);
            }
        }
    }
    (whole + halves.div_ceil(2) + opened, whole)
}

/// What one surface takes, for the reply.
fn surface_count(
    room: RoomId,
    surface: Surface,
    region: &MultiPolygon<f64>,
    needs: &[Need],
    start: Start,
) -> Laid {
    Laid {
        room,
        surface,
        area: round2(region.unsigned_area() / 10_000.0),
        whole: needs.iter().filter(|n| n.whole).count(),
        cut: needs.iter().filter(|n| !n.whole).count(),
        start,
    }
}

/// Adhesive for a tile, kg/m²: the larger the tile the larger the notch.
fn adhesive_rate(tile: [f64; 2]) -> f64 {
    let side = tile[0].max(tile[1]);
    if side <= 20.0 {
        3.0
    } else if side <= 40.0 {
        4.5
    } else if side <= 60.0 {
        6.0
    } else {
        8.0
    }
}

/// Grout, kg/m²: the joints' volume over a square metre of tiles.
fn grout_rate(layout: &Layout, thickness: f64) -> f64 {
    let (a, b) = (layout.tile[0] * 10.0, layout.tile[1] * 10.0);
    (a + b) / (a * b) * thickness * layout.joint * GROUT_DENSITY
}

/// One kind of tile over its surfaces: offcuts shared among them.
fn totals(
    needs: &[Vec<Need>],
    layout: &Layout,
    spec: &Tiles,
    laid: &[Laid],
    floor: bool,
) -> Totals {
    let all: Vec<Need> = needs.iter().flatten().copied().collect();
    let (tiles, whole) = pack(&all, layout);
    let cut = all.len() - whole;
    let buy = (tiles as f64 * (1.0 + spec.reserve / 100.0) - 1e-9).ceil() as usize;
    let area: f64 = laid
        .iter()
        .filter(|l| matches!(l.surface, Surface::Floor) == floor)
        .map(|l| l.area)
        .sum();
    let tile_m2 = layout.tile[0] * layout.tile[1] / 10_000.0;
    let boxes = (layout.box_m2 > 0.0)
        .then(|| (buy as f64 * tile_m2 / layout.box_m2 - 1e-9).ceil() as usize);
    Totals {
        area: round2(area),
        whole,
        cut,
        tiles,
        buy,
        boxes,
        adhesive: round2(area * adhesive_rate(layout.tile)),
        grout: round2(area * grout_rate(layout, spec.thickness)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use newera_core::{FurnitureId, Point2, Wall};

    /// A room `w` × `d` cm inside 15 cm walls 270 cm high, named `name`.
    fn room(name: &str, w: f64, d: f64) -> Home {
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
            name,
            corners.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
        ));
        home
    }

    /// Floors only, laid from `start` in `bond`.
    fn floor_only(start: Start, bond: Bond) -> Tiles {
        Tiles {
            floor: Some(Layout {
                bond,
                start,
                ..Layout::default()
            }),
            walls: Walls::None,
            ..Tiles::default()
        }
    }

    /// A floor laid from the corner: whole tiles, cuts, offcuts, reserve, adhesive and grout.
    #[test]
    fn a_floor_from_the_corner_counts_whole_tiles_and_cuts() {
        // 400 × 300 in 60 × 60 with 2 mm joints: 6 × 4 whole, a row of six
        // 59.2 cm pieces, a column of four 38.8 cm ones and the corner; the
        // corner fits no offcut, so 24 + 6 + 4 + 1 tiles.
        let est = tiles(
            &room("Sala", 400.0, 300.0),
            &[RoomId(10)],
            &floor_only(Start::Corner, Bond::Straight),
        )
        .unwrap();
        let floor = est.floor.unwrap();
        assert_eq!((floor.whole, floor.cut, floor.tiles), (24, 11, 35));
        assert_eq!(floor.area, 12.0);
        assert_eq!(floor.buy, 37, "5 % reserve");
        // 6 kg/m² for 60 cm tiles; (600 + 600) / 600² × 8 × 2 × 1.6 kg/m².
        assert_eq!(floor.adhesive, 72.0);
        assert!((floor.grout - 1.02).abs() < 0.01, "{}", floor.grout);
        assert_eq!((est.adhesive_bags, est.grout_packs), (3, 1));
        assert!(est.walls.is_none());
        assert_eq!(est.waterproofing, 0.0, "a living room is not wet");
    }

    /// A room named twice counts once; a stair climbing to the room from the
    /// storey below leaves its void untiled.
    #[test]
    fn a_room_twice_once_and_no_floor_over_a_stair_void() {
        use newera_core::{Furniture, Level, LevelId};
        let spec = floor_only(Start::Corner, Bond::Straight);
        let mut home = room("Sala", 400.0, 300.0);
        let once = tiles(&home, &[RoomId(10)], &spec).unwrap().floor.unwrap();
        let twice = tiles(&home, &[RoomId(10), RoomId(10)], &spec)
            .unwrap()
            .floor
            .unwrap();
        assert_eq!(once, twice);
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
        for wall in &mut home.walls {
            wall.level = Some(LevelId(2));
        }
        home.rooms[0].level = Some(LevelId(2));
        home.furniture.push(Furniture {
            id: FurnitureId(30),
            catalog: "stairs".into(),
            name: "Escada".into(),
            position: Point2::new(300.0, 157.5),
            width: 100.0,
            depth: 200.0,
            height: 282.0,
            level: Some(LevelId(1)),
            ..Furniture::default()
        });
        let floor = tiles(&home, &[RoomId(10)], &spec).unwrap().floor.unwrap();
        assert!((floor.area - 10.0).abs() < 0.01, "{}", floor.area);
        // A bathroom up there waterproofs the floor there is: 10 m² and the
        // 20 cm skirt round 14 m of wall.
        home.rooms[0].name = "Banheiro".into();
        let est = tiles(&home, &[RoomId(10)], &spec).unwrap();
        assert!(
            (est.waterproofing - 12.8).abs() < 0.01,
            "{}",
            est.waterproofing
        );
    }

    /// A bathtub on the storey below does not make a room wet; one on its
    /// own storey does.
    #[test]
    fn a_bath_wets_its_own_storey_only() {
        use newera_core::{Furniture, Level, LevelId};
        let mut home = room("Sala", 400.0, 300.0);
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
        for wall in &mut home.walls {
            wall.level = Some(LevelId(2));
        }
        home.rooms[0].level = Some(LevelId(2));
        home.furniture.push(Furniture {
            id: FurnitureId(40),
            catalog: "bathtub".into(),
            position: Point2::new(200.0, 50.0),
            width: 170.0,
            depth: 70.0,
            height: 55.0,
            level: Some(LevelId(1)),
            ..Furniture::default()
        });
        let spec = floor_only(Start::Corner, Bond::Straight);
        assert_eq!(
            tiles(&home, &[RoomId(10)], &spec).unwrap().waterproofing,
            0.0
        );
        home.furniture[0].level = Some(LevelId(2));
        assert!(tiles(&home, &[RoomId(10)], &spec).unwrap().waterproofing > 12.0);
    }

    /// A cove hangs at the ceiling: the floor under it is tiled.
    #[test]
    fn a_cove_takes_no_floor() {
        use newera_core::Furniture;
        let mut home = room("Sala", 400.0, 300.0);
        let strip = |id: u64, x: f64, y: f64, w: f64, d: f64| Furniture {
            id: FurnitureId(id),
            position: Point2::new(x, y),
            width: w,
            depth: d,
            height: 10.0,
            elevation: 250.0,
            ..Furniture::default()
        };
        let mut cove = Furniture {
            id: FurnitureId(50),
            position: Point2::new(207.5, 157.5),
            width: 400.0,
            depth: 300.0,
            height: 270.0,
            children: vec![
                strip(51, 207.5, 17.5, 400.0, 20.0),
                strip(52, 207.5, 297.5, 400.0, 20.0),
            ],
            ..Furniture::default()
        };
        cove.properties.insert("joinery:kind".into(), "cove".into());
        home.furniture.push(cove);
        let spec = floor_only(Start::Corner, Bond::Straight);
        let floor = tiles(&home, &[RoomId(10)], &spec).unwrap().floor.unwrap();
        assert_eq!(floor.area, 12.0);
    }

    /// A small square in the middle of a diagonal tile is no edge triangle:
    /// two of them take two tiles.
    #[test]
    fn two_exact_halves_do_not_share_a_tile_nor_is_a_small_cut_dust() {
        // A triangle that is exactly half its cell touches the diagonal: the
        // saw's kerf leaves no room for its twin.
        let exact = MultiPolygon::new(vec![Polygon::new(
            LineString::from(vec![(0.0, 0.0), (60.0, 0.0), (0.0, 60.0), (0.0, 0.0)]),
            vec![],
        )]);
        assert!(!within_half(&exact, [0.0, 0.0, 60.0, 60.0]));
        let smaller = MultiPolygon::new(vec![Polygon::new(
            LineString::from(vec![(0.0, 0.0), (59.0, 0.0), (0.0, 59.0), (0.0, 0.0)]),
            vec![],
        )]);
        assert!(within_half(&smaller, [0.0, 0.0, 60.0, 60.0]));
        // 10.5 cm of floor in 1 cm tiles from the corner: 100 whole and 21
        // cuts, none of them dust.
        let region = MultiPolygon::new(vec![Polygon::new(
            LineString::from(vec![
                (0.0, 0.0),
                (10.5, 0.0),
                (10.5, 10.5),
                (0.0, 10.5),
                (0.0, 0.0),
            ]),
            vec![],
        )]);
        let layout = Layout {
            tile: [1.0, 1.0],
            joint: 0.0,
            ..Layout::default()
        };
        let needs = lay(&region, 0.0, &layout, Start::Corner, false);
        let whole = needs.iter().filter(|n| n.whole).count();
        assert_eq!((whole, needs.len() - whole), (100, 21));
    }

    #[test]
    fn diagonal_pieces_pair_only_as_triangles() {
        let spec = Tiles {
            floor: Some(Layout {
                bond: Bond::Diagonal,
                start: Start::Center,
                ..Layout::default()
            }),
            walls: Walls::None,
            reserve: 0.0,
            ..Tiles::default()
        };
        let mut home = room("Sala", 42.0, 42.0);
        let mut other = room("Sala", 42.0, 42.0);
        for w in &mut other.walls {
            w.id = WallId(w.id.0 + 10);
            w.start.x += 200.0;
            w.end.x += 200.0;
        }
        let mut second = other.rooms.remove(0);
        second.id = RoomId(11);
        for p in &mut second.points {
            p.x += 200.0;
        }
        home.walls.extend(other.walls);
        home.rooms.push(second);
        let floor = tiles(&home, &[RoomId(10), RoomId(11)], &spec)
            .unwrap()
            .floor
            .unwrap();
        assert_eq!(floor.tiles, 2);
    }

    /// Auto takes the cheaper start, and the diagonal costs more tiles.
    #[test]
    fn auto_takes_the_start_that_saves_and_the_diagonal_costs_more() {
        let home = room("Sala", 400.0, 300.0);
        let count = |start, bond| {
            tiles(&home, &[RoomId(10)], &floor_only(start, bond))
                .unwrap()
                .floor
                .unwrap()
                .tiles
        };
        let auto = count(Start::Auto, Bond::Straight);
        assert!(auto <= count(Start::Corner, Bond::Straight));
        assert!(auto <= count(Start::Center, Bond::Straight));
        assert!(count(Start::Auto, Bond::Diagonal) > auto);
        assert!(count(Start::Auto, Bond::Running) >= auto);
    }

    /// A bathroom is tiled to the ceiling but behind the bath, and waterproofed.
    #[test]
    fn a_bathroom_is_tiled_to_the_ceiling_and_waterproofed() {
        let mut home = room("Banheiro", 300.0, 200.0);
        // A bath against the first wall, clear of the side walls.
        home.furniture.push(Furniture {
            id: FurnitureId(30),
            catalog: "bathtub".into(),
            name: "Banheira".into(),
            position: Point2::new(7.5 + 150.0, 7.5 + 35.0),
            width: 150.0,
            depth: 70.0,
            height: 55.0,
            ..Furniture::default()
        });
        let est = tiles(&home, &[RoomId(10)], &Tiles::default()).unwrap();
        let walls = est.walls.clone().unwrap();
        // 10 m of wall 2.7 m high, less 1.5 × 0.55 behind the bath.
        assert!((walls.area - (27.0 - 0.825)).abs() < 0.01, "{}", walls.area);
        // Floor less the bath.
        assert!((est.floor.as_ref().unwrap().area - (6.0 - 1.05)).abs() < 0.01);
        // Floor 6 + skirt 10 × 0.2 + bath wall 1.5 × (1.8 − 0.2).
        assert!(
            (est.waterproofing - 10.4).abs() < 0.01,
            "{}",
            est.waterproofing
        );
        let behind = Tiles {
            behind_bath: true,
            ..Tiles::default()
        };
        let est = tiles(&home, &[RoomId(10)], &behind).unwrap();
        assert!((est.walls.unwrap().area - 27.0).abs() < 0.01);
    }

    /// A kitchen gets the splashback between its cabinets and no floor under them.
    #[test]
    fn a_kitchen_takes_the_splashback_only() {
        let mut home = room("Cozinha", 300.0, 200.0);
        let mut cabinet = |id: u64, z: [f64; 2]| {
            let mut f = Furniture {
                id: FurnitureId(id),
                catalog: "box".into(),
                name: "Armário".into(),
                position: Point2::new(7.5 + 100.0, 7.5 + 30.0),
                width: 120.0,
                depth: 60.0,
                elevation: z[0],
                height: z[1] - z[0],
                ..Furniture::default()
            };
            f.properties.insert("joinery:kind".into(), "cabinet".into());
            home.furniture.push(f);
        };
        cabinet(31, [0.0, 90.0]);
        cabinet(32, [150.0, 220.0]);
        let est = tiles(&home, &[RoomId(10)], &Tiles::default()).unwrap();
        let walls = est.walls.unwrap();
        // 120 × 60 between the counter and the wall cabinets.
        assert!((walls.area - 0.72).abs() < 0.01, "{}", walls.area);
        // The floor under the base cabinet is left out.
        assert!((est.floor.unwrap().area - (6.0 - 0.72)).abs() < 0.01);
    }

    /// A wall cabinet over one end of a counter sets the splashback there
    /// only; two overlapping cabinets on the floor take it away once.
    #[test]
    fn the_splashback_follows_each_wall_cabinet_and_overlaps_count_once() {
        let mut home = room("Cozinha", 300.0, 200.0);
        let cabinet = |id: u64, x: f64, w: f64, z: [f64; 2]| {
            let mut f = Furniture {
                id: FurnitureId(id),
                catalog: "box".into(),
                name: "Armário".into(),
                position: Point2::new(7.5 + 10.0 + x + w / 2.0, 7.5 + 30.0),
                width: w,
                depth: 60.0,
                elevation: z[0],
                height: z[1] - z[0],
                ..Furniture::default()
            };
            f.properties.insert("joinery:kind".into(), "cabinet".into());
            f
        };
        // A 200 cm counter 10 cm off the corner; a 50 cm wall cabinet over
        // its first 50 cm.
        home.furniture.push(cabinet(31, 0.0, 200.0, [0.0, 90.0]));
        home.furniture.push(cabinet(32, 0.0, 50.0, [150.0, 220.0]));
        let est = tiles(&home, &[RoomId(10)], &Tiles::default()).unwrap();
        // 50 × 60 under the cabinet, 150 × 60 (the fallback) beside it.
        let walls = est.walls.unwrap();
        assert!(
            (walls.area - (0.5 * 0.6 + 1.5 * 0.6)).abs() < 0.01,
            "{}",
            walls.area
        );
        // A second counter overlapping the first by 50 cm: the floor loses
        // their union, 250 × 60.
        home.furniture.push(cabinet(33, 150.0, 100.0, [0.0, 90.0]));
        let est = tiles(&home, &[RoomId(10)], &Tiles::default()).unwrap();
        let floor = est.floor.unwrap();
        assert!((floor.area - (6.0 - 1.5)).abs() < 0.01, "{}", floor.area);
    }

    /// Pieces that fit an offcut and diagonal halves share tiles.
    #[test]
    fn offcuts_and_halves_save_tiles() {
        let layout = Layout {
            tile: [60.0, 60.0],
            ..Layout::default()
        };
        let piece = |w: f64, h: f64| Need {
            whole: false,
            size: [w, h],
            half: false,
        };
        // Two 30 × 60 pieces come from one tile, four halves from two.
        assert_eq!(pack(&[piece(29.0, 60.0), piece(29.0, 60.0)], &layout).0, 1);
        let half = Need {
            whole: false,
            size: [60.0, 60.0],
            half: true,
        };
        assert_eq!(pack(&[half; 4], &layout).0, 2);
        assert_eq!(pack(&[piece(40.0, 60.0), piece(40.0, 60.0)], &layout).0, 2);
    }

    /// Which rooms are tiled by default, and a reserve out of range is refused.
    #[test]
    fn rooms_and_nonsense() {
        assert!(usually_tiled(&Room::new(RoomId(1), "Banheiro", vec![])));
        assert!(!usually_tiled(&Room::new(RoomId(1), "Quarto", vec![])));
        let bad = Tiles {
            reserve: 80.0,
            ..Tiles::default()
        };
        assert!(tiles(&room("Sala", 400.0, 300.0), &[RoomId(10)], &bad).is_err());
    }
}
