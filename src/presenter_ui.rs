//! Private native console plus a notes-free audience WebView. No display settings change.
use std::{cell::{Cell,RefCell},rc::Rc,task::{Poll,Waker},time::{Duration,Instant}};
use adw::{gdk,gio,glib,gtk,prelude::*};
use webkit6::prelude::*;
use lectern::{model::Deck,presenter::{Talk,Navigation,DisplayArea}};

fn monitors(window:&adw::ApplicationWindow)->Vec<gdk::Monitor>{let model=gtk::prelude::WidgetExt::display(window).monitors();(0..model.n_items()).filter_map(|i|model.item(i)?.downcast::<gdk::Monitor>().ok()).filter(|m|m.is_valid()).collect()}
fn area(m:&gdk::Monitor)->DisplayArea{let g=m.geometry();DisplayArea{x:g.x(),y:g.y(),width:g.width(),height:g.height()}}
// Keep the window independently shareable and movable without adding
// controls over the slide. Leave media and interactive content alone.
fn windowed_audience(window: &gtk::Window, console: &adw::ApplicationWindow) {
    // A fully covered Wayland surface can stop receiving frame callbacks.
    // Keep slides above our console without taking its keyboard focus. In
    // fullscreen allow the user to switch back to the console normally.
    window.set_transient_for(Some(console));
    let parent = console.downgrade();
    window.connect_fullscreened_notify(move |audience| {
        if audience.is_fullscreen() {
            audience.set_transient_for(None::<&gtk::Window>);
        } else if let Some(console) = parent.upgrade() {
            audience.set_transient_for(Some(&console));
        }
    });
    window.set_decorated(false);
    let press = gtk::GestureClick::new();
    press.set_button(gdk::BUTTON_PRIMARY);
    press.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = window.downgrade();
    press.connect_pressed(move |click, _, x, y| {
        let Some(window) = weak.upgrade() else { return };
        if window.is_fullscreen() { return; }
        let Some(surface) = window.surface().and_downcast::<gdk::Toplevel>() else { return };
        let Some(device) = click.current_event_device() else { return };
        let time = click.current_event_time();
        let right = window.width() as f64 - x;
        let bottom = window.height() as f64 - y;
        use gdk::SurfaceEdge as Edge;
        let edge = match (x < 6., right < 6., y < 6., bottom < 6.) {
            (true, _, true, _) => Edge::NorthWest,
            (_, true, true, _) => Edge::NorthEast,
            (true, _, _, true) => Edge::SouthWest,
            (_, true, _, true) => Edge::SouthEast,
            (true, _, _, _) => Edge::West,
            (_, true, _, _) => Edge::East,
            (_, _, true, _) => Edge::North,
            (_, _, _, true) => Edge::South,
            _ if y < 24. && right > 150. => {
                click.set_state(gtk::EventSequenceState::Claimed);
                surface.begin_move(&device, 1, x, y, time);
                return;
            }
            _ => return,
        };
        click.set_state(gtk::EventSequenceState::Claimed);
        surface.begin_resize(edge, Some(&device), 1, x, y, time);
    });
    window.add_controller(press);
}

