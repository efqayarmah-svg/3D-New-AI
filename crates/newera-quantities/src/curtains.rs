//! Curtains and blinds: what each window of the rooms takes.
//!
//! A curtain hangs from a rod running past the window on both sides (but
//! not past the wall it is on), fixed to the ceiling or above the window,
//! and falls to the floor or below the sill. The fabric is the rod's length
//! times the fullness, in two panels on a wide window, each with its side
//! hems; a fabric as wide as the drop is cut along its length (most
//! sheers), a narrower one in widths of the drop, its header and hem added.
//! Heading tape runs along the top of every panel, a hook every 10 cm. A
//! blind is made to the opening: inside the reveal, or over it with an
//! overlap on every side.

use newera_core::{FurnitureId, Home, RoomId, WallId};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::faces::{HoleKind, room_faces};
use crate::wallpaper::EstimateError;

/// Where the rod is fixed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RodAt {
    /// To the ceiling, a few cm below it.
    #[default]
    Ceiling,
    /// On the wall, above the window.
    Window,
}

/// How far the curtain falls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DropTo {
    /// To a centimetre above the floor.
    #[default]
    Floor,
    /// A little below the sill.
    Sill,
}

/// One layer of curtain: its fabric and how full it hangs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Fabric {
    /// Width of the fabric as sold, cm.
    pub width: f64,
    /// Fabric across the curtain for every cm of rod.
    pub fullness: f64,
}

impl Default for Fabric {
    /// Curtain fabric 140 cm wide, twice as full as the rod.
    fn default() -> Self {
        Self {
            width: 140.0,
            fullness: 2.0,
        }
    }
}

/// What the windows get and how.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Curtains {
    /// Curtains, of `curtain` fabric.
    pub curtains: bool,
    pub curtain: Fabric,
    /// A sheer behind them, of `sheer` fabric.
    pub sheers: bool,
    pub sheer: Fabric,
    /// A blind on every window.
    pub blinds: bool,
    pub rod_at: RodAt,
    pub drop_to: DropTo,
    /// Rod past the window on each side, cm.
    pub overhang: f64,
    /// Rod lengths sold, cm, shortest first; a longer rod is made to size.
    pub rods: Vec<f64>,
    /// A bracket at least every so many cm of rod.
    pub bracket_spacing: f64,
    /// Blind over the opening on every side, cm; 0 for inside the reveal.
    pub blind_overlap: f64,
}

impl Default for Curtains {
    /// Curtains and sheers to the floor from a ceiling rod 15 cm past the
    /// window each side, no blinds.
    fn default() -> Self {
        Self {
            curtains: true,
            curtain: Fabric::default(),
            sheers: true,
            sheer: Fabric {
                width: 300.0,
                fullness: 2.5,
            },
            blinds: false,
            rod_at: RodAt::Ceiling,
            drop_to: DropTo::Floor,
            overhang: 15.0,
            rods: vec![150.0, 200.0, 250.0, 300.0, 350.0, 400.0],
            bracket_spacing: 150.0,
            blind_overlap: 5.0,
        }
    }
}

/// The rod stops this far below the ceiling, cm.
const BELOW_CEILING: f64 = 5.0;
/// A wall rod this far above the window, cm.
const ABOVE_WINDOW: f64 = 15.0;
/// A sill-length curtain falls this far below the sill, cm.
const BELOW_SILL: f64 = 15.0;
/// Header and hem of a drop, cm.
const HEM: f64 = 25.0;
/// Side hems of a panel, both sides together, cm.
const SIDES: f64 = 10.0;
/// One hook every so many cm of heading tape.
const HOOK: f64 = 10.0;
/// One panel up to this rod length, a pair above, cm.
const ONE_PANEL: f64 = 100.0;

/// One layer of curtain on one window.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Layer {
    pub panels: usize,
    /// Each panel's width laid flat, hems included, cm.
    pub panel_width: f64,
    /// Fabric to buy, cm of its length.
    pub fabric: f64,
    /// Widths of fabric per panel; 0 when cut along its length.
    pub widths: usize,
    /// Heading tape, cm.
    pub tape: f64,
    pub hooks: usize,
}

/// One window and what it takes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WindowCount {
    pub id: FurnitureId,
    pub room: RoomId,
    pub wall: WallId,
    /// Opening, cm.
    pub width: f64,
    pub sill: f64,
    pub top: f64,
    /// Rod the window needs and the one bought, cm.
    pub rod: f64,
    pub rod_bought: f64,
    pub brackets: usize,
    /// Rod height above the floor, and the curtain's finished drop, cm.
    pub rod_height: f64,
    pub drop: f64,
    pub curtain: Option<Layer>,
    pub sheer: Option<Layer>,
    /// Blind [width, height], cm.
    pub blind: Option<[f64; 2]>,
}

