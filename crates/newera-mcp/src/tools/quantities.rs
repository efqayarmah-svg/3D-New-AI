//! Material quantities: how much to buy for the finishes of a room, and how
//! to cut it.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::{ErrorData, tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use super::NewEraMcp;
use super::reply::invalid;

/// What to count and with what paper.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct QuantitiesParams {
    /// `wallpaper` (default); `concrete` and `masonry` count the whole home.
    #[schemars(extend(
        "enum" = [
            "wallpaper",
            "stretch_ceiling",
            "tiles",
            "skirting",
            "door_trim",
            "curtains",
            "paint",
            "screed",
            "concrete",
            "masonry"
        ]
    ))]
    what: Option<String>,
    /// Room ids, counted together (default: the storey's rooms each count
    /// usually takes).
    rooms: Option<Vec<String>>,
    /// For `wallpaper`: only these walls (an accent wall).
    walls: Option<Vec<String>>,
    /// For `wallpaper`: roll [width, length] cm (default 52×1000 in Brazil,
    /// else 53×1005).
    roll: Option<[f64; 2]>,
    /// For `wallpaper`: pattern repeat cm; 0 or none for no pattern to match.
    repeat: Option<f64>,
    /// For `wallpaper`: pattern shift between strips cm (half the repeat
    /// for a half-drop).
    drop: Option<f64>,
    /// For `wallpaper`: allowance at each end of a piece cm (default 5).
    trim: Option<f64>,
    /// For `wallpaper` and `paint`: from this height up cm.
    from: Option<f64>,
    /// For `wallpaper`: paper up to this height cm (default the ceiling).
    to: Option<f64>,
    /// For `wallpaper`: left bare under the ceiling cm: cornice,
    /// stretch-ceiling profile.
    below_ceiling: Option<f64>,
    /// For `wallpaper`, `tiles`, `skirting` and `paint`: behind built-in
    /// joinery too (default false).
    behind_built_ins: Option<bool>,
    /// For `wallpaper`: paper the kitchen splashback too (default false).
    splashback: Option<bool>,
    /// For `wallpaper`: rolls added beyond the cut (default 0).
    spare: Option<u32>,
    /// For `stretch_ceiling`: widest film in one piece cm (default 320).
    film_width: Option<f64>,
    /// For `stretch_ceiling`, `skirting` and `door_trim`: length sold cm.
    bar_length: Option<f64>,
    /// For `stretch_ceiling`: least drop below the slab cm (default 5).
    below_slab: Option<f64>,
    /// For `tiles`: floor tile [w, h] cm (default 60×60; [0, 0] for no floor).
    floor_tile: Option<[f64; 2]>,
    /// For `tiles`: wall tile [w, h] cm (default 60×30, laid lengthwise).
    wall_tile: Option<[f64; 2]>,
    /// For `tiles`: joint mm (default 2).
    joint: Option<f64>,
    /// For `tiles`: straight (default), running or diagonal.
    #[schemars(extend("enum" = ["straight", "running", "diagonal"]))]
    bond: Option<String>,
    /// For `tiles`: auto (default, fewest tiles), center or corner.
    #[schemars(extend("enum" = ["auto", "center", "corner"]))]
    start: Option<String>,
    /// For `tiles`: auto (default), full, splashback or none.
    #[schemars(extend("enum" = ["auto", "full", "splashback", "none"]))]
    tile_walls: Option<String>,
    /// For `tiles`: walls tiled up to this height cm (default the ceiling).
    wall_to: Option<f64>,
    /// For `tiles`: tiles bought for breakage % (default 5).
    reserve: Option<f64>,
    /// For `tiles`: under and behind a bathtub too.
    behind_bath: Option<bool>,
    /// For `skirting`: fitted (default, with parts) or mitred.
    #[schemars(extend("enum" = ["fitted", "mitred"]))]
    system: Option<String>,
    /// For `skirting`: board [height, thickness] cm (default 8×2).
    board: Option<[f64; 2]>,
    /// For `skirting` and `door_trim`: door casing width cm (default 7).
    casing: Option<f64>,
    /// For `door_trim`: door frame depth cm (default 7).
    frame_depth: Option<f64>,
    /// For `door_trim`: extension board widths cm (default 10, 15, 20).
    extension_widths: Option<Vec<f64>>,
    /// For `door_trim`: doorways with no door too (default false).
    passages: Option<bool>,
    /// For `curtains`: of curtains, sheers, blinds (default the first two).
    dress: Option<Vec<String>>,
    /// For `curtains`: rod on the ceiling (default) or window.
    #[schemars(extend("enum" = ["ceiling", "window"]))]
    rod_at: Option<String>,
    /// For `curtains`: to the floor (default) or sill.
    #[schemars(extend("enum" = ["floor", "sill"]))]
    drop_to: Option<String>,
    /// For `paint`: coats (default 2).
    coats: Option<u32>,
    /// For `screed`: thickness cm (default 5).
    thickness: Option<f64>,
    /// For `concrete`: the beams drawn are concrete (default false).
    beams: Option<bool>,
    /// Also give every piece.
    cuts: Option<bool>,
}

