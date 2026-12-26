//! Native document controls. Rust owns state; disk I/O stays off the GTK thread.
use std::{cell::{Cell, RefCell}, path::PathBuf, rc::Rc};
use adw::{gio, glib, gtk, prelude::*};
use lectern::{object_clipboard::{self, ObjectCopy}, editor::{History, Request}, model::{AssetSource, Content, Deck, Element, Operation, Slide, new_id}, project::{self, Loaded, Location}};
use crate::workspace::Workspace;
use webkit6::prelude::WebViewExt;

enum Command { Citations, Startup(PathBuf), Own(bool), ExportPptx, ExportZip, Interact(String), About, Present(bool), Help, Demo, New, Open, Save, SaveAs, Rename, Close, OpenPath(PathBuf), Export(bool) }

pub struct ProjectWindow {
    pub window: adw::ApplicationWindow,
    pub html_preview:RefCell<Option<Rc<crate::interactive_ui::Preview>>>,
    pub presentation:RefCell<Option<Rc<crate::presenter_ui::Session>>>,
    pub workspace: RefCell<Workspace>,
    deck: Rc<RefCell<Deck>>,
    location: RefCell<Option<Location>>,
    title: adw::WindowTitle,
    content: adw::ToolbarView,
    headers: [adw::HeaderBar;3],
    keys: RefCell<gtk::EventControllerKey>,
    actions: RefCell<Vec<gio::SimpleAction>>,
    dirty: Cell<bool>,
    history: RefCell<History>,
    text_session: RefCell<Option<Deck>>,
    saved: RefCell<Deck>,
    rename_folder: Cell<bool>,
    busy: Cell<bool>,
    allow_close: Cell<bool>,
    profile: RefCell<Option<PathBuf>>,
    choosing: Cell<bool>,
    requested: RefCell<Option<PathBuf>>,
    clipboard_busy: Cell<bool>,
    figure_links: Rc<crate::figure_links::Links>,
    last_paste: RefCell<Vec<u8>>,
    paste_serial: Cell<u32>,
}

async fn io<T: Send + 'static>(task: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    gio::spawn_blocking(task).await.map_err(|_| "The file operation stopped unexpectedly.".to_string())?
}

impl ProjectWindow {
    pub(crate) fn initialize_startup(self:&Rc<Self>,root:PathBuf,opening_file:bool){
        self.profile.replace(Some(root.clone()));
        if !opening_file {
            self.choosing.set(true);
            self.start(Command::Startup(root));
        }
    }

    async fn remember(&self, renamed: Option<PathBuf>) {
        let Some(root) = self.profile.borrow().clone() else { return };
        let Some(directory) = self.project_directory() else { return };
        let entry = lectern::startup::Recent { title: self.deck.borrow().title.clone(), directory };
        if let Err(e) = io(move || lectern::startup::update_recents(&root, Some(entry), renamed.as_deref())).await {
            eprintln!("Could not update recent projects: {e}");
        }
    }

    async fn load_project(self: &Rc<Self>, path: PathBuf) -> Result<(), String> {
        let loaded = io(move || project::load(&path)).await?;
        self.replace(loaded.deck, Some(loaded.location));
        self.remember(None).await;
        Ok(())
    }

    async fn startup(self: &Rc<Self>, root: PathBuf) -> Result<(), String> {
        use crate::startup_ui::Choice;
        let profile = root.clone();
        let demo = io(move || lectern::startup::prepare(&profile, false)).await?;
        if let Some(deck) = demo.filter(|_| self.requested.borrow().is_none()) {
            self.replace(deck, None);
            return Ok(());
        }
        loop {
            let profile = root.clone();
            let entries = io(move || lectern::startup::recents(&profile).map_err(|e| e.to_string()))
                .await.unwrap_or_else(|e| { eprintln!("Recent projects unavailable: {e}"); vec![] });
            let choice = if let Some(path) = self.requested.take() {
                Choice::Recent(path)
            } else {
                let selected = crate::startup_ui::choose(&self.window, entries).await;
                // A file manager can send Open while the chooser is visible.
                self.requested.take().map(Choice::Recent).unwrap_or(selected)
            };
            let path = match choice {
                Choice::New => return Ok(()), // The initial editor already has an empty deck.
                Choice::Open => match self.choose_folder(false).await {
                    Ok(Some(path)) => path,
                    Ok(None) => continue,
                    Err(e) => { self.message("Could not choose a project", &e).await; continue; }
                },
                Choice::Recent(path) => path,
                Choice::Forget(path) => {
                    let profile = root.clone();
                    if let Err(e) = io(move || lectern::startup::update_recents(&profile, None, Some(&path))).await {
                        self.message("Could not update recent projects", &e).await;
                    }
                    continue;
                }
            };
            match self.load_project(path).await {
                Ok(()) => return Ok(()),
                Err(e) => self.message("Could not open project", &format!(
                    "{e}\n\nIf the folder moved or needs permission, use Open to select it again."
                )).await,
            }
        }
    }

