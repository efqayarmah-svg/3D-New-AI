//! Grouping and lining up the pieces picked on the plan, from the Editar
//! menu and its keys: Agrupar (Ctrl+G), Desagrupar (Ctrl+Shift+G), and the
//! "Alinhar e distribuir" submenu. Each is one undoable step, the same
//! `newera_core::arrange` functions the MCP `arrange` tool calls.

use eframe::egui;
use newera_core::arrange::{self, Edge};
use newera_core::{Axis, Command, ElementId, FurnitureId};

use crate::app::{NewEraApp, menu_item};
use crate::icon;

/// A way of lining pieces up, as the submenu lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Alignment {
    Left,
    CenterX,
    Right,
    Top,
    CenterY,
    Bottom,
}

impl Alignment {
    /// Every alignment, in the order the submenu lists them.
    const ALL: [Self; 6] = [
        Self::Left,
        Self::CenterX,
        Self::Right,
        Self::Top,
        Self::CenterY,
        Self::Bottom,
    ];

    /// The axis it moves pieces along and the edge it holds them by. The
    /// plan's y grows down, so its top is the low edge.
    const fn axis_edge(self) -> (Axis, Edge) {
        match self {
            Self::Left => (Axis::X, Edge::Low),
            Self::CenterX => (Axis::X, Edge::Middle),
            Self::Right => (Axis::X, Edge::High),
            Self::Top => (Axis::Y, Edge::Low),
            Self::CenterY => (Axis::Y, Edge::Middle),
            Self::Bottom => (Axis::Y, Edge::High),
        }
    }

    /// The menu entry: icon and words.
    fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Left => (icon::ALIGN_LEFT, crate::i18n::tr("Alinhar à esquerda")),
            Self::CenterX => (
                icon::ALIGN_CENTER_HORIZONTAL,
                crate::i18n::tr("Centralizar na horizontal"),
            ),
            Self::Right => (icon::ALIGN_RIGHT, crate::i18n::tr("Alinhar à direita")),
            Self::Top => (icon::ALIGN_TOP, crate::i18n::tr("Alinhar em cima")),
            Self::CenterY => (
                icon::ALIGN_CENTER_VERTICAL,
                crate::i18n::tr("Centralizar na vertical"),
            ),
            Self::Bottom => (icon::ALIGN_BOTTOM, crate::i18n::tr("Alinhar embaixo")),
        }
    }
}

impl NewEraApp {
    /// The pieces picked on the plan, groups as one: the parts of a group
    /// are not on the plan on their own.
    pub(crate) fn selected_pieces(&self) -> Vec<FurnitureId> {
        let doc = self.document.read();
        self.selection
            .iter()
            .filter_map(|id| match id {
                ElementId::Furniture(f) if doc.home().furniture.iter().any(|p| p.id == *f) => {
                    Some(*f)
                }
                _ => None,
            })
            .collect()
    }

    /// The groups among the picked pieces.
    fn selected_groups(&self) -> Vec<FurnitureId> {
        // Read before the document is locked here: `selected_pieces` locks
        // it too, and a lock taken twice on one thread can wait forever on
        // a writer queued between the two.
        let pieces = self.selected_pieces();
        let doc = self.document.read();
        pieces
            .into_iter()
            .filter(|id| {
                doc.home()
                    .piece(*id)
                    .is_some_and(newera_core::Furniture::is_group)
            })
            .collect()
    }

    /// Joins the picked pieces into a group, which is then what is picked.
    pub(crate) fn group_selection(&mut self) {
        let ids: Vec<ElementId> = self
            .selected_pieces()
            .into_iter()
            .map(ElementId::from)
            .collect();
        if ids.len() < 2 {
            return;
        }
        let mut made = None;
        self.run(|doc| {
            made = Some(arrange::group(doc, &ids, crate::i18n::tr("Grupo"))?);
            Ok(())
        });
        if let Some(id) = made {
            self.selection = std::iter::once(ElementId::from(id)).collect();
        }
    }

    /// Puts the parts of the picked groups back on the plan, picked.
    pub(crate) fn ungroup_selection(&mut self) {
        let groups = self.selected_groups();
        if groups.is_empty() {
            return;
        }
        let mut parts = Vec::new();
        // What `arrange::ungroup` does to one group, done to all of them in
        // one undo step.
        self.run(|doc| {
            let mut commands = Vec::new();
            for id in &groups {
                let Some(group) = doc.home().piece(*id).cloned() else {
                    continue;
                };
                parts.extend(group.children.iter().map(|c| c.id));
                commands.push(Command::remove(*id));
                commands.extend(group.children.into_iter().map(Command::insert));
            }
            doc.execute(Command::Batch { commands })
        });
        if !parts.is_empty() {
            self.selection = parts.into_iter().map(ElementId::from).collect();
        }
    }

    /// Lines the picked pieces up with one another.
    pub(crate) fn align_selection(&mut self, alignment: Alignment) {
        let ids = self.selected_pieces();
        if ids.len() < 2 {
            return;
        }
        let (axis, edge) = alignment.axis_edge();
        self.run(|doc| arrange::align_together(doc, &ids, axis, edge).map(|_| ()));
    }