#[tool_router(router = quantities_router, vis = "pub(crate)")]
impl NewEraMcp {
    #[tool(
        name = "quantities",
        description = "Material estimate: what to buy for rooms and how to cut it (reply fields in the output schema). wallpaper: rolls; strips to each wall's height, pieces round doors and windows from offcuts, none behind built-ins, pattern matched. stretch_ceiling: film panels in the direction taking fewest, profile bars, corners, light platforms, pipe bypasses, the drop. tiles: floor and wall tiles straight, running or diagonal, cuts from offcuts, walls by room, adhesive, grout, spacers, waterproofing. skirting: boards round the walls, stopping at door casings and fixed units, joints hidden; fitted or mitred. door_trim: casings and jamb extensions of every door. curtains: rods, fabric, blinds per window. paint: walls, ceilings, primer, cans. screed: bags or cement and sand. concrete: slabs, columns, footings, steel. masonry: bricks, mortar, lintels. cuts=true lists every piece. cut_list counts the joinery's boards."
    )]
    pub(crate) fn quantities(
        &self,
        Parameters(p): Parameters<QuantitiesParams>,
    ) -> Result<String, ErrorData> {
        use newera_quantities::{Wallpaper, estimate};
        let what = p.what.as_deref().unwrap_or("wallpaper");
        if !matches!(
            what,
            "wallpaper"
                | "stretch_ceiling"
                | "tiles"
                | "skirting"
                | "door_trim"
                | "curtains"
                | "paint"
                | "screed"
                | "concrete"
                | "masonry"
        ) {
            return Err(invalid(format!(
                "what `{what}`: wallpaper, stretch_ceiling, tiles, skirting, door_trim, curtains, paint, screed, concrete or masonry"
            )));
        }
        let ceiling = what == "stretch_ceiling";
        let doc = self.document.read();
        let home = doc.home();
        if what == "concrete" {
            return concrete(home, &p);
        }
        if what == "masonry" {
            return masonry(home);
        }
        let mut left_out: Vec<serde_json::Value> = Vec::new();
        let rooms: Vec<newera_core::RoomId> = if let Some(ids) = &p.rooms {
            ids.iter()
                .map(|id| {
                    id.parse()
                        .map_err(|_| invalid(format!("`{id}` is not a room id like r3")))
                })
                .collect::<Result<_, _>>()?
        } else {
            let shown = home.current_level();
            let mut ids = Vec::new();
            for r in home
                .rooms
                .iter()
                .filter(|r| home.resolve_level(r.level) == shown)
            {
                let counted = match what {
                    "stretch_ceiling" => newera_quantities::usually_ceiled(r),
                    "tiles" => newera_quantities::usually_tiled(r),
                    "skirting" => newera_quantities::usually_skirted(r),
                    "door_trim" => true,
                    "curtains" => newera_quantities::usually_curtained(r),
                    "paint" | "screed" => newera_quantities::usually_painted(r),
                    _ => newera_quantities::usually_papered(r),
                };
                if counted {
                    ids.push(r.id);
                } else {
                    left_out.push(serde_json::json!([r.id.to_string(), r.name]));
                }
            }
            ids
        };
        if rooms.is_empty() {
            return Err(invalid(if left_out.is_empty() {
                "no rooms on this storey: draw them with create"
            } else {
                "no room here takes it (wet or outdoor rooms only): name them in rooms"
            }));
        }
        if ceiling {
            return stretch_ceiling(home, &rooms, &p, left_out);
        }
        if what == "tiles" {
            return tiles(home, &rooms, &p, left_out);
        }
        if what == "skirting" {
            return skirting(home, &rooms, &p, left_out);
        }
        if what == "door_trim" {
            return door_trim(home, &rooms, &p);
        }
        if what == "curtains" {
            return curtains(home, &rooms, &p, left_out);
        }
        if what == "paint" {
            return paint(home, &rooms, &p, left_out);
        }
        if what == "screed" {
            return screed(home, &rooms, &p, left_out);
        }
        let walls: Vec<newera_core::WallId> = p
            .walls
            .iter()
            .flatten()
            .map(|id| {
                id.parse()
                    .map_err(|_| invalid(format!("`{id}` is not a wall id like w3")))
            })
            .collect::<Result<_, _>>()?;
        let base = Wallpaper::local(home);
        let [roll_width, roll_length] = p.roll.unwrap_or([base.roll_width, base.roll_length]);
        let spec = Wallpaper {
            roll_width,
            roll_length,
            repeat: p.repeat.unwrap_or(0.0),
            drop: p.drop.unwrap_or(0.0),
            trim: p.trim.unwrap_or(base.trim),
            from: p.from.unwrap_or(0.0),
            to: p.to,
            below_ceiling: p.below_ceiling.unwrap_or(0.0),
            behind_built_ins: p.behind_built_ins.unwrap_or(false),
            splashback: p.splashback.unwrap_or(false),
            spare: p.spare.unwrap_or(0),
        };
        let est = estimate(home, &rooms, &walls, &spec).map_err(|e| invalid(e.to_string()))?;
        let round = |v: f64| (v * 10.0).round() / 10.0 + 0.0;
        // Built-ins papered behind are not hidden; doors and windows always are.
        let behind = spec.behind_built_ins;
        let faces: Vec<serde_json::Value> = est
            .faces
            .iter()
            .map(|f| {
                serde_json::json!([
                    f.room.to_string(),
                    f.wall.to_string(),
                    round(f.length),
                    round(f.area * 10.0) / 10.0,
                    f.strips
                ])
            })
            .collect();
        let hidden: Vec<serde_json::Value> = est
            .faces
            .iter()
            .flat_map(|f| {
                f.holes
                    .iter()
                    .filter(move |h| h.kind.is_opening() || !behind)
                    .map(move |h| {
                        let kind = match h.kind {
                            newera_quantities::HoleKind::Door { .. } => "door",
                            newera_quantities::HoleKind::Window { .. } => "window",
                            newera_quantities::HoleKind::Passage { .. } => "passage",
                            newera_quantities::HoleKind::BuiltIn { .. } => "built_in",
                        };
                        serde_json::json!([
                            f.wall.to_string(),
                            h.kind.id().to_string(),
                            kind,
                            round(h.x[0]),
                            round(h.x[1]),
                            round(h.z[0]),
                            round(h.z[1])
                        ])
                    })
            })
            .collect();
        let mut reply = serde_json::json!({
            "what": "wallpaper",
            "roll": [spec.roll_width, spec.roll_length],
            "rolls": est.rolls,
            "rolls_at_least": est.rolls_at_least,
            "m2": est.area,
            "paper_m2": est.paper,
            "waste": est.waste,
            "strips": est.strips.len(),
            "faces": faces,
            "hidden": hidden,
        });
        if !left_out.is_empty() {
            reply["left_out"] = left_out.into();
        }
        if !est.skipped.is_empty() {
            reply["skipped"] = est
                .skipped
                .iter()
                .map(|s| serde_json::json!([s.room.to_string(), s.wall.to_string(), s.why]))
                .collect();
        }
        if p.cuts == Some(true) {
            reply["cuts"] = est
                .pieces
                .iter()
                .map(|c| {
                    let strip = &est.strips[c.strip];
                    serde_json::json!([
                        c.roll + 1,
                        c.at,
                        c.length,
                        strip.face,
                        strip.wall.to_string(),
                        round(strip.x[0]),
                        c.z[0],
                        c.z[1],
                        c.offcut
                    ])
                })
                .collect();
        }
        Ok(reply.to_string())
    }
}