/// The count for every window of the rooms asked.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CurtainEstimate {
    pub spec: Curtains,
    pub windows: Vec<WindowCount>,
    /// Rods by length bought, `(cm, count)`, shortest first.
    pub rods: Vec<(f64, usize)>,
    pub brackets: usize,
    /// Fabric, m, rounded up to the 10 cm it is cut by.
    pub curtain_fabric: f64,
    pub sheer_fabric: f64,
    /// Heading tape, m, and hooks.
    pub tape: f64,
    pub hooks: usize,
    /// Blinds by size, `([w, h] cm, count)`.
    pub blinds: Vec<([f64; 2], usize)>,
}

/// Whether a room usually gets curtains: any room under a roof.
pub fn usually_curtained(room: &newera_core::Room) -> bool {
    crate::ceiling::usually_ceiled(room)
}

/// Counts the curtains, rods and blinds of every window of `rooms`.
pub fn curtains(
    home: &Home,
    rooms: &[RoomId],
    spec: &Curtains,
) -> Result<CurtainEstimate, EstimateError> {
    check(spec)?;
    let mut windows = Vec::new();
    let mut seen: Vec<FurnitureId> = Vec::new();
    for id in rooms {
        let room = home
            .rooms
            .iter()
            .find(|r| r.id == *id)
            .ok_or(EstimateError::NoRoom(*id))?;
        let (faces, _) = room_faces(home, room);
        for face in &faces {
            for hole in &face.holes {
                let HoleKind::Window { id } = hole.kind else {
                    continue;
                };
                // A window between two rooms counted is dressed once.
                if seen.contains(&id) {
                    continue;
                }
                seen.push(id);
                windows.push(window(face, hole, room.id, id, spec));
            }
        }
    }
    let mut rods: Vec<(f64, usize)> = Vec::new();
    let mut blinds: Vec<([f64; 2], usize)> = Vec::new();
    for w in &windows {
        match rods.iter_mut().find(|r| (r.0 - w.rod_bought).abs() < 1e-6) {
            Some(r) => r.1 += 1,
            None => rods.push((w.rod_bought, 1)),
        }
        if let Some(size) = w.blind {
            match blinds
                .iter_mut()
                .find(|b| (b.0[0] - size[0]).abs() < 1e-6 && (b.0[1] - size[1]).abs() < 1e-6)
            {
                Some(b) => b.1 += 1,
                None => blinds.push((size, 1)),
            }
        }
    }
    rods.sort_by(|a, b| a.0.total_cmp(&b.0));
    let metres = |cm: f64| (cm / 10.0 - 1e-9).ceil().max(0.0) / 10.0;
    let layers = || {
        windows
            .iter()
            .flat_map(|w| w.curtain.iter().chain(w.sheer.iter()))
    };
    Ok(CurtainEstimate {
        spec: spec.clone(),
        rods: if spec.curtains || spec.sheers {
            rods
        } else {
            Vec::new()
        },
        brackets: if spec.curtains || spec.sheers {
            windows.iter().map(|w| w.brackets).sum()
        } else {
            0
        },
        curtain_fabric: metres(
            windows
                .iter()
                .filter_map(|w| w.curtain.as_ref())
                .map(|l| l.fabric)
                .sum(),
        ),
        sheer_fabric: metres(
            windows
                .iter()
                .filter_map(|w| w.sheer.as_ref())
                .map(|l| l.fabric)
                .sum(),
        ),
        tape: metres(layers().map(|l| l.tape).sum()),
        hooks: layers().map(|l| l.hooks).sum(),
        blinds,
        windows,
    })
}

/// Refuses what no window dressing has.
fn check(spec: &Curtains) -> Result<(), EstimateError> {
    for f in [&spec.curtain, &spec.sheer] {
        if !(50.0..=600.0).contains(&f.width) || !(1.0..=4.0).contains(&f.fullness) {
            return Err(EstimateError::Spec(
                "fabric width must be 50 to 600 cm and fullness 1 to 4",
            ));
        }
    }
    if !(0.0..=100.0).contains(&spec.overhang)
        || !(30.0..=300.0).contains(&spec.bracket_spacing)
        || !(0.0..=30.0).contains(&spec.blind_overlap)
    {
        return Err(EstimateError::Spec(
            "overhang must be 0 to 100 cm, bracket_spacing 30 to 300, blind_overlap 0 to 30",
        ));
    }
    if spec.rods.iter().any(|r| !(30.0..=800.0).contains(r)) {
        return Err(EstimateError::Spec("rod lengths must be 30 to 800 cm"));
    }
    Ok(())
}

