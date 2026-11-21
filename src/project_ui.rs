//! Native document controls. Rust owns state; disk I/O stays off the GTK thread.
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc};
use adw::{gio, glib, gtk, prelude::*};
use lectern::{model::{AssetSource, Deck}, project::{self, Loaded, Location}};
use crate::workspace::Workspace;

enum Command { New, Open, Save, SaveAs, Rename, Close, OpenPath(PathBuf) }

pub struct ProjectWindow {
    pub window: adw::ApplicationWindow,
    pub workspace: RefCell<Workspace>,
    deck: Rc<RefCell<Deck>>,
    location: RefCell<Option<Location>>,
    title: adw::WindowTitle,
    content: adw::ToolbarView,
    keys: RefCell<gtk::EventControllerKey>,
    actions: RefCell<Vec<gio::SimpleAction>>,
    dirty: Cell<bool>,
    busy: Cell<bool>,
    allow_close: Cell<bool>,
}

async fn io<T: Send + 'static>(task: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    gio::spawn_blocking(task).await.map_err(|_| "The file operation stopped unexpectedly.".to_string())?
}

impl ProjectWindow {
    pub fn new(app: &adw::Application, initial: Option<Loaded>) -> Rc<Self> {
        let (data, location) = match initial {
            Some(loaded) => (loaded.deck, Some(loaded.location)),
            None => (lectern::samples::deck(), None),
        };
        let deck = Rc::new(RefCell::new(data));
        let workspace = Workspace::new(deck.clone());
        let title = adw::WindowTitle::new("", "");
        let header = adw::HeaderBar::builder().title_widget(&title).build();
        for (icon, tooltip, action) in [("document-new-symbolic", "New presentation (Ctrl+N)", "win.new"),
            ("document-open-symbolic", "Open project folder (Ctrl+O)", "win.open")] {
            let button = gtk::Button::from_icon_name(icon);
            button.set_tooltip_text(Some(tooltip));
            button.set_action_name(Some(action));
            header.pack_start(&button);
        }
        let menu = gio::Menu::new();
        menu.append(Some("Save As…"), Some("win.save-as"));
        menu.append(Some("Rename Presentation…"), Some("win.rename"));
        let more = gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).build();
        more.set_tooltip_text(Some("Presentation menu"));
        header.pack_end(&more);
        let save = gtk::Button::with_label("Save");
        save.set_action_name(Some("win.save"));
        save.set_tooltip_text(Some("Save project (Ctrl+S)"));
        header.pack_end(&save);
        let content = adw::ToolbarView::new();
        content.add_top_bar(&header);
        content.set_content(Some(&workspace.root));
        let window = adw::ApplicationWindow::builder().application(app).title("Lectern")
            .default_width(1280).default_height(800).width_request(940).height_request(540)
            .content(&content).build();
        let keys = crate::navigation::install(&window, &workspace.slides, workspace.prepared.clone(), deck.borrow().slides.len());
        let this = Rc::new(Self { window, workspace: RefCell::new(workspace), deck, location: RefCell::new(location),
            title, content, keys: RefCell::new(keys), actions: RefCell::new(Vec::new()),
            dirty: Cell::new(false), busy: Cell::new(false), allow_close: Cell::new(false) });
        for (name, accelerator) in [("new", "<Control>n"), ("open", "<Control>o"), ("save", "<Control>s"),
            ("save-as", "<Control><Shift>s"), ("rename", "F2")] {
            let action = gio::SimpleAction::new(name, None);
            let weak = Rc::downgrade(&this);
            action.connect_activate(move |_, _| {
                if let Some(this) = weak.upgrade() {
                    let command = match name { "new" => Command::New, "open" => Command::Open,
                        "save" => Command::Save, "save-as" => Command::SaveAs, _ => Command::Rename };
                    this.start(command);
                }
            });
            app.set_accels_for_action(&format!("win.{name}"), &[accelerator]);
            this.window.add_action(&action);
            this.actions.borrow_mut().push(action);
        }
        let weak = Rc::downgrade(&this);
        this.window.connect_close_request(move |_| {
            let Some(this) = weak.upgrade() else { return glib::Propagation::Proceed; };
            if this.allow_close.get() { return glib::Propagation::Proceed; }
            this.start(Command::Close);
            glib::Propagation::Stop
        });
        this.refresh();
        this.window.present();
        this
    }

    pub fn open_path(self: &Rc<Self>, path: PathBuf) { self.start(Command::OpenPath(path)); }

    fn refresh(&self) {
        self.keys.borrow().set_propagation_phase(if self.busy.get() { gtk::PropagationPhase::None } else { gtk::PropagationPhase::Capture });
        let data = self.deck.borrow();
        let mark = if self.dirty.get() { " •" } else { "" };
        self.title.set_title(&format!("{}{mark}", data.title));
        self.window.set_title(Some(&format!("{}{mark} — Lectern", data.title)));
        let location = self.location.borrow();
        let subtitle = location.as_ref().map(|location| location.directory.display().to_string()).unwrap_or("Not saved".into());
        self.title.set_subtitle(&subtitle);
        for action in self.actions.borrow().iter() {
            action.set_enabled(!self.busy.get() && (action.name() != "save" || self.dirty.get() || location.is_none()));
        }
    }

    fn replace(&self, deck: Deck, location: Option<Location>) {
        let positions = { let old = self.workspace.borrow(); (old.root.position(), old.inner.position()) };
        self.window.remove_controller(&*self.keys.borrow());
        *self.deck.borrow_mut() = deck;
        *self.location.borrow_mut() = location;
        self.dirty.set(false);
        let workspace = Workspace::new(self.deck.clone());
        workspace.root.set_position(positions.0);
        workspace.inner.set_position(positions.1);
        *self.keys.borrow_mut() = crate::navigation::install(&self.window, &workspace.slides,
            workspace.prepared.clone(), self.deck.borrow().slides.len());
        self.content.set_content(Some(&workspace.root));
        *self.workspace.borrow_mut() = workspace;
        self.refresh();
    }

    fn start(self: &Rc<Self>, command: Command) {
        if self.busy.replace(true) { return; }
        self.refresh();
        let this = self.clone();
        glib::spawn_future_local(async move {
            if let Err(error) = this.execute(command).await { this.message("Project operation failed", &error).await; }
            this.busy.set(false);
            this.refresh();
        });
    }

    async fn message(&self, title: &str, body: &str) {
        let dialog = adw::AlertDialog::new(Some(title), Some(body));
        dialog.add_response("ok", "OK");
        dialog.set_default_response(Some("ok"));
        dialog.choose_future(Some(&self.window)).await;
    }

    async fn confirm_changes(&self) -> Result<bool, String> {
        if !self.dirty.get() { return Ok(true); }
        let dialog = adw::AlertDialog::new(Some("Save changes?"), Some("Save your changes before leaving this presentation."));
        dialog.add_responses(&[("cancel", "Cancel"), ("discard", "Discard Changes"), ("save", "Save")]);
        dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
        dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("save"));
        dialog.set_close_response("cancel");
        match dialog.choose_future(Some(&self.window)).await.as_str() {
            "discard" => Ok(true), "save" => self.save(false).await, _ => Ok(false),
        }
    }

    async fn choose_folder(&self, saving: bool) -> Result<Option<PathBuf>, String> {
        let dialog = gtk::FileDialog::builder().title(if saving { "Save Lectern project in a folder" } else { "Open Lectern project folder" })
            .accept_label(if saving { "Save Here" } else { "Open Project" }).modal(true).build();
        if let Some(location) = self.location.borrow().as_ref() {
            dialog.set_initial_folder(Some(&gio::File::for_path(&location.directory)));
        }
        match dialog.select_folder_future(Some(&self.window)).await {
            Ok(file) => file.path().map(Some).ok_or("Choose a local folder for this project.".into()),
            Err(error) if error.matches(gtk::DialogError::Dismissed) || error.matches(gtk::DialogError::Cancelled) => Ok(None),
            Err(error) => Err(format!("Could not choose a project folder: {error}")),
        }
    }

    async fn save(&self, save_as: bool) -> Result<bool, String> {
        let previous = self.location.borrow().clone();
        let choose = save_as || previous.is_none();
        let directory = if choose {
            let Some(directory) = self.choose_folder(true).await? else { return Ok(false); };
            directory
        } else { previous.as_ref().unwrap().directory.clone() };
        let directory = io(move || project::folder(&directory)).await?;
        let same = previous.as_ref().is_some_and(|previous| previous.directory == directory);
        if !same && self.deck.borrow().assets.iter().any(|asset| matches!(asset.source, AssetSource::Project { .. })) {
            return Err("This project has relative asset links. Save in its current folder to preserve those links.".into());
        }
        let expected = if same { Some(previous.as_ref().unwrap().revision.clone()) } else {
            let target = directory.clone();
            let revision = io(move || project::existing_revision(&target)).await?;
            if revision.is_some() {
                let dialog = adw::AlertDialog::new(Some("Replace this folder’s deck?"),
                    Some("This replaces deck.json in the selected folder. Other files in the folder are kept."));
                dialog.add_responses(&[("cancel", "Cancel"), ("replace", "Replace Deck")]);
                dialog.set_response_appearance("replace", adw::ResponseAppearance::Destructive);
                dialog.set_close_response("cancel");
                dialog.set_default_response(Some("cancel"));
                if dialog.choose_future(Some(&self.window)).await != "replace" { return Ok(false); }
            }
            revision
        };
        let deck = self.deck.borrow().clone();
        let saved = io(move || project::save(&directory, &deck, expected.as_deref())).await?;
        *self.location.borrow_mut() = Some(saved.location);
        self.dirty.set(false);
        self.refresh();
        if let Some(warning) = saved.durability_warning { self.message("Deck saved", &warning).await; }
        Ok(true)
    }

    async fn execute(&self, command: Command) -> Result<(), String> {
        match command {
            Command::Save => { self.save(false).await?; }
            Command::SaveAs => { self.save(true).await?; }
            Command::Rename => {
                let entry = gtk::Entry::builder().text(&self.deck.borrow().title).max_length(512).activates_default(true).build();
                entry.set_accessible_role(gtk::AccessibleRole::TextBox);
                let dialog = adw::AlertDialog::new(Some("Rename presentation"), None);
                dialog.set_extra_child(Some(&entry));
                dialog.add_responses(&[("cancel", "Cancel"), ("rename", "Rename")]);
                dialog.set_default_response(Some("rename"));
                dialog.set_close_response("cancel");
                if dialog.choose_future(Some(&self.window)).await == "rename" {
                    let title = entry.text().trim().to_string();
                    if title.is_empty() { return Err("Enter a presentation title.".into()); }
                    let mut candidate = self.deck.borrow().clone();
                    if candidate.title != title {
                        candidate.title = title;
                        candidate.validate()?;
                        *self.deck.borrow_mut() = candidate;
                        self.dirty.set(true);
                    }
                }
            }
            Command::New => { if self.confirm_changes().await? { self.replace(Deck::blank(), None); } }
            Command::Open | Command::OpenPath(_) => {
                if !self.confirm_changes().await? { return Ok(()); }
                let path = if let Command::OpenPath(path) = command { path } else {
                    let Some(path) = self.choose_folder(false).await? else { return Ok(()); };
                    path
                };
                let loaded = io(move || project::load(&path)).await?;
                self.replace(loaded.deck, Some(loaded.location));
            }
            Command::Close => {
                if self.confirm_changes().await? { self.allow_close.set(true); self.window.close(); }
            }
        }
        Ok(())
    }
}
