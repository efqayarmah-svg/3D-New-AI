//! Autosave and crash recovery on the desktop. Every few minutes (the
//! interval is in Preferências) a project with unsaved changes is written to
//! the app's own folder, each window to a file of its own beside a lock file
//! it holds locked while it runs; saving the project, or closing the window,
//! clears that copy. A copy whose lock nobody holds is work a crash or a
//! power cut took away, and the next window to open offers it back — never
//! one of a window that is still running.
//!
//! The browser editor has its own, `recovery_web`, which mirrors the
//! project into the page's storage a moment after every change: a tab is
//! closed without a question, a window is not. Its strings are the ones
//! said here too.
//!
//! The copy is the project's JSON and where it was saved: the models and
//! images it points at stay where they are, so a restored project finds
//! them where the lost one did.

use serde::{Deserialize, Serialize};

/// Minutes between two autosaves; 0 turns it off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Interval(pub(crate) u32);

impl Default for Interval {
    /// Five minutes: what is lost to a crash is at most that much work.
    fn default() -> Self {
        Self(5)
    }
}

impl Interval {
    /// The choices Preferências offers, off first.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) const CHOICES: [Self; 6] = [Self(0), Self(1), Self(5), Self(10), Self(15), Self(30)];

    /// The choice as the window says it.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn label(self) -> String {
        if self.0 == 0 {
            crate::i18n::tr("Desligado").to_owned()
        } else {
            crate::i18n::fill("A cada {} min", &[&self.0])
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use desktop::*;

#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use std::fs::File;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use newera_core::Document;
    use serde::{Deserialize, Serialize};
    use web_time::Instant;

    use crate::app::NewEraApp;
    use eframe::egui;

    /// What every copy's file name starts with; `<prefix><pid>-<start>-<n>.json`
    /// is the copy of one running window, and `.lock` beside it is held
    /// locked by that window for as long as it runs.
    const PREFIX: &str = "autosave-";

    /// A project as autosaved: its JSON, and where its file and its assets
    /// were.
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub(crate) struct Snapshot {
        /// Format of this file, 1.
        version: u32,
        /// The home's name.
        pub(crate) name: String,
        /// The project file it was opened from or last saved to.
        pub(crate) path: Option<PathBuf>,
        /// The folder its relative assets resolve against.
        pub(crate) asset_dir: Option<PathBuf>,
        /// When it was written, seconds since 1970.
        pub(crate) saved_at: u64,
        /// The project, as a `.newera` file's JSON.
        project: String,
    }

    impl Snapshot {
        /// A copy of `doc` as it is now.
        pub(crate) fn of(doc: &Document) -> Self {
            Self {
                version: 1,
                name: doc.home().name.clone(),
                path: doc.path().map(Path::to_path_buf),
                asset_dir: doc.asset_dir(),
                saved_at: now(),
                project: newera_core::to_project_json(doc),
            }
        }

        /// Puts the copy back into `doc`: the same file and assets as before,
        /// and unsaved, since its file does not have this work yet.
        ///
        /// # Errors
        /// When the JSON is not a project.
        pub(crate) fn restore(&self, doc: &mut Document) -> Result<(), String> {
            let project =
                newera_core::from_project_json(&self.project).map_err(|e| e.to_string())?;
            project.load_into(doc);
            doc.set_path(self.path.clone());
            doc.set_asset_dir(self.asset_dir.clone());
            doc.mark_unsaved();
            Ok(())
        }

        /// Minutes since it was written.
        pub(crate) fn minutes_ago(&self) -> u64 {
            now().saturating_sub(self.saved_at) / 60
        }
    }

    /// Seconds since 1970.
    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    /// Where the copies go: beside the settings. A window built for a test
    /// has none unless the test gives it one, so no test reads or writes the
    /// user's own.
    pub(crate) fn default_dir() -> Option<PathBuf> {
        if cfg!(test) {
            return None;
        }
        Some(eframe::storage_dir("3D New Era AI")?.join("recovery"))
    }

    /// Writes `snapshot` to `path` through a temporary file beside it, made
    /// durable before it takes the name: a crash or a power cut in the
    /// middle leaves the previous copy whole.
    ///
    /// # Errors
    /// When the folder or the file cannot be written.
    pub(crate) fn write(path: &Path, snapshot: &Snapshot) -> std::io::Result<()> {
        use std::io::Write as _;
        let dir = path.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(dir)?;
        let tmp = path.with_extension("json.tmp");
        {
            let mut file = File::create(&tmp)?;
            file.write_all(&serde_json::to_vec(snapshot).map_err(std::io::Error::other)?)?;
            file.sync_all()?;
        }
        std::fs::rename(&tmp, path)?;
        // The rename itself is in the folder: on Unix it lasts once the
        // folder is synced too. Windows has no such call on a folder.
        #[cfg(unix)]
        File::open(dir)?.sync_all()?;
        Ok(())
    }

    /// The copy in `path`, if there is one that can be read.
    pub(crate) fn read(path: &Path) -> Option<Snapshot> {
        let bytes = std::fs::read(path).ok()?;
        match serde_json::from_slice::<Snapshot>(&bytes) {
            Ok(snapshot) if snapshot.version == 1 => Some(snapshot),
            Ok(_) => None,
            Err(err) => {
                tracing::warn!("autosave {} unreadable: {err}", path.display());
                None
            }
        }
    }

    /// Removes a file, saying so when it cannot.
    fn remove(path: &Path) {
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => tracing::warn!("autosave {} not removed: {err}", path.display()),
        }
    }

