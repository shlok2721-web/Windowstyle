//! File-chooser mode: `file-manager --picker=open|save|folder [FOLDER]`.
//!
//! The normal explorer with a bar under it. The chosen paths are written to stdout, each
//! followed by a NUL byte, and the exit status is 0. Cancelling (or closing the window)
//! writes nothing and exits with status 1. The desktop portal service
//! (`integration/windowstyle-dbus.py`) drives this mode.
//!
//! Options: `--title=TEXT`, `--accept-label=TEXT`, `--multiple`, `--current-name=NAME`,
//! `--filter=NAME|PATTERN;PATTERN` (repeatable; a pattern containing `/` is a MIME type,
//! anything else a file-name glob) and `--filter-index=N`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use egui_explorer::{Entry, ExplorerState, ViewMode};

/// Set once a choice has been written; `main` turns it into the exit status.
pub static ACCEPTED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Open,
    Save,
    Folder,
}

struct Filter {
    name: String,
    patterns: Vec<String>,
}

pub struct Picker {
    pub mode: Mode,
    pub title: String,
    accept_label: String,
    multiple: bool,
    name: String,
    filters: Vec<Filter>,
    filter: usize,
    /// The single selected file last copied into the name field.
    last_selected: Option<PathBuf>,
    /// An existing file the user was asked about; a second Save replaces it.
    confirm_replace: Option<PathBuf>,
    message: String,
}

/// What the host must do after drawing the bar or handling an activation.
pub enum Action {
    None,
    /// The filter changed: list the folder again.
    Reload,
    Navigate(PathBuf),
    NewFolder,
    Accept(Vec<PathBuf>),
    Cancel,
}

impl Picker {
    pub fn from_args(args: &[String]) -> Option<Self> {
        let value = |key: &str| args.iter().find_map(|a| a.strip_prefix(key));
        let mode = match value("--picker=")? {
            "save" => Mode::Save,
            "folder" => Mode::Folder,
            _ => Mode::Open,
        };
        let filters: Vec<Filter> = args
            .iter()
            .filter_map(|a| a.strip_prefix("--filter="))
            .filter_map(|spec| {
                let (name, patterns) = spec.split_once('|')?;
                Some(Filter {
                    name: name.to_owned(),
                    patterns: patterns
                        .split(';')
                        .filter(|p| !p.is_empty())
                        .map(str::to_owned)
                        .collect(),
                })
            })
            .collect();
        let filter = value("--filter-index=")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
            .min(filters.len().saturating_sub(1));
        let default_title = match mode {
            Mode::Open => "Open",
            Mode::Save => "Save As",
            Mode::Folder => "Select Folder",
        };
        let default_label = match mode {
            Mode::Open => "Open",
            Mode::Save => "Save",
            Mode::Folder => "Select Folder",
        };
        Some(Self {
            mode,
            title: value("--title=").unwrap_or(default_title).to_owned(),
            accept_label: value("--accept-label=")
                .unwrap_or(default_label)
                // GTK marks the keyboard mnemonic with an underscore.
                .replace('_', ""),
            multiple: args.iter().any(|a| a == "--multiple"),
            name: value("--current-name=").unwrap_or_default().to_owned(),
            filters,
            filter,
            last_selected: None,
            confirm_replace: None,
            message: String::new(),
        })
    }

    fn matches(&self, entry: &Entry) -> bool {
        if entry.is_dir() {
            return true;
        }
        if self.mode == Mode::Folder {
            return false;
        }
        let Some(filter) = self.filters.get(self.filter) else {
            return true;
        };
        let mut mime = None;
        filter.patterns.iter().any(|pattern| {
            if pattern.contains('/') {
                let mime = mime.get_or_insert_with(|| fm_mime::guess(&entry.path).mime);
                match pattern.strip_suffix('*') {
                    Some(prefix) => mime.starts_with(prefix),
                    None => mime == pattern,
                }
            } else {
                let pattern: Vec<char> = pattern.chars().collect();
                let name: Vec<char> = entry.name.chars().collect();
                glob(&pattern, &name)
            }
        })
    }

    /// Hide entries the current filter excludes. Cheap when nothing needs removing.
    pub fn apply_filter(&self, state: &mut ExplorerState) {
        if state.entries.iter().all(|e| self.matches(e)) {
            return;
        }
        let kept: Vec<Entry> = state
            .entries
            .iter()
            .filter(|e| self.matches(e))
            .cloned()
            .collect();
        state.set_entries(kept);
    }