pub struct Start {pub monitor:Option<gdk::Monitor>,pub console_monitor:Option<gdk::Monitor>,pub index:usize}
pub async fn choose(window:&adw::ApplicationWindow,deck:&Deck,current:usize,from_first:bool)->Option<Start>{
    let screens=monitors(window);let owner=window.surface().and_then(|s|gtk::prelude::WidgetExt::display(window).monitor_at_surface(&s));
    let own=owner.as_ref().and_then(|own|screens.iter().position(|m|m==own));let areas:Vec<_>=screens.iter().map(area).collect();let builtin:Vec<bool>=screens.iter().map(|m|m.connector().is_some_and(|name|{let n=name.to_ascii_lowercase();["edp","lvds","dsi"].iter().any(|prefix|n.starts_with(prefix))})).collect();let external:Vec<bool>=builtin.iter().map(|built_in|builtin.iter().any(|v|*v) && !built_in).collect();let preferred=own.and_then(|i|lectern::presenter::display_pair(&areas,i,&external));
    let dialog=adw::AlertDialog::new(Some("Start presenting"),Some("Choose an audience output for slides and a different private console output. Separate outputs use fullscreen windows. Mirrored displays cannot keep notes private; choose Windowed to share just the audience window."));
    let fields=gtk::Box::new(gtk::Orientation::Vertical,8);let names:Vec<String>=std::iter::once("Windowed (screen sharing or rehearsal)".into()).chain(screens.iter().enumerate().map(|(i,m)|{let a=area(m);format!("Display {} · {} · {} × {}{}",i+1,m.model().as_deref().unwrap_or("Monitor"),a.width,a.height,if Some(m)==owner.as_ref(){" · this window"}else{""})})).collect();
    let label=gtk::Label::new(Some("Audience display"));label.set_xalign(0.0);fields.append(&label);let display=gtk::DropDown::from_strings(&names.iter().map(String::as_str).collect::<Vec<_>>());display.set_selected(preferred.map_or(0,|(i,_)|i as u32+1));fields.append(&display);
    let private_label=gtk::Label::new(Some("Private console display"));private_label.set_xalign(0.0);fields.append(&private_label);
    let private_names:Vec<String>=std::iter::once("Keep this editor's display".into()).chain(names.iter().skip(1).cloned()).collect();let private=gtk::DropDown::from_strings(&private_names.iter().map(String::as_str).collect::<Vec<_>>());private.set_selected(preferred.map_or(0,|(_,i)|i as u32+1));fields.append(&private);
    let error=gtk::Label::new(None);error.set_wrap(true);error.add_css_class("error");fields.append(&error);
    let first=gtk::CheckButton::with_label("Start from the first slide");first.set_active(from_first);fields.append(&first);
    let hint=gtk::Label::new(Some("Start the stopwatch with the play icon or the first forward reveal/slide change. Escape ends presentation mode from either view."));hint.set_wrap(true);hint.set_max_width_chars(58);fields.append(&hint);
    dialog.set_extra_child(Some(&fields));dialog.add_responses(&[("cancel","Cancel"),("present","Present")]);dialog.set_default_response(Some("cancel"));dialog.set_close_response("cancel");
    let update=std::rc::Rc::new({let display=display.downgrade();let private=private.downgrade();let error=error.downgrade();let screens=screens.clone();let owner=owner.clone();let weak=dialog.downgrade();move ||{
        let(Some(display),Some(private),Some(error))=(display.upgrade(),private.upgrade(),error.upgrade())else{return;};
        let audience=display.selected().checked_sub(1).and_then(|i|screens.get(i as usize));let console=private.selected().checked_sub(1).and_then(|i|screens.get(i as usize)).or(owner.as_ref());private.set_sensitive(audience.is_some());
        let valid=audience.is_none() || audience.zip(console).is_some_and(|(a,c)|area(a)!=area(c));error.set_text(if valid{""}else{"Choose different audience and private display areas, or use Windowed."});if let Some(dialog)=weak.upgrade(){dialog.set_response_enabled("present",valid);}
    }});
    let refresh=update.clone();display.connect_selected_notify(move |_|refresh());let refresh=update.clone();private.connect_selected_notify(move |_|refresh());update();
    if dialog.choose_future(Some(window)).await!="present"{return None;}
    let monitor=display.selected().checked_sub(1).and_then(|i|screens.get(i as usize)).cloned();let console_monitor=if monitor.is_some(){private.selected().checked_sub(1).and_then(|i|screens.get(i as usize)).cloned().or(owner)}else{None};
    if monitor.as_ref().zip(console_monitor.as_ref()).is_some_and(|(a,c)|area(a)==area(c)){return None;}
    Some(Start{monitor,console_monitor,index:if first.is_active(){0}else{current.min(deck.slides.len()-1)}})

}

