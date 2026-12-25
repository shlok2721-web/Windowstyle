//! The opt-in "make Windowstyle your file manager" prompt.
//!
//! Shown once on first launch, and again with `file-manager --setup`. Nothing on the system
//! changes unless the user ticks a box and confirms. The work is done by
//! `integration/setup.sh`, which is embedded here so a bare release binary can run it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use egui_explorer::dialogs;

const SCRIPT: &str = include_str!("../../integration/setup.sh");
const SERVICE: &str = include_str!("../../integration/windowstyle-dbus.py");
const ICON: &str = include_str!("../../assets/Desktop-icon.svg");

pub struct SetupPrompt {
    /// Remembers that the user has answered, so the prompt does not return on every launch.
    marker: PathBuf,
    default_manager: bool,
    show_in_folder: bool,
    dialogs: bool,
    running: Option<Receiver<Result<(), String>>>,
    /// Outcome of the last run: success flag and the text to show.
    outcome: Option<(bool, String)>,
}

impl SetupPrompt {
    /// `None` when there is nothing to ask: already answered and not explicitly requested.
    pub fn new(config_dir: &Path, requested: bool) -> Option<Self> {
        let marker = config_dir.join("integration-asked");
        (requested || !marker.exists()).then(|| Self {
            marker,
            default_manager: false,
            show_in_folder: false,
            dialogs: false,
            running: None,
            outcome: None,
        })
    }

    fn remember(&self) {
        if let Some(parent) = self.marker.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(error) = fs::write(&self.marker, "1\n") {
            eprintln!("Could not remember the setup answer: {error}");
        }
    }

    fn start(&mut self, ctx: &egui::Context, flags: Vec<&'static str>) {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let spawned = thread::Builder::new()
            .name("file-manager-setup".into())
            .spawn(move || {
                let _ = tx.send(run_script(&flags));
                ctx.request_repaint();
            });
        match spawned {
            Ok(_) => {
                self.outcome = None;
                self.running = Some(rx);
            }
            Err(error) => self.outcome = Some((false, error.to_string())),
        }
    }

    /// Draw the prompt. Returns `false` once it should be dropped.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        if let Some(rx) = self.running.as_ref() {
            match rx.try_recv() {
                Ok(result) => {
                    self.running = None;
                    self.outcome = Some(match result {
                        Ok(()) => {
                            self.remember();
                            (true, "Done. Log out and back in if something does not change.".into())
                        }
                        Err(error) => (false, error),
                    });
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.running = None;
                    self.outcome = Some((false, "Setup stopped unexpectedly.".into()));
                }
            }
        }

        let busy = self.running.is_some();
        let finished = self.outcome.as_ref().is_some_and(|(ok, _)| *ok);
        let (mut enable, mut remove, mut close) = (false, false, false);
        let id = dialogs::session_id(ctx, "integration_setup", true);
        let response = dialogs::show(ctx, id, "Set up Windowstyle", 460.0, |ui| {
            dialogs::body(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.label("Choose what Windowstyle should do on this computer:");
                ui.add_enabled_ui(!busy && !finished, |ui| {
                    ui.checkbox(&mut self.default_manager, "Be my default file manager");
                    ui.checkbox(
                        &mut self.show_in_folder,
                        "Handle \"Show in folder\" from browsers and other apps",
                    );
                    ui.checkbox(
                        &mut self.dialogs,
                        "Be the Open / Save window for other apps (asks for your password)",
                    );
                });
                ui.label("You can reopen this later with: file-manager --setup");
                if busy {
                    ui.label("Working…");
                }
                if let Some((_, message)) = self.outcome.as_ref() {
                    ui.add(egui::Label::new(message.as_str()).wrap());
                }
            });
            dialogs::footer(ui, |ui| {
                if finished {
                    close |= dialogs::button(ui, "Close", true).clicked();
                } else if !busy {
                    let any = self.default_manager || self.show_in_folder || self.dialogs;
                    ui.add_enabled_ui(any, |ui| {
                        enable = dialogs::button(ui, "Enable", true).clicked();
                    });
                    close |= dialogs::button(ui, "Not now", false).clicked();
                    remove = dialogs::button(ui, "Turn all off", false).clicked();
                }
            });
        });
        // Escape or a click outside counts as "Not now", but never while the script runs.
        close |= response.dismissed && !busy;

        if enable {
            let flags = [
                (self.default_manager, "--default"),
                (self.show_in_folder, "--show-in-folder"),
                (self.dialogs, "--dialogs"),
            ]
            .into_iter()
            .filter_map(|(wanted, flag)| wanted.then_some(flag))
            .collect();
            self.start(ctx, flags);
        } else if remove {
            self.start(ctx, vec!["--remove"]);
        }
        if close {
            self.remember();
        }
        !close
    }
}

/// Unpack the embedded files and run the setup script. Blocking: call off the UI thread.
fn run_script(flags: &[&str]) -> Result<(), String> {
    let text = |error: std::io::Error| error.to_string();
    let dir = dirs::data_local_dir()
        .ok_or("No user data directory.")?
        .join("windowstyle-setup");
    fs::create_dir_all(&dir).map_err(text)?;
    for (name, contents) in [
        ("setup.sh", SCRIPT),
        ("windowstyle-dbus.py", SERVICE),
        ("Desktop-icon.svg", ICON),
    ] {
        fs::write(dir.join(name), contents).map_err(text)?;
    }
    let binary = std::env::current_exe().map_err(text)?;
    let output = Command::new("sh")
        .arg(dir.join("setup.sh"))
        .args(flags)
        .env("WINDOWSTYLE_SOURCE_BIN", binary)
        .env("WINDOWSTYLE_ASSETS", &dir)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(text)?;
    if output.status.success() {
        return Ok(());
    }
    // The last few lines carry the reason.
    let errors = String::from_utf8_lossy(&output.stderr);
    let mut tail: Vec<&str> = errors.lines().rev().take(4).collect();
    tail.reverse();
    Err(if tail.is_empty() {
        "Setup failed or was cancelled.".into()
    } else {
        tail.join("\n")
    })
}
