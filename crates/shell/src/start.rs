//! Start navigation and edits. Drag and keyboard actions share the same commands.
use crate::app::App;
use crate::state::{Field, State, What};
use crate::views::topic;
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::start::{Folder, Key, Pins};
use std::borrow::Cow;

#[derive(Default)]
pub struct Panel {
    pub folder: Option<u64>,
    pub renaming: bool,
    pub focus: Option<Key>,
    pub drag: Option<(Key, Target)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Outside,
    Insert(usize),
    Group(Key),
    MoveOut,
}

#[derive(Clone)]
pub enum Command {
    Visit(Key),
    Back,
    New(String),
    Rename(u64),
    SaveName,
    CancelName,
    Dissolve(u64),
    MoveInto(String, u64),
    MoveOut(String),
    Reorder(Key, usize),
    Group(String, String),
}

impl State {
    pub fn start_pins(&self) -> Cow<'_, Pins> {
        match &self.cfg.bar.start_pins {
            Some(pins) => Cow::Borrowed(pins),
            None => Cow::Owned(Pins::from_taskbar(self.pins())),
        }
    }

    pub fn start_contains(&self, id: &str) -> bool {
        self.cfg.bar.start_pins.as_ref().map_or_else(|| self.pins().iter().any(|s| s == id), |pins| pins.contains(id))
    }

    pub fn start_folder(&self) -> Option<&Folder> {
        self.cfg.bar.start_pins.as_ref()?.folder(self.start.folder?)
    }

    pub fn folder_title<'a>(&self, f: &'a Folder) -> &'a str {
        if self.cfg.context.presentation || f.name.is_empty() {
            tr("Folder")
        } else {
            &f.name
        }
    }
}

impl App {
    pub fn edit_start(&mut self, change: impl FnOnce(&mut Pins)) {
        let mut pins = self.st.start_pins().into_owned();
        change(&mut pins);
        if pins == *self.st.start_pins() {
            return;
        }
        let apps: Vec<_> = self.st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
        let mut targets = self.st.cfg.bar.start_targets.clone();
        pins.relink(&mut targets, &self.st.shortcuts, &apps);
        self.set(|c| {
            c.bar.start_pins = Some(pins);
            c.bar.start_targets = targets;
        });
    }

    pub fn check_start_folder(&mut self) {
        if self.st.start.folder.is_some() && self.st.start_folder().is_none() {
            self.start_page(None, None);
        }
    }

    fn start_page(&mut self, folder: Option<u64>, focus: Option<Key>) {
        if self.panel() != Some(&What::Start) {
            return;
        }
        self.show_focus(None);
        self.st.start = Panel { folder, focus, ..Default::default() };
        self.st.drafts.remove(&Field::StartFolder);
        self.st.drafts.insert(Field::Search, TextBox::default());
        self.st.results.clear();
        self.st.selected = 0;
        self.set_field(folder.is_none().then_some(Field::Search));
        self.dirty |= topic::VIEW | topic::SEARCH;
    }

    fn rename_start_folder(&mut self, id: u64) {
        if self.st.cfg.context.presentation {
            return;
        }
        let Some(folder) = self.st.cfg.bar.start_pins.as_ref().and_then(|p| p.folder(id)) else { return };
        let mut name = TextBox::new(&folder.name);
        name.select_all();
        self.start_page(Some(id), None);
        self.st.start.renaming = true;
        self.st.drafts.insert(Field::StartFolder, name);
        self.set_field(Some(Field::StartFolder));
    }

    pub fn start_command(&mut self, cmd: Command) {
        use Command::*;
        if self.panel() != Some(&What::Start) {
            return;
        }
        let parent = self.st.start.folder;
        match cmd {
            Visit(Key::App(id)) => self.launch(id, false),
            Visit(Key::Folder(id)) => {
                let first = self.st.start_pins().folder(id).and_then(|f| f.apps.first().cloned());
                if let Some(app) = first {
                    self.start_page(Some(id), Some(Key::App(app)));
                }
            }
            Back => self.start_page(None, parent.map(Key::Folder)),
            New(app) => {
                let mut created = None;
                self.edit_start(|p| created = p.create(&app, None, tr("Folder")));
                if let Some(id) = created {
                    self.rename_start_folder(id);
                }
            }
            Rename(id) => self.rename_start_folder(id),
            SaveName | CancelName => {
                let Some(id) = parent else { return };
                if matches!(cmd, SaveName) {
                    let name = self.st.draft(Field::StartFolder).to_string();
                    if name.trim().is_empty() || !self.st.ime.is_empty() {
                        return;
                    }
                    self.edit_start(|p| p.rename(id, &name));
                }
                let first = self.st.start_pins().folder(id).and_then(|f| f.apps.first().cloned());
                self.start_page(Some(id), first.map(Key::App));
            }
            Dissolve(id) => {
                let first = self.st.start_pins().folder(id).and_then(|f| f.apps.first().cloned());
                self.edit_start(|p| p.dissolve(id));
                self.start_page(None, first.map(Key::App));
            }
            MoveInto(app, id) => {
                self.edit_start(|p| p.move_into(&app, id));
                self.start_page(None, Some(Key::Folder(id)));
            }
            MoveOut(app) => {
                self.edit_start(|p| p.move_out(&app));
                self.start_page(None, Some(Key::App(app)));
            }
            Reorder(key, pos) => {
                self.edit_start(|p| p.reorder(parent, &key, pos));
                self.st.start.focus = Some(key);
                self.dirty |= topic::VIEW;
            }
            Group(target, other) => {
                let mut created = None;
                self.edit_start(|p| created = p.create(&target, Some(&other), tr("Folder")));
                if let Some(id) = created {
                    self.start_page(None, Some(Key::Folder(id)));
                }
            }
        }
    }
}
