//! The "Alvenaria" tab of the quantities window: the bricks or blocks every
//! wall of the home takes, its mortar and the lintels over its openings —
//! saved as a shopping list in CSV.

use eframe::egui::{self, RichText};
use newera_quantities::{Masonry, MasonryEstimate, Mix};

use crate::app::NewEraApp;
use crate::icon;

/// The tab's choices, and the count last made.
#[derive(Debug)]
pub(crate) struct MasonryTab {
    pub(crate) spec: Masonry,
    read: Option<Cached>,
}

/// A count, with what it was made from.
#[derive(Debug)]
struct Cached {
    revision: u64,
    spec: Masonry,
    read: Result<MasonryEstimate, String>,
}

impl MasonryTab {
    /// The tab for `home`, with the bags sold where it is.
    pub(crate) fn new(home: &newera_core::Home) -> Self {
        Self {
            spec: Masonry::local(home),
            read: None,
        }
    }

    /// Drops the count made, for another project.
    pub(crate) fn forget(&mut self) {
        self.read = None;
    }

    /// The count, made again only when the plan or the choices changed.
    pub(crate) fn read(&mut self, app: &NewEraApp) -> Result<MasonryEstimate, String> {
        let doc = app.document.read();
        let revision = doc.revision();
        if let Some(c) = &self.read
            && c.revision == revision
            && c.spec == self.spec
        {
            return c.read.clone();
        }
        let read = newera_quantities::masonry(doc.home(), &self.spec).map_err(|e| e.to_string());
        self.read = Some(Cached {
            revision,
            spec: self.spec.clone(),
            read: read.clone(),
        });
        read
    }
}

/// A number as the window's language writes it, with at most two decimals.
fn num(v: f64) -> String {
    let text = format!("{:.2}", v + 0.0);
    let text = text.trim_end_matches('0').trim_end_matches('.').to_owned();
    if crate::i18n::decimal_comma() {
        text.replace('.', ",")
    } else {
        text
    }
}

/// A brick or block, by the wall construction it builds.
fn unit_name(id: &str) -> String {
    newera_core::wall_type(id).map_or_else(|| id.to_owned(), |t| crate::i18n::tr(t.name).to_owned())
}

/// A wall family not laid, in words.
fn family(name: &str) -> &'static str {
    crate::i18n::tr(match name {
        "drywall" => "Drywall",
        "concrete" => "Concreto",
        "glass" => "Vidro",
        _ => "Madeira",
    })
}

/// The shopping list as CSV: item, quantity, unit.
fn shopping_csv(est: &MasonryEstimate) -> String {
    let mut rows: Vec<(String, String, &str)> = Vec::new();
    for (unit, _, n) in &est.by_unit {
        rows.push((unit_name(unit.id), n.to_string(), "un"));
    }
    if est.mortar > 0.0 {
        match est.spec.mix {
            Mix::Bagged => rows.push((
                crate::i18n::fill(
                    "Argamassa de assentamento, saco de {} kg",
                    &[&num(est.spec.bag_kg)],
                ),
                est.bags.to_string(),
                "un",
            )),
            Mix::Site => {
                rows.push((
                    crate::i18n::fill("Cimento, saco de {} kg", &[&num(est.spec.cement_kg)]),
                    est.cement_bags.to_string(),
                    "un",
                ));
                rows.push((crate::i18n::tr("Areia").to_owned(), num(est.sand), "m³"));
            }
        }
    }
    if est.lintel_length > 0.0 {
        rows.push((
            crate::i18n::tr("Vergas e contravergas").to_owned(),
            num(est.lintel_length),
            "m",
        ));
    }
    let quote = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("item,qty,unit\n");
    for (item, qty, unit) in rows {
        out.push_str(&quote(&item));
        out.push(',');
        out.push_str(&quote(&qty));
        out.push(',');
        out.push_str(unit);
        out.push('\n');
    }
    out
}