    /// Draw the bottom bar. Call before the explorer so it gets the outermost panel.
    pub fn bar(&mut self, ui: &mut egui::Ui, state: &mut ExplorerState) -> Action {
        self.follow_selection(state);
        let mut action = Action::None;
        egui::Panel::bottom(egui::Id::new("fm_picker_bar")).show(ui, |ui| {
            ui.add_space(8.0);
            if self.mode != Mode::Folder {
                ui.horizontal(|ui| {
                    ui.spacing_mut().interact_size.y = egui_explorer::dialogs::FIELD_H;
                    ui.label(if self.mode == Mode::Save { "Save as:" } else { "File name:" });
                    let reserved = if self.filters.is_empty() { 8.0 } else { 228.0 };
                    let width = (ui.available_width() - reserved).max(120.0);
                    let (field, _) = egui_explorer::dialogs::text_field(
                        ui,
                        egui::Id::new("fm_picker_name"),
                        &mut self.name,
                        "File name",
                        false,
                        width,
                        0.0,
                    );
                    if field.changed() {
                        self.confirm_replace = None;
                        self.message.clear();
                    }
                    if field.lost_focus()
                        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter))
                    {
                        action = self.accept(state);
                    }
                    if !self.filters.is_empty() {
                        let before = self.filter;
                        egui::ComboBox::from_id_salt("fm_picker_filter")
                            .selected_text(self.filters[self.filter].name.clone())
                            .width(200.0)
                            .show_ui(ui, |ui| {
                                for (index, filter) in self.filters.iter().enumerate() {
                                    ui.selectable_value(&mut self.filter, index, filter.name.clone());
                                }
                            });
                        if before != self.filter {
                            action = Action::Reload;
                        }
                    }
                });
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                egui_explorer::dialogs::style_controls(ui);
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.spacing_mut().interact_size.y = 28.0;
                if self.mode != Mode::Open && ui.button("New folder").clicked() {
                    action = Action::NewFolder;
                }
                let thumbnails = state.view == ViewMode::LargeIcons;
                if ui.button(if thumbnails { "List view" } else { "Thumbnail view" }).clicked() {
                    state.view = if thumbnails {
                        ViewMode::Details
                    } else {
                        ViewMode::LargeIcons
                    };
                }
                ui.checkbox(&mut state.show_hidden, "Hidden files");
                // Dialog buttons sit at the bottom right, the primary one outermost.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(self.accept_label.as_str()).clicked() {
                        action = self.accept(state);
                    }
                    if ui.button("Cancel").clicked() {
                        action = Action::Cancel;
                    }
                    ui.label(self.message.as_str());
                });
            });
            ui.add_space(8.0);
        });
        action
    }

    fn follow_selection(&mut self, state: &ExplorerState) {
        let selected = state.selected_entries();
        let single = match selected.as_slice() {
            [entry] if !entry.is_dir() => Some((entry.path.clone(), entry.name.clone())),
            _ => None,
        };
        let path = single.as_ref().map(|(path, _)| path.clone());
        if path != self.last_selected {
            if let Some((_, name)) = single {
                self.name = name;
                self.confirm_replace = None;
                self.message.clear();
            }
            self.last_selected = path;
        }
    }

    /// A file was double-clicked or activated with Enter.
    pub fn activate(&mut self, path: &Path, state: &ExplorerState) -> Action {
        match self.mode {
            Mode::Folder => Action::None,
            Mode::Open => {
                let selected = state.selected_paths();
                if self.multiple && selected.len() > 1 && selected.iter().all(|p| !p.is_dir()) {
                    Action::Accept(selected)
                } else {
                    Action::Accept(vec![path.to_path_buf()])
                }
            }
            Mode::Save => {
                if let Some(name) = path.file_name() {
                    self.name = name.to_string_lossy().into_owned();
                }
                self.save_to(path.to_path_buf())
            }
        }
    }

    fn accept(&mut self, state: &ExplorerState) -> Action {
        let selected = state.selected_paths();
        match self.mode {
            Mode::Folder => {
                let folders: Vec<PathBuf> = selected.into_iter().filter(|p| p.is_dir()).collect();
                if !folders.is_empty() && (self.multiple || folders.len() == 1) {
                    Action::Accept(folders)
                } else if state.location.is_dir() {
                    Action::Accept(vec![state.location.clone()])
                } else {
                    self.fail("Open a folder first.")
                }
            }
            Mode::Open => {
                if self.multiple && selected.len() > 1 && selected.iter().all(|p| !p.is_dir()) {
                    return Action::Accept(selected);
                }
                if let [only] = selected.as_slice()
                    && only.is_dir()
                {
                    return Action::Navigate(only.clone());
                }
                // A selected file wins: in search results it is not inside `location`.
                if let [only] = selected.as_slice()
                    && only.file_name().is_some_and(|n| n.to_string_lossy() == self.name)
                {
                    return Action::Accept(vec![only.clone()]);
                }
                if self.name.is_empty() {
                    return self.fail("Choose a file.");
                }
                let path = state.location.join(&self.name);
                if path.is_dir() {
                    self.name.clear();
                    Action::Navigate(path)
                } else if path.is_file() {
                    Action::Accept(vec![path])
                } else {
                    self.fail("That file does not exist.")
                }
            }
            Mode::Save => {
                if self.name.is_empty() {
                    if let [only] = selected.as_slice()
                        && only.is_dir()
                    {
                        return Action::Navigate(only.clone());
                    }
                    return self.fail("Type a file name.");
                }
                let typed = Path::new(&self.name);
                if !typed.is_absolute() && !state.location.is_dir() {
                    return self.fail("Open a folder to save into.");
                }
                let path = state.location.join(typed);
                if path.is_dir() {
                    self.name.clear();
                    return Action::Navigate(path);
                }
                if !path.parent().is_some_and(Path::is_dir) {
                    return self.fail("That folder does not exist.");
                }
                self.save_to(path)
            }
        }
    }

    fn save_to(&mut self, path: PathBuf) -> Action {
        if path.exists() && self.confirm_replace.as_ref() != Some(&path) {
            self.message = format!(
                "The file already exists. Press {} again to replace it.",
                self.accept_label
            );
            self.confirm_replace = Some(path);
            return Action::None;
        }
        Action::Accept(vec![path])
    }

    fn fail(&mut self, message: &str) -> Action {
        self.message = message.to_owned();
        Action::None
    }
}