/// What one window takes.
fn window(
    face: &crate::faces::Face,
    hole: &crate::faces::Hole,
    room: RoomId,
    id: FurnitureId,
    spec: &Curtains,
) -> WindowCount {
    let [x0, x1] = hole.x;
    let [sill, top] = hole.z;
    let width = x1 - x0;
    // The rod runs past the window, but not past the wall.
    let (r0, r1) = (
        (x0 - spec.overhang).max(0.0),
        (x1 + spec.overhang).min(face.length),
    );
    let rod = r1 - r0;
    let mut sorted = spec.rods.clone();
    sorted.sort_by(f64::total_cmp);
    let rod_bought = sorted
        .iter()
        .copied()
        .find(|l| *l >= rod - 1e-6)
        .unwrap_or_else(|| (rod / 10.0 - 1e-9).ceil() * 10.0);
    let brackets = (rod / spec.bracket_spacing - 1e-9).ceil().max(1.0) as usize + 1;
    // The lowest ceiling over the rod.
    let ceiling = face
        .ceiling
        .iter()
        .filter(|(x, _)| (r0..=r1).contains(x))
        .map(|p| p.1)
        .fold(face.ceiling_at(r0).min(face.ceiling_at(r1)), f64::min);
    let rod_height = match spec.rod_at {
        RodAt::Ceiling => ceiling - BELOW_CEILING,
        RodAt::Window => (top + ABOVE_WINDOW).min(ceiling - BELOW_CEILING),
    };
    let bottom = match spec.drop_to {
        DropTo::Sill if sill - BELOW_SILL > 1.0 => sill - BELOW_SILL,
        _ => 1.0,
    };
    let drop = (rod_height - bottom).max(0.0);
    let layer = |fabric: &Fabric| {
        let panels = if rod > ONE_PANEL { 2 } else { 1 };
        let panel_width = rod * fabric.fullness / panels as f64 + SIDES;
        let cut = drop + HEM;
        let (fabric_cm, widths) = if fabric.width >= cut {
            // Turned: the fabric's width is the drop.
            (panel_width * panels as f64, 0)
        } else {
            let widths = (panel_width / fabric.width - 1e-9).ceil().max(1.0) as usize;
            (cut * (widths * panels) as f64, widths)
        };
        let tape = panel_width * panels as f64;
        Layer {
            panels,
            panel_width: round1(panel_width),
            fabric: round1(fabric_cm),
            widths,
            tape: round1(tape),
            hooks: (tape / HOOK).ceil() as usize,
        }
    };
    let blind = spec.blinds.then(|| {
        if spec.blind_overlap > 0.0 {
            [
                round1(width + 2.0 * spec.blind_overlap),
                round1(top - sill + 2.0 * spec.blind_overlap),
            ]
        } else {
            // Inside the reveal, a centimetre narrower to turn freely.
            [round1(width - 1.0), round1(top - sill)]
        }
    });
    WindowCount {
        id,
        room,
        wall: face.wall,
        width: round1(width),
        sill: round1(sill),
        top: round1(top),
        rod: round1(rod),
        rod_bought,
        brackets,
        rod_height: round1(rod_height),
        drop: round1(drop),
        curtain: spec.curtains.then(|| layer(&spec.curtain)),
        sheer: spec.sheers.then(|| layer(&spec.sheer)),
        blind,
    }
}

/// Rounded to the millimetre.
fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the figures compared are exact by construction
mod tests {
    use super::*;
    use newera_core::{Furniture, Opening, OpeningKind, Point2, Room, Wall};