    /// How many windows this process has opened, so each copy of it has a
    /// name of its own.
    static WINDOWS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

    /// The lock file beside a copy.
    fn lock_of(json: &Path) -> PathBuf {
        json.with_extension("lock")
    }

    /// Opens `path` and locks it for this process, when no other process
    /// holds it: a window that is running holds its own until it exits, and
    /// the system lets go of it when that window crashes.
    fn claim(path: &Path) -> Option<File> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)
            .ok()?;
        file.try_lock().ok()?;
        Some(file)
    }

    /// One copy: its file, and the lock that says who it belongs to.
    #[derive(Debug)]
    pub(crate) struct Copy {
        /// The copy itself.
        pub(crate) json: PathBuf,
        /// Held locked while it is this window's, released before removal.
        lock: Option<File>,
    }

    impl Copy {
        /// Removes the copy and its lock file: the work it held is saved or
        /// let go.
        fn remove(mut self) {
            remove(&self.json);
            // Windows does not remove an open file: the lock goes first.
            drop(self.lock.take());
            remove(&lock_of(&self.json));
        }
    }

    /// A copy a window that is no longer running left behind, with its lock
    /// now held by this one so a second window starting does not offer it
    /// too.
    #[derive(Debug)]
    pub(crate) struct Orphan {
        pub(crate) snapshot: Snapshot,
        pub(crate) copy: Copy,
    }

    /// The copies in `dir` whose windows are gone, newest first, each
    /// claimed by this window. Lock files left with no copy beside them (a
    /// window that crashed before its first autosave) are tidied away.
    fn orphans(dir: &Path, own: Option<&Path>) -> Vec<Orphan> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with(PREFIX) || Some(path.as_path()) == own.map(lock_of).as_deref() {
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str());
            if ext == Some("lock") {
                let json = path.with_extension("json");
                if !json.exists()
                    && let Some(lock) = claim(&path)
                {
                    drop(lock);
                    remove(&path);
                }
                continue;
            }
            if ext != Some("json") || Some(path.as_path()) == own {
                continue;
            }
            let Some(lock) = claim(&lock_of(&path)) else {
                continue; // its window is running
            };
            if let Some(snapshot) = read(&path) {
                found.push(Orphan {
                    snapshot,
                    copy: Copy {
                        json: path,
                        lock: Some(lock),
                    },
                });
            }
        }
        found.sort_by_key(|o| std::cmp::Reverse(o.snapshot.saved_at));
        found
    }

    /// What the window keeps about autosaving.
    #[derive(Debug)]
    pub(crate) struct State {
        /// This window's copy, its lock held from the start; `None` turns
        /// autosave off (a test window, or no folder to write in).
        pub(crate) own: Option<Copy>,
        /// When the last copy was written, or the window opened.
        pub(crate) last: Instant,
        /// The revision this window's copy holds, when it has one on disk.
        pub(crate) revision: Option<u64>,
        /// Copies left by windows that are gone, newest first: the first is
        /// offered, the rest wait for the next launch.
        pub(crate) found: Vec<Orphan>,
        /// The copy brought back, kept until the work in it is saved — not
        /// merely written over by this window's autosave, which may by then
        /// hold another project loaded on top of it.
        pub(crate) restored: Option<Copy>,
    }

    impl State {
        /// The state of a window opening: a copy of its own in `dir`,
        /// locked, and the copies windows that are gone left there.
        pub(crate) fn new(dir: Option<&Path>) -> Self {
            let own = dir.and_then(|dir| {
                std::fs::create_dir_all(dir).ok()?;
                let window = WINDOWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let json = dir.join(format!(
                    "{PREFIX}{}-{}-{window}.json",
                    std::process::id(),
                    now()
                ));
                let lock = claim(&lock_of(&json))?;
                Some(Copy {
                    json,
                    lock: Some(lock),
                })
            });
            let found = match (dir, &own) {
                (Some(dir), Some(own)) => orphans(dir, Some(&own.json)),
                _ => Vec::new(),
            };
            Self {
                own,
                last: Instant::now(),
                revision: None,
                found,
                restored: None,
            }
        }

        /// Offers `snapshot` as if a window that is gone had left it, for a
        /// screenshot of the question.
        #[cfg(test)]
        pub(crate) fn offer(&mut self, snapshot: Snapshot) {
            self.found.push(Orphan {
                snapshot,
                copy: Copy {
                    json: PathBuf::from("autosave-screenshot.json"),
                    lock: None,
                },
            });
        }

        /// Lets this window's copy go: the project was saved, or let go.
        pub(crate) fn clear(&mut self) {
            if let Some(own) = &self.own {
                remove(&own.json);
            }
            self.revision = None;
        }

        /// The project was saved: neither this window's copy nor one it
        /// brought back holds anything its file does not.
        pub(crate) fn saved(&mut self) {
            self.clear();
            if let Some(copy) = self.restored.take() {
                copy.remove();
            }
        }

        /// The window is closing: its copy and its lock file go, and the
        /// copies it claimed but did not bring back wait for the next launch.
        pub(crate) fn close(&mut self) {
            self.clear();
            if let Some(own) = self.own.take() {
                own.remove();
            }
        }
    }

    /// Writes a copy of a project with unsaved changes once the interval
    /// has passed since the last one, and clears the copy once the project
    /// is saved. Runs every frame; most frames it only compares numbers.
    pub(crate) fn tick(app: &mut NewEraApp, ctx: &egui::Context) {
        let Some(path) = app.autosave.own.as_ref().map(|c| c.json.clone()) else {
            return;
        };
        // A copy found at launch is the user's to keep or let go first.
        if !app.autosave.found.is_empty() {
            return;
        }
        let doc = app.document.read();
        if !doc.is_modified() {
            drop(doc);
            if app.autosave.revision.is_some() {
                app.autosave.clear();
            }
            return;
        }
        let minutes = app.settings.autosave.0;
        if minutes == 0 || app.autosave.revision == Some(doc.revision()) {
            return;
        }
        let every = Duration::from_mins(u64::from(minutes));
        let waited = app.autosave.last.elapsed();
        if waited < every {
            ctx.request_repaint_after(every.saturating_sub(waited));
            return;
        }
        let snapshot = Snapshot::of(&doc);
        let revision = doc.revision();
        drop(doc);
        app.autosave.last = Instant::now();
        match write(&path, &snapshot) {
            Ok(()) => app.autosave.revision = Some(revision),
            Err(err) => {
                tracing::warn!("autosave failed: {err}");
                app.set_status(crate::i18n::fill("⚠ Não foi possível salvar: {}", &[&err]));
            }
        }
    }

    /// Asks whether to bring back the copy a window that is gone left.
    /// Returns true while it is still asking. Not while a project is being
    /// opened (from the command line, say): that would land on top of what
    /// was brought back.
    pub(crate) fn ask(app: &mut NewEraApp, ctx: &egui::Context) -> bool {
        let Some(orphan) = app.autosave.found.first() else {
            return false;
        };
        if crate::jobs::busy(app) {
            return true;
        }
        let found = &orphan.snapshot;
        let name = crate::i18n::shown_home(&found.name);
        let minutes = found.minutes_ago();
        let where_from = found.path.as_ref().map(|p| p.display().to_string());
        let mut answer = None;
        let modal = crate::theme::modal(ctx, egui::Id::unique("newera-recover"));
        modal.show(ctx, |ui| {
            ui.set_width(430.0);
            crate::theme::title(ui, crate::i18n::tr("Recuperar projeto"));
            crate::theme::body(ui, |ui| {
                ui.label(crate::i18n::tr(
                    "O programa foi fechado sem salvar este projeto. Uma cópia automática ficou guardada.",
                ));
                ui.add_space(6.0);
                ui.strong(name);
                if let Some(path) = where_from {
                    ui.weak(path);
                }
                ui.weak(crate::i18n::fill("Salvo automaticamente há {} min.", &[&minutes]));
            });
            crate::theme::footer(ui, |ui| {
                if crate::theme::primary(ui, crate::i18n::tr("Recuperar")).clicked() {
                    answer = Some(true);
                }
                if crate::theme::secondary(ui, crate::i18n::tr("Descartar")).clicked() {
                    answer = Some(false);
                }
            });
        });
        let Some(answer) = answer else {
            return true;
        };
        let orphan = app.autosave.found.remove(0);
        // The others wait for the next launch, their locks let go.
        app.autosave.found.clear();
        if !answer {
            orphan.copy.remove();
            return false;
        }
        let restored = orphan.snapshot.restore(&mut app.document.write());
        match restored {
            Ok(()) => {
                app.after_load();
                app.autosave.restored = Some(orphan.copy);
                app.set_status(crate::i18n::tr("Projeto recuperado desta sessão."));
            }
            Err(err) => app.set_status(crate::i18n::fill(
                "⚠ Não foi possível abrir {}: {}",
                &[&crate::i18n::tr("Recuperar projeto"), &err],
            )),
        }
        false
    }

    #[cfg(test)]
    mod tests {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        use newera_core::{Command, SharedDocument, Wall};

        use super::*;

        /// A folder of this test's own under the system's temporary one,
        /// emptied of what an earlier run of it left.
        fn scratch(name: &str) -> PathBuf {
            let dir = std::env::temp_dir().join(format!(
                "newera-autosave-test-{name}-{}",
                std::process::id()
            ));
            forget(&dir);
            dir
        }

        /// Removes the copies and locks a test left in `dir`, and `dir`.
        fn forget(dir: &Path) {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    if entry.file_name().to_string_lossy().starts_with(PREFIX) {
                        remove(&entry.path());
                    }
                }
            }
            let _ = std::fs::remove_dir(dir);
        }

        /// The copies in `dir`.
        fn copies(dir: &Path) -> Vec<PathBuf> {
            std::fs::read_dir(dir)
                .map(|entries| {
                    entries
                        .flatten()
                        .map(|e| e.path())
                        .filter(|p| p.extension().is_some_and(|e| e == "json"))
                        .collect()
                })
                .unwrap_or_default()
        }

        /// A copy as a window that crashed leaves it: no lock held.
        fn left_behind(dir: &Path, doc: &Document) -> PathBuf {
            let json = dir.join(format!("{PREFIX}1-1.json"));
            write(&json, &Snapshot::of(doc)).unwrap();
            json
        }

        /// A document with one wall, unsaved, as if it was drawn in a file.
        fn drawn() -> Document {
            let mut doc = Document::default();
            doc.mark_saved("/projetos/casa.newera");
            let id = doc.new_wall_id();
            doc.execute(Command::insert(Wall::new(
                id,
                newera_core::Point2::new(0.0, 0.0),
                newera_core::Point2::new(300.0, 0.0),
            )))
            .unwrap();
            doc
        }

        /// A copy written and read back restores the walls, the file it
        /// belonged to and the fact that it is not saved there.
        #[test]
        fn a_copy_comes_back_whole_and_unsaved() {
            let dir = scratch("roundtrip");
            let json = left_behind(&dir, &drawn());
            let found = read(&json).expect("the copy is there");
            let mut doc = Document::default();
            found.restore(&mut doc).unwrap();
            assert_eq!(doc.home().walls.len(), 1);
            assert_eq!(doc.path(), Some(Path::new("/projetos/casa.newera")));
            assert!(doc.is_modified());
            forget(&dir);
        }

        /// A window that is running keeps its copy to itself: a second one
        /// starting does not offer it, and offers it once the first is gone.
        #[test]
        fn a_running_windows_copy_is_not_offered() {
            let dir = scratch("instances");
            let mut first = State::new(Some(&dir));
            let own = first.own.as_ref().unwrap().json.clone();
            write(&own, &Snapshot::of(&drawn())).unwrap();
            let second = State::new(Some(&dir));
            assert!(second.found.is_empty(), "the first window is running");
            assert_ne!(second.own.as_ref().unwrap().json, own);
            drop(second);
            // As a crash would: the lock goes with the process, the copy stays.
            drop(first.own.take());
            let third = State::new(Some(&dir));
            assert_eq!(third.found.len(), 1);
            assert_eq!(third.found[0].copy.json, own);
            let fourth = State::new(Some(&dir));
            assert!(fourth.found.is_empty(), "claimed by the third window");
            drop((third, fourth));
            forget(&dir);
        }

        /// An editor whose autosave goes to `dir`, on `doc`.
        fn app(doc: Document, dir: &Path) -> Harness<'static, NewEraApp> {
            let document = SharedDocument::new(doc);
            let dir = dir.to_path_buf();
            let mut h = Harness::builder()
                .with_size(egui::vec2(1280.0, 800.0))
                .with_step_dt(1.0 / 60.0)
                .build_eframe(move |cc| {
                    let mut app = NewEraApp::new(cc, document, None);
                    app.autosave = State::new(Some(&dir));
                    app
                });
            h.run_steps(3);
            h
        }

        /// Unsaved work is copied once the interval has passed, into the
        /// window's own file, and the copy goes once the project is saved.
        #[test]
        fn unsaved_work_is_copied_and_the_copy_cleared_on_save() {
            let dir = scratch("tick");
            let mut h = app(drawn(), &dir);
            assert!(copies(&dir).is_empty(), "not before the interval");
            h.state_mut().autosave.last =
                Instant::now().checked_sub(Duration::from_mins(10)).unwrap();
            h.run_steps(2);
            let own = h.state().autosave.own.as_ref().unwrap().json.clone();
            assert_eq!(read(&own).map(|s| s.name), Some("Nova casa".to_owned()));
            h.state()
                .document
                .write()
                .mark_saved("/projetos/casa.newera");
            h.run_steps(2);
            assert!(copies(&dir).is_empty(), "saved: the copy goes");
            h.state_mut().autosave.close();
            forget(&dir);
        }

        /// Off in Preferências means no copy, however long it waits.
        #[test]
        fn off_writes_nothing() {
            let dir = scratch("off");
            let mut h = app(drawn(), &dir);
            h.state_mut().settings.autosave = super::super::Interval(0);
            h.state_mut().autosave.last = Instant::now()
                .checked_sub(Duration::from_mins(100))
                .unwrap();
            h.run_steps(2);
            assert!(copies(&dir).is_empty());
            h.state_mut().autosave.close();
            forget(&dir);
        }

        /// A copy a crashed window left is offered at launch; Recuperar
        /// brings the work back, and the copy stays until that work is saved
        /// — a project loaded over it, counted as saved, is not a save.
        #[test]
        fn the_copy_left_behind_is_offered_and_kept_until_saved() {
            let dir = scratch("offer");
            let json = left_behind(&dir, &drawn());
            let mut h = app(Document::default(), &dir);
            h.run_steps(2);
            h.get_by_label("Recuperar projeto");
            h.get_by_label("Recuperar").click();
            h.run_steps(3);
            assert!(h.query_by_label("Recuperar projeto").is_none());
            {
                let doc = h.state().document.read();
                assert_eq!(doc.home().walls.len(), 1);
                assert!(doc.is_modified());
            }
            h.state()
                .document
                .write()
                .load(newera_core::Home::default());
            h.run_steps(2);
            assert!(json.exists(), "kept: the restored work was not saved");
            // Work on the project loaded over it is autosaved on its own:
            // that copy does not hold the restored work either.
            {
                let document = h.state().document.clone();
                let mut doc = document.write();
                let id = doc.new_wall_id();
                doc.execute(Command::insert(Wall::new(
                    id,
                    newera_core::Point2::new(0.0, 0.0),
                    newera_core::Point2::new(100.0, 0.0),
                )))
                .unwrap();
            }
            h.state_mut().autosave.last =
                Instant::now().checked_sub(Duration::from_mins(10)).unwrap();
            h.run_steps(2);
            assert!(
                h.state().autosave.revision.is_some(),
                "the new work is copied"
            );
            assert!(
                json.exists(),
                "kept: an autosave of other work is not a save"
            );
            h.state_mut().autosave.saved();
            assert!(!json.exists(), "saved: the copy goes");
            h.state_mut().autosave.close();
            forget(&dir);
        }

        /// While a project opens, the question waits: answered then, the
        /// project opening would land on top of what was brought back.
        #[test]
        fn the_question_waits_for_a_project_being_opened() {
            let dir = scratch("busy");
            left_behind(&dir, &drawn());
            let mut h = app(Document::default(), &dir);
            let (go, wait) = std::sync::mpsc::channel::<()>();
            crate::jobs::start(h.state_mut(), "Abrindo projeto", String::new(), move || {
                let _ = wait.recv();
                Box::new(|_: &mut NewEraApp| {})
            });
            h.run_steps(3);
            assert!(h.query_by_label("Recuperar").is_none(), "not while opening");
            go.send(()).unwrap();
            for _ in 0..20 {
                h.run_steps(1);
                if !crate::jobs::busy(h.state()) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            h.run_steps(3);
            h.get_by_label("Recuperar");
            h.state_mut().autosave.close();
            drop(h);
            forget(&dir);
        }

        /// Descartar lets the copy go for good.
        #[test]
        fn discarding_the_copy_removes_it() {
            let dir = scratch("discard");
            let json = left_behind(&dir, &drawn());
            let mut h = app(Document::default(), &dir);
            h.run_steps(2);
            h.get_by_label("Descartar").click();
            h.run_steps(3);
            assert!(!json.exists());
            assert!(!lock_of(&json).exists());
            assert!(h.state().document.read().home().walls.is_empty());
            h.state_mut().autosave.close();
            forget(&dir);
        }
    }
}