/// The tab. True when its button asked for the shopping list, which
/// [`export`] writes once the window is drawn.
pub(crate) fn body(app: &NewEraApp, ui: &mut egui::Ui, tab: &mut MasonryTab) -> bool {
    let mut save = false;
    choices(ui, &mut tab.spec);
    ui.separator();
    match tab.read(app) {
        Err(err) => {
            ui.colored_label(egui::Color32::from_rgb(200, 60, 50), format!("⚠ {err}"));
        }
        Ok(est) if est.walls.is_empty() && est.other.is_empty() => {
            ui.weak(crate::i18n::tr("Nenhuma parede para assentar."));
        }
        Ok(est) => {
            result(ui, &est);
            ui.separator();
            if ui
                .button(format!(
                    "{} {}",
                    icon::EXPORT,
                    crate::i18n::tr("Salvar lista de compras (CSV)")
                ))
                .clicked()
            {
                save = true;
            }
        }
    }
    save
}

/// A field of centimetres.
fn cm(value: &mut f64, range: std::ops::RangeInclusive<f64>) -> egui::DragValue<'_> {
    egui::DragValue::new(value)
        .range(range)
        .suffix(" cm")
        .speed(0.1)
        .max_decimals(1)
}

/// The joints, the plaster set aside, the mortar and the lintels.
fn choices(ui: &mut egui::Ui, spec: &mut Masonry) {
    egui::Grid::new("masonry-choices")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(crate::i18n::tr("Junta"));
            ui.add(cm(&mut spec.joint, 0.0..=3.0));
            ui.end_row();
            ui.label(crate::i18n::tr("Reboco das duas faces"));
            ui.add(cm(&mut spec.plaster, 0.0..=10.0));
            ui.end_row();
            ui.label(crate::i18n::tr("Argamassa"));
            ui.horizontal(|ui| {
                ui.radio_value(
                    &mut spec.mix,
                    Mix::Bagged,
                    crate::i18n::tr("Pronta em sacos"),
                );
                ui.radio_value(
                    &mut spec.mix,
                    Mix::Site,
                    crate::i18n::tr("Cimento e areia na obra"),
                );
                match spec.mix {
                    Mix::Bagged => ui.add(
                        egui::DragValue::new(&mut spec.bag_kg)
                            .range(1.0..=100.0)
                            .speed(1.0)
                            .suffix(" kg"),
                    ),
                    Mix::Site => ui.add(
                        egui::DragValue::new(&mut spec.sand_parts)
                            .range(1.0..=10.0)
                            .speed(0.1)
                            .max_decimals(1)
                            .prefix("1:"),
                    ),
                };
            });
            ui.end_row();
            ui.label(crate::i18n::tr("Vergas passam do vão"));
            ui.add(cm(&mut spec.bearing, 0.0..=100.0).speed(1.0));
            ui.end_row();
            ui.label(crate::i18n::tr("Perda"));
            ui.add(
                egui::DragValue::new(&mut spec.loss)
                    .range(0.0..=50.0)
                    .speed(0.5)
                    .suffix(" %"),
            );
            ui.end_row();
        });
}