/// The stretch-ceiling count, as the reply gives it.
fn stretch_ceiling(
    home: &newera_core::Home,
    rooms: &[newera_core::RoomId],
    p: &QuantitiesParams,
    left_out: Vec<serde_json::Value>,
) -> Result<String, ErrorData> {
    use newera_quantities::{Platform, StretchCeiling, ceilings};
    let base = StretchCeiling::default();
    let spec = StretchCeiling {
        film_width: p.film_width.unwrap_or(base.film_width),
        bar_length: p.bar_length.unwrap_or(base.bar_length),
        drop: p.below_slab.unwrap_or(base.drop),
        ..base
    };
    let est = ceilings(home, rooms, &spec).map_err(|e| invalid(e.to_string()))?;
    let rows: Vec<serde_json::Value> = est
        .rooms
        .iter()
        .map(|r| {
            // Shown to the millimetre; the count keeps them as measured.
            let mm = |v: f64| (v * 10.0).round() / 10.0;
            let panels: Vec<[f64; 2]> = r
                .panels
                .iter()
                .map(|x| [mm(x.width), mm(x.length)])
                .collect();
            let mut row = serde_json::json!([
                r.room.to_string(),
                r.area,
                r.perimeter,
                panels,
                r.film,
                r.seams,
                r.drop,
                r.height
            ]);
            if r.sloping
                && let Some(list) = row.as_array_mut()
            {
                list.push("sloping".into());
            }
            row
        })
        .collect();
    let mut platforms: Vec<serde_json::Value> = Vec::new();
    for r in &est.rooms {
        let mut kinds: Vec<(String, usize)> = Vec::new();
        for f in &r.fixtures {
            let kind = match &f.platform {
                Platform::Round { diameter } => format!("round {diameter}"),
                Platform::Square { width, depth } => format!("square {width}x{depth}"),
                Platform::Hook => "hook".to_owned(),
            };
            match kinds.iter_mut().find(|k| k.0 == kind) {
                Some(k) => k.1 += 1,
                None => kinds.push((kind, 1)),
            }
        }
        platforms.extend(
            kinds
                .into_iter()
                .map(|(k, n)| serde_json::json!([r.room.to_string(), k, n])),
        );
    }
    let pipes: Vec<serde_json::Value> = est
        .rooms
        .iter()
        .flat_map(|r| {
            r.pipes
                .iter()
                .map(move |id| serde_json::json!([r.room.to_string(), id.to_string()]))
        })
        .collect();
    let mut reply = serde_json::json!({
        "what": "stretch_ceiling",
        "m2": est.area,
        "film_m2": est.film,
        "seams_m": est.seams,
        "perimeter_m": est.perimeter,
        "bars": est.bars,
        "bars_at_least": est.bars_at_least,
        "bar_cm": spec.bar_length,
        "corners": [est.inside_corners, est.outside_corners],
        "fasteners": est.fasteners,
        "ceilings": rows,
        "platforms": platforms,
    });
    if !pipes.is_empty() {
        reply["pipes"] = pipes.into();
    }
    if !left_out.is_empty() {
        reply["left_out"] = left_out.into();
    }
    if p.cuts == Some(true) {
        reply["cuts"] = est
            .pieces
            .iter()
            .map(|c| serde_json::json!([c.bar + 1, c.at, c.length, c.room.to_string()]))
            .collect();
    }
    Ok(reply.to_string())
}