    pub fn new(app: &adw::Application, initial: Option<Loaded>) -> Rc<Self> {
        let (data, location) = match initial {
            Some(loaded) => (loaded.deck, Some(loaded.location)),
            // Explicit diagnostics retain their fixtures; ordinary launches start blank.
            None => (if std::env::var_os("LECTERN_VERIFY_RENDER").is_some() && std::env::var_os("LECTERN_VERIFY_STARTUP").is_none() && std::env::var_os("LECTERN_VERIFY_FIRST_LAUNCH").is_none() {
                if std::env::var_os("LECTERN_VERIFY_MANY").is_some() { crate::verification::many_deck() } else { lectern::samples::deck() }
            } else { Deck::blank() }, None),
        };
        let saved = RefCell::new(data.clone());
        let deck = Rc::new(RefCell::new(data));
        let workspace = Workspace::new(deck.clone());
        let figure_links = crate::figure_links::Links::new(workspace.stage.figures.clone(),workspace.stage.media_sources.clone());
        let title = adw::WindowTitle::new("", "");
        let headers = std::array::from_fn(|_| adw::HeaderBar::new());
        let app_heading = gtk::Label::new(Some("Lectern")); app_heading.add_css_class("heading");
        headers[0].set_title_widget(Some(&app_heading));
        headers[1].set_title_widget(Some(&title));
        headers[2].set_title_widget(Some(&gtk::Box::new(gtk::Orientation::Horizontal,0)));
        for (index,header) in headers.iter().enumerate() {
            header.add_css_class("flat");
            header.set_show_start_title_buttons(index == 0); header.set_show_end_title_buttons(index == 2);
            workspace.panes[index].add_top_bar(header);
        }
        for (icon, tooltip, action) in [("document-open-symbolic", "Open project folder (Ctrl+O)", "win.open")] {
            let button = gtk::Button::from_icon_name(icon);
            button.set_tooltip_text(Some(tooltip));
            button.set_action_name(Some(action));
            headers[0].pack_start(&button);
        }
        for (icon, tooltip, action) in [("edit-undo-symbolic", "Undo (Ctrl+Z)", "win.undo"), ("edit-redo-symbolic", "Redo (Ctrl+Shift+Z)", "win.redo")] {
            let button = gtk::Button::from_icon_name(icon); button.set_tooltip_text(Some(tooltip)); button.set_action_name(Some(action)); headers[1].pack_start(&button);
        }
        let starts=gio::Menu::new();starts.append(Some("From first slide"),Some("win.present"));starts.append(Some("From current slide"),Some("win.present-current"));
        let present=adw::SplitButton::builder().label("Present").action_name("win.present").menu_model(&starts).build();present.add_css_class("suggested-action");present.set_tooltip_text(Some("Present from the first slide (F5) · dropdown for current slide (Shift+F5)"));headers[1].pack_end(&present);
        let notes=gtk::Button::with_label("Presenter notes");notes.set_action_name(Some("win.notes"));notes.set_tooltip_text(Some("Show or hide private notes (Ctrl+Shift+N)"));headers[1].pack_end(&notes);
        let menu = gio::Menu::new();
        menu.append(Some("New Presentation"), Some("win.new"));
        menu.append(Some("Open Project…"), Some("win.open"));
        menu.append(Some("Present…"),Some("win.present"));menu.append(Some("Presenter notes"),Some("win.notes"));
        menu.append(Some("Cut Object"), Some("win.cut-object"));
        menu.append(Some("Copy Object"), Some("win.copy-object"));
        menu.append(Some("Paste Object"), Some("win.paste-object"));
        menu.append(Some("Rename Presentation…"), Some("win.rename"));
        let exports=gio::Menu::new();
        exports.append(Some("HTML"),Some("win.export-html"));
        exports.append(Some("PDF"),Some("win.export-pdf"));
        exports.append(Some("PPTX"),Some("win.export-pptx"));
        exports.append(Some("ZIP"),Some("win.export-zip"));
        menu.append_submenu(Some("Export"),&exports);
        menu.append(Some("Make project copies of all assets"),Some("win.own-assets"));
        let help=gio::Menu::new();help.append(Some("Help & authoring guide…"),Some("win.help"));help.append(Some("Open demo presentation"),Some("win.demo"));menu.append_submenu(Some("Help"),&help);
        menu.append(Some("About Lectern"),Some("win.about"));
        let more = gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).build();
        more.set_tooltip_text(Some("Presentation menu"));
        headers[2].pack_end(&more);
        let saves = gio::Menu::new();
        saves.append(Some("Save As…"), Some("win.save-as"));
        let save = adw::SplitButton::builder().label("Save").action_name("win.save").menu_model(&saves).build();
        save.add_css_class("raised");
        save.set_tooltip_text(Some("Save project (Ctrl+S)"));
        headers[2].pack_start(&save);
        let content = adw::ToolbarView::new();
        content.set_content(Some(&workspace.root));
        let window = adw::ApplicationWindow::builder().application(app).title("Lectern")
            .default_width(1280).default_height(800).width_request(940).height_request(540)
            .content(&content).build();
        window.add_css_class("lectern-window");
        let keys = crate::navigation::install(&window, &workspace.slides, workspace.prepared.clone(), deck.borrow().slides.len(), workspace.stage.clone());
        let this = Rc::new(Self { window, html_preview:RefCell::new(None),presentation:RefCell::new(None),workspace: RefCell::new(workspace), deck, location: RefCell::new(location),
            title, content, headers, keys: RefCell::new(keys), actions: RefCell::new(Vec::new()),
            profile: RefCell::default(), choosing: Cell::new(false), requested: RefCell::default(),
            saved, history: RefCell::new(History::default()), text_session: RefCell::new(None), dirty: Cell::new(false), rename_folder: Cell::new(false), busy: Cell::new(false), allow_close: Cell::new(false), figure_links, clipboard_busy: Cell::new(false), last_paste: RefCell::new(Vec::new()), paste_serial: Cell::new(0) });
        for (name, accelerator) in [("export-pptx",""),("export-zip",""),("own-assets",""),("about",""),("present","F5"),("present-current","<Shift>F5"),("notes","<Control><Shift>n"),("help", "F1"), ("demo", "<Control><Alt>d"), ("new", "<Control>n"), ("open", "<Control>o"), ("save", "<Control>s"),
            ("save-as", "<Control><Shift>s"), ("rename", "F2"), ("export-html", "<Control><Alt>h"), ("export-pdf", "<Control><Alt>p")] {
            let action = gio::SimpleAction::new(name, None);
            let weak = Rc::downgrade(&this);
            action.connect_activate(move |_, _| {
                if let Some(this) = weak.upgrade() {
                    if name == "notes" {
                        this.commit_inspector(false);
                        this.history.borrow_mut().finish_notes();
                        this.workspace.borrow().notes.toggle();
                        return;
                    }
                    let command = match name { "export-pptx"=>Command::ExportPptx,"export-zip"=>Command::ExportZip,"own-assets"=>Command::Own(true), "about"=>Command::About,"present"=>Command::Present(false),"present-current"=>Command::Present(true),"help"=>Command::Help,"demo"=>Command::Demo, "new" => Command::New, "open" => Command::Open,
                        "save" => Command::Save, "save-as" => Command::SaveAs, "export-html"=>Command::Export(false), "export-pdf"=>Command::Export(true), _ => Command::Rename };
                    this.start(command);
                }
            });
            if !accelerator.is_empty(){app.set_accels_for_action(&format!("win.{name}"), &[accelerator]);}
            this.window.add_action(&action);
            this.actions.borrow_mut().push(action);
        }
        for (name, accelerators) in [("undo", vec!["<Control>z"]), ("redo", vec!["<Control><Shift>z", "<Control>y"])] {
            let action = gio::SimpleAction::new(name, None);
            let weak = Rc::downgrade(&this);
            action.connect_activate(move |_, _| { if let Some(this) = weak.upgrade() { this.history_step(name == "redo"); } });
            app.set_accels_for_action(&format!("win.{name}"), &accelerators);
            this.window.add_action(&action); this.actions.borrow_mut().push(action);
        }
        for name in ["cut-object", "copy-object", "paste-object"] {
            let action = gio::SimpleAction::new(name,None); let weak = Rc::downgrade(&this);
            action.connect_activate(move |_,_| { if let Some(this) = weak.upgrade() {
                if name == "paste-object" {
                    this.paste_object();
                } else {
                    this.copy_object(name == "cut-object");
                }
            } });
            this.window.add_action(&action); this.actions.borrow_mut().push(action);
        }
        let clipboard_keys = gtk::EventControllerKey::new(); clipboard_keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&this);
        clipboard_keys.set_name(Some("lectern-object-clipboard"));
        clipboard_keys.connect_key_pressed(move |_,key,_,modifiers| {
            let Some(this) = weak.upgrade() else { return glib::Propagation::Proceed; };
            use gtk::gdk::ModifierType as M;
            if !modifiers.contains(M::CONTROL_MASK)
                || modifiers.intersects(M::ALT_MASK | M::SHIFT_MASK | M::META_MASK | M::SUPER_MASK) {
                return glib::Propagation::Proceed;
            }
            if this.workspace.borrow().stage.editing.get() || gtk::prelude::RootExt::focus(&this.window).is_some_and(|widget| widget.is::<gtk::Editable>() || widget.is::<gtk::TextView>() || widget.downcast_ref::<gtk::Label>().is_some_and(|label|label.is_selectable())) { return glib::Propagation::Proceed; }
            if this.window.visible_dialog().is_some() || this.busy.get() || this.workspace.borrow().stage.previewing.get() {
                return glib::Propagation::Proceed;
            }
            if matches!(key, gtk::gdk::Key::x | gtk::gdk::Key::c) && this.selected().is_some() {
                this.copy_object(key == gtk::gdk::Key::x);
                glib::Propagation::Stop
            }
            else if key == gtk::gdk::Key::v { this.paste_object(); glib::Propagation::Stop }
            else { glib::Propagation::Proceed }
        });
        this.window.add_controller(clipboard_keys);
        let weak = Rc::downgrade(&this);
        this.window.clipboard().connect_changed(move |_| { if let Some(this) = weak.upgrade() { this.refresh(); } });
        this.connect_editor();
        let weak = Rc::downgrade(&this);
        glib::timeout_add_local(std::time::Duration::from_millis(750),move || {
            let Some(this) = weak.upgrade() else { return glib::ControlFlow::Break; };
            if this.can_edit() && !this.workspace.borrow().inspector.pending.get() && !this.figure_links.is_loading() && this.figure_links.take_changed() {
                let before = this.deck.borrow().clone(); this.sync_edited_slides_inner(&before,None,true);
            }
            let directory = this.location.borrow().as_ref().map(|location| location.directory.clone());
            this.figure_links.poll(&this.deck.borrow(),directory);
            this.refresh_figure_inspector();
            let workspace=this.workspace.borrow();let views=workspace.stage.figures.borrow();let id=this.deck.borrow().bibliography.as_ref().map(|b|b.asset_id.clone());
            let error=id.as_ref().and_then(|id|views.get(id)).map(|v|v.message.as_str()).unwrap_or("");
            workspace.inspector.citations.set_tooltip_text(Some(if error.is_empty(){"Manage bibliography, citation format and generated references"}else{error}));
            if error.is_empty()||error.starts_with("Loading "){workspace.inspector.citations.remove_css_class("error");}else{workspace.inspector.citations.add_css_class("error");}
            glib::ControlFlow::Continue
        });
        let weak = Rc::downgrade(&this);
        this.window.connect_close_request(move |_| {
            let Some(this) = weak.upgrade() else { return glib::Propagation::Proceed; };
            if this.allow_close.get() { return glib::Propagation::Proceed; }
            if let Some(preview)=this.html_preview.borrow().as_ref(){preview.end();return glib::Propagation::Stop;}
            if let Some(session)=this.presentation.borrow().as_ref(){session.end();return glib::Propagation::Stop;}
            this.start(Command::Close);
            glib::Propagation::Stop
        });
        let outside = gtk::GestureClick::new(); outside.set_button(1);
        outside.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(&this);
        outside.connect_pressed(move |_, _, x, y| {
            let Some(this) = weak.upgrade() else { return; };
            let stage = this.workspace.borrow().stage.clone();
            if !stage.editing.get() { return; }
            if stage.view.compute_bounds(&this.window).is_some_and(|bounds|
                !bounds.contains_point(&gtk::graphene::Point::new(x as f32,y as f32))) {
                stage.finish_inline();
            }
        });
        this.window.add_controller(outside);
        this.refresh();
        this.window.present();
        this
    }

    fn selected(&self) -> Option<(String, Element)> {
        let workspace = self.workspace.borrow();
        let id = workspace.stage.selection.borrow().clone()?;
        let data = self.deck.borrow();
        let slide = data.slides.get(workspace.stage.index())?;
        Some((slide.id.clone(), slide.elements.iter().find(|element| element.id == id)?.clone()))
    }

    fn copy_object(self: &Rc<Self>, cut: bool) {
        self.commit_inspector(false);
        if self.busy.get() || self.workspace.borrow().stage.editing.get() { return; }
        if cut && (!self.can_edit() || self.clipboard_busy.get() || self.workspace.borrow().inspector.pending.get()) {
            self.workspace.borrow().stage.status().set_label("Finish the current edit before cutting.");
            return;
        }
        let Some((slide_id,element)) = self.selected() else { return; };
        let result = (|| {
            let data = self.deck.borrow(); let location = self.location.borrow();
            let copy = ObjectCopy::capture(&data,&element,location.as_ref().map(|location| location.directory.as_path()))?;
            let bytes = copy.encode()?;
            let object = gtk::gdk::ContentProvider::for_bytes(object_clipboard::MIME,&glib::Bytes::from_owned(bytes));
            let plain = gtk::gdk::ContentProvider::for_value(&copy.plain_text().to_value());
            let provider = gtk::gdk::ContentProvider::new_union(&[object,plain]);
            self.window.clipboard().set_content(Some(&provider)).map_err(|error| error.to_string())
        })();
        let status = self.workspace.borrow().stage.status();
        match result {
            Ok(()) if cut => {
                // Only remove the exact captured object after GTK owns both clipboard formats.
                self.apply_edit(Operation::Remove { slide_id, element_id: element.id });
            }
            Ok(()) => status.set_label("Object copied"),
            Err(error) => status.set_label(&error),
        }
    }

    fn paste_object(self: &Rc<Self>) {
        if !self.can_edit() || self.clipboard_busy.replace(true) { return; }
        let clipboard = self.window.clipboard();
        if !clipboard.formats().contain_mime_type(object_clipboard::MIME) {
            self.clipboard_busy.set(false); self.workspace.borrow().stage.status().set_label("Copy a Lectern object to paste here."); return;
        }
        let epoch = self.workspace.borrow().stage.epoch();
        let slide_id = self.deck.borrow().slides[self.workspace.borrow().stage.index()].id.clone();
        self.refresh();
        let this = self.clone();
        glib::spawn_future_local(async move {
            let result: Result<Vec<u8>,String> = glib::future_with_timeout(std::time::Duration::from_secs(3), async {
                let (stream,_) = clipboard.read_future(&[object_clipboard::MIME],glib::Priority::DEFAULT).await.map_err(|error| error.to_string())?;
                let mut bytes = Vec::new();
                loop {
                    let chunk = stream.read_bytes_future(64*1024,glib::Priority::DEFAULT).await.map_err(|error| error.to_string())?;
                    if chunk.is_empty() { break; }
                    bytes.extend_from_slice(&chunk);
                    if bytes.len()>object_clipboard::MAX_BYTES { return Err("Object clipboard data is too large.".into()); }
                }
                Ok(bytes)
            }).await.unwrap_or_else(|_| Err("Clipboard did not respond. Try copying the object again.".into()));
            this.clipboard_busy.set(false);
            if this.workspace.borrow().stage.epoch() != epoch || !this.can_edit()
                || this.deck.borrow().slides[this.workspace.borrow().stage.index()].id != slide_id { this.refresh(); return; }
            let applied = result.and_then(|bytes| {
                let copy = ObjectCopy::decode(&bytes)?;
                let serial = if *this.last_paste.borrow() == bytes { this.paste_serial.get().saturating_add(1) } else { 1 };
                let (operation,id) = {
                    let data = this.deck.borrow(); let location = this.location.borrow();
                    copy.prepare(&data,&slide_id,location.as_ref().map(|location| location.directory.as_path()),serial)?
                };
                let changed = this.history.borrow_mut().apply(&mut this.deck.borrow_mut(),operation)?;
                if changed {
                    *this.last_paste.borrow_mut() = bytes; this.paste_serial.set(serial);
                    this.workspace.borrow().stage.selection.replace(Some(id)); this.after_edit(true);
                }
                Ok(())
            });
            if let Err(error) = applied { this.workspace.borrow().stage.status().set_label(&error); }
            this.refresh();
        });
    }

    fn connect_editor(self: &Rc<Self>) {
        let inspector = self.workspace.borrow().inspector.clone();
        for (button, kind) in [(inspector.template, 0), (inspector.sections, 1), (inspector.section, 2), (inspector.palette, 3)] {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| { if let Some(this) = weak.upgrade() { this.edit_template_settings(kind); } });
        }
        let citation_button=self.workspace.borrow().inspector.citations.clone();let weak=Rc::downgrade(self);
        citation_button.connect_clicked(move |_|{if let Some(this)=weak.upgrade(){this.start(Command::Citations);}});
        let workspace = self.workspace.borrow().clone();
        let weak = Rc::downgrade(self);
        workspace.notes.connect(self.deck.clone(), move |id, notes| {
            let Some(this) = weak.upgrade() else { return };
            let result = this.history.borrow_mut().edit_notes(&mut this.deck.borrow_mut(), id, notes);
            let workspace = this.workspace.borrow();
            if let Err(error) = result {
                workspace.notes.sync(&this.deck.borrow(), workspace.stage.index());
                workspace.notes.error.set_label(&error);
                workspace.notes.error.set_visible(true);
                return;
            }
            this.dirty.set(*this.deck.borrow() != *this.saved.borrow());
            this.refresh_actions(&workspace, &this.deck.borrow(), false);
        });
        let weak = Rc::downgrade(self);
        workspace.notes.editor.connect_has_focus_notify(move |editor| {
            if !editor.has_focus() {
                if let Some(this) = weak.upgrade() { this.history.borrow_mut().finish_notes(); }
            }
        });
        let weak = Rc::downgrade(self);
        workspace.set_slide_handler(move |action| { if let Some(this) = weak.upgrade() { this.slide_action(action); } });
        let weak = Rc::downgrade(self);
        workspace.stage.set_handler(move |request| {
            if let Some(this) = weak.upgrade() { this.editor_request(request); }
        });
        let weak=Rc::downgrade(self);workspace.inspector.appearances.connect_clicked(move |_|{
            let Some(this)=weak.upgrade()else{return;};this.commit_inspector(false);if !this.can_edit()||this.workspace.borrow().inspector.pending.get(){return;}
            glib::spawn_future_local(async move {
                let before=this.deck_snapshot();let index=this.workspace.borrow().stage.index();
                this.busy.set(true);this.refresh();
                let operation=crate::appearances_ui::edit(&this.window,&before,index).await;
                this.busy.set(false);this.refresh();
                if let Some(op)=operation{
                    let result=this.history.borrow_mut().apply(&mut this.deck.borrow_mut(),op);
                    match result{Ok(true)=>this.sync_edited_slides(&before,Some(index)),Err(e)=>this.message("Appearances were not applied",&e).await,_=>()}
                }
            });
        });
        let stage=workspace.stage.clone();let guard=workspace.inspector.syncing.clone();let weak=Rc::downgrade(self);
        workspace.inspector.snapping.connect_toggled(move|button|{if guard.get(){return;}let mut options=stage.canvas.get();options.snapping=button.is_active();stage.configure_canvas(options);if let Some(this)=weak.upgrade(){this.refresh();}});
        let weak=Rc::downgrade(self);let guard=workspace.inspector.syncing.clone();let ids=workspace.inspector.object_ids.clone();
        workspace.inspector.objects.connect_selected_notify(move|choice|{
            if guard.get(){return;}let Some(this)=weak.upgrade()else{return;};
            let id=ids.borrow().get(choice.selected() as usize).cloned().filter(|id|!id.is_empty());
            this.commit_inspector(false);if this.workspace.borrow().inspector.pending.get(){this.refresh();return;}
            this.editor_request(lectern::editor::Request::Select{id:id.clone()});
            let stage=this.workspace.borrow().stage.clone();stage.select_object(id);
            this.refresh();
        });
        for(button,marker)in &workspace.inspector.inline_format {
            let stage=workspace.stage.clone();let marker=marker.clone();button.connect_clicked(move |_|{stage.view.grab_focus();let marker=serde_json::to_string(&marker).unwrap();stage.view.evaluate_javascript(&format!("window.activeTextEditor?.format({marker})"),None,None,gio::Cancellable::NONE, |_|{});});
        }
        let stage=workspace.stage.clone();let syncing=workspace.inspector.syncing.clone();workspace.inspector.inline_alignment.connect_selected_notify(move |choice|{if syncing.get()||!stage.editing.get(){return;}let align=["left","center","right"][choice.selected().min(2) as usize];stage.view.evaluate_javascript(&format!("window.setTextAlignment?.('{align}')"),None,None,gio::Cancellable::NONE, |_|{});});
        for(button,command)in[(&workspace.inspector.finish_inline,"window.finishTextEditing?.()"),(&workspace.inspector.cancel_inline,"window.cancelTextEditing?.()")] {let stage=workspace.stage.clone();button.connect_clicked(move |_|{stage.view.evaluate_javascript(command,None,None,gio::Cancellable::NONE, |_|{});});}
        for(i,button)in workspace.inspector.reference_buttons.iter().enumerate(){let weak=Rc::downgrade(self);button.connect_clicked(move |_|{let Some(this)=weak.upgrade()else{return;};let inspector=this.workspace.borrow().inspector.clone();let old=inspector.reference.get();this.commit_inspector(false);if inspector.pending.get(){for(j,b)in inspector.reference_buttons.iter().enumerate(){b.set_active(j==old.index());}return;}inspector.set_reference(lectern::editor::ReferencePoint::ALL[i]);this.refresh();});}
        for (button, equation) in [(workspace.inspector.add.clone(), false), (workspace.inspector.add_equation.clone(), true)] {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                let Some(this) = weak.upgrade() else { return; };
                if !this.can_edit() { return; }
                let index = this.workspace.borrow().stage.index();
                let slide_id = this.deck.borrow().slides[index].id.clone();
                let element = lectern::customization::new_element(&this.deck.borrow(), equation);
                this.workspace.borrow().stage.selection.replace(Some(element.id.clone()));
                this.apply_edit(Operation::Add { slide_id, element });
            });
        }
        let weak = Rc::downgrade(self);
        workspace.inspector.macros.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() { this.edit_math_macros(); }
        });
        for (button,relink) in [(workspace.inspector.add_figure.clone(),false),(workspace.inspector.relink.clone(),true)] {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| { if let Some(this) = weak.upgrade() {
                if relink && this.selected().is_some_and(|(_,e)|matches!(e.content,Content::InteractiveHtml{..})){this.choose_html(true);return;}
                if relink && this.selected().is_some_and(|(_,element)|matches!(element.content,Content::Video {..})){this.choose_video(true);}else{this.choose_figure(relink);}
            } });
        }
        let weak=Rc::downgrade(self);
        workspace.inspector.make_copy.connect_clicked(move |_|{if let Some(this)=weak.upgrade(){this.start(Command::Own(false));}});
        let weak = Rc::downgrade(self);
        workspace.inspector.add_html.connect_clicked(move |_|{if let Some(this)=weak.upgrade(){this.choose_html(false);}});
        let weak=Rc::downgrade(self);
        workspace.inspector.preview_video.connect_clicked(move |_| {
            let Some(this)=weak.upgrade() else {return;};
            this.commit_inspector(false);
            if this.workspace.borrow().inspector.pending.get() {return;}
            let Some((_,element))=this.selected().filter(|(_,e)|matches!(e.content,Content::Video{..})) else {return;};
            glib::spawn_future_local(async move {
                // A valid field commit may still be refreshing its thumbnail.
                for _ in 0..100 {
                    if this.selected().is_none_or(|(_,e)|e.id!=element.id){return;}
                    if this.can_edit(){
                        let id=serde_json::to_string(&element.id).unwrap();
                        this.workspace.borrow().stage.view.evaluate_javascript(&format!("[...document.querySelectorAll('.element')].find(e=>e.dataset.id==={id})?.querySelector('.preview-video')?.click()"),None,None,gio::Cancellable::NONE, |_| {});
                        return;
                    }
                    glib::timeout_future(std::time::Duration::from_millis(50)).await;
                }
            });
        });
        let weak=Rc::downgrade(self);workspace.inspector.interact_html.connect_clicked(move |_|{if let Some(this)=weak.upgrade(){if let Some((_,e))=this.selected(){this.start(Command::Interact(e.id));}}});
        let weak=Rc::downgrade(self);
        workspace.inspector.add_video.connect_clicked(move |_| {if let Some(this)=weak.upgrade(){this.choose_video(false);}});
        let weak = Rc::downgrade(self);
        workspace.inspector.fit_figure.connect_clicked(move |_| {
            let Some(this) = weak.upgrade() else { return; };
            if !this.can_edit() { return; }
            let Some((slide_id,element)) = this.selected() else { return; };
            let Some(asset_id)=element.content.poster_id() else{return;};
            let rect = this.figure_links.views.borrow().get(asset_id).and_then(|view|view.image.as_ref())
                .map(|image|lectern::figures::fitted_rect(image.width,image.height,element.rect));
            if let Some(rect) = rect { this.apply_edit(Operation::SetRect {slide_id,element_id:element.id,rect}); }
        });
        let weak = Rc::downgrade(self);
        workspace.inspector.add_slide.connect_clicked(move |_| {
            let Some(this) = weak.upgrade() else { return; };
            if !this.can_edit() { return; }
            let slide = Slide { appearances:Vec::new(), notes:String::new(),id: new_id(), title: format!("Slide {}", this.deck.borrow().slides.len() + 1), section_id: None, elements: Vec::new() };
            let before = this.deck.borrow().clone();
            let result = this.history.borrow_mut().apply(&mut this.deck.borrow_mut(), Operation::AddSlide { slide });
            match result {
                Ok(true) => {
                    this.dirty.set(*this.deck.borrow() != *this.saved.borrow());
                    let last = this.deck.borrow().slides.len() - 1;
                    this.hold_slide_creation_status();
                    this.sync_edited_slides(&before, Some(last));
                }
                Err(error) => this.workspace.borrow().stage.status().set_label(&error), _ => (),
            }
        });
        let weak = Rc::downgrade(self);
        workspace.inspector.connect_commits(move || {
            if let Some(this) = weak.upgrade() { this.commit_inspector(false); }
        });
        let weak = Rc::downgrade(self);
        workspace.inspector.set_presentation_font(&self.deck.borrow().default_font);
        workspace.inspector.connect_presentation_font(move |family| {
            let Some(this) = weak.upgrade() else { return; };
            if !this.can_edit() || this.deck.borrow().default_font == family { return; }
            let before = this.deck.borrow().clone();
            let result = this.history.borrow_mut().apply(&mut this.deck.borrow_mut(), Operation::SetDefaultFont { family });
            match result { Ok(true) => this.sync_edited_slides(&before, None), Err(error) => this.workspace.borrow().inspector.error.set_label(&error), _ => () }
        });
        let weak=Rc::downgrade(self);let guard=workspace.inspector.syncing.clone();
        workspace.inspector.default_code_font.connect_font_desc_notify(move |button|{
            if guard.get(){return;}let Some(this)=weak.upgrade()else{return;};let Some(family)=button.font_desc().and_then(|d|d.family()).map(|f|f.to_string())else{return;};
            if !this.can_edit()||this.deck.borrow().default_code_font==family{return;}
            let before=this.deck_snapshot();let result=this.history.borrow_mut().apply(&mut this.deck.borrow_mut(),Operation::SetDefaultCodeFont{family});
            match result{Ok(true)=>this.sync_edited_slides(&before,None),Err(error)=>this.workspace.borrow().inspector.error.set_label(&error),_=>()}
        });
        for (button, forward) in [(workspace.move_up.clone(), false), (workspace.move_down.clone(), true)] {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                let Some(this) = weak.upgrade() else { return; };
                this.commit_inspector(false);
                if !this.can_edit() { return; }
                let index = this.workspace.borrow().stage.index();
                let count = this.deck.borrow().slides.len();
                let target = if forward { (index+1).min(count-1) } else { index.saturating_sub(1) };
                if index == target { return; }
                let before = this.deck.borrow().clone();
                let slide_id = before.slides[index].id.clone();
                let result = this.history.borrow_mut().apply(&mut this.deck.borrow_mut(), Operation::ReorderSlide { slide_id, index: target });
                match result { Ok(true) => this.sync_edited_slides(&before, Some(target)), Err(error) => this.workspace.borrow().stage.status().set_label(&error), _ => () }
            });
        }
        let weak = Rc::downgrade(self);
        workspace.inspector.delete.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() { this.editor_request(Request::Delete); }
        });
        for (direction, button) in workspace.inspector.layers.iter().enumerate() {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                let Some(this) = weak.upgrade() else { return; };
                if !this.can_edit() { return; }
                this.commit_inspector(false);
                if this.workspace.borrow().inspector.pending.get() { return; }
                let Some((slide_id, element)) = this.selected() else { return; };
                let target = {
                    let data = this.deck.borrow();
                    let elements = &data.slides[this.workspace.borrow().stage.index()].elements;
                    let Some(index) = elements.iter().position(|item| item.id == element.id) else { return; };
                    match direction { 0 => index.saturating_sub(1), 1 => (index+1).min(elements.len()-1), 2 => 0, _ => elements.len()-1 }
                };
                let result = this.history.borrow_mut().apply(&mut this.deck.borrow_mut(), Operation::ReorderElement { slide_id, element_id: element.id, index: target });
                match result {
                    Ok(true) => this.after_edit(true), Ok(false) => (),
                    Err(error) => this.workspace.borrow().inspector.error.set_label(&error),
                }
            });
        }
        // Enable document actions when the initial preview pass completes.
        let weak = Rc::downgrade(self);
        let epoch = workspace.stage.epoch();
        glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
            let Some(this) = weak.upgrade() else { return glib::ControlFlow::Break; };
            let workspace = this.workspace.borrow();
            if workspace.stage.epoch() != epoch { return glib::ControlFlow::Break; }
            let ready = workspace.prepared.get(); drop(workspace);
            if ready { this.refresh(); glib::ControlFlow::Break } else { glib::ControlFlow::Continue }
        });
    }

    pub fn slide_action(self: &Rc<Self>, action: crate::slide_controls::Action) {
        self.commit_inspector(false);
        if !self.can_edit() || self.workspace.borrow().inspector.pending.get() { return; }
        let before = self.deck_snapshot();
        let id = match &action { crate::slide_controls::Action::Move {id,..} | crate::slide_controls::Action::Duplicate {id} | crate::slide_controls::Action::Delete {id} => id };
        let Some(source) = before.slides.iter().position(|slide| &slide.id == id) else { return; };
        let current = self.workspace.borrow().stage.index();
        let (operation, target) = match action {
            crate::slide_controls::Action::Move {id,boundary} => {
                let Some(target) = lectern::editor::reorder_destination(source,boundary,before.slides.len()) else { return; };
                (Operation::ReorderSlide {slide_id:id,index:target},target)
            }
            crate::slide_controls::Action::Duplicate {id} => (Operation::DuplicateSlide {slide_id:id},source+1),
            crate::slide_controls::Action::Delete {id} => {
                if before.slides.len() == 1 { return; }
                let target = if source < current {current-1} else if source == current {current.min(before.slides.len()-2)} else {current};
                (Operation::DeleteSlide {slide_id:id},target)
            }
        };
        let result = self.history.borrow_mut().apply(&mut self.deck.borrow_mut(),operation);
        match result { Ok(true) => self.sync_edited_slides(&before,Some(target)), Err(error) => self.workspace.borrow().stage.status().set_label(&error), _ => () }
    }

    fn refresh_figure_inspector(&self) {
        let Some((_,element)) = self.selected() else { return; };
        let ids=element.content.asset_ids();if ids.is_empty(){return;}
        let data=self.deck.borrow();let inspector=self.workspace.borrow().inspector.clone();let views=self.figure_links.views.borrow();
        let mut ready=true;let mut loading=false;let mut details=Vec::new();let mut names=Vec::new();
        for(id_index,id)in ids.iter().enumerate(){
            let Some(asset)=data.assets.iter().find(|a|a.id==*id)else{ready=false;continue;};
            let source=match &asset.source{AssetSource::External{path}=>path.clone(),AssetSource::Project{path}=>format!("Project link: {path}"),AssetSource::Owned{path}=>format!("Project copy: {path}")};
            let view=views.get(*id);let valid=view.is_some_and(|v|v.image.is_some()||(asset.media_type==lectern::model::MediaType::Html&&v.message.is_empty()));ready&=valid;
            loading|=view.is_none()||view.is_some_and(|v|v.message.starts_with("Loading"));
            let role=if matches!(element.content,Content::InteractiveHtml{..}){if id_index==0{"HTML"}else{"Preview"}}else{"Source"};
            let message=if valid{if matches!(asset.source,AssetSource::Owned{..}){"Project copy"}else{"Linked"}}else{view.map(|v|v.message.as_str()).filter(|s|!s.is_empty()).unwrap_or("Loading…")};details.push(format!("{role}\n{source}\n{message}"));
            names.push(std::path::Path::new(match &asset.source{AssetSource::External{path}|AssetSource::Project{path}|AssetSource::Owned{path}=>path}).file_name().and_then(|n|n.to_str()).unwrap_or("Source").to_string());
        }
        inspector.figure_source.set_text(&details.join("\n\n"));inspector.source_details.set_tooltip_text(Some(&names.join(" · ")));
        let owned=ids.iter().all(|id|data.assets.iter().any(|a|a.id==*id&&matches!(a.source,AssetSource::Owned{..})));
        inspector.make_copy.set_sensitive(!owned);inspector.make_copy.set_tooltip_text(Some(if owned{"These sources are already project-owned copies"}else{"Copy these sources into the project; shared sources update together. Originals are kept."}));
        inspector.figure_status.set_text(if ready{if owned{"Project copy"}else{"Linked"}}else if loading{"Loading…"}else{"Source unavailable"});
        inspector.video_hint.set_visible(false);
        if let Content::Video{asset_id,..}=&element.content{let gif=data.assets.iter().any(|a|a.id==*asset_id&&a.media_type==lectern::model::MediaType::Gif);inspector.video_loop.set_visible(!gif);inspector.video_muted.set_visible(!gif);}
        let padded=element.content.poster_id().and_then(|id|views.get(id)).and_then(|v|v.image.as_ref()).is_some_and(|image|{let r=lectern::figures::fitted_rect(image.width,image.height,element.rect);(r.width-element.rect.width).abs()>0.01||(r.height-element.rect.height).abs()>0.01});inspector.fit_figure.set_visible(padded);
    }

    pub fn figures_busy(&self) -> bool { self.figure_links.is_busy() }
    pub fn figure_event_count(&self) -> u64 { self.figure_links.event_count() }

    pub async fn set_figure_path(self: &Rc<Self>, path: PathBuf, relink: bool) -> Result<(),String> {self.set_linked_path(path,relink,false).await}
    pub async fn set_video_path(self: &Rc<Self>, path: PathBuf, relink: bool) -> Result<(),String> {self.set_linked_path(path,relink,true).await}
    async fn set_linked_path(self: &Rc<Self>, path: PathBuf, relink: bool, video:bool) -> Result<(),String> {
        self.commit_inspector(false);
        if !self.can_edit() || self.workspace.borrow().inspector.pending.get() { return Err("Finish the current edit before linking a figure.".into()); }
        let index = self.workspace.borrow().stage.index();
        let slide_id = self.deck.borrow().slides[index].id.clone();
        let target = if relink {
            Some(self.selected().filter(|(_,element)| matches!(element.content,Content::Figure {..}) && !video || matches!(element.content,Content::Video {..}) && video).ok_or(if video {"Select a video to relink."}else{"Select a figure to relink."})?.1)
        } else { None };
        let directory = self.location.borrow().as_ref().map(|location| location.directory.clone());
        let asset = if video {lectern::video::asset_for_path(&path,directory.as_deref())?} else {lectern::figures::asset_for_path(&path,directory.as_deref())?};
        let resolved = lectern::figures::resolve(&asset,directory.as_deref())?;
        self.busy.set(true); self.refresh();
        let media = asset.media_type;
        let loaded = io(move || if video {lectern::video::load(&resolved,media)} else {lectern::figures::load(&resolved,media)}).await;
        self.busy.set(false); self.refresh();
        let image = loaded?;
        let (operation,id) = if let Some(element) = target {
            (if video {Operation::RelinkVideo {slide_id,element_id:element.id.clone(),asset:asset.clone()}}else{Operation::RelinkFigure {slide_id,element_id:element.id.clone(),asset:asset.clone()}},element.id)
        } else {
            let element = Element {id:new_id(),rect:lectern::customization::media_box(&self.deck.borrow(),video).map(|r|lectern::figures::fitted_rect(image.width,image.height,r)).unwrap_or_else(||lectern::figures::initial_rect(&image,&self.deck.borrow())),content:if video {Content::Video {asset_id:asset.id.clone(),playback:Default::default()}}else{Content::Figure {asset_id:asset.id.clone()}}};
            let id = element.id.clone(); (if video {Operation::AddVideo {slide_id,element,asset:asset.clone()}}else{Operation::AddFigure {slide_id,element,asset:asset.clone()}},id)
        };
        let changed = self.history.borrow_mut().apply(&mut self.deck.borrow_mut(),operation)?;
        if changed {
            self.workspace.borrow().stage.selection.replace(Some(id));
            self.figure_links.poll(&self.deck.borrow(),directory);
            let mut views = self.figure_links.views.borrow_mut();
            let used:usize = views.values().filter_map(|view|view.image.as_ref()).map(|image|image.png.len()).sum();
            let view = if used + image.png.len() <= lectern::figures::MAX_CACHE_BYTES {
                lectern::figures::View {bibliography:None,image:Some(image),message:String::new()}
            } else { lectern::figures::View {bibliography:None,image:None,message:"Figure preview cache is full (128 MiB).".into()} };
            views.insert(asset.id,view); drop(views);
            self.after_edit(true);
        }
        Ok(())
    }

    fn choose_figure(self: &Rc<Self>, relink: bool) {
        self.commit_inspector(false);
        if !self.can_edit() || self.workspace.borrow().inspector.pending.get() { return; }
        self.busy.set(true); self.refresh();
        let this = self.clone();
        glib::spawn_future_local(async move {
            let filter = gtk::FileFilter::new(); filter.set_name(Some("Figures · PNG, JPEG, SVG, PDF"));
            for suffix in ["png","jpg","jpeg","svg","pdf"] { filter.add_suffix(suffix); }
            let filters = gio::ListStore::new::<gtk::FileFilter>(); filters.append(&filter);
            let dialog = gtk::FileDialog::builder().title(if relink {"Relink figure"} else {"Link figure"})
                .accept_label(if relink {"Relink"} else {"Link Figure"}).modal(true).filters(&filters).build();
            let result = dialog.open_future(Some(&this.window)).await;
            this.busy.set(false); this.refresh();
            let result = match result {
                Ok(file) => match file.path() { Some(path) => this.set_figure_path(path,relink).await, None => Err("Choose a local figure file.".into()) },
                Err(error) if error.matches(gtk::DialogError::Dismissed) || error.matches(gtk::DialogError::Cancelled) => return,
                Err(error) => Err(format!("Could not choose a figure: {error}")),
            };
            if let Err(error) = result { this.message("Figure was not linked",&error).await; }
        });
    }

    pub async fn set_html_paths(self:&Rc<Self>,path:PathBuf,poster_path:PathBuf,relink:bool)->Result<(),String>{
        self.commit_inspector(false);if !self.can_edit()||self.workspace.borrow().inspector.pending.get(){return Err("Finish the current edit before linking HTML.".into());}
        let index=self.workspace.borrow().stage.index();let slide_id=self.deck.borrow().slides[index].id.clone();let target=if relink{Some(self.selected().filter(|(_,e)|matches!(e.content,Content::InteractiveHtml{..})).ok_or("Select interactive HTML to relink.")?.1)}else{None};
        let directory=self.location.borrow().as_ref().map(|l|l.directory.clone());let asset=lectern::interactive::asset_for_path(&path,directory.as_deref())?;let poster=lectern::figures::asset_for_path(&poster_path,directory.as_deref())?;
        self.busy.set(true);self.refresh();let media=poster.media_type;let result=io(move||{lectern::interactive::load(&path)?;lectern::figures::load(&poster_path,media)}).await;self.busy.set(false);self.refresh();let image=result?;
        let (op,id)=if let Some(e)=target{(Operation::SetInteractiveSources{slide_id,element_id:e.id.clone(),asset,poster},e.id)}else{
            let rect=lectern::customization::media_box(&self.deck.borrow(),false).map(|r|lectern::figures::fitted_rect(image.width,image.height,r)).unwrap_or_else(||lectern::figures::initial_rect(&image,&self.deck.borrow()));let element=Element{id:new_id(),rect,content:Content::InteractiveHtml{asset_id:asset.id.clone(),poster_asset_id:poster.id.clone()}};let id=element.id.clone();(Operation::Paste{slide_id,element,assets:vec![asset,poster],macros:Default::default()},id)};
        if self.history.borrow_mut().apply(&mut self.deck.borrow_mut(),op)?{self.workspace.borrow().stage.selection.replace(Some(id));self.figure_links.poll(&self.deck.borrow(),directory);self.after_edit(true);}Ok(())
    }
    fn choose_html(self:&Rc<Self>,relink:bool){
        self.commit_inspector(false);if !self.can_edit()||self.workspace.borrow().inspector.pending.get(){return;}self.busy.set(true);self.refresh();let this=self.clone();
        glib::spawn_future_local(async move{
            let result:Result<Option<(PathBuf,PathBuf)>,String>=async{
                let filter=gtk::FileFilter::new();filter.set_name(Some("Self-contained HTML · libraries and data must be embedded"));for suffix in ["html","htm"]{filter.add_suffix(suffix);}let filters=gio::ListStore::new::<gtk::FileFilter>();filters.append(&filter);
                let pick=gtk::FileDialog::builder().title(if relink{"Relink interactive HTML source"}else{"Link interactive HTML source"}).filters(&filters).modal(true).build();
                let source=match pick.open_future(Some(&this.window)).await{Ok(f)=>f.path().ok_or("Choose a local HTML file.")?,Err(e) if e.matches(gtk::DialogError::Dismissed)||e.matches(gtk::DialogError::Cancelled)=>return Ok(None),Err(e)=>return Err(e.to_string())};
                let filter=gtk::FileFilter::new();filter.set_name(Some("Static companion for preview and PDF · PNG, JPEG, SVG, PDF"));for suffix in ["png","jpg","jpeg","svg","pdf"]{filter.add_suffix(suffix);}let filters=gio::ListStore::new::<gtk::FileFilter>();filters.append(&filter);
                let pick=gtk::FileDialog::builder().title("Choose static companion figure for previews and PDF").filters(&filters).modal(true).build();
                match pick.open_future(Some(&this.window)).await{Ok(f)=>Ok(Some((source,f.path().ok_or("Choose a local static companion figure.")?))),Err(e) if e.matches(gtk::DialogError::Dismissed)||e.matches(gtk::DialogError::Cancelled)=>Ok(None),Err(e)=>Err(e.to_string())}
            }.await;this.busy.set(false);this.refresh();let result=match result{Ok(Some((a,p)))=>this.set_html_paths(a,p,relink).await,Ok(None)=>Ok(()),Err(e)=>Err(e)};if let Err(e)=result{this.message("HTML was not linked",&e).await;}
        });
    }
    async fn interact_html(self:&Rc<Self>,id:&str)->Result<(),String>{
        let deck=self.deck_snapshot();let index=self.workspace.borrow().stage.index();let object=deck.slides[index].elements.iter().find(|e|e.id==id).ok_or("The interactive object no longer exists.")?;let Content::InteractiveHtml{asset_id,..}=&object.content else{return Err("Select interactive HTML.".into());};let asset=deck.assets.iter().find(|a|a.id==*asset_id).ok_or("HTML source link missing.")?;let directory=self.location.borrow().as_ref().map(|l|l.directory.clone());let path=lectern::figures::resolve(asset,directory.as_deref())?;let source=io(move||lectern::interactive::load(&path)).await?;
        let preview=crate::interactive_ui::Preview::prepare(&self.window,&source).await?;self.html_preview.replace(Some(preview.clone()));preview.run().await;self.html_preview.borrow_mut().take();self.window.present();Ok(())
    }

    fn choose_video(self:&Rc<Self>, relink:bool) {
        self.commit_inspector(false);if !self.can_edit()||self.workspace.borrow().inspector.pending.get(){return;}
        self.busy.set(true);self.refresh();let this=self.clone();
        glib::spawn_future_local(async move {
            let filter=gtk::FileFilter::new();filter.set_name(Some("Video · MP4, GIF, WebM"));for suffix in ["mp4","m4v","gif","webm"]{filter.add_suffix(suffix);}
            let filters=gio::ListStore::new::<gtk::FileFilter>();filters.append(&filter);
            let dialog=gtk::FileDialog::builder().title(if relink{"Relink video"}else{"Link video / animated GIF"}).modal(true).filters(&filters).build();
            let result=dialog.open_future(Some(&this.window)).await;this.busy.set(false);this.refresh();
            match result {
                Ok(file)=>{let result=match file.path(){Some(path)=>this.set_video_path(path,relink).await,None=>Err("Choose a local video file.".into())};if let Err(error)=result{this.message("Video was not linked",&error).await;}},
                Err(error) if error.matches(gtk::DialogError::Dismissed)||error.matches(gtk::DialogError::Cancelled)=>(),
                Err(error)=>this.message("Cannot choose video",&error.to_string()).await,
            }
        });
    }

    pub fn apply_math_macros(self: &Rc<Self>, source: &str) -> Result<(), String> {
        let macros = lectern::model::parse_math_macros(source)?;
        if !self.can_edit() { return Err("Wait for the current edit to finish.".into()); }
        let before = self.deck.borrow().clone();
        let changed = self.history.borrow_mut().apply(&mut self.deck.borrow_mut(), Operation::SetMathMacros { macros })?;
        if changed { self.sync_edited_slides(&before, None); }
        Ok(())
    }

    fn edit_math_macros(self: &Rc<Self>) {
        self.commit_inspector(false);
        if !self.can_edit() { return; }
        let this = self.clone();
        glib::spawn_future_local(async move {
            let dialog = adw::AlertDialog::new(Some("Presentation math macros"), Some("Custom macros for this presentation only. Saved definitions appear below. One definition per line, for example \\myR = \\mathbb{R} or \\vect = \\mathbf{#1}. Used by inline math and equations on every slide."));
            let fields = gtk::Box::new(gtk::Orientation::Vertical, 8);
            let source = gtk::TextView::new(); source.set_monospace(true); source.set_wrap_mode(gtk::WrapMode::WordChar);
            source.buffer().set_text(&this.deck.borrow().math_macros.iter().map(|(key,value)| format!("{key} = {value}")).collect::<Vec<_>>().join("\n"));
            let scroll = gtk::ScrolledWindow::builder().has_frame(true).min_content_height(180).min_content_width(350).child(&source).build();
            fields.append(&scroll);
            let error = gtk::Label::new(None); error.set_wrap(true); error.add_css_class("error"); fields.append(&error);
            dialog.set_extra_child(Some(&fields));
            dialog.add_responses(&[("cancel", "Cancel"), ("apply", "Apply macros")]);
            dialog.set_default_response(Some("cancel")); dialog.set_close_response("cancel");
            let weak_dialog = dialog.downgrade(); let weak_error = error.downgrade();
            source.buffer().connect_changed(move |buffer| {
                let Some(dialog) = weak_dialog.upgrade() else { return; };
                let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true);
                let result = lectern::model::parse_math_macros(&text);
                dialog.set_response_enabled("apply", result.is_ok());
                if let Some(error) = weak_error.upgrade() { error.set_label(&result.err().unwrap_or_default()); }
            });
            this.busy.set(true); this.refresh();
            let response = dialog.choose_future(Some(&this.window)).await;
            this.busy.set(false); this.refresh();
            if response == "apply" {
                let buffer = source.buffer(); let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true);
                if let Err(message) = this.apply_math_macros(&text) { this.workspace.borrow().stage.status().set_label(&message); }
            }
        });
    }

    fn edit_template_settings(self: &Rc<Self>, kind: u8) {
        self.commit_inspector(false);
        if !self.can_edit() || self.workspace.borrow().inspector.pending.get() { return; }
        let this = self.clone();
        glib::spawn_future_local(async move {
            let before = this.deck_snapshot();
            let index = this.workspace.borrow().stage.index();
            let directory = this.location.borrow().as_ref().map(|location| location.directory.clone());
            this.busy.set(true); this.refresh();
            let operation = crate::template_ui::edit(&this.window, &before, index, directory, kind).await;
            this.busy.set(false); this.refresh();
            if let Some(operation) = operation {
                let result = this.history.borrow_mut().apply(&mut this.deck.borrow_mut(), operation);
                match result {
                    Ok(true) => this.sync_edited_slides(&before, Some(index)),
                    Err(error) => this.message("Settings were not applied", &error).await,
                    _ => (),
                }
            }
        });
    }

    fn commit_inspector(self: &Rc<Self>, explicit: bool) {
        let inspector = self.workspace.borrow().inspector.clone();
        let stage = self.workspace.borrow().stage.clone();
        if self.busy.get() || stage.editing.get() || stage.previewing.get() || stage.is_navigating()
            || self.workspace.borrow().frozen.is_visible() || self.workspace.borrow().cover.is_visible()
            || (!explicit && !inspector.pending.get()) { return; }
        let Some((slide_id, mut element)) = self.selected() else { return; };
        let restore_color=inspector.paint.intent.get()==Some(false)
            && matches!(&element.content,Content::Text{style,..} if style.preset.is_some());
        if !restore_color && matches!(element.content, Content::Text { .. } | Content::Math { .. }) && !lectern::customization::valid_paint(&inspector.color.text()) {
            inspector.error.set_label("Invalid color code"); return;
        }
        let resync=inspector.update(&mut element,&self.deck.borrow());
        let attempted_rect = element.rect;
        let result = self.history.borrow_mut().apply(&mut self.deck.borrow_mut(), Operation::Replace { slide_id, element });
        match result {
            Ok(changed) => {
                if let Some((_, element)) = self.selected() { inspector.sync_rect(element.rect); }
                inspector.pending.set(false);
                inspector.revision.set(inspector.revision.get().wrapping_add(1));
                inspector.error.set_label("");
                if changed { self.after_edit(resync); }
            }
            Err(error) => {
                if std::env::var_os("LECTERN_VERIFY_EDITOR").is_some() { eprintln!("INSPECTOR CHECK: rejected {attempted_rect:?}: {error}"); }
                inspector.error.set_label(&error);
            }
        }
    }

    fn can_edit(&self) -> bool {
        let workspace = self.workspace.borrow();
        !self.busy.get() && workspace.prepared.get() && workspace.stage.is_ready() && !workspace.stage.editing.get() && !workspace.stage.previewing.get()
    }

    fn editor_request(self: &Rc<Self>, request: Request) {
        if self.busy.get() || !self.workspace.borrow().prepared.get() { return; }
        if let Request::Playback {active}=request {self.workspace.borrow().stage.previewing.set(active);self.refresh();return;}
        if self.workspace.borrow().stage.previewing.get(){return;}
        if let Request::Editing { active } = request {
            if active && self.text_session.borrow().is_none() {
                *self.text_session.borrow_mut() = Some(self.deck.borrow().clone());
                self.workspace.borrow().stage.editing.set(true);
                self.workspace.borrow().stage.status().set_label("Editing rich text · Ctrl+Enter to finish · Esc to cancel · Tab indents");
                self.workspace.borrow().stage.focus_text();
            } else if !active { self.finish_text(false); }
            self.refresh(); return;
        }
        if matches!(request, Request::CancelEditing) { self.finish_text(true); return; }
        if let Request::Align {id, align} = &request {
            if self.workspace.borrow().stage.editing.get() {
                if let Some((slide_id, element)) = self.selected().filter(|(_,element)|element.id == *id) {
                    if matches!(element.content,Content::Text {..}) && self.deck.borrow_mut().apply(Operation::SetAlignment {slide_id,element_id:id.clone(),align:*align}).is_ok() {
                        self.dirty.set(*self.deck.borrow() != *self.saved.borrow());
                    }
                }
                return;
            }
        }
        if self.workspace.borrow().stage.editing.get() {
            if let Request::Text { id, text } = request {
                if let Some((slide_id, element)) = self.selected().filter(|(_, element)| element.id == id) {
                    let result = self.deck.borrow_mut().apply(Operation::SetText { slide_id, element_id: element.id, text: text.clone() });
                    if result.is_ok() {
                        self.workspace.borrow().stage.preview_text(&id, &text);
                        self.dirty.set(*self.deck.borrow() != *self.saved.borrow());
                        self.refresh();
                    }
                }
            }
            return;
        }
        if !self.can_edit() { return; }
        match request {
            Request::Interact{id}=>self.start(Command::Interact(id)),
            Request::Select { id } => {
                self.workspace.borrow().stage.view.grab_focus();
                if *self.workspace.borrow().stage.selection.borrow() == id { return; }
                self.commit_inspector(false);
                if id.as_ref().is_some_and(|id| !self.deck.borrow().slides[self.workspace.borrow().stage.index()].elements.iter().any(|element| &element.id == id)) { return; }
                self.workspace.borrow().stage.selection.replace(id);
                let selected = self.selected();
                self.workspace.borrow().inspector.show_design(selected.as_ref().map(|(_, element)| element),&self.deck.borrow());
                self.refresh();
            }
            Request::Nudge {direction} => {
                if let Some((slide_id,element)) = self.selected() {
                    let rect = lectern::editor::nudged_rect(element.rect,self.deck.borrow().dimensions,direction);
                    self.apply_edit(Operation::SetRect {slide_id,element_id:element.id,rect});
                }
            }
            Request::Rect { id, rect } => {
                if let Some((slide_id, element)) = self.selected().filter(|(_, element)| element.id == id) {
                    self.apply_edit(Operation::SetRect { slide_id, element_id: element.id, rect });
                }
            }
            Request::Align { id, align } => {
                if let Some((slide_id,element)) = self.selected().filter(|(_,element)|element.id == id) {
                    self.apply_edit(Operation::SetAlignment {slide_id,element_id:element.id,align});
                }
            }
            Request::Text { id, text } => {
                if let Some((slide_id, element)) = self.selected().filter(|(_, element)| element.id == id) {
                    self.apply_edit(Operation::SetText { slide_id, element_id: element.id, text });
                }
            }
            Request::Delete => {
                if let Some((slide_id, element)) = self.selected() {
                    self.apply_edit(Operation::Remove { slide_id, element_id: element.id });
                }
            }
            Request::Undo => self.history_step(false), Request::Redo => self.history_step(true),
            Request::Previous | Request::Next => {
                let workspace = self.workspace.borrow();
                let index = workspace.stage.index();
                let next = if matches!(request, Request::Next) { (index + 1).min(self.deck.borrow().slides.len() - 1) } else { index.saturating_sub(1) };
                crate::navigation::select_index(&workspace.slides,next);
            }
            Request::Editing { .. } | Request::CancelEditing | Request::Playback {..} => (),
        }
    }

    fn finish_text(self: &Rc<Self>, cancel: bool) {
        let Some(previous) = self.text_session.borrow_mut().take() else { return; };
        self.workspace.borrow().stage.editing.set(false);
        if cancel { *self.deck.borrow_mut() = previous; }
        else { self.history.borrow_mut().record_session(previous, &self.deck.borrow()); }
        self.after_edit(true);
    }

    fn apply_edit(self: &Rc<Self>, operation: Operation) {
        if !self.can_edit() { return; }
        let result = self.history.borrow_mut().apply(&mut self.deck.borrow_mut(), operation);
        match result {
            Ok(true) => self.after_edit(true),
            Ok(false) => (),
            Err(error) => {
                self.workspace.borrow().stage.reload();
                let this = self.clone();
                glib::spawn_future_local(async move { this.message("Edit was not applied", &error).await; });
            }
        }
    }

    fn after_edit(self: &Rc<Self>, sync_inspector: bool) {
        self.dirty.set(*self.deck.borrow() != *self.saved.borrow());
        let selected = self.selected();
        let workspace = self.workspace.borrow();
        if sync_inspector { workspace.inspector.show_design(selected.as_ref().map(|(_, element)| element),&self.deck.borrow()); }
        if selected.is_none() { workspace.stage.selection.borrow_mut().take(); }
        workspace.prepared.set(false);
        if !workspace.stage.is_navigating() { workspace.stage.update(); }
        let epoch = workspace.stage.epoch();
        let session = workspace.stage.session_id();
        let weak = Rc::downgrade(self);
        workspace.stage.refresh_preview(workspace.previews[workspace.stage.index()].clone(), move || {
            let Some(this) = weak.upgrade() else { return; };
            if this.workspace.borrow().stage.epoch() != epoch || this.workspace.borrow().stage.session_id() != session { return; }
            this.workspace.borrow().prepared.set(true);
            this.refresh();
        });
        drop(workspace);
        self.refresh();
    }

    fn history_step(self: &Rc<Self>, redo: bool) {
        self.commit_inspector(false);
        if !self.can_edit() { return; }
        let before = self.deck.borrow().clone();
        let changed = if redo { self.history.borrow_mut().redo(&mut self.deck.borrow_mut()) }
            else { self.history.borrow_mut().undo(&mut self.deck.borrow_mut()) };
        if !changed { return; }
        // Undoing private metadata must not reload the slide or recapture thumbnails.
        let notes_index = {
            let after = self.deck.borrow();
            before.slides.iter().zip(&after.slides).position(|(a,b)| a.id == b.id && a.notes != b.notes)
                .filter(|&index| {
                    let mut adjusted = before.clone();
                    adjusted.slides[index].notes.clone_from(&after.slides[index].notes);
                    adjusted == *after
                })
        };
        if let Some(index) = notes_index {
            let workspace = self.workspace.borrow();
            if workspace.stage.index() != index { crate::navigation::select_index(&workspace.slides, index); }
            self.dirty.set(*self.deck.borrow() != *self.saved.borrow());
            self.refresh();
        } else {
            self.sync_edited_slides(&before, None);
        }
    }

    fn sync_edited_slides(self: &Rc<Self>, before: &Deck, target: Option<usize>) {
        self.sync_edited_slides_inner(before,target,false);
    }
    fn sync_edited_slides_inner(self: &Rc<Self>, before: &Deck, target: Option<usize>, force_previews: bool) {
        let after = self.deck.borrow().clone();
        let current = self.workspace.borrow().stage.index();
        let structural = force_previews || before.bibliography!=after.bibliography || (after.bibliography.is_some()&&before.slides!=after.slides) || before.designs != after.designs || before.theme_id != after.theme_id || before.template != after.template || before.sections != after.sections || before.math_macros != after.math_macros || before.default_font != after.default_font || before.default_code_font!=after.default_code_font || before.slides.iter().map(|slide| &slide.id).ne(after.slides.iter().map(|slide| &slide.id));
        let changed = after.slides.iter().enumerate().find(|(_, slide)| before.slides.iter()
            .find(|old| old.id == slide.id).is_none_or(|old| old != *slide)).map(|(index, _)| index);
        let retained = before.slides.get(current).and_then(|slide| after.slides.iter().position(|item| item.id == slide.id));
        let index = target.or(changed).or(retained).unwrap_or(current).min(after.slides.len() - 1);
        let preserved = self.workspace.borrow().stage.selection.borrow().clone().filter(|id|
            after.slides[index].elements.iter().any(|element| &element.id == id));
        if structural {
            {
                let workspace = self.workspace.borrow();
                if let Ok(texture) = workspace.stage.thumbnail() { workspace.frozen_picture.set_paintable(Some(&texture)); }
                workspace.frozen.set_visible(true);
                workspace.stage.selection.borrow_mut().take();
            }
            self.workspace.borrow_mut().sync_rows(before, &after);
            self.window.remove_controller(&*self.keys.borrow());
            let workspace = self.workspace.borrow();
            *self.keys.borrow_mut() = crate::navigation::install(&self.window, &workspace.slides,
                workspace.prepared.clone(), after.slides.len(), workspace.stage.clone());
        }
        let list = self.workspace.borrow().slides.clone();
        list.select_row(list.row_at_index(index as i32).as_ref());
        self.workspace.borrow().counter.set_label(&format!("Slide {} of {}", index + 1, after.slides.len()));
        if structural {
            let workspace = self.workspace.borrow().clone();
            crate::thumbnails::prepare(&workspace.stage, workspace.previews.clone(), &workspace.slides, &workspace.frozen, workspace.prepared.clone());
            self.dirty.set(*self.deck.borrow() != *self.saved.borrow());
            self.refresh();
            if let Some(id) = preserved.as_ref() {
                workspace.inspector.show_design(after.slides[index].elements.iter().find(|element| &element.id == id),&after);
            }
            let epoch = workspace.stage.epoch(); let weak = Rc::downgrade(self);
            glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
                let Some(this) = weak.upgrade() else { return glib::ControlFlow::Break; };
                if this.workspace.borrow().stage.epoch() != epoch { return glib::ControlFlow::Break; }
                if !this.workspace.borrow().prepared.get() || !this.workspace.borrow().stage.is_ready() { return glib::ControlFlow::Continue; }
                this.workspace.borrow().stage.select_object(preserved.clone());
                let selected = this.selected();
                this.workspace.borrow().inspector.show_design(selected.as_ref().map(|(_,element)| element),&this.deck.borrow());
                this.refresh(); glib::ControlFlow::Break
            });
        } else { self.after_edit(true); }
    }

    pub(crate) fn project_directory(&self)->Option<PathBuf>{self.location.borrow().as_ref().map(|l|l.directory.clone())}
    pub fn deck_snapshot(&self) -> Deck { self.deck.borrow().clone() }
    pub fn finish_diagnostic(&self) { self.allow_close.set(true); self.window.close(); }

    pub fn is_busy(&self) -> bool { self.busy.get() || self.clipboard_busy.get() }

    pub fn open_path(self: &Rc<Self>, path: PathBuf) {
        if self.choosing.get() {
            self.requested.replace(Some(path));
            if let Some(dialog) = self.window.visible_dialog() { dialog.close(); }
        } else {
            self.start(Command::OpenPath(path));
        }
    }

    fn hold_slide_creation_status(self:&Rc<Self>){
        let stage=self.workspace.borrow().stage.clone();let status=stage.status();let epoch=stage.epoch();status.begin_activity("Creating slide…");let weak=Rc::downgrade(self);
        glib::timeout_add_local(std::time::Duration::from_millis(50),move ||{
            let Some(this)=weak.upgrade()else{return glib::ControlFlow::Break;};
            if !status.activity_active(){return glib::ControlFlow::Break;}
            let workspace=this.workspace.borrow();
            if stage.epoch()!=epoch||stage.view.root().is_none(){status.finish_activity();return glib::ControlFlow::Break;}
            if stage.has_failed(){status.set_label("Slide could not be created");return glib::ControlFlow::Break;}
            if workspace.prepared.get()&&stage.is_ready(){status.finish_activity();return glib::ControlFlow::Break;}
            glib::ControlFlow::Continue
        });
    }

    fn refresh(&self) {
        self.refresh_figure_inspector();
        let workspace = self.workspace.borrow();
        let editing = workspace.stage.editing.get() || workspace.stage.previewing.get();
        workspace.root.set_sensitive(!self.busy.get());
        workspace.inspector.root.set_sensitive(!editing && !workspace.frozen.is_visible());
        workspace.inspector.inline_tools.set_visible(workspace.stage.editing.get());
        workspace.inspector.inline_tools.set_sensitive(!self.busy.get()&&!workspace.stage.previewing.get());
        workspace.slides.set_sensitive(!editing && workspace.prepared.get());
        workspace.move_up.set_sensitive(!editing && !self.busy.get() && workspace.prepared.get() && workspace.stage.index() > 0);
        workspace.move_down.set_sensitive(!editing && !self.busy.get() && workspace.prepared.get() && workspace.stage.index()+1 < self.deck.borrow().slides.len());
        workspace.stage.set_editing_enabled(!self.busy.get() && workspace.prepared.get());
        let mut options=workspace.stage.canvas.get();options.active=true;options.reference=workspace.inspector.reference.get().index();workspace.stage.configure_canvas(options);
        let old=workspace.inspector.syncing.replace(true);workspace.inspector.snapping.set_active(options.snapping);workspace.inspector.syncing.set(old);


        self.keys.borrow().set_propagation_phase(if self.busy.get() { gtk::PropagationPhase::None } else { gtk::PropagationPhase::Capture });
        let data = self.deck.borrow();
        let can_assign=!editing && workspace.prepared.get() && !self.busy.get();
        let has_objects=!data.slides[workspace.stage.index()].elements.is_empty();
        workspace.inspector.appearances.set_sensitive(can_assign && has_objects);
        workspace.inspector.appearances.set_tooltip_text(Some(if has_objects{"Choose which objects appear at each presentation step"}else{"Add an object to this slide before assigning a reveal order"}));
        let has_sections=!data.sections.is_empty();
        workspace.inspector.section.set_sensitive(can_assign && has_sections);
        workspace.inspector.section.set_tooltip_text(Some(if has_sections{"Assign this slide to a presentation section"}else{"Create a section using Create → Sections before assigning this slide"}));
        let elements = &data.slides[workspace.stage.index()].elements;
        workspace.inspector.sync_objects(elements,workspace.stage.selection.borrow().as_deref(),data.dimensions);
        let position = workspace.stage.selection.borrow().as_ref().and_then(|id| elements.iter().position(|element| &element.id == id));
        for (direction, button) in workspace.inspector.layers.iter().enumerate() {
            let movable = position.is_some_and(|index| if direction==0 || direction==2 { index>0 } else { index+1<elements.len() });
            button.set_sensitive(!editing && workspace.prepared.get() && workspace.stage.is_ready() && movable);
        }
        workspace.inspector.set_presentation_font(&data.default_font);
        let old=workspace.inspector.syncing.replace(true);workspace.inspector.default_code_font.set_font_desc(&gtk::pango::FontDescription::from_string(&data.default_code_font));workspace.inspector.syncing.set(old);
        workspace.inspector.resolve_color(&data);
        workspace.notes.editor.set_sensitive(!editing && workspace.prepared.get());
        if workspace.prepared.get() { workspace.notes.sync(&data, workspace.stage.index()); }
        self.refresh_actions(&workspace, &data, editing);
    }

    fn refresh_actions(&self, workspace: &Workspace, data: &Deck, editing: bool) {
        let mark = if self.dirty.get() { " •" } else { "" };
        self.title.set_title(&format!("{}{mark}", data.title));
        self.window.set_title(Some(&format!("{}{mark} — Lectern", data.title)));
        let location = self.location.borrow();
        let subtitle = location.as_ref().map(|location| location.directory.display().to_string()).unwrap_or("Not saved".into());
        self.title.set_subtitle(&subtitle);
        for action in self.actions.borrow().iter() {
            let enabled = match action.name().as_str() {
                "own-assets" => lectern::portable::used_ids(&data).iter().any(|id|data.assets.iter().any(|a|a.id==*id&&!matches!(a.source,AssetSource::Owned{..}))),
                "undo" => self.history.borrow().can_undo(), "redo" => self.history.borrow().can_redo(),
                "cut-object" => !self.clipboard_busy.get() && workspace.stage.selection.borrow().is_some(),
                "copy-object" => workspace.stage.selection.borrow().is_some(),
                "paste-object" => !self.clipboard_busy.get() && self.window.clipboard().formats().contain_mime_type(object_clipboard::MIME),
                "save" => self.dirty.get() || location.is_none(), _ => true,
            };
            action.set_enabled(!self.busy.get() && !editing && workspace.prepared.get() && enabled);
        }
    }

    fn replace(self: &Rc<Self>, deck: Deck, location: Option<Location>) {
        let reference=self.workspace.borrow().inspector.reference.get();
        let positions = { let old = self.workspace.borrow(); (old.root.position(), old.inner.position()) };
        self.window.remove_controller(&*self.keys.borrow());
        let stage = self.workspace.borrow().stage.clone();
        stage.begin_document();
        if let Some(overlay) = stage.view.parent().and_then(|parent| parent.downcast::<gtk::Overlay>().ok()) {
            overlay.set_child(None::<&gtk::Widget>);
        }
        self.text_session.borrow_mut().take();
        self.figure_links.invalidate();
        *self.saved.borrow_mut() = deck.clone();
        *self.history.borrow_mut() = History::default();
        *self.deck.borrow_mut() = deck;
        *self.location.borrow_mut() = location;
        self.dirty.set(false);
        self.rename_folder.set(false);
        for (pane,header) in self.workspace.borrow().panes.iter().zip(&self.headers) { pane.remove(header); }
        let workspace = Workspace::with_stage(self.deck.clone(), Some(stage));
        let old = self.workspace.borrow();
        workspace.notes.height.set(if old.notes.editor.is_mapped() {
            old.notes.split.height() - old.notes.split.position() - 6
        } else { old.notes.height.get() });
        drop(old);
        workspace.inspector.set_reference(reference);
        for (pane,header) in workspace.panes.iter().zip(&self.headers) { pane.add_top_bar(header); }
        workspace.root.set_position(positions.0);
        workspace.inner.set_position(positions.1);
        *self.keys.borrow_mut() = crate::navigation::install(&self.window, &workspace.slides,
            workspace.prepared.clone(), self.deck.borrow().slides.len(), workspace.stage.clone());
        self.content.set_content(Some(&workspace.root));
        *self.workspace.borrow_mut() = workspace;
        self.connect_editor();
        self.refresh();
    }

    fn start(self: &Rc<Self>, command: Command) {
        let stage=self.workspace.borrow().stage.clone();
        if stage.previewing.get(){
            let this=self.clone();
            stage.view.evaluate_javascript("window.closeMediaPreview?.()",None,None,gio::Cancellable::NONE,move |_|{
                this.workspace.borrow().stage.previewing.set(false);this.start(command);
            });return;
        }
        self.commit_inspector(false);
        if self.workspace.borrow().stage.editing.get() {
            self.workspace.borrow().stage.status().set_label("Finish or cancel text editing before continuing.");
            return;
        }
        if self.busy.get() { return; }
        self.history.borrow_mut().finish_notes();
        self.busy.set(true);
        self.refresh();
        let this = self.clone();let exporting=matches!(command,Command::Export(_)|Command::ExportZip|Command::ExportPptx);let presenting=matches!(command,Command::Present(_));
        glib::spawn_future_local(async move {
            if let Err(error) = this.execute(command).await { this.message(if exporting {"Export failed"}else if presenting {"Presentation"}else{"Project operation failed"}, &error).await; }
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
        let dialog = gtk::FileDialog::builder().title(if saving { "Choose a location for the new project folder" } else { "Open Lectern project folder" })
            .accept_label(if saving { "Create Project Here" } else { "Open Project" }).modal(true).build();
        let initial=self.location.borrow().as_ref().map(|location|location.directory.clone());
        if let Some(directory)=initial {
            if let Some(hint)=lectern::portal::chooser_hint(&directory,saving).await {
                dialog.set_initial_folder(Some(&gio::File::for_path(hint)));
            }
        }
        match dialog.select_folder_future(Some(&self.window)).await {
            Ok(file) => file.path().map(Some).ok_or("Choose an extracted project folder containing deck.json. ZIP archives must be extracted first.".into()),
            Err(error) if error.matches(gtk::DialogError::Dismissed) || error.matches(gtk::DialogError::Cancelled) => Ok(None),
            Err(error) => Err(format!("Could not choose a project folder: {error}")),
        }
    }

    async fn own_choose(self:&Rc<Self>,all:bool)->Result<(),String>{
        let ids=if all{lectern::portable::used_ids(&self.deck.borrow())}else{
            self.selected().ok_or("Select an object with linked sources.")?.1.content.asset_ids().into_iter().map(str::to_owned).collect()
        };
        let count=self.deck.borrow().assets.iter().filter(|a|ids.contains(&a.id)&&!matches!(a.source,AssetSource::Owned{..})).count();
        if count==0{return Ok(());}
        let prompt=format!("Copy {count} source file(s) into this project and stop following their originals? Shared sources update together. HTML includes its preview. Original files are kept. Undo restores links; copied files remain available for Redo.{}",if self.location.borrow().is_none(){" Save the project first in the next dialog."}else{""});
        let d=adw::AlertDialog::new(Some("Make project copies?"),Some(&prompt));d.add_responses(&[("cancel","Cancel"),("copy","Make copies")]);d.set_default_response(Some("cancel"));d.set_close_response("cancel");
        if d.choose_future(Some(&self.window)).await!="copy"{return Ok(());}
        let needs_save=self.location.borrow().is_none();
        if needs_save&&!self.save(false).await?{return Ok(());}
        self.own_ids(ids).await
    }
    pub async fn own_ids(self:&Rc<Self>,ids:std::collections::BTreeSet<String>)->Result<(),String>{
        let directory=self.location.borrow().as_ref().ok_or("Save the project before making project copies.")?.directory.clone();
        let before=self.deck_snapshot();let snapshot=before.clone();
        self.workspace.borrow().stage.status().set_label("Copying project assets…");
        let operation=io(move||{let copies=lectern::portable::copies(&snapshot,&directory,&ids)?;copies.write_to(&directory)?;Ok(copies.operation)}).await?;
        if self.deck_snapshot()!=before{return Err("The presentation changed while copying; retry. Copies were retained without changing links.".into());}
        let changed=self.history.borrow_mut().apply(&mut self.deck.borrow_mut(),operation)?;
        if changed{self.sync_edited_slides_inner(&before,None,true);}
        Ok(())
    }
    async fn zip_choose(self:&Rc<Self>)->Result<(),String>{
        let filter=gtk::FileFilter::new();filter.set_name(Some("Editable Lectern project ZIP (includes presenter notes)"));filter.add_suffix("zip");let filters=gio::ListStore::new::<gtk::FileFilter>();filters.append(&filter);
        let name:String=self.deck.borrow().title.chars().take(100).map(|c|if c.is_control()||c=='/'||c=='\\'{'-'}else{c}).collect();
        let picker=gtk::FileDialog::builder().title("Export editable project ZIP (includes presenter notes)").initial_name(format!("{}.zip",name.trim_matches([' ','.']))).filters(&filters).build();
        match picker.save_future(Some(&self.window)).await{Ok(file)=>self.zip_path(file.path().ok_or("Choose a local ZIP destination.")?).await,Err(e)if e.matches(gtk::DialogError::Dismissed)||e.matches(gtk::DialogError::Cancelled)=>Ok(()),Err(e)=>Err(e.to_string())}
    }
    pub async fn zip_path(self:&Rc<Self>,path:PathBuf)->Result<(),String>{
        if self.workspace.borrow().inspector.pending.get(){return Err("Correct the pending inspector value before exporting.".into());}
        let deck=self.deck_snapshot();let directory=self.location.borrow().as_ref().map(|l|l.directory.clone());
        self.workspace.borrow().stage.status().set_label("Packaging project assets…");
        let shown=path.clone();io(move||lectern::portable::write_archive(&deck,directory.as_deref(),&path)).await?;
        self.workspace.borrow().stage.status().set_label(&format!("Exported {}",shown.display()));Ok(())
    }

    async fn pptx_choose(self:&Rc<Self>)->Result<(),String>{
        let filter=gtk::FileFilter::new();filter.set_name(Some("PowerPoint presentation"));filter.add_suffix("pptx");let filters=gio::ListStore::new::<gtk::FileFilter>();filters.append(&filter);
        let name:String=self.deck.borrow().title.chars().take(120).map(|c|if c.is_control()||c=='/'||c=='\\'{'-'}else{c}).collect();
        let picker=gtk::FileDialog::builder().title("Export .pptx").initial_name(format!("{}.pptx",name.trim_matches([' ','.']))).filters(&filters).build();
        match picker.save_future(Some(&self.window)).await{Ok(file)=>self.pptx_path(file.path().ok_or("Choose a local PowerPoint destination.")?).await,Err(e)if e.matches(gtk::DialogError::Dismissed)||e.matches(gtk::DialogError::Cancelled)=>Ok(()),Err(e)=>Err(e.to_string())}
    }
    pub async fn pptx_path(self:&Rc<Self>,path:PathBuf)->Result<(),String>{
        if self.workspace.borrow().inspector.pending.get(){return Err("Correct the pending inspector value before exporting.".into());}
        if !path.extension().is_some_and(|s|s.eq_ignore_ascii_case("pptx")){return Err("Choose a .pptx export filename.".into());}
        let deck=self.deck_snapshot();let directory=self.location.borrow().as_ref().map(|l|l.directory.clone());
        lectern::pptx::validate_destination(&deck,directory.as_deref(),&path)?;
        let destination=lectern::export::Destination::inspect(&path)?;
        self.workspace.borrow().stage.status().set_label("Preparing PowerPoint…");
        let snapshot=io(move||lectern::export::Snapshot::freeze(&deck,directory.as_deref())).await?;
        self.workspace.borrow().stage.status().set_label("Rendering PowerPoint layers…");
        let bytes=crate::pptx_ui::render(snapshot).await?;
        io(move||destination.write(&bytes)).await?;
        self.workspace.borrow().stage.status().set_label(&format!("Exported {}",path.display()));Ok(())
    }

    async fn export_choose(self:&Rc<Self>,pdf:bool)->Result<(),String>{
        let extension=if pdf {"pdf"}else{"html"};let filter=gtk::FileFilter::new();filter.set_name(Some(if pdf {"PDF presentation"}else{"Standalone HTML presentation"}));filter.add_suffix(extension);
        let filters=gio::ListStore::new::<gtk::FileFilter>();filters.append(&filter);
        let suggested:String=self.deck.borrow().title.chars().take(120).map(|ch|if ch.is_control() || ch=='/' || ch=='\\' {'-'}else{ch}).collect();
        let dialog=gtk::FileDialog::builder().title(if pdf {"Export PDF"}else{"Export standalone HTML"}).initial_name(format!("{}.{}",suggested.trim_matches([' ','.']),extension)).filters(&filters).build();
        let file=match dialog.save_future(Some(&self.window)).await {
            Ok(file)=>file,Err(error) if error.matches(gtk::DialogError::Dismissed)||error.matches(gtk::DialogError::Cancelled)=>return Ok(()),Err(error)=>return Err(error.to_string()),
        };
        let path=file.path().ok_or("Choose a local export destination.")?;
        self.export_path(path,pdf).await
    }
    pub async fn export_path(self:&Rc<Self>,path:PathBuf,pdf:bool)->Result<(),String>{
        if self.workspace.borrow().inspector.pending.get(){return Err("Correct the pending inspector value before exporting.".into());}
        let extension=if pdf {"pdf"}else{"html"};if path.extension().and_then(|s|s.to_str()).map(str::to_ascii_lowercase).as_deref()!=Some(extension){return Err(format!("Choose a .{extension} export filename."));}
        let deck=self.deck.borrow().clone();let directory=self.location.borrow().as_ref().map(|location|location.directory.clone());
        let canonical=|file:&std::path::Path|std::fs::canonicalize(file).ok().or_else(||Some(std::fs::canonicalize(file.parent()?).ok()?.join(file.file_name()?)));
        let output=canonical(&path).ok_or("Choose an existing export folder.")?;
        if directory.as_ref().is_some_and(|base|canonical(&base.join("deck.json")).as_ref()==Some(&output)) || deck.assets.iter().any(|asset|lectern::figures::resolve(asset,directory.as_deref()).ok().and_then(|source|canonical(&source)).as_ref()==Some(&output)){return Err("Choose an output separate from the project and linked source files.".into());}
        let destination=lectern::export::Destination::inspect(&path)?;
        self.workspace.borrow().stage.status().set_label("Freezing export assets…");
        let snapshot=io(move ||lectern::export::Snapshot::freeze(&deck,directory.as_deref())).await?;
        let dimensions=snapshot.deck().dimensions;let pages=snapshot.deck().slides.len();
        let html=io(move ||snapshot.html(pdf)).await?;
        self.workspace.borrow().stage.status().set_label("Preparing portable presentation…");
        let renderer=crate::export_ui::Renderer::load(&html).await?;
        let bytes=if pdf {
            let temp=path.parent().ok_or("Choose an export folder.")?.join(format!(".lectern-pdf-{}.pdf",new_id()));
            struct Cleanup(PathBuf);impl Drop for Cleanup{fn drop(&mut self){let _=std::fs::remove_file(&self.0);}}
            let _cleanup=Cleanup(temp.clone());renderer.pdf(&temp,dimensions.width,dimensions.height,pages).await?
        }else{html.into_bytes()};
        io(move ||destination.write(&bytes)).await?;
        self.workspace.borrow().stage.status().set_label(&format!("Exported {}",path.display()));Ok(())
    }

    async fn choose_name(&self, heading: &str, body: &str, accept: &str) -> Option<String> {
        let entry = gtk::Entry::builder().text(&self.deck.borrow().title).max_length(512).activates_default(true).build();
        let dialog = adw::AlertDialog::new(Some(heading), Some(body));
        dialog.set_extra_child(Some(&entry));
        dialog.add_responses(&[("cancel", "Cancel"), ("accept", accept)]);
        dialog.set_default_response(Some("accept"));
        dialog.set_close_response("cancel");
        (dialog.choose_future(Some(&self.window)).await == "accept").then(|| entry.text().trim().to_string())
    }

    async fn save(&self, save_as: bool) -> Result<bool, String> {
        let previous = self.location.borrow().clone();
        let mut deck = self.deck.borrow().clone();
        lectern::citations::sync_snapshot(&mut deck,&self.workspace.borrow().stage.figures.borrow());
        let saved = if save_as || previous.is_none() {
            let Some(name) = self.choose_name("Name the project folder", "Lectern will create a folder with this name in the location you choose next.", "Choose Location…").await else { return Ok(false); };
            project::validate_name(&name)?;
            if deck.assets.iter().any(|asset| matches!(asset.source, AssetSource::Project { .. })) {
                let directory = previous.as_ref().ok_or("Save the source project before creating a linked copy.")?.directory.clone();
                lectern::figures::externalize_project_links(&mut deck,&directory);
            }
            let Some(parent) = self.choose_folder(true).await? else { return Ok(false); };
            deck.title = name;
            let candidate = deck.clone();
            let assets=self.history.borrow().owned_assets();let base=previous.as_ref().map(|p|p.directory.clone());let owned_deck=deck.clone();
            let owned=io(move||lectern::portable::Files::owned(&owned_deck,&assets,base.as_deref())).await?;
            let checked_parent = parent.clone(); let checked_name = deck.title.clone();
            let collision = io(move || project::named_collision(&checked_parent, &checked_name)).await?;
            if let Some(location) = collision {
                let dialog = adw::AlertDialog::new(Some("Overwrite this presentation?"), Some(&format!(
                    "{} already contains a Lectern project. Replace its presentation data? Other files in this folder will be kept.", location.directory.display())));
                dialog.add_responses(&[("cancel", "Cancel"), ("replace", "Overwrite")]);
                dialog.set_response_appearance("replace", adw::ResponseAppearance::Destructive);
                dialog.set_close_response("cancel"); dialog.set_default_response(Some("cancel"));
                if dialog.choose_future(Some(&self.window)).await != "replace" { return Ok(false); }
                io(move || project::replace_confirmed_with_assets(&location, &candidate,&owned)).await?
            } else { io(move || project::create_named_with_assets(&parent, &candidate,&owned)).await? }
        } else {
            let mut previous = previous.clone().unwrap();
            let renaming = self.rename_folder.get() && previous.directory.file_name().is_none_or(|name| name != deck.title.as_str());
            if renaming {
                let target = previous.directory.parent().ok_or("Use Save As to create a named project folder.")?.join(&deck.title);
                let needs_parent=lectern::portal::needs_parent_access(&previous.directory);
                let description=if needs_parent {
                    format!("From: {}\nTo: {}\n\nThe folder and its contents move together. Next, choose the folder containing this project to allow the rename.",
                        previous.directory.file_name().unwrap_or_default().to_string_lossy(),deck.title)
                }else{format!("From: {}\nTo: {}\n\nThe folder and all its contents move together.",previous.directory.display(),target.display())};
                let dialog = adw::AlertDialog::new(Some("Rename the project folder and save?"),Some(&description));
                dialog.add_responses(&[("cancel", "Cancel"), ("rename", "Rename and Save")]);
                dialog.set_close_response("cancel");
                dialog.set_default_response(Some("cancel"));
                if dialog.choose_future(Some(&self.window)).await != "rename" { return Ok(false); }
                if needs_parent {
                    let picker=gtk::FileDialog::builder().title("Choose the folder containing this project")
                        .accept_label("Allow Rename").modal(true).build();
                    if let Some(hint)=lectern::portal::chooser_hint(&previous.directory,true).await {
                        picker.set_initial_folder(Some(&gio::File::for_path(hint)));
                    }
                    let parent=match picker.select_folder_future(Some(&self.window)).await {
                        Ok(file)=>file.path().ok_or("Choose a local containing folder.")?,
                        Err(e) if e.matches(gtk::DialogError::Dismissed)||e.matches(gtk::DialogError::Cancelled)=>return Ok(false),
                        Err(e)=>return Err(e.to_string()),
                    };
                    previous=lectern::portal::through_parent(&previous,&parent).await?;
                }
            }
            let candidate = deck.clone();
            io(move || if renaming { project::save_renamed(&previous, &candidate) }
                else { project::save(&previous.directory, &candidate, Some(&previous.revision)) }).await?
        };
        *self.saved.borrow_mut() = deck.clone();
        self.history.borrow_mut().rebase_title(&deck.title);
        if save_as { if let Some(previous) = &previous { self.history.borrow_mut().externalize_project_links(&previous.directory); } }
        *self.deck.borrow_mut() = deck;
        let renamed = previous.filter(|old| !save_as && old.directory != saved.location.directory)
            .map(|old| old.directory);
        *self.location.borrow_mut() = Some(saved.location);
        self.dirty.set(false);
        self.rename_folder.set(false);
        self.refresh();
        self.remember(renamed).await;
        if let Some(warning) = saved.durability_warning { self.message("Deck saved", &warning).await; }
        Ok(true)
    }

    async fn open_demo(self:&Rc<Self>)->Result<(),String>{
        if self.confirm_changes().await? {let deck=io(||lectern::demo::prepare(&lectern::demo::source_directory())).await?;self.replace(deck,None);}Ok(())
    }
    async fn present(self:&Rc<Self>,current:bool)->Result<(),String>{
        let deck=self.deck_snapshot();let index=self.workspace.borrow().stage.index();let Some(start)=crate::presenter_ui::choose(&self.window,&deck,index,!current).await else{return Ok(());};
        let status=self.workspace.borrow().stage.status();let previous=status.text();status.set_label("Preparing presentation…");
        let result=async {
            let directory=self.location.borrow().as_ref().map(|l|l.directory.clone());let snapshot_deck=deck.clone();
            let posters = {
                let workspace = self.workspace.borrow();
                let views = workspace.stage.figures.borrow();
                deck.assets.iter().filter(|asset| asset.media_type.is_video())
                    .filter_map(|asset| views.get(&asset.id).map(|v| (asset.id.clone(), v.clone())))
                    .collect()
            };
            let snapshot=io(move||lectern::export::Snapshot::freeze_with_posters(&snapshot_deck,directory.as_deref(),&posters)).await?;
            let session=crate::presenter_ui::Session::prepare(&self.window,deck,snapshot,start).await?;let phase=self.keys.borrow().propagation_phase();self.keys.borrow().set_propagation_phase(gtk::PropagationPhase::None);self.presentation.replace(Some(session.clone()));let result=session.run().await;self.presentation.borrow_mut().take();self.keys.borrow().set_propagation_phase(phase);result
        }.await;status.set_label(&previous);result
    }
    async fn edit_citations(self:&Rc<Self>)->Result<(),String>{
        let mut before=self.deck_snapshot();let views=self.workspace.borrow().stage.figures.borrow().clone();
        let source_error=before.bibliography.as_ref().and_then(|b|views.get(&b.asset_id)).map(|v|v.message.clone()).unwrap_or_default();
        lectern::citations::sync_snapshot(&mut before,&views);
        let selected=self.selected().filter(|(_,e)|matches!(e.content,Content::Text{..})).map(|(s,e)|(s,e.id));
        let directory=self.location.borrow().as_ref().map(|l|l.directory.clone());
        let Some(mut draft)=crate::citations_ui::edit(&self.window,&before,directory,source_error).await else{return Ok(());};
        if draft.copy&&draft.bibliography.is_some()&&self.location.borrow().is_none()&&!self.save(false).await? {return Ok(());}
        let directory=self.location.borrow().as_ref().map(|l|l.directory.clone());
        if let(Some(b),Some(asset))=(&mut draft.bibliography,&draft.asset){
            let a=asset.clone();let d=directory.clone();b.entries=io(move||lectern::figures::resolve(&a,d.as_deref()).and_then(|p|lectern::citations::load(&p))).await?;
        }
        let previous=self.deck_snapshot();let mut candidate=previous.clone();
        candidate.apply(Operation::SetBibliography{bibliography:draft.bibliography,asset:draft.asset,references:draft.references})?;
        if draft.copy {if let Some(b)=&candidate.bibliography{
            let ids=std::collections::BTreeSet::from([b.asset_id.clone()]);let dir=directory.clone().ok_or("Save the project before copying bibliography.")?;let snapshot=candidate.clone();
            let operation=io(move||{let plan=lectern::portable::copies(&snapshot,&dir,&ids)?;plan.write_to(&dir)?;Ok(plan.operation)}).await?;candidate.apply(operation)?;
        }}
        if let Some(key)=draft.insert {
            let citation=format!("\\cite{{{key}}}");
            if let Some((slide_id,id))=selected {
                let old=candidate.slides.iter().find(|s|s.id==slide_id).and_then(|s|s.elements.iter().find(|e|e.id==id)).and_then(|e|if let Content::Text{text,..}=&e.content{Some(text.clone())}else{None}).ok_or("The selected text object no longer exists.")?;
                candidate.apply(Operation::SetText{slide_id,element_id:id,text:lectern::citations::append_source(&old,&key)?})?;
            }else{
                let slide_id=candidate.slides[self.workspace.borrow().stage.index()].id.clone();let mut e=lectern::customization::new_element(&candidate,false);if let Content::Text{text,..}=&mut e.content{*text=citation;}candidate.apply(Operation::Add{slide_id,element:e})?;
            }
        }
        candidate.validate()?;if candidate!=previous {
            self.history.borrow_mut().record_session(previous.clone(),&candidate);*self.deck.borrow_mut()=candidate;self.sync_edited_slides_inner(&previous,None,true);
        }
        Ok(())
    }

    async fn execute(self: &Rc<Self>, command: Command) -> Result<(), String> {
        match command {
            Command::Startup(root) => {
                let result = self.startup(root).await;
                self.choosing.set(false);
                if let Some(path) = self.requested.take() { self.load_project(path).await?; }
                result?;
            },
            Command::Citations=>self.edit_citations().await?,
            Command::Own(all)=>self.own_choose(all).await?,
            Command::ExportPptx=>self.pptx_choose().await?,
            Command::ExportZip=>self.zip_choose().await?,
            Command::Interact(id)=>self.interact_html(&id).await?,
            Command::About=>{crate::about_ui::show(&self.window);},
            Command::Present(current)=>self.present(current).await?,
            Command::Help=>{if crate::help_ui::show(&self.window).await{self.open_demo().await?;}},
            Command::Demo=>self.open_demo().await?,
            Command::Export(pdf)=>{self.export_choose(pdf).await?;},
            Command::Save => { self.save(false).await?; }
            Command::SaveAs => { self.save(true).await?; }
            Command::Rename => {
                let Some(title) = self.choose_name("Rename presentation", "The project folder will also use this name when you save.", "Rename").await else { return Ok(()); };
                project::validate_name(&title)?;
                let mut candidate = self.deck.borrow().clone();
                let rename_folder = self.location.borrow().as_ref().is_some_and(|location|
                    location.directory.file_name().is_none_or(|name| name != title.as_str()));
                if candidate.title != title || self.rename_folder.get() != rename_folder {
                    candidate.title = title.clone();
                    candidate.validate()?;
                    *self.deck.borrow_mut() = candidate;
                    self.history.borrow_mut().rebase_title(&title);
                    self.rename_folder.set(rename_folder);
                    self.dirty.set(true);
                }
            }
            Command::New => { if self.confirm_changes().await? { self.replace(Deck::blank(), None); } }
            Command::Open | Command::OpenPath(_) => {
                if !self.confirm_changes().await? { return Ok(()); }
                let path = if let Command::OpenPath(path) = command {
                    let profile = self.profile.borrow().clone();
                    if let Some(root) = profile {
                        if let Err(e) = io(move || lectern::startup::prepare(&root, true)).await {
                            eprintln!("First-launch preference: {e}");
                        }
                    }
                    path
                } else {
                    let Some(path) = self.choose_folder(false).await? else { return Ok(()); };
                    path
                };
                self.load_project(path).await?;
            }
            Command::Close => {
                if self.confirm_changes().await? { self.allow_close.set(true); self.window.close(); }
            }
        }
        Ok(())
    }
}