pub struct Session {
    pub audience:gtk::Window,
    pub notes:gtk::TextView,
    pub next:webkit6::WebView,
    pub state:RefCell<Talk>,
    window:adw::ApplicationWindow,
    original:gtk::Widget,
    title:Option<glib::GString>,
    console:gtk::Box,
    deck:Deck,
    audience_view:webkit6::WebView,
    next_stack:gtk::Stack,
    next_title:gtk::Label,
    current:gtk::Label,
    count:gtk::Label,
    timer:gtk::Label,
    timer_button:gtk::Button,
    previous:gtk::Button,
    next_button:gtk::Button,
    target:Option<gdk::Monitor>,
    console_target:Option<gdk::Monitor>,
    original_monitor:Option<gdk::Monitor>,
    original_fullscreen:bool,
    original_maximized:bool,
    placed_console:Cell<bool>,
    anchor:Instant,
    viewport:Cell<(i32,i32,i32,i32)>,
    closed:Cell<bool>,
    active:Cell<bool>,
    wake:RefCell<Option<Waker>>,
    error:RefCell<Option<String>>,
    keys:RefCell<Vec<(gtk::Widget,gtk::EventControllerKey)>>,
    signals:RefCell<Vec<(glib::Object,glib::SignalHandlerId)>>,
}
impl Session {
    pub async fn prepare(window:&adw::ApplicationWindow,deck:Deck,snapshot:lectern::export::Snapshot,start:Start)->Result<Rc<Self>,String>{
        deck.validate()?;let state=Talk::with_appearances(deck.slides.iter().map(|s|s.appearances.len()).collect(),start.index)?;
        if start.monitor.iter().chain(start.console_monitor.iter()).any(|m|!m.is_valid()){return Err("The chosen audience display was disconnected. Choose a screen again.".into());}
        // The export snapshot is already notes-free; these extra styles affect this live view only.
        let audience_html=snapshot.html(false)?.replace("</head>","<style>#viewer-controls{display:none!important}html,body{background:#000!important}.media-preview video::-webkit-media-controls-fullscreen-button,.reveal-player::-webkit-media-controls-fullscreen-button{display:none}</style></head>");
        let next_html=snapshot.html(true)?.replace("</head>","<style>html,body{background:#000!important}</style></head>");
        let audience_renderer=crate::export_ui::Renderer::load(&audience_html).await?;let next_renderer=crate::export_ui::Renderer::load(&next_html).await?;
        let audience_view=audience_renderer.view;if let Some(settings)=webkit6::prelude::WebViewExt::settings(&audience_view){settings.set_enable_fullscreen(false);}let next=next_renderer.view;audience_view.connect_context_menu(|_,_,_|true);next.connect_context_menu(|_,_,_|true);next.set_size_request(1,1);next.set_can_target(false);next.set_focusable(false);next.set_hexpand(true);next.set_vexpand(true);
        let audience=gtk::Window::builder().title("Lectern · Audience presentation").default_width(960).default_height(540).child(&audience_view).build();if let Some(app)=window.application(){audience.set_application(Some(&app));}
        if start.monitor.is_none() {
            windowed_audience(&audience, window);
        }
        let console=gtk::Box::new(gtk::Orientation::Vertical,0);let header=adw::HeaderBar::new();let heading=adw::WindowTitle::new("Presenter view",&deck.title);header.set_title_widget(Some(&heading));console.append(&header);
        let bar=gtk::Box::new(gtk::Orientation::Horizontal,8);for set in [bar.clone().upcast::<gtk::Widget>()]{set.set_margin_start(12);set.set_margin_end(12);set.set_margin_top(8);set.set_margin_bottom(8);}
        let previous=gtk::Button::with_label("Previous");let next_button=gtk::Button::with_label("Next");let count=gtk::Label::new(None);let spacer=gtk::Box::new(gtk::Orientation::Horizontal,0);spacer.set_hexpand(true);
        let timer=gtk::Label::new(Some("00:00"));timer.add_css_class("title-1");timer.add_css_class("monospace");timer.add_css_class("presenter-timer");timer.set_width_chars(8);let timer_button=gtk::Button::from_icon_name("media-playback-start-symbolic");timer_button.set_tooltip_text(Some("Start timer"));timer_button.update_property(&[gtk::accessible::Property::Label("Start timer")]);let reset=gtk::Button::with_label("Reset timer");
        for w in [previous.clone().upcast::<gtk::Widget>(),next_button.clone().upcast(),count.clone().upcast(),spacer.upcast(),timer.clone().upcast(),timer_button.clone().upcast(),reset.clone().upcast()]{bar.append(&w);}console.append(&bar);
        let current=gtk::Label::new(None);current.set_xalign(0.0);current.set_wrap(true);current.add_css_class("title-2");current.set_margin_start(16);current.set_margin_end(16);current.set_margin_bottom(10);console.append(&current);
        let body=gtk::Paned::new(gtk::Orientation::Horizontal);body.set_hexpand(true);body.set_vexpand(true);body.set_position(560);let left=gtk::Box::new(gtk::Orientation::Vertical,8);left.set_overflow(gtk::Overflow::Hidden);left.set_margin_start(12);left.set_margin_end(12);let next_title=gtk::Label::new(None);next_title.set_wrap(true);next_title.set_xalign(0.0);left.append(&next_title);
        let next_stack=gtk::Stack::new();next_stack.set_overflow(gtk::Overflow::Hidden);next_stack.set_vexpand(true);let frame=gtk::AspectFrame::builder().ratio(16.0/9.0).obey_child(false).child(&next).build();frame.set_overflow(gtk::Overflow::Hidden);next_stack.add_named(&frame,Some("slide"));let end=gtk::Label::new(Some("End of presentation"));end.add_css_class("title-2");next_stack.add_named(&end,Some("end"));left.append(&next_stack);body.set_start_child(Some(&left));
        let right=gtk::Box::new(gtk::Orientation::Vertical,8);right.set_margin_start(12);right.set_margin_end(12);let notes_label=gtk::Label::new(Some("Presenter notes · private"));notes_label.set_xalign(0.0);notes_label.add_css_class("heading");right.append(&notes_label);
        let notes=gtk::TextView::new();notes.set_editable(false);notes.set_cursor_visible(false);notes.set_wrap_mode(gtk::WrapMode::WordChar);notes.add_css_class("presenter-notes");notes.set_left_margin(12);notes.set_right_margin(12);notes.set_top_margin(12);notes.set_bottom_margin(12);let scroll=gtk::ScrolledWindow::builder().min_content_width(260).has_frame(true).vexpand(true).child(&notes).build();right.append(&scroll);body.set_end_child(Some(&right));console.append(&body);
        let footer=gtk::Box::new(gtk::Orientation::Horizontal,8);footer.set_margin_start(12);footer.set_margin_end(12);footer.set_margin_top(10);footer.set_margin_bottom(10);let full=gtk::Button::with_label("Toggle audience fullscreen");let stop=gtk::Button::with_label("End presentation (Esc)");stop.add_css_class("destructive-action");let notice=gtk::Label::new(Some(if start.monitor.is_some(){"Slides only on the chosen display · Esc ends"}else{"Share only “Lectern · Audience presentation” to keep notes private"}));notice.set_wrap(true);notice.set_hexpand(true);notice.set_xalign(0.0);footer.append(&notice);footer.append(&full);footer.append(&stop);console.append(&footer);
        let session=Rc::new(Self{audience,notes,next,state:RefCell::new(state),window:window.clone(),original:window.content().ok_or("Editor content is unavailable.")?,title:window.title(),console,deck,audience_view,next_stack,next_title,current,count,timer,timer_button,previous,next_button,target:start.monitor,console_target:start.console_monitor,original_monitor:window.surface().and_then(|s|gtk::prelude::WidgetExt::display(window).monitor_at_surface(&s)),original_fullscreen:window.is_fullscreen(),original_maximized:window.is_maximized(),placed_console:Cell::new(false),anchor:Instant::now(),viewport:Cell::new((0,0,0,0)),closed:Cell::new(false),active:Cell::new(false),wake:RefCell::new(None),error:RefCell::new(None),keys:RefCell::new(vec![]),signals:RefCell::new(vec![])});
        for(button,action)in[(&session.previous,Navigation::Previous),(&session.next_button,Navigation::Next)]{let weak=Rc::downgrade(&session);button.connect_clicked(move |_|{if let Some(s)=weak.upgrade(){s.navigate(action);}});}
        let weak=Rc::downgrade(&session);session.timer_button.connect_clicked(move |_|{if let Some(s)=weak.upgrade(){let mut state=s.state.borrow_mut();if state.clock.running(){state.clock.pause(s.anchor.elapsed());}else{state.clock.start(s.anchor.elapsed());}drop(state);s.sync_timer();}});
        let weak=Rc::downgrade(&session);reset.connect_clicked(move |_|{if let Some(s)=weak.upgrade(){s.state.borrow_mut().clock.reset();s.sync_timer();}});
        let weak=Rc::downgrade(&session);stop.connect_clicked(move |_|{if let Some(s)=weak.upgrade(){s.end();}});
        let weak = Rc::downgrade(&session);
        full.connect_clicked(move |_| {
            let Some(s) = weak.upgrade() else { return };
            if s.audience.is_fullscreen() {
                s.audience.unfullscreen();
            } else {
                if let Some(monitor) = &s.target {
                    s.audience.fullscreen_on_monitor(monitor);
                } else {
                    // Some window managers refuse fullscreen for a transient.
                    s.audience.set_transient_for(None::<&gtk::Window>);
                    s.audience.fullscreen();
                }
                s.audience.present();
            }
        });
        let weak=Rc::downgrade(&session);session.audience.connect_close_request(move |_|{if let Some(s)=weak.upgrade(){s.end();}glib::Propagation::Stop});
        for (widget,console_keys) in [(window.clone().upcast::<gtk::Widget>(),true),(session.audience.clone().upcast(),false)]{let keys=gtk::EventControllerKey::new();keys.set_name(Some("lectern-presenter-keys"));keys.set_propagation_phase(gtk::PropagationPhase::Capture);let weak=Rc::downgrade(&session);keys.connect_key_pressed(move |_,key,_,modifiers|{let Some(s)=weak.upgrade()else{return glib::Propagation::Proceed;};if key==gdk::Key::Escape{s.end();return glib::Propagation::Stop;}if !console_keys{return glib::Propagation::Proceed;}if key==gdk::Key::space && gtk::prelude::RootExt::focus(&s.window).is_some_and(|w|w.is::<gtk::Button>()||w.ancestor(gtk::Button::static_type()).is_some()){return glib::Propagation::Proceed;}if modifiers.intersects(gdk::ModifierType::CONTROL_MASK|gdk::ModifierType::ALT_MASK|gdk::ModifierType::SUPER_MASK){return glib::Propagation::Proceed;}let action=match key{gdk::Key::Right|gdk::Key::Down|gdk::Key::Page_Down|gdk::Key::space=>Some(Navigation::Next),gdk::Key::Left|gdk::Key::Up|gdk::Key::Page_Up=>Some(Navigation::Previous),gdk::Key::Home=>Some(Navigation::First),gdk::Key::End=>Some(Navigation::Last),_=>None};if let Some(a)=action{s.navigate(a);glib::Propagation::Stop}else{glib::Propagation::Proceed}});widget.add_controller(keys.clone());session.keys.borrow_mut().push((widget,keys));}
        let Some(manager)=session.audience_view.user_content_manager()else{session.end();return Err("Audience keyboard context is unavailable.".into());};if !manager.register_script_message_handler("presenter",Some("lectern-presenter")){session.end();return Err("Could not initialize presentation keyboard navigation.".into());}let weak=Rc::downgrade(&session);manager.connect_script_message_received(Some("presenter"),move |_,value|{let Some(s)=weak.upgrade()else{return;};if !value.is_string(){return;}let text=value.to_str();if text.len()>32{return;}match text.as_str(){"exit"=>s.end(),"next"=>s.navigate(Navigation::Next),"previous"=>s.navigate(Navigation::Previous),"first"=>s.navigate(Navigation::First),"last"=>s.navigate(Navigation::Last),_=>()}});
        let install=session.audience_view.call_async_javascript_function_future("window.addEventListener('keydown',e=>{if(e.ctrlKey||e.altKey||e.metaKey)return;const k=e.key;if(k!=='Escape'&&(document.querySelector('.media-preview')||e.target?.closest?.('button,video,input,textarea,select,a,[contenteditable]')))return;const action=k==='Escape'?'exit':['ArrowRight','ArrowDown','PageDown',' '].includes(k)?'next':['ArrowLeft','ArrowUp','PageUp'].includes(k)?'previous':k==='Home'?'first':k==='End'?'last':null;if(action){e.preventDefault();e.stopImmediatePropagation();window.webkit.messageHandlers.presenter.postMessage(action);}},true);new MutationObserver(()=>{for(const button of document.querySelectorAll('.media-preview nav button'))button.textContent='Close media';}).observe(document.body,{childList:true});return true;",None,Some("lectern-presenter"),None).await;
        if let Err(e)=install{if !session.closed.get(){session.end();return Err(format!("Could not initialize presentation keys: {e}"));}}
        Ok(session)
    }
    fn issue(self:&Rc<Self>,view:&webkit6::WebView,index:usize,step:usize,play:bool){let weak=Rc::downgrade(self);view.evaluate_javascript(&format!("window.lecternShow({index},{step},{play})"),None,None,gio::Cancellable::NONE,move |result|{if let Err(e)=result{if let Some(s)=weak.upgrade(){if !s.closed.get(){*s.error.borrow_mut()=Some(format!("Presentation rendering failed: {e}"));s.end();}}}});}
    pub fn navigate(self:&Rc<Self>,action:Navigation){
        if self.closed.get(){return;}
        let mut state=self.state.borrow_mut();let before=(state.index,state.step);
        let changed=state.navigate(action,self.anchor.elapsed());
        let play=action==Navigation::Next&&state.index==before.0&&state.step>before.1;
        drop(state);if changed{self.sync(play);}
    }
    fn sync(self:&Rc<Self>,play:bool){let state=self.state.borrow();let slide=&self.deck.slides[state.index];self.current.set_text(&format!("Slide {} · {}",state.index+1,slide.title));self.count.set_text(&format!("{} / {} · Step {} / {}",state.index+1,state.count,state.step,state.total_steps()));self.previous.set_sensitive(state.can_previous());self.next_button.set_sensitive(state.can_next());self.notes.buffer().set_text(if slide.notes.is_empty(){"No presenter notes for this slide."}else{&slide.notes});self.issue(&self.audience_view,state.index,state.step,play);
        if let Some(next)=state.upcoming(){self.next_stack.set_visible_child_name("slide");self.next_title.set_text(&format!("Next · {}",self.deck.slides[next].title));self.issue(&self.next,next,0,false);}else{self.next_stack.set_visible_child_name("end");self.next_title.set_text("Next · End of presentation");}drop(state);self.sync_timer();}
    fn fit_views(self:&Rc<Self>){
        let size=(self.audience_view.width(),self.audience_view.height(),self.next.width(),self.next.height());
        if self.viewport.replace(size)!=size {
            self.audience_view.evaluate_javascript("window.dispatchEvent(new Event('resize'))",None,None,gio::Cancellable::NONE,|_|{});
            if let Some(i)=self.state.borrow().upcoming(){self.issue(&self.next,i,0,false);self.next.evaluate_javascript("window.dispatchEvent(new Event('resize'))",None,None,gio::Cancellable::NONE,|_|{});}
        }
    }
    pub(crate) fn sync_timer(&self){let state=self.state.borrow();self.timer.set_text(&lectern::presenter::format_time(state.clock.elapsed(self.anchor.elapsed())));let label=if state.clock.running(){"Pause timer"}else if state.clock.started(){"Resume timer"}else{"Start timer"};self.timer_button.set_icon_name(if state.clock.running(){"media-playback-pause-symbolic"}else{"media-playback-start-symbolic"});self.timer_button.set_tooltip_text(Some(label));self.timer_button.update_property(&[gtk::accessible::Property::Label(label)]);}
    fn watch_displays(self:&Rc<Self>){let display=gtk::prelude::WidgetExt::display(&self.window);let model=display.monitors();let weak=Rc::downgrade(self);let id=model.connect_items_changed(move |_,_,_,_|{if let Some(s)=weak.upgrade(){s.display_changed();}});self.signals.borrow_mut().push((model.upcast(),id));for monitor in monitors(&self.window){let weak=Rc::downgrade(self);let id=monitor.connect_invalidate(move |_|{if let Some(s)=weak.upgrade(){s.display_changed();}});self.signals.borrow_mut().push((monitor.clone().upcast(),id));let weak=Rc::downgrade(self);let id=monitor.connect_geometry_notify(move |_|{if let Some(s)=weak.upgrade(){s.display_changed();}});self.signals.borrow_mut().push((monitor.upcast(),id));}}
    fn display_changed(&self){if !self.closed.get(){*self.error.borrow_mut()=Some("Display configuration changed. Presentation ended to keep presenter notes private. Choose your screens again.".into());self.end();}}
    pub fn end(&self){if self.closed.replace(true){return;}self.state.borrow_mut().clock.pause(self.anchor.elapsed());for(obj,id)in self.signals.borrow_mut().drain(..){obj.disconnect(id);}for(widget,keys)in self.keys.borrow_mut().drain(..){widget.remove_controller(&keys);}for view in [&self.audience_view,&self.next]{view.stop_loading();view.load_html("<!doctype html><title>Presentation ended</title>",None);}self.audience.destroy();if self.active.replace(false){self.window.set_content(Some(&self.original));self.window.set_title(self.title.as_deref());if self.placed_console.replace(false){if self.original_fullscreen{if let Some(m)=self.original_monitor.as_ref().filter(|m|m.is_valid()){self.window.fullscreen_on_monitor(m);}else{self.window.fullscreen();}}else{self.window.unfullscreen();if self.original_maximized{self.window.maximize();}else{self.window.unmaximize();}}}self.window.present();}if let Some(wake)=self.wake.borrow_mut().take(){wake.wake();}}
    pub async fn run(self:&Rc<Self>)->Result<(),String>{
        if self.closed.get(){return Ok(());}
        if self.target.iter().chain(self.console_target.iter()).any(|m|!m.is_valid()){self.end();return Err("The chosen audience display was disconnected. Choose your screens again.".into());}
        if self.target.is_some() && (self.console_target.is_none() || self.target.as_ref().zip(self.console_target.as_ref()).is_some_and(|(a,c)|area(a)==area(c))){self.end();return Err("Choose different private and audience displays, or use Windowed.".into());}
        self.active.set(true);self.window.set_content(Some(&self.console));self.window.set_title(Some("Lectern · Presenter view"));if let Some(m)=&self.console_target{self.placed_console.set(true);self.window.fullscreen_on_monitor(m);}self.audience.present();if let Some(m)=&self.target{self.audience.fullscreen_on_monitor(m);}self.sync(false);self.window.present();self.watch_displays();
        let weak=Rc::downgrade(self);glib::timeout_add_local(Duration::from_millis(200),move ||{let Some(s)=weak.upgrade()else{return glib::ControlFlow::Break;};if s.closed.get(){return glib::ControlFlow::Break;}s.sync_timer();s.fit_views();glib::ControlFlow::Continue});
        std::future::poll_fn(|cx|{if self.closed.get(){Poll::Ready(())}else{*self.wake.borrow_mut()=Some(cx.waker().clone());Poll::Pending}}).await;
        match self.error.borrow_mut().take(){Some(e)=>Err(e),None=>Ok(())}
    }
    pub fn audience_view(&self)->&webkit6::WebView{&self.audience_view}
    pub fn is_closed(&self)->bool{self.closed.get()}
}