/// The tile count, as the reply gives it.
fn tiles(
    home: &newera_core::Home,
    rooms: &[newera_core::RoomId],
    p: &QuantitiesParams,
    left_out: Vec<serde_json::Value>,
) -> Result<String, ErrorData> {
    use newera_quantities::{Bond, Layout, Start, Surface, Tiles, Walls};
    let base = Tiles::local(home);
    let bond = match p.bond.as_deref().unwrap_or("straight") {
        "straight" => Bond::Straight,
        "running" => Bond::Running,
        "diagonal" => Bond::Diagonal,
        other => {
            return Err(invalid(format!(
                "bond `{other}`: straight, running or diagonal"
            )));
        }
    };
    let start = match p.start.as_deref().unwrap_or("auto") {
        "auto" => Start::Auto,
        "center" => Start::Center,
        "corner" => Start::Corner,
        other => return Err(invalid(format!("start `{other}`: auto, center or corner"))),
    };
    let walls = match p.tile_walls.as_deref().unwrap_or("auto") {
        "auto" => Walls::Auto,
        "full" => Walls::Full,
        "splashback" => Walls::Splashback,
        "none" => Walls::None,
        other => {
            return Err(invalid(format!(
                "tile_walls `{other}`: auto, full, splashback or none"
            )));
        }
    };
    let joint = p.joint.unwrap_or(2.0);
    let layout = |tile: [f64; 2]| Layout {
        tile,
        joint,
        bond,
        start,
        box_m2: 0.0,
    };
    let floor_tile = p.floor_tile.unwrap_or([60.0, 60.0]);
    let spec = Tiles {
        floor: (floor_tile != [0.0, 0.0]).then(|| layout(floor_tile)),
        wall: layout(p.wall_tile.unwrap_or(base.wall.tile)),
        walls,
        wall_to: p.wall_to,
        reserve: p.reserve.unwrap_or(base.reserve),
        under_built_ins: p.behind_built_ins.unwrap_or(false),
        behind_bath: p.behind_bath.unwrap_or(false),
        ..base
    };
    let est = newera_quantities::tiles(home, rooms, &spec).map_err(|e| invalid(e.to_string()))?;
    let total = |t: &newera_quantities::Totals| {
        serde_json::json!({
            "m2": t.area,
            "whole": t.whole,
            "cut": t.cut,
            "tiles": t.tiles,
            "buy": t.buy,
            "adhesive_kg": t.adhesive,
            "grout_kg": t.grout,
        })
    };
    let surfaces: Vec<serde_json::Value> = est
        .laid
        .iter()
        .map(|l| {
            let on = match l.surface {
                Surface::Floor => "floor".to_owned(),
                Surface::Wall { wall, .. } => wall.to_string(),
            };
            let start = match l.start {
                Start::Center => "center",
                Start::Corner => "corner",
                Start::Auto => "auto",
            };
            serde_json::json!([l.room.to_string(), on, l.area, l.whole, l.cut, start])
        })
        .collect();
    let mut reply = serde_json::json!({
        "what": "tiles",
        "m2": round2(est.floor.as_ref().map_or(0.0, |t| t.area) + est.walls.as_ref().map_or(0.0, |t| t.area)),
        "surfaces": surfaces,
        "waterproofing_m2": est.waterproofing,
        "adhesive_bags": est.adhesive_bags,
        "bag_kg": spec.bag_kg,
        "grout_packs": est.grout_packs,
        "grout_pack_kg": spec.grout_kg,
        "spacers": est.spacers,
    });
    if let Some(t) = &est.floor {
        reply["floor"] = total(t);
    }
    if let Some(t) = &est.walls {
        reply["walls"] = total(t);
    }
    if !left_out.is_empty() {
        reply["left_out"] = left_out.into();
    }
    Ok(reply.to_string())
}

/// The skirting count, as the reply gives it.
fn skirting(
    home: &newera_core::Home,
    rooms: &[newera_core::RoomId],
    p: &QuantitiesParams,
    left_out: Vec<serde_json::Value>,
) -> Result<String, ErrorData> {
    use newera_quantities::{End, Skirting, System};
    let base = Skirting::default();
    let system = match p.system.as_deref().unwrap_or("fitted") {
        "fitted" => System::Fitted,
        "mitred" => System::Mitred,
        other => return Err(invalid(format!("system `{other}`: fitted or mitred"))),
    };
    let [height, depth] = p.board.unwrap_or([base.height, base.depth]);
    let spec = Skirting {
        system,
        bar_length: p.bar_length.unwrap_or(base.bar_length),
        height,
        depth,
        casing: p.casing.unwrap_or(base.casing),
        behind_built_ins: p.behind_built_ins.unwrap_or(false),
        ..base
    };
    let est =
        newera_quantities::skirting(home, rooms, &spec).map_err(|e| invalid(e.to_string()))?;
    let one = |v: f64| (v * 10.0).round() / 10.0 + 0.0;
    let rows: Vec<serde_json::Value> = est
        .rooms
        .iter()
        .map(|r| {
            serde_json::json!([
                r.room.to_string(),
                r.length,
                r.inside_corners,
                r.outside_corners,
                r.doors,
                r.built_ins,
                r.joints,
                r.hidden_joints
            ])
        })
        .collect();
    let mut reply = serde_json::json!({
        "what": "skirting",
        "system": if system == System::Mitred { "mitred" } else { "fitted" },
        "m": est.length,
        "bars": est.bars,
        "bars_at_least": est.bars_at_least,
        "bar_cm": spec.bar_length,
        "corners": [est.inside_corners, est.outside_corners],
        "joints": [est.connectors, est.hidden_joints],
        "rooms": rows,
    });
    if system == System::Fitted {
        reply["caps"] = serde_json::json!(est.caps);
        reply["fasteners"] = est.fasteners.into();
    } else {
        reply["tubes"] = est.tubes.into();
    }
    if !left_out.is_empty() {
        reply["left_out"] = left_out.into();
    }
    if !est.skipped.is_empty() {
        reply["skipped"] = est
            .skipped
            .iter()
            .map(|s| serde_json::json!([s.room.to_string(), s.wall.to_string(), s.why]))
            .collect();
    }
    if p.cuts == Some(true) {
        let end = |e: &End| match e {
            End::Inside => "inside".to_owned(),
            End::Outside => "outside".to_owned(),
            End::Reveal { id } => format!("reveal {id}"),
            End::Room => "room".to_owned(),
            End::Door { id } => format!("door {id}"),
            End::Fixed { id } => format!("fixed {id}"),
            End::Open => "open".to_owned(),
        };
        reply["runs"] = est
            .runs
            .iter()
            .map(|r| {
                let joints: Vec<f64> = r.joints.iter().map(|j| one(j.at)).collect();
                serde_json::json!([
                    r.room.to_string(),
                    r.wall.map(|w| w.to_string()),
                    one(r.length),
                    one(r.need),
                    end(&r.ends[0]),
                    end(&r.ends[1]),
                    joints
                ])
            })
            .collect();
        reply["cuts"] = est
            .pieces
            .iter()
            .map(|c| serde_json::json!([c.bar + 1, c.at, c.length, c.room.to_string()]))
            .collect();
    }
    Ok(reply.to_string())
}

