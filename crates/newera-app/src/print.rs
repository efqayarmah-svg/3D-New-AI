//! "Imprimir…": the page setup — paper, orientation, scale and what goes on
//! the pages (the plan of the storey on show, its furniture list as a table,
//! the 3D view) — and a PDF made from it.
//!
//! egui has no print dialog of its own, and the system's is out of reach of
//! a window drawn by the GPU, so printing goes through the PDF: on Linux and
//! macOS it is handed to the CUPS spooler (`lp`, or `lpr`), on Windows to
//! the program the system prints PDFs with; where neither works it opens in
//! the system's PDF viewer, to print from there. In the browser it opens in
//! a tab of its own, where the browser's print is a click away. "Salvar
//! PDF…" keeps the file instead.

use eframe::egui;
use newera_core::{Home, LengthUnit};
use newera_draw::{PdfOptions, PdfPage, SceneOptions, plan_scene};

use crate::app::NewEraApp;
use crate::furniture_list::Column;
use crate::icon;

/// Paper the pages are printed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Paper {
    #[default]
    A4,
    A3,
    Letter,
}

impl Paper {
    /// Every paper, in the order the window lists them.
    const ALL: [Self; 3] = [Self::A4, Self::A3, Self::Letter];

    /// Width and height upright, cm.
    const fn size_cm(self) -> [f64; 2] {
        match self {
            Self::A4 => [21.0, 29.7],
            Self::A3 => [29.7, 42.0],
            Self::Letter => [21.59, 27.94],
        }
    }

    /// The paper's name.
    fn label(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::A3 => "A3",
            Self::Letter => crate::i18n::tr("Carta (Letter)"),
        }
    }

    /// The paper closest to `[width, height]` in points (Sweet Home 3D's
    /// page setup), whichever way round.
    fn nearest(points: [f64; 2]) -> Self {
        let cm = points.map(|p| p / 72.0 * 2.54);
        let (short, long) = (cm[0].min(cm[1]), cm[0].max(cm[1]));
        Self::ALL
            .into_iter()
            .min_by(|a, b| {
                let off = |p: Self| {
                    let [w, h] = p.size_cm();
                    (w - short).abs() + (h - long).abs()
                };
                off(*a).total_cmp(&off(*b))
            })
            .unwrap_or_default()
    }
}

/// How large the plan is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Scale {
    /// As large as the page takes.
    #[default]
    Fit,
    /// 1:50.
    Fifty,
    /// 1:100.
    Hundred,
}

impl Scale {
    /// Every scale, in the order the window lists them.
    const ALL: [Self; 3] = [Self::Fit, Self::Fifty, Self::Hundred];

    /// The denominator, `None` to fit the page.
    const fn denominator(self) -> Option<f64> {
        match self {
            Self::Fit => None,
            Self::Fifty => Some(50.0),
            Self::Hundred => Some(100.0),
        }
    }

    /// The scale as the window says it.
    fn label(self) -> &'static str {
        match self {
            Self::Fit => crate::i18n::tr("Ajustada à folha"),
            Self::Fifty => "1:50",
            Self::Hundred => "1:100",
        }
    }
}

/// The page setup.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PrintWindow {
    pub(crate) paper: Paper,
    pub(crate) landscape: bool,
    pub(crate) scale: Scale,
    /// The plan of the storey on show.
    pub(crate) plan: bool,
    /// Its furniture, as a table.
    pub(crate) furniture: bool,
    /// The 3D view as it is on screen.
    pub(crate) view_3d: bool,
}

impl Default for PrintWindow {
    /// A4 landscape, the plan fitted to it, with the furniture list; the 3D
    /// view where it can be drawn.
    fn default() -> Self {
        Self {
            paper: Paper::A4,
            landscape: true,
            scale: Scale::Fit,
            plan: true,
            furniture: true,
            view_3d: cfg!(not(target_arch = "wasm32")),
        }
    }
}