    /// Evens out the gaps between the picked pieces along `axis`.
    pub(crate) fn distribute_selection(&mut self, axis: Axis) {
        let ids = self.selected_pieces();
        if ids.len() < 3 {
            return;
        }
        self.run(|doc| arrange::distribute_evenly(doc, &ids, axis).map(|_| ()));
    }
}

/// The Editar menu's entries for groups and alignment.
pub(crate) fn menu(app: &mut NewEraApp, ui: &mut egui::Ui) {
    let pieces = app.selected_pieces().len();
    let groups = app.selected_groups().len();
    if menu_item(
        ui,
        icon::SELECTION_PLUS,
        crate::i18n::tr("Agrupar"),
        "Ctrl+G",
        pieces >= 2,
    ) {
        app.group_selection();
    }
    if menu_item(
        ui,
        icon::SELECTION_SLASH,
        crate::i18n::tr("Desagrupar"),
        "Ctrl+Shift+G",
        groups > 0,
    ) {
        app.ungroup_selection();
    }
    ui.add_enabled_ui(pieces >= 2, |ui| {
        ui.menu_button(
            format!(
                "{} {}",
                icon::ALIGN_LEFT,
                crate::i18n::tr("Alinhar e distribuir")
            ),
            |ui| {
                for alignment in Alignment::ALL {
                    let (glyph, label) = alignment.label();
                    if menu_item(ui, glyph, label, "", true) {
                        app.align_selection(alignment);
                    }
                    if alignment == Alignment::Right {
                        ui.separator();
                    }
                }
                ui.separator();
                if menu_item(
                    ui,
                    icon::COLUMNS,
                    crate::i18n::tr("Distribuir na horizontal"),
                    "",
                    pieces >= 3,
                ) {
                    app.distribute_selection(Axis::X);
                }
                if menu_item(
                    ui,
                    icon::ROWS,
                    crate::i18n::tr("Distribuir na vertical"),
                    "",
                    pieces >= 3,
                ) {
                    app.distribute_selection(Axis::Y);
                }
            },
        );
    });
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use newera_core::{Command, Document, Furniture, Point2, SharedDocument};

    use super::*;

    /// An editor with three boxes in a loose row, all of them picked.
    fn app() -> Harness<'static, NewEraApp> {
        let mut doc = Document::default();
        for (x, y) in [(0.0, 0.0), (130.0, 40.0), (400.0, 20.0)] {
            let id = doc.new_furniture_id();
            doc.execute(Command::insert(Furniture {
                id,
                catalog: "box".into(),
                name: format!("Caixa {x}"),
                position: Point2::new(x, y),
                width: 60.0,
                depth: 40.0,
                height: 50.0,
                ..Furniture::default()
            }))
            .unwrap();
        }
        let document = SharedDocument::new(doc);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .with_step_dt(1.0 / 60.0)
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(3);
        h.state_mut().select_all();
        h.run_steps(2);
        h
    }

    /// The pieces' centers on the plan.
    fn centers(h: &Harness<'_, NewEraApp>) -> Vec<(f64, f64)> {
        h.state()
            .document
            .read()
            .home()
            .furniture
            .iter()
            .map(|f| (f.position.x, f.position.y))
            .collect()
    }

    /// Ctrl+G groups the picked pieces into one, undone in one step;
    /// Ctrl+Shift+G puts them back.
    #[test]
    fn ctrl_g_groups_and_ctrl_shift_g_ungroups() {
        let mut h = app();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::G);
        h.run_steps(3);
        {
            let doc = h.state().document.read();
            assert_eq!(doc.home().furniture.len(), 1);
            assert!(doc.home().furniture[0].is_group());
        }
        assert_eq!(h.state().selection.len(), 1, "the group is picked");
        h.key_press_modifiers(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::G,
        );
        h.run_steps(3);
        assert_eq!(h.state().document.read().home().furniture.len(), 3);
        assert_eq!(h.state().selection.len(), 3, "the parts are picked");
        h.state_mut().run(Document::undo);
        assert_eq!(h.state().document.read().home().furniture.len(), 1);
    }

    /// Editar → Agrupar does what Ctrl+G does.
    #[test]
    fn the_edit_menu_groups() {
        let mut h = app();
        h.get_by_label("Editar").click();
        h.run_steps(3);
        h.get_by_label_contains("Agrupar").click();
        h.run_steps(3);
        assert_eq!(h.state().document.read().home().furniture.len(), 1);
    }

    /// Editar → Alinhar e distribuir lines the tops up and evens the gaps.
    #[test]
    fn the_edit_menu_aligns_and_distributes() {
        let mut h = app();
        h.get_by_label("Editar").click();
        h.run_steps(3);
        h.get_by_label_contains("Alinhar e distribuir").hover();
        h.run_steps(3);
        h.get_by_label_contains("Alinhar em cima").click();
        h.run_steps(3);
        assert!(
            centers(&h).iter().all(|(_, y)| (*y - 0.0).abs() < 1e-9),
            "{:?}",
            centers(&h)
        );
        h.state_mut().distribute_selection(Axis::X);
        let xs: Vec<f64> = centers(&h).iter().map(|(x, _)| *x).collect();
        assert!((xs[1] - 200.0).abs() < 1e-9, "{xs:?}");
        h.state_mut().run(Document::undo);
        h.state_mut().run(Document::undo);
        assert!((centers(&h)[1].1 - 40.0).abs() < 1e-9, "each one undoes");
    }
}