/// Write the result for the caller.
pub fn emit(paths: &[PathBuf]) {
    let mut out = std::io::stdout().lock();
    for path in paths {
        let _ = out.write_all(path.as_os_str().as_encoded_bytes());
        let _ = out.write_all(b"\0");
    }
    if out.flush().is_ok() {
        ACCEPTED.store(true, Ordering::Release);
    }
}

/// `*`, `?` and `[...]` matching (GTK sends patterns such as `*.[pP][nN][gG]`).
fn glob(pattern: &[char], name: &[char]) -> bool {
    let (mut p, mut n) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while n < name.len() {
        if pattern.get(p) == Some(&'*') {
            star = Some((p, n));
            p += 1;
            continue;
        }
        if let Some(next) = match_one(pattern, p, name[n]) {
            p = next;
            n += 1;
        } else if let Some((star_p, star_n)) = star {
            p = star_p + 1;
            n = star_n + 1;
            star = Some((star_p, n));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|c| *c == '*')
}

/// Match one character at `pattern[p]`; returns the next pattern position on success.
fn match_one(pattern: &[char], p: usize, c: char) -> Option<usize> {
    let same = |a: char| a.to_lowercase().eq(c.to_lowercase());
    match *pattern.get(p)? {
        '?' => Some(p + 1),
        '[' => {
            let end = p + 1 + pattern[p + 1..].iter().position(|x| *x == ']')?;
            let mut set = &pattern[p + 1..end];
            let negate = matches!(set.first(), Some(&('!' | '^')));
            if negate {
                set = &set[1..];
            }
            let mut found = false;
            let mut i = 0;
            while i < set.len() {
                if i + 2 < set.len() && set[i + 1] == '-' {
                    found |= (set[i]..=set[i + 2]).contains(&c);
                    i += 3;
                } else {
                    found |= set[i] == c;
                    i += 1;
                }
            }
            (found != negate).then_some(end + 1)
        }
        literal => same(literal).then_some(p + 1),
    }
}