impl PrintWindow {
    /// The page setup a home brought with it (an imported Sweet Home 3D
    /// file keeps one), or the default.
    pub(crate) fn for_home(home: &Home) -> Self {
        let Some(print) = &home.print else {
            return Self::default();
        };
        let scale = match print.plan_scale {
            Some(s) if (s - 0.02).abs() < 1e-6 => Scale::Fifty,
            Some(s) if (s - 0.01).abs() < 1e-6 => Scale::Hundred,
            _ => Scale::Fit,
        };
        Self {
            paper: Paper::nearest([print.paper_width, print.paper_height]),
            landscape: !matches!(print.orientation, newera_core::PaperOrientation::Portrait),
            scale,
            plan: print.plan,
            furniture: print.furniture,
            view_3d: print.view_3d && cfg!(not(target_arch = "wasm32")),
        }
    }

    /// The PDF options of this setup for a home called `title`.
    fn options(&self, title: &str) -> PdfOptions {
        let [w, h] = self.paper.size_cm();
        PdfOptions {
            paper_cm: if self.landscape { [h, w] } else { [w, h] },
            scale: self.scale.denominator(),
            title: title.to_owned(),
            ..PdfOptions::default()
        }
    }

    /// Whether anything is asked for at all.
    fn has_pages(&self) -> bool {
        self.plan || self.furniture || self.view_3d
    }
}

/// What a print is made from, taken from the window when the button is
/// pressed: the work runs without the document.
pub(crate) struct Sheet {
    pub(crate) setup: PrintWindow,
    pub(crate) home: Home,
    pub(crate) assets: Option<std::path::PathBuf>,
    pub(crate) view: newera_render::View,
    pub(crate) unit: LengthUnit,
    /// Pixels of the 3D view's picture, wide by high.
    pub(crate) picture: [u32; 2],
}

impl Sheet {
    /// The PDF: the pages asked for, in the order plan, list, 3D.
    pub(crate) fn pdf(&self) -> Vec<u8> {
        let level = self.home.current_level();
        let shown = self.home.level_view(level);
        let title = crate::i18n::shown_home(&self.home.name);
        let scene = plan_scene(
            &shown,
            &SceneOptions {
                unit: self.unit,
                show_background: true,
                ..SceneOptions::default()
            },
        );
        let mut pages = Vec::new();
        if self.setup.plan {
            pages.push(PdfPage::Plan(&scene));
        }
        if self.setup.furniture {
            let columns: Vec<Column> = PRINTED.to_vec();
            let rows = newera_core::inventory::rows(&self.home, false);
            pages.push(PdfPage::Table {
                title: format!("{} · {title}", crate::i18n::tr("Lista de móveis")),
                columns: columns.iter().map(|c| c.label().to_owned()).collect(),
                widths: columns.iter().map(|c| c.print_width()).collect(),
                rows: rows
                    .iter()
                    .map(|r| columns.iter().map(|c| c.cell(r, self.unit)).collect())
                    .collect(),
            });
        }
        if self.setup.view_3d
            && let Some(jpeg) = self.picture()
        {
            pages.push(PdfPage::Image {
                title: format!("{} · {title}", crate::i18n::tr("Vista 3D")),
                jpeg,
                width: self.picture[0],
                height: self.picture[1],
            });
        }
        newera_draw::to_pdf_pages(&pages, &self.setup.options(&title))
    }

    /// The 3D view drawn in software, as a JPEG.
    fn picture(&self) -> Option<Vec<u8>> {
        newera_core::progress::step("Montando o modelo 3D", 0, 0);
        let [w, h] = self.picture;
        let image =
            newera_render::render_home(&self.home, &self.view, w, h, self.assets.as_deref());
        let rgb = image::DynamicImage::ImageRgba8(image).into_rgb8();
        let mut out = std::io::Cursor::new(Vec::new());
        rgb.write_to(&mut out, image::ImageFormat::Jpeg).ok()?;
        Some(out.into_inner())
    }
}

/// The columns of the printed furniture list: the storey is the page's own.
const PRINTED: [Column; 11] = [
    Column::Name,
    Column::Catalog,
    Column::Width,
    Column::Depth,
    Column::Height,
    Column::Elevation,
    Column::Angle,
    Column::Color,
    Column::Room,
    Column::Brand,
    Column::Price,
];

/// What the window's buttons ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Print,
    SavePdf,
}