    /// A 400 × 300 room inside 15 cm walls 270 cm high, a 120 × 110 window
    /// 90 cm up centered `x` cm along wall 1 (y = 0).
    fn room_with_window(x: f64, width: f64) -> Home {
        let mut home = Home::default();
        home.wall_height = 270.0;
        let corners = [(0.0, 0.0), (415.0, 0.0), (415.0, 315.0), (0.0, 315.0)];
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
            "Quarto",
            corners.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
        ));
        home.furniture.push(Furniture {
            id: FurnitureId(20),
            catalog: "window".into(),
            position: Point2::new(x, 0.0),
            width,
            depth: 15.0,
            height: 110.0,
            elevation: 90.0,
            opening: Some(Opening {
                kind: OpeningKind::Window,
                ..Opening::default()
            }),
            ..Furniture::default()
        });
        home
    }

    fn count(home: &Home, spec: &Curtains) -> CurtainEstimate {
        curtains(home, &[RoomId(10)], spec).unwrap()
    }

    #[test]
    fn a_window_gets_a_rod_curtains_and_sheers_to_the_floor() {
        let est = count(&room_with_window(200.0, 120.0), &Curtains::default());
        let w = &est.windows[0];
        assert_eq!((w.width, w.sill, w.top), (120.0, 90.0, 200.0));
        // 120 + 2 × 15: a 150 cm rod; brackets at 150 cm: two.
        assert_eq!((w.rod, w.rod_bought, w.brackets), (150.0, 150.0, 2));
        // 5 cm under the 270 cm ceiling, to 1 cm above the floor.
        assert_eq!((w.rod_height, w.drop), (265.0, 264.0));
        // Curtain: a pair, 150 × 2 / 2 + 10 = 160 cm each; 140 cm fabric
        // takes two widths a panel, 289 cm long: 4 × 289.
        let c = w.curtain.as_ref().unwrap();
        assert_eq!((c.panels, c.panel_width, c.widths), (2, 160.0, 2));
        assert_eq!(c.fabric, 4.0 * 289.0);
        // Sheer: 300 cm wide fabric turned, 150 × 2.5 / 2 + 10 each.
        let s = w.sheer.as_ref().unwrap();
        assert_eq!((s.widths, s.panel_width, s.fabric), (0, 197.5, 395.0));
        assert_eq!(est.curtain_fabric, 11.6);
        assert_eq!(est.sheer_fabric, 4.0);
        assert_eq!(est.tape, 7.2, "320 + 395 cm");
        assert_eq!(est.hooks, 32 + 40);
        assert_eq!(est.rods, [(150.0, 1)]);
        assert!(est.blinds.is_empty());
    }

    #[test]
    fn the_rod_stops_at_the_wall_and_sill_curtains_stop_below_the_sill() {
        // A window 10 cm from the corner: the rod runs 15 cm past its far
        // side but only to the corner on the near one.
        let spec = Curtains {
            rod_at: RodAt::Window,
            drop_to: DropTo::Sill,
            sheers: false,
            ..Curtains::default()
        };
        let est = count(&room_with_window(7.5 + 10.0 + 60.0, 120.0), &spec);
        let w = &est.windows[0];
        assert_eq!(w.rod, 10.0 + 120.0 + 15.0);
        assert_eq!(w.rod_bought, 150.0);
        assert_eq!((w.rod_height, w.drop), (215.0, 215.0 - 75.0));
        assert!(w.sheer.is_none());
        assert_eq!(est.sheer_fabric, 0.0);
    }

    #[test]
    fn blinds_over_the_opening_or_inside_it_and_long_rods_made_to_size() {
        let spec = Curtains {
            curtains: false,
            sheers: false,
            blinds: true,
            ..Curtains::default()
        };
        let home = room_with_window(200.0, 120.0);
        let est = count(&home, &spec);
        assert_eq!(est.blinds, [([130.0, 120.0], 1)]);
        assert!(est.rods.is_empty() && est.brackets == 0);
        let inside = Curtains {
            blind_overlap: 0.0,
            ..spec
        };
        assert_eq!(count(&home, &inside).blinds, [([119.0, 110.0], 1)]);
        // A 380 cm window in a 400 cm wall: the rod meets both corners,
        // 400 cm, four brackets; with no length sold that long it is made
        // to size.
        let est = count(&room_with_window(207.5, 380.0), &Curtains::default());
        let w = &est.windows[0];
        assert_eq!((w.rod, w.rod_bought, w.brackets), (400.0, 400.0, 4));
        let est = count(
            &room_with_window(207.5, 380.0),
            &Curtains {
                rods: vec![150.0, 300.0],
                ..Curtains::default()
            },
        );
        assert_eq!(est.windows[0].rod_bought, 400.0, "made to size");
    }

    #[test]
    fn nonsense_is_refused() {
        let home = room_with_window(200.0, 120.0);
        let spec = Curtains {
            overhang: -1.0,
            ..Curtains::default()
        };
        assert!(curtains(&home, &[RoomId(10)], &spec).is_err());
        assert!(curtains(&home, &[RoomId(9)], &Curtains::default()).is_err());
        assert!(usually_curtained(&Room::new(RoomId(1), "Quarto", vec![])));
    }
}