/// The door trim count, as the reply gives it.
fn door_trim(
    home: &newera_core::Home,
    rooms: &[newera_core::RoomId],
    p: &QuantitiesParams,
) -> Result<String, ErrorData> {
    use newera_quantities::DoorTrim;
    let base = DoorTrim::default();
    let length = p.bar_length.unwrap_or(base.casing_length);
    let spec = DoorTrim {
        casing_width: p.casing.unwrap_or(base.casing_width),
        casing_length: length,
        extension_length: length,
        frame_depth: p.frame_depth.unwrap_or(base.frame_depth),
        extension_widths: p
            .extension_widths
            .clone()
            .unwrap_or(base.extension_widths.clone()),
        passages: p.passages.unwrap_or(false),
        ..base
    };
    let est =
        newera_quantities::door_trim(home, rooms, &spec).map_err(|e| invalid(e.to_string()))?;
    let one = |v: f64| (v * 10.0).round() / 10.0 + 0.0;
    let doors: Vec<serde_json::Value> = est
        .doors
        .iter()
        .map(|d| {
            let rooms: Vec<String> = d.rooms.iter().map(ToString::to_string).collect();
            let extension = d
                .extension
                .as_ref()
                .map(|e| serde_json::json!([one(e.need), e.board, e.across]));
            serde_json::json!([
                d.id.to_string(),
                d.wall.to_string(),
                rooms,
                [one(d.width), one(d.height)],
                one(d.wall_thickness),
                d.sides,
                extension
            ])
        })
        .collect();
    let mut reply = serde_json::json!({
        "what": "door_trim",
        "doors": doors,
        "casings": [est.casings.count, est.casings.length],
        "extensions": est
            .extensions
            .iter()
            .map(|s| serde_json::json!([s.width, s.count, s.length]))
            .collect::<Vec<_>>(),
    });
    if !est.too_long.is_empty() {
        reply["too_long"] = est
            .too_long
            .iter()
            .map(|(id, l)| serde_json::json!([id.to_string(), l]))
            .collect();
    }
    if p.cuts == Some(true) {
        let mut cuts = Vec::new();
        for (kind, s) in std::iter::once(("casing", &est.casings))
            .chain(est.extensions.iter().map(|s| ("extension", s)))
        {
            for c in &s.pieces {
                cuts.push(serde_json::json!([
                    kind,
                    s.width,
                    c.bar + 1,
                    c.at,
                    c.length,
                    c.door.to_string()
                ]));
            }
        }
        reply["cuts"] = cuts.into();
    }
    Ok(reply.to_string())
}

/// The curtain count, as the reply gives it.
fn curtains(
    home: &newera_core::Home,
    rooms: &[newera_core::RoomId],
    p: &QuantitiesParams,
    left_out: Vec<serde_json::Value>,
) -> Result<String, ErrorData> {
    use newera_quantities::{Curtains, DropTo, RodAt};
    let base = Curtains::default();
    let dress: Vec<&str> = p.dress.as_ref().map_or_else(
        || vec!["curtains", "sheers"],
        |d| d.iter().map(String::as_str).collect(),
    );
    if let Some(bad) = dress
        .iter()
        .find(|d| !matches!(**d, "curtains" | "sheers" | "blinds"))
    {
        return Err(invalid(format!(
            "dress `{bad}`: curtains, sheers or blinds"
        )));
    }
    let spec = Curtains {
        curtains: dress.contains(&"curtains"),
        sheers: dress.contains(&"sheers"),
        blinds: dress.contains(&"blinds"),
        rod_at: match p.rod_at.as_deref().unwrap_or("ceiling") {
            "ceiling" => RodAt::Ceiling,
            "window" => RodAt::Window,
            other => return Err(invalid(format!("rod_at `{other}`: ceiling or window"))),
        },
        drop_to: match p.drop_to.as_deref().unwrap_or("floor") {
            "floor" => DropTo::Floor,
            "sill" => DropTo::Sill,
            other => return Err(invalid(format!("drop_to `{other}`: floor or sill"))),
        },
        ..base
    };
    let est =
        newera_quantities::curtains(home, rooms, &spec).map_err(|e| invalid(e.to_string()))?;
    let windows: Vec<serde_json::Value> = est
        .windows
        .iter()
        .map(|w| {
            serde_json::json!([
                w.id.to_string(),
                w.room.to_string(),
                w.wall.to_string(),
                [w.width, w.sill, w.top],
                [w.rod, w.rod_bought],
                w.drop,
                w.curtain
                    .as_ref()
                    .map(|l| serde_json::json!([l.panels, l.panel_width])),
                w.blind
            ])
        })
        .collect();
    let mut reply = serde_json::json!({
        "what": "curtains",
        "windows": windows,
        "rods": est.rods.iter().map(|r| serde_json::json!([r.0, r.1])).collect::<Vec<_>>(),
        "brackets": est.brackets,
        "curtain_m": est.curtain_fabric,
        "sheer_m": est.sheer_fabric,
        "tape_m": est.tape,
        "hooks": est.hooks,
        "blinds": est.blinds.iter().map(|b| serde_json::json!([b.0, b.1])).collect::<Vec<_>>(),
    });
    if !left_out.is_empty() {
        reply["left_out"] = left_out.into();
    }
    Ok(reply.to_string())
}