/// Draws the window while it is open.
pub(crate) fn show(app: &mut NewEraApp, ctx: &egui::Context) {
    let Some(mut window) = app.print.take() else {
        return;
    };
    let mut open = true;
    let mut action = None;
    egui::Window::new(format!("{} {}", icon::PRINTER, crate::i18n::tr("Imprimir")))
        .id(egui::Id::unique("print-window"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
        .show(ctx, |ui| {
            egui::Grid::new("print-grid")
                .num_columns(2)
                .spacing([16.0, 10.0])
                .show(ui, |ui| {
                    ui.label(crate::i18n::tr("Papel"));
                    ui.horizontal(|ui| {
                        for paper in Paper::ALL {
                            ui.radio_value(&mut window.paper, paper, paper.label());
                        }
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Orientação"));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut window.landscape, false, crate::i18n::tr("Retrato"));
                        ui.radio_value(&mut window.landscape, true, crate::i18n::tr("Paisagem"));
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Escala da planta"));
                    ui.horizontal(|ui| {
                        for scale in Scale::ALL {
                            ui.radio_value(&mut window.scale, scale, scale.label());
                        }
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Incluir"));
                    ui.vertical(|ui| {
                        ui.checkbox(&mut window.plan, crate::i18n::tr("Planta do pavimento"));
                        ui.checkbox(&mut window.furniture, crate::i18n::tr("Lista de móveis"));
                        ui.add_enabled_ui(cfg!(not(target_arch = "wasm32")), |ui| {
                            ui.checkbox(&mut window.view_3d, crate::i18n::tr("Vista 3D"))
                                .on_disabled_hover_text(crate::i18n::tr(
                                    "Disponível no aplicativo para desktop.",
                                ));
                        });
                    });
                    ui.end_row();
                });
            ui.add_space(6.0);
            ui.weak(if cfg!(target_arch = "wasm32") {
                crate::i18n::tr("O PDF abre numa aba nova; imprima de lá.")
            } else {
                crate::i18n::tr(
                    "O PDF vai para a impressora padrão do sistema; sem ela, abre no visualizador de PDF.",
                )
            });
            ui.separator();
            ui.add_enabled_ui(window.has_pages() && !crate::jobs::busy(app), |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .button(format!("{} {}", icon::PRINTER, crate::i18n::tr("Imprimir")))
                        .clicked()
                    {
                        action = Some(Action::Print);
                    }
                    if ui
                        .button(format!("{} {}", icon::EXPORT, crate::i18n::tr("Salvar PDF…")))
                        .clicked()
                    {
                        action = Some(Action::SavePdf);
                    }
                });
            });
        });
    if let Some(action) = action {
        let sheet = sheet(app, &window);
        match action {
            Action::Print => print(app, sheet),
            Action::SavePdf => save(app, sheet),
        }
        open = false;
    }
    if open {
        app.print = Some(window);
    }
}

/// What the pages are made from, as the window shows it now.
fn sheet(app: &NewEraApp, setup: &PrintWindow) -> Sheet {
    let (home, assets) = {
        let doc = app.document.read();
        (doc.home().clone(), doc.asset_dir())
    };
    Sheet {
        setup: setup.clone(),
        home,
        assets,
        view: app.scene.current_view(),
        unit: app.unit(),
        picture: [1600, 1200],
    }
}

/// Makes the PDF in the background and sends it to the printer.
#[cfg(not(target_arch = "wasm32"))]
fn print(app: &mut NewEraApp, sheet: Sheet) {
    let name = sheet.home.name.clone();
    crate::jobs::start(
        app,
        crate::i18n::tr("Imprimindo"),
        name.clone(),
        move || {
            newera_core::progress::step("Desenhando a planta", 0, 0);
            let bytes = sheet.pdf();
            let written = print_file(&std::env::temp_dir(), &name, &bytes);
            let file = written
                .as_ref()
                .map_or_else(|_| std::path::PathBuf::new(), Clone::clone);
            let sent = written
                .map_err(|e| e.to_string())
                .and_then(|file| spool(&file));
            Box::new(move |app: &mut NewEraApp| {
                match sent {
                Ok(Sent::Printer) => app.set_status(crate::i18n::tr("Enviado para a impressora.")),
                // Handed over, not known to be open: the viewer is not waited
            // for, so the file's place is said too, to open it by hand.
            Ok(Sent::Viewer) => app.set_status(crate::i18n::fill(
                    "Sem impressora pelo sistema: o PDF foi entregue ao visualizador de PDF; se ele não abrir, abra o arquivo {}",
                    &[&file.display()],
                )),
                Err(err) => app.set_status(crate::i18n::fill("⚠ Falha ao imprimir: {}", &[&err])),
            }
            })
        },
    );
}

/// In the browser the PDF opens in a tab of its own, for the browser's print.
/// It takes the sheet as the desktop one does, which moves it to a thread.
#[cfg(target_arch = "wasm32")]
#[allow(clippy::needless_pass_by_value)]
fn print(app: &mut NewEraApp, sheet: Sheet) {
    let name = format!("{}.pdf", file_stem(&sheet.home.name));
    let bytes = sheet.pdf();
    match crate::files::open_in_tab(&name, &bytes, "application/pdf") {
        Ok(crate::files::Shown::Tab) => {
            app.set_status(crate::i18n::tr("O PDF abre numa aba nova; imprima de lá."));
        }
        Ok(crate::files::Shown::Downloaded) => app.set_status(crate::i18n::tr(
            "O navegador não abriu a aba nova: o PDF foi baixado; imprima de lá.",
        )),
        Err(err) => app.set_status(crate::i18n::fill("⚠ Falha ao imprimir: {}", &[&err])),
    }
}

/// Keeps the PDF where the user says: a save dialog on the desktop, a
/// download in the browser.
fn save(app: &mut NewEraApp, sheet: Sheet) {
    let name = format!("{}.pdf", file_stem(&sheet.home.name));
    #[cfg(target_arch = "wasm32")]
    match crate::files::save_bytes("PDF", "pdf", &name, move || Ok(sheet.pdf())) {
        Ok(Some(path)) => app.set_status(crate::i18n::fill("Planta exportada para {}", &[&path])),
        Ok(None) => {}
        Err(err) => app.set_status(crate::i18n::fill("⚠ Falha ao exportar: {}", &[&err])),
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dialog = crate::files::save_dialog("PDF", "pdf", &name);
        app.ask_file(dialog, move |app, path| {
            let Some(mut path) = path else {
                return;
            };
            // Something else started while the dialog was open: say so
            // rather than leave the choice with no PDF and no word.
            if crate::jobs::busy(app) {
                app.set_status(crate::i18n::tr(
                    "⚠ Outra tarefa estava em andamento: o PDF não foi salvo. Tente de novo.",
                ));
                return;
            }
            if path.extension().is_none() {
                path.set_extension("pdf");
            }
            let file = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            crate::jobs::start(app, crate::i18n::tr("Exportando"), file, move || {
                newera_core::progress::step("Desenhando a planta", 0, 0);
                let done = std::fs::write(&path, sheet.pdf()).map_err(|e| e.to_string());
                Box::new(move |app: &mut NewEraApp| match done {
                    Ok(()) => app.set_status(crate::i18n::fill(
                        "Planta exportada para {}",
                        &[&path.display()],
                    )),
                    Err(err) => {
                        app.set_status(crate::i18n::fill("⚠ Falha ao exportar: {}", &[&err]));
                    }
                })
            });
        });
    }
}

/// A home's name as part of a file name: no separators or characters a file
/// system refuses.
fn file_stem(name: &str) -> String {
    let stem: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let stem = stem.trim();
    if stem.is_empty() {
        "projeto".to_owned()
    } else {
        stem.to_owned()
    }
}

/// Writes `bytes` to a file of its own in `dir`, named after the home and
/// made new (never one already there): a second print does not reopen a
/// file the first one's viewer or spooler may still hold, and the name is
/// not one another program could have put there first.
///
/// # Errors
/// When no file can be created in `dir`.
#[cfg(not(target_arch = "wasm32"))]
fn print_file(
    dir: &std::path::Path,
    name: &str,
    bytes: &[u8],
) -> std::io::Result<std::path::PathBuf> {
    use std::io::Write as _;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let stem = file_stem(name);
    let mut last = None;
    for attempt in 0..32u32 {
        let path = dir.join(format!(
            "newera-print-{stem}-{}-{stamp}-{attempt}.pdf",
            std::process::id()
        ));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        // Readable by its owner alone: a shared temporary folder is not a
        // place to leave somebody's plan open to every account.
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        match options.open(&path) {
            Ok(mut file) => {
                file.write_all(bytes)?;
                return Ok(path);
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => last = Some(err),
            Err(err) => return Err(err),
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("no print file")))
}

/// A path as a PowerShell single-quoted string. PowerShell ends such a
/// string at any of its single quotes — the typographic ones too — and
/// takes each doubled as one of itself.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn powershell_quoted(text: &str) -> String {
    let mut out = String::from("'");
    for c in text.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            out.push(c);
        }
        out.push(c);
    }
    out.push('\'');
    out
}

/// Starts `program` without waiting for it to end; a thread of its own
/// collects it when it does. False when it could not be started.
#[cfg(not(any(target_arch = "wasm32", windows)))]
fn launched(program: &str, args: &[&std::ffi::OsStr]) -> bool {
    use std::process::{Command, Stdio};
    match Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            true
        }
        Err(_) => false,
    }
}