/// The count: by unit, the mortar, the lintels, each wall.
fn result(ui: &mut egui::Ui, est: &MasonryEstimate) {
    let area: f64 = est.walls.iter().map(|w| w.area).sum();
    ui.label(
        RichText::new(crate::i18n::fill("{} m² de alvenaria", &[&num(area)]))
            .heading()
            .strong(),
    );
    for (unit, m2, n) in &est.by_unit {
        ui.label(crate::i18n::fill(
            "{}: {} m², {} peças.",
            &[&unit_name(unit.id), &num(*m2), n],
        ));
    }
    if est.mortar > 0.0 {
        match est.spec.mix {
            Mix::Bagged => ui.label(crate::i18n::fill(
                "Argamassa: {} m³, {} kg, {} sacos de {} kg.",
                &[
                    &num(est.mortar),
                    &num(est.mortar_kg),
                    &est.bags,
                    &num(est.spec.bag_kg),
                ],
            )),
            Mix::Site => ui.label(crate::i18n::fill(
                "Cimento: {} kg, {} sacos de {} kg; areia: {} m³.",
                &[
                    &num(est.cement_kg),
                    &est.cement_bags,
                    &num(est.spec.cement_kg),
                    &num(est.sand),
                ],
            )),
        };
    }
    if !est.lintels.is_empty() {
        ui.label(crate::i18n::fill(
            "Vergas e contravergas: {} m em {} peças.",
            &[&num(est.lintel_length), &est.lintels.len()],
        ));
    }
    for (name, m2) in &est.other {
        ui.weak(crate::i18n::fill(
            "Não assentadas: {} m² de {}.",
            &[&num(*m2), &family(name)],
        ));
    }
    egui::ScrollArea::vertical()
        .max_height(220.0)
        .show(ui, |ui| {
            egui::Grid::new("masonry-walls")
                .striped(true)
                .show(ui, |ui| {
                    for key in ["Parede", "Tijolo ou bloco", "Comprimento", "Área", "Peças"] {
                        ui.weak(crate::i18n::tr(key));
                    }
                    ui.end_row();
                    for w in &est.walls {
                        ui.label(w.wall.to_string());
                        let name = unit_name(w.unit.id);
                        ui.label(if w.guessed { format!("{name} *") } else { name });
                        ui.label(format!("{} m", num(w.length)));
                        ui.label(format!("{} m²", num(w.area)));
                        ui.label(w.units.to_string());
                        ui.end_row();
                    }
                });
        });
    ui.weak(crate::i18n::tr(
        "Paredes pela linha de centro e altura média, menos portas, janelas e vãos. * Parede sem tipo: tijolo cerâmico pela espessura do núcleo, sem o reboco. Vergas e contravergas passam do vão dos dois lados.",
    ));
}

/// Saves the shopping list [`body`] asked for.
pub(crate) fn export(app: &mut NewEraApp, tab: &mut MasonryTab) {
    let Ok(est) = tab.read(app) else {
        return;
    };
    let bytes = shopping_csv(&est).into_bytes();
    let name = format!("{}-alvenaria.csv", app.document.read().home().name);
    #[cfg(target_arch = "wasm32")]
    match crate::files::save_bytes("CSV", "csv", &name, move || Ok(bytes)) {
        Ok(Some(path)) => app.set_status(crate::i18n::fill("Lista salva em {}", &[&path])),
        Ok(None) => {}
        Err(err) => app.set_status(crate::i18n::fill("⚠ Não foi possível salvar: {}", &[&err])),
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dialog = crate::files::save_dialog("CSV", "csv", &name);
        app.ask_file(dialog, move |app, path| {
            let Some(path) = path else {
                return;
            };
            match std::fs::write(&path, bytes) {
                Ok(()) => {
                    app.set_status(crate::i18n::fill("Lista salva em {}", &[&path.display()]));
                }
                Err(err) => {
                    app.set_status(crate::i18n::fill("⚠ Não foi possível salvar: {}", &[&err]));
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tab counts a brick wall and the list names the bricks and bags.
    #[test]
    fn the_tab_counts_the_walls() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        use newera_core::{Document, Point2, SharedDocument, Wall};
        let mut home = newera_core::Home::default();
        let id = home.new_wall_id();
        let mut w = Wall::new(id, Point2::new(0.0, 0.0), Point2::new(400.0, 0.0));
        w.thickness = 14.0;
        w.height = 270.0;
        w.wall_type = Some("tijolo-9".into());
        home.walls.push(w);
        let document = SharedDocument::new(Document::new(home));
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 900.0))
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        crate::estimate::open(h.state_mut(), crate::estimate::Tab::Masonry);
        h.run_steps(4);
        h.get_by_label("10,8 m² de alvenaria");
        h.get_by_label("Tijolo cerâmico 9 cm: 10,8 m², 284 peças.");
        let mut window = h.state_mut().estimate.take().unwrap();
        let est = window.masonry.read(h.state()).unwrap();
        h.state_mut().estimate = Some(window);
        let csv = shopping_csv(&est);
        assert!(csv.contains("\"Tijolo cerâmico 9 cm\",\"284\",un"), "{csv}");
        assert!(
            csv.contains("\"Argamassa de assentamento, saco de 20 kg\""),
            "{csv}"
        );
    }
}
