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
    /// `wallpaper` (default): rolls of paper. `stretch_ceiling`: film,
    /// perimeter profile and light platforms.
    #[schemars(extend("enum" = ["wallpaper", "stretch_ceiling"]))]
    what: Option<String>,
    /// Room ids, counted together so offcuts serve every room (default: the
    /// current storey's rooms but wet and outdoor ones for wallpaper, outdoor
    /// ones for ceilings).
    rooms: Option<Vec<String>>,
    /// For `wallpaper`: only these walls of the rooms (an accent wall).
    walls: Option<Vec<String>>,
    /// For `wallpaper`: roll [width, length] cm (default 52×1000 in Brazil,
    /// else 53×1005).
    roll: Option<[f64; 2]>,
    /// For `wallpaper`: pattern repeat cm; 0 or none for no pattern to match.
    repeat: Option<f64>,
    /// For `wallpaper`: pattern shift from one strip to the next cm: 0
    /// straight, half the repeat for a half-drop.
    drop: Option<f64>,
    /// For `wallpaper`: allowance at the top and the bottom of every piece cm
    /// (default 5).
    trim: Option<f64>,
    /// For `wallpaper`: paper from this height up cm, above a dado.
    from: Option<f64>,
    /// For `wallpaper`: paper up to this height cm (default the ceiling).
    to: Option<f64>,
    /// For `wallpaper`: left bare under the ceiling cm: cornice,
    /// stretch-ceiling profile.
    below_ceiling: Option<f64>,
    /// For `wallpaper`: paper behind built-in joinery too (default false).
    behind_built_ins: Option<bool>,
    /// For `wallpaper`: paper the kitchen splashback too (default false).
    splashback: Option<bool>,
    /// For `wallpaper`: rolls added beyond the cut (default 0).
    spare: Option<u32>,
    /// For `stretch_ceiling`: widest film in one piece cm (default 320).
    film_width: Option<f64>,
    /// For `stretch_ceiling`: profile bar length cm (default 250).
    bar_length: Option<f64>,
    /// For `stretch_ceiling`: least drop below the slab cm (default 5; more
    /// where recessed lights need it).
    below_slab: Option<f64>,
    /// Also give every piece: wallpaper by roll and strip, profile by bar.
    cuts: Option<bool>,
}

#[tool_router(router = quantities_router, vis = "pub(crate)")]
impl NewEraMcp {
    #[tool(
        name = "quantities",
        description = "Material estimate: what to buy for rooms and how to cut it. wallpaper: strips one roll wide cut to each wall's height (sloping ceilings too) plus trim, short pieces above and below doors and windows from offcuts, none behind built-in joinery or on the splashback, the pattern matched (straight or half-drop); reply rolls, rolls_at_least, m² of wall and paper, waste, faces [[room,wall,cm,m²,strips]], hidden [[wall,id,door|window|passage|built_in,x0,x1,z0,z1]]. stretch_ceiling: film panels in the direction taking fewest, perimeter profile bars with offcuts, corners, fasteners, a platform per ceiling light, pipe bypasses, the drop recessed lights need; reply ceilings [[room,m²,perimeter m,panels [[w,l]],film m²,seams m,drop,height cm]], platforms, bars. cuts=true lists every piece (wallpaper [roll,at,cm,face,wall,strip x,z0,z1,offcut]). cut_list counts the joinery's boards."
    )]
    pub(crate) fn quantities(
        &self,
        Parameters(p): Parameters<QuantitiesParams>,
    ) -> Result<String, ErrorData> {
        use newera_quantities::{Wallpaper, estimate};
        let ceiling = match p.what.as_deref().unwrap_or("wallpaper") {
            "wallpaper" => false,
            "stretch_ceiling" => true,
            other => {
                return Err(invalid(format!(
                    "what `{other}`: wallpaper or stretch_ceiling"
                )));
            }
        };
        let doc = self.document.read();
        let home = doc.home();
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
                let counted = if ceiling {
                    newera_quantities::usually_ceiled(r)
                } else {
                    newera_quantities::usually_papered(r)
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

    #[test]
    fn what_it_cannot_count_is_said() {
        let s = server();
        let p = QuantitiesParams {
            what: Some("tiles".into()),
            ..QuantitiesParams::default()
        };
        assert!(
            s.quantities(Parameters(p))
                .unwrap_err()
                .message
                .contains("wallpaper")
        );
        let p = QuantitiesParams {
            rooms: Some(vec!["w1".into()]),
            ..QuantitiesParams::default()
        };
        assert!(s.quantities(Parameters(p)).is_err());
    }
}