/// Where a print went.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sent {
    /// To the system's print queue.
    Printer,
    /// Handed to the system's PDF viewer, to be printed from there; whether
    /// it opened is not waited for.
    Viewer,
}

/// Hands `file` to the system's printing, or to its PDF viewer when there
/// is no printing to hand it to.
///
/// # Errors
/// When neither takes it.
#[cfg(not(target_arch = "wasm32"))]
fn spool(file: &std::path::Path) -> Result<Sent, String> {
    use std::process::{Command, Stdio};
    let ran = |program: &str, args: &[&std::ffi::OsStr]| {
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    #[cfg(not(windows))]
    let path = file.as_os_str();
    #[cfg(windows)]
    {
        // The program PDFs are opened with prints them to the default
        // printer through the shell's "print" verb.
        // One argument, quoted by PowerShell's own rules: `cmd /C start`
        // would be handed a path re-quoted by Rust's rules, which cmd reads
        // its own way.
        let quoted = powershell_quoted(&file.display().to_string());
        let shell = |command: String| {
            ran(
                "powershell",
                &[
                    "-NoProfile".as_ref(),
                    "-NonInteractive".as_ref(),
                    "-Command".as_ref(),
                    command.as_ref(),
                ],
            )
        };
        if shell(format!("Start-Process -FilePath {quoted} -Verb Print")) {
            return Ok(Sent::Printer);
        }
        if shell(format!("Start-Process -FilePath {quoted}")) {
            return Ok(Sent::Viewer);
        }
    }
    #[cfg(not(windows))]
    {
        // CUPS, on Linux and macOS alike; `lpr` where `lp` is not there.
        if ran("lp", &[path]) || ran("lpr", &[path]) {
            return Ok(Sent::Printer);
        }
        let viewer = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        // Started, not waited for: `xdg-open` can stay as long as the viewer
        // it opened, and the print job would stay busy with it.
        if launched(viewer, &[path]) {
            return Ok(Sent::Viewer);
        }
    }
    Err(crate::i18n::tr("nenhuma impressora nem visualizador de PDF encontrados").to_owned())
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use newera_core::{Command, Document, Furniture, Point2, SharedDocument};

    use super::*;

    /// An editor with a sofa, settled for a few frames.
    fn app() -> Harness<'static, NewEraApp> {
        let mut doc = Document::default();
        let id = doc.new_furniture_id();
        doc.execute(Command::insert(Furniture {
            id,
            catalog: "sofa".into(),
            name: "Sofá".into(),
            position: Point2::new(100.0, 100.0),
            width: 200.0,
            depth: 90.0,
            height: 80.0,
            ..Furniture::default()
        }))
        .unwrap();
        let document = SharedDocument::new(doc);
        let mut h = Harness::builder()
            .with_size(egui::vec2(1280.0, 800.0))
            .with_step_dt(1.0 / 60.0)
            .build_eframe(move |cc| NewEraApp::new(cc, document, None));
        h.run_steps(5);
        h
    }

    /// Arquivo → Imprimir… opens the page setup with what it can include.
    #[test]
    fn the_file_menu_opens_the_page_setup() {
        let mut h = app();
        h.get_by_label("Arquivo").click();
        h.run_steps(3);
        h.get_by_label_contains("Imprimir…").click();
        h.run_steps(4);
        assert!(h.state().print.is_some());
        h.get_by_label("Planta do pavimento");
        h.get_by_label_contains("Salvar PDF…");
        h.get_by_label("Retrato").click();
        h.run_steps(3);
        assert_eq!(h.state().print.as_ref().map(|p| p.landscape), Some(false));
    }

    /// The pages asked for are the pages made: the plan, the furniture
    /// table with the piece in it, and the 3D view as a picture.
    #[test]
    fn the_pdf_holds_the_pages_asked_for() {
        let h = app();
        let mut sheet = sheet(h.state(), &PrintWindow::default());
        sheet.picture = [64, 48];
        let pdf = sheet.pdf();
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/Count 3"), "plan, list and 3D");
        assert!(text.contains("<00E1>"), "the sofa's á is set in the font");
        assert!(text.contains("/DCTDecode"));
        assert!(
            text.contains("/MediaBox [0 0 841.89 595.28]"),
            "A4 landscape"
        );
        sheet.setup.view_3d = false;
        sheet.setup.plan = false;
        let text = String::from_utf8_lossy(&sheet.pdf()).into_owned();
        assert!(text.contains("/Count 1"));
        assert!(!text.contains("/DCTDecode"));
    }

    /// A page setup imported from Sweet Home 3D comes up as it was saved.
    #[test]
    fn an_imported_page_setup_is_kept() {
        let mut home = Home::default();
        home.print = Some(newera_core::PrintSettings {
            orientation: newera_core::PaperOrientation::Portrait,
            paper_width: 842.0,
            paper_height: 1191.0,
            margins: [0.0; 4],
            furniture: false,
            plan: true,
            view_3d: false,
            plan_scale: Some(0.01),
            header: None,
            footer: None,
            levels: None,
        });
        let setup = PrintWindow::for_home(&home);
        assert_eq!(setup.paper, Paper::A3);
        assert!(!setup.landscape);
        assert_eq!(setup.scale, Scale::Hundred);
        assert!(!setup.furniture);
    }

    /// Each print gets a file of its own, and a quote of any kind in a path
    /// stays inside PowerShell's string.
    #[test]
    fn print_files_are_new_and_paths_quoted() {
        let dir = std::env::temp_dir();
        let a = print_file(&dir, "Casa", b"%PDF-a").unwrap();
        let b = print_file(&dir, "Casa", b"%PDF-b").unwrap();
        assert_ne!(a, b);
        assert_eq!(std::fs::read(&b).unwrap(), b"%PDF-b");
        for file in [a, b] {
            let _ = std::fs::remove_file(file);
        }
        assert_eq!(
            powershell_quoted("C:\\Users\\O'Neil\\Joana\u{2019}s.pdf"),
            "'C:\\Users\\O''Neil\\Joana\u{2019}\u{2019}s.pdf'"
        );
    }

    /// A print file is its owner's alone.
    #[cfg(unix)]
    #[test]
    fn print_files_are_readable_by_their_owner_only() {
        use std::os::unix::fs::PermissionsExt as _;
        let file = print_file(&std::env::temp_dir(), "Privada", b"%PDF").unwrap();
        let mode = std::fs::metadata(&file).unwrap().permissions().mode();
        let _ = std::fs::remove_file(&file);
        assert_eq!(mode & 0o777, 0o600);
    }

    /// A viewer is started, not waited for: a program that runs on returns
    /// at once, and one that does not exist says so.
    #[cfg(all(unix, not(target_arch = "wasm32")))]
    #[test]
    fn the_viewer_is_not_waited_for() {
        let started = std::time::Instant::now();
        assert!(launched("sleep", &["3".as_ref()]));
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        assert!(!launched("newera-no-such-viewer", &[]));
    }

    /// File names keep letters and lose separators.
    #[test]
    fn file_names_are_safe() {
        assert_eq!(file_stem("Casa/Praia: 2"), "Casa_Praia_ 2");
        assert_eq!(file_stem("  "), "projeto");
    }
}