/// The paint count, as the reply gives it.
fn paint(
    home: &newera_core::Home,
    rooms: &[newera_core::RoomId],
    p: &QuantitiesParams,
    left_out: Vec<serde_json::Value>,
) -> Result<String, ErrorData> {
    use newera_quantities::{Coat, Paint};
    let base = Paint::local(home);
    let coat = |c: &Coat| Coat {
        coats: p.coats.unwrap_or(c.coats),
        ..c.clone()
    };
    let spec = Paint {
        wall: coat(&base.wall),
        ceiling: coat(&base.ceiling),
        from: p.from.unwrap_or(base.from),
        behind_built_ins: p.behind_built_ins.unwrap_or(false),
        ..base.clone()
    };
    let est = newera_quantities::paint(home, rooms, &spec).map_err(|e| invalid(e.to_string()))?;
    let litres = |l: &Option<newera_quantities::Litres>| {
        l.as_ref().map(|l| {
            serde_json::json!({
                "m2": l.area,
                "litres": l.litres,
                "cans": l.cans.iter().map(|c| serde_json::json!([c.0, c.1])).collect::<Vec<_>>(),
            })
        })
    };
    let rows: Vec<serde_json::Value> = est
        .rooms
        .iter()
        .map(|r| serde_json::json!([r.room.to_string(), r.walls, r.reveals, r.ceiling]))
        .collect();
    let mut reply = serde_json::json!({
        "what": "paint",
        "rooms": rows,
        "wall_paint": litres(&est.wall),
        "ceiling_paint": litres(&est.ceiling),
        "primer": litres(&est.primer),
    });
    if !left_out.is_empty() {
        reply["left_out"] = left_out.into();
    }
    Ok(reply.to_string())
}

/// The screed count, as the reply gives it.
fn screed(
    home: &newera_core::Home,
    rooms: &[newera_core::RoomId],
    p: &QuantitiesParams,
    left_out: Vec<serde_json::Value>,
) -> Result<String, ErrorData> {
    let base = newera_quantities::Screed::local(home);
    let spec = newera_quantities::Screed {
        thickness: p.thickness.unwrap_or(base.thickness),
        ..base
    };
    let est = newera_quantities::screed(home, rooms, &spec).map_err(|e| invalid(e.to_string()))?;
    let mut reply = serde_json::json!({
        "what": "screed",
        "m2": est.area,
        "cm": spec.thickness,
        "m3": est.volume,
        "mix_bags": [est.bags, spec.bag_kg],
        "site_mix": {"cement_bags": [est.cement_bags, spec.cement_kg], "sand_m3": est.sand},
        "film_m2": est.film,
        "edge_strip_m": est.edge_strip,
        "rooms": est.rooms.iter().map(|r| serde_json::json!([r.room.to_string(), r.area, r.perimeter])).collect::<Vec<_>>(),
    });
    if !left_out.is_empty() {
        reply["left_out"] = left_out.into();
    }
    Ok(reply.to_string())
}

/// The concrete count of the whole home, as the reply gives it.
fn concrete(home: &newera_core::Home, p: &QuantitiesParams) -> Result<String, ErrorData> {
    use newera_quantities::Element;
    let spec = newera_quantities::Concrete {
        beams: p.beams.unwrap_or(false),
        ..newera_quantities::Concrete::local(home)
    };
    let est = newera_quantities::concrete(home, &spec).map_err(|e| invalid(e.to_string()))?;
    let pours: Vec<serde_json::Value> = est
        .pours
        .iter()
        .map(|p| {
            let kind = match p.element {
                Element::Slab => "slab",
                Element::Column => "column",
                Element::Beam => "beam",
                Element::Footing => "footing",
            };
            serde_json::json!([kind, p.level.map(|l| l.to_string()), p.count, p.volume])
        })
        .collect();
    let reply = serde_json::json!({
        "what": "concrete",
        "m3": est.volume,
        "pours": pours,
        "site_mix": {
            "cement_bags": [est.cement_bags, spec.cement_kg],
            "sand_m3": est.sand,
            "gravel_m3": est.gravel,
            "water_l": est.water,
        },
        "steel_kg": est.steel,
    });
    Ok(reply.to_string())
}

/// The masonry count of the whole home, as the reply gives it.
fn masonry(home: &newera_core::Home) -> Result<String, ErrorData> {
    let spec = newera_quantities::Masonry::local(home);
    let est = newera_quantities::masonry(home, &spec).map_err(|e| invalid(e.to_string()))?;
    let walls: Vec<serde_json::Value> = est
        .walls
        .iter()
        .map(|w| {
            serde_json::json!([
                w.wall.to_string(),
                w.unit.id,
                w.guessed,
                w.length,
                w.area,
                w.units
            ])
        })
        .collect();
    let mut reply = serde_json::json!({
        "what": "masonry",
        "m2": est.walls.iter().map(|w| w.area).sum::<f64>(),
        "units": est.by_unit.iter().map(|b| serde_json::json!([b.0.id, b.1, b.2])).collect::<Vec<_>>(),
        "laid": walls,
        "m3": est.mortar,
        "mix_bags": [est.bags, spec.bag_kg],
        "site_mix": {"cement_bags": [est.cement_bags, spec.cement_kg], "sand_m3": est.sand},
        "lintels_m": est.lintel_length,
    });
    if !est.other.is_empty() {
        reply["not_laid"] = est
            .other
            .iter()
            .map(|o| serde_json::json!([o.0, o.1]))
            .collect();
    }
    Ok(reply.to_string())
}

/// Rounded to the hundredth.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The demo-sized house: two rooms, a partition, two doors, two windows.
    fn server() -> NewEraMcp {
        let mut home = newera_core::Home::default();
        home.wall_height = 250.0;
        let p = newera_core::Point2::new;
        let outline = [p(0.0, 0.0), p(800.0, 0.0), p(800.0, 600.0), p(0.0, 600.0)];
        for (i, (a, b)) in outline
            .iter()
            .zip(outline.iter().cycle().skip(1))
            .enumerate()
        {
            let mut w = newera_core::Wall::new(newera_core::WallId(i as u64 + 1), *a, *b);
            w.thickness = 20.0;
            home.walls.push(w);
        }
        let mut w = newera_core::Wall::new(newera_core::WallId(5), p(450.0, 0.0), p(450.0, 600.0));
        w.thickness = 12.0;
        home.walls.push(w);
        for (id, x0, x1) in [(6, 0.0, 450.0), (7, 450.0, 800.0)] {
            home.rooms.push(newera_core::Room::new(
                newera_core::RoomId(id),
                "Sala",
                vec![p(x0, 0.0), p(x1, 0.0), p(x1, 600.0), p(x0, 600.0)],
            ));
        }
        NewEraMcp::new(newera_core::SharedDocument::new(
            newera_core::Document::new(home),
        ))
    }

    /// The reply as JSON.
    fn ask(server: &NewEraMcp, args: serde_json::Value) -> serde_json::Value {
        let p: QuantitiesParams = serde_json::from_value(args).unwrap();
        serde_json::from_str(&server.quantities(Parameters(p)).unwrap()).unwrap()
    }

    /// With no rooms named every room is counted, with the usual roll.
    #[test]
    fn every_room_is_counted_with_one_paper() {
        let s = server();
        let all = ask(&s, serde_json::json!({}));
        assert_eq!(all["faces"].as_array().unwrap().len(), 8);
        let one = ask(&s, serde_json::json!({"rooms": ["r6"]}));
        assert!(one["rolls"].as_u64() < all["rolls"].as_u64());
        assert_eq!(one["roll"], serde_json::json!([53.0, 1005.0]));
        assert!(one.get("cuts").is_none());
    }

    /// With cuts, every piece names its roll and wall.
    #[test]
    fn the_cuts_say_which_roll_and_where() {
        let s = server();
        let r = ask(
            &s,
            serde_json::json!({"rooms": ["r7"], "walls": ["w2"], "repeat": 64, "cuts": true}),
        );
        let cuts = r["cuts"].as_array().unwrap();
        // 580 cm of wall: 11 strips of 250 + 10 cm.
        assert_eq!(cuts.len(), 11);
        assert!(
            cuts.iter()
                .all(|c| c[2] == 260.0 && c[3] == 0 && c[4] == "w2")
        );
        assert!(cuts.iter().all(|c| c[0].as_u64().unwrap() >= 1));
    }

    /// The ceilings answer panels, bars, corners and cuts; wide film makes a room seamless.
    #[test]
    fn the_stretch_ceilings_give_film_profile_and_platforms() {
        let s = server();
        let r = ask(
            &s,
            serde_json::json!({"what": "stretch_ceiling", "cuts": true}),
        );
        let rows = r["ceilings"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        // The living room, 434 × 580 inside: two panels of 3.2 m film.
        let sala = rows.iter().find(|row| row[0] == "r6").unwrap();
        assert_eq!(sala[3].as_array().unwrap().len(), 2);
        assert!(r["bars"].as_u64().unwrap() >= r["bars_at_least"].as_u64().unwrap());
        assert_eq!(r["corners"], serde_json::json!([8, 0]));
        assert!(!r["cuts"].as_array().unwrap().is_empty());
        let wide = ask(
            &s,
            serde_json::json!({"what": "stretch_ceiling", "rooms": ["r6"], "film_width": 500}),
        );
        assert_eq!(
            wide["ceilings"][0][3].as_array().unwrap().len(),
            1,
            "seamless in 5 m film"
        );
    }

    /// A bathroom answers floor, walls and waterproofing; a bond that does not exist is refused.
    #[test]
    fn the_tiles_of_a_bathroom_give_floor_walls_and_waterproofing() {
        let s = server();
        {
            let mut doc = s.document.write();
            let mut home = doc.home().clone();
            home.rooms[1].name = "Banheiro".into();
            *doc = newera_core::Document::new(home);
        }
        let r = ask(&s, serde_json::json!({"what": "tiles"}));
        assert_eq!(
            r["left_out"].as_array().unwrap().len(),
            1,
            "the living room"
        );
        assert!(r["floor"]["tiles"].as_u64().unwrap() > 0);
        assert!(
            r["walls"]["m2"].as_f64().unwrap() > 40.0,
            "floor to ceiling"
        );
        assert!(r["waterproofing_m2"].as_f64().unwrap() > 19.0);
        let p: QuantitiesParams =
            serde_json::from_value(serde_json::json!({"what": "tiles", "bond": "zigzag"})).unwrap();
        assert!(
            s.quantities(Parameters(p))
                .unwrap_err()
                .message
                .contains("diagonal")
        );
    }

    /// The two rooms joined by a doorway with no door: each runs its side,
    /// the first its reveal, every corner counted once.
    #[test]
    fn the_skirting_goes_round_a_doorway_and_stops_at_a_door() {
        let s = server();
        {
            let mut doc = s.document.write();
            let mut home = doc.home().clone();
            let opening =
                |id: u64, cat: &str, kind, at: (f64, f64), angle: f64| newera_core::Furniture {
                    id: newera_core::FurnitureId(id),
                    catalog: cat.into(),
                    position: newera_core::Point2::new(at.0, at.1),
                    angle,
                    width: 90.0,
                    depth: 12.0,
                    height: 210.0,
                    opening: Some(newera_core::Opening {
                        kind,
                        ..newera_core::Opening::default()
                    }),
                    ..newera_core::Furniture::default()
                };
            home.furniture.push(opening(
                30,
                "passage",
                newera_core::OpeningKind::Passage,
                (450.0, 300.0),
                90.0,
            ));
            home.furniture.push(opening(
                31,
                "door",
                newera_core::OpeningKind::Door,
                (200.0, 0.0),
                0.0,
            ));
            *doc = newera_core::Document::new(home);
        }
        let r = ask(&s, serde_json::json!({"what": "skirting", "cuts": true}));
        // Both reveal sides, 12 cm deep, run by the first room; each room
        // turns into them twice.
        let runs = r["runs"].as_array().unwrap();
        let reveal: Vec<_> = runs
            .iter()
            .filter(|run| run[4] == "room" && run[5] == "room")
            .collect();
        assert_eq!(reveal.len(), 2, "{runs:?}");
        assert_eq!(r["corners"], serde_json::json!([8, 4]));
        assert_eq!(r["caps"], serde_json::json!([1, 1]), "the door");
        assert!(r["bars"].as_u64().unwrap() >= r["bars_at_least"].as_u64().unwrap());
        let mitred = ask(
            &s,
            serde_json::json!({"what": "skirting", "system": "mitred", "bar_length": 300}),
        );
        assert!(mitred.get("caps").is_none());
        assert!(mitred["tubes"].as_u64().unwrap() >= 3);
    }

    /// The partition door has a casing each side; the 12 cm partition is
    /// 5 cm deeper than the frame.
    #[test]
    fn the_door_trim_gives_casings_and_extensions() {
        let s = server();
        {
            let mut doc = s.document.write();
            let mut home = doc.home().clone();
            home.furniture.push(newera_core::Furniture {
                id: newera_core::FurnitureId(31),
                catalog: "door".into(),
                position: newera_core::Point2::new(450.0, 300.0),
                angle: 90.0,
                width: 80.0,
                depth: 12.0,
                height: 210.0,
                opening: Some(newera_core::Opening::default()),
                ..newera_core::Furniture::default()
            });
            *doc = newera_core::Document::new(home);
        }
        let r = ask(&s, serde_json::json!({"what": "door_trim", "cuts": true}));
        let doors = r["doors"].as_array().unwrap();
        assert_eq!(doors.len(), 1);
        assert_eq!(doors[0][5], 2, "casing on both sides");
        assert_eq!(doors[0][6], serde_json::json!([5.0, 10.0, 1]));
        assert_eq!(r["casings"], serde_json::json!([5, 220.0]));
        assert_eq!(r["extensions"][0][1], 3);
        assert_eq!(r["cuts"].as_array().unwrap().len(), 6 + 3);
    }

    /// Each room's window gets a rod, curtains and sheers; blinds when asked.
    #[test]
    fn the_curtains_of_the_windows() {
        let s = server();
        {
            let mut doc = s.document.write();
            let mut home = doc.home().clone();
            home.furniture.push(newera_core::Furniture {
                id: newera_core::FurnitureId(32),
                catalog: "window".into(),
                position: newera_core::Point2::new(200.0, 0.0),
                width: 120.0,
                depth: 20.0,
                height: 110.0,
                elevation: 100.0,
                opening: Some(newera_core::Opening {
                    kind: newera_core::OpeningKind::Window,
                    ..newera_core::Opening::default()
                }),
                ..newera_core::Furniture::default()
            });
            *doc = newera_core::Document::new(home);
        }
        let r = ask(&s, serde_json::json!({"what": "curtains"}));
        assert_eq!(r["windows"].as_array().unwrap().len(), 1);
        assert_eq!(r["rods"], serde_json::json!([[150.0, 1]]));
        assert!(r["curtain_m"].as_f64().unwrap() > 9.0);
        assert!(r["blinds"].as_array().unwrap().is_empty());
        let b = ask(
            &s,
            serde_json::json!({"what": "curtains", "dress": ["blinds"], "drop_to": "sill"}),
        );
        assert_eq!(b["blinds"], serde_json::json!([[[130.0, 120.0], 1]]));
        assert_eq!(b["curtain_m"], 0.0);
        let p: QuantitiesParams =
            serde_json::from_value(serde_json::json!({"what": "curtains", "dress": ["drapes"]}))
                .unwrap();
        assert!(
            s.quantities(Parameters(p))
                .unwrap_err()
                .message
                .contains("blinds")
        );
    }

    /// Both rooms' walls and ceilings, and the cans they take.
    #[test]
    fn the_paint_of_the_rooms() {
        let s = server();
        let r = ask(&s, serde_json::json!({"what": "paint"}));
        assert_eq!(r["rooms"].as_array().unwrap().len(), 2);
        let wall = r["wall_paint"]["m2"].as_f64().unwrap();
        assert!(wall > 40.0, "{wall}");
        assert!(r["ceiling_paint"]["litres"].as_f64().unwrap() > 0.0);
        let three = ask(&s, serde_json::json!({"what": "paint", "coats": 3}));
        assert!(
            three["wall_paint"]["litres"].as_f64().unwrap()
                > r["wall_paint"]["litres"].as_f64().unwrap()
        );
    }

    /// The screed of both rooms; the concrete of the home's slab.
    #[test]
    fn the_screed_and_the_concrete() {
        let s = server();
        let r = ask(&s, serde_json::json!({"what": "screed", "thickness": 4}));
        assert!(r["m3"].as_f64().unwrap() > 1.5);
        assert_eq!(r["rooms"].as_array().unwrap().len(), 2);
        let c = ask(&s, serde_json::json!({"what": "concrete"}));
        assert!(c["m3"].as_f64().unwrap() > 0.0, "{c}");
        assert_eq!(c["pours"][0][0], "slab");
        // Untyped walls are brick by their thickness.
        let m = ask(&s, serde_json::json!({"what": "masonry"}));
        assert_eq!(m["laid"].as_array().unwrap().len(), 5);
        assert!(m["units"][0][2].as_u64().unwrap() > 100);
    }

    /// An unknown count and a wrong room id are refused with what to give instead.
    #[test]
    fn what_it_cannot_count_is_said() {
        let s = server();
        let p = QuantitiesParams {
            what: Some("bricks".into()),
            ..QuantitiesParams::default()
        };
        assert!(
            s.quantities(Parameters(p))
                .unwrap_err()
                .message
                .contains("concrete or masonry")
        );
        let p = QuantitiesParams {
            rooms: Some(vec!["w1".into()]),
            ..QuantitiesParams::default()
        };
        assert!(s.quantities(Parameters(p)).is_err());
    }
}
