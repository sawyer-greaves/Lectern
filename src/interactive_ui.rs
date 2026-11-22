//! Explicit isolated HTML interaction. No editor/presenter bridge is registered.
use std::{cell::{Cell,RefCell},rc::Rc,task::{Poll,Waker}};
use adw::{glib,gtk,prelude::*};
use webkit6::prelude::*;

pub async fn offline_filter(view:&webkit6::WebView)->Result<(),String>{
    let root=if std::env::var_os("LECTERN_VERIFY_RENDER").is_some(){std::env::current_dir().map_err(|e|e.to_string())?.join(".cache/interactive-filter")}else{glib::user_cache_dir().join("lectern/interactive-filter")};
    std::fs::create_dir_all(&root).map_err(|_|"Cannot prepare offline HTML request filter.")?;
    let store=webkit6::UserContentFilterStore::new(root.to_str().ok_or("Invalid cache location.")?);
    let rules=glib::Bytes::from_static(br#"[{"trigger":{"url-filter":"^https?://"},"action":{"type":"block"}},{"trigger":{"url-filter":"^wss?://"},"action":{"type":"block"}},{"trigger":{"url-filter":"^ftp://"},"action":{"type":"block"}}]"#);
    let filter=store.save_future("offline-v1",&rules).await.map_err(|e|format!("Cannot prepare offline HTML filter: {e}"))?;
    view.user_content_manager().ok_or("HTML content manager unavailable.")?.add_filter(&filter);Ok(())
}
pub struct Preview {pub window:gtk::Window,pub view:webkit6::WebView,closed:Cell<bool>,wake:RefCell<Option<Waker>>}
impl Preview {
    pub async fn prepare(parent:&adw::ApplicationWindow,source:&str)->Result<Rc<Self>,String>{
        let data=lectern::interactive::encoded(source)?;let script=include_str!("../assets/interactive/interactive.js");
        let html=format!("<!doctype html><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline' 'unsafe-eval' data: blob:; style-src 'unsafe-inline' data: blob:; frame-src blob:; connect-src 'none'; img-src data: blob:; font-src data: blob:; base-uri 'none'; object-src 'none'; worker-src 'none'; form-action 'none'\"><style>html,body{{margin:0;height:100%;overflow:hidden}}iframe{{width:100%;height:100%;border:0;background:white}}</style><script>{script}\nwindow.exportReady=Promise.resolve(true);window.addEventListener('DOMContentLoaded',()=>{{window.widget=LecternInteractive.open('{data}',document.body,()=>{{widget.dispose();document.body.textContent='Interaction closed. Close this window to return to editing.';}});}});</script><body></body>");
        let renderer=crate::export_ui::Renderer::load(&html).await?;let view=renderer.view;if let Some(settings)=webkit6::prelude::WebViewExt::settings(&view){settings.set_enable_fullscreen(false);}
        let box_=gtk::Box::new(gtk::Orientation::Vertical,0);let bar=gtk::Box::new(gtk::Orientation::Horizontal,8);bar.set_margin_start(12);bar.set_margin_end(12);bar.set_margin_top(8);bar.set_margin_bottom(8);let hint=gtk::Label::new(Some("Offline interactive HTML · Escape closes · external resources disabled"));hint.set_wrap(true);hint.set_hexpand(true);bar.append(&hint);let close=gtk::Button::with_label("Close interaction (Esc)");bar.append(&close);box_.append(&bar);view.set_vexpand(true);view.set_hexpand(true);box_.append(&view);
        let window=gtk::Window::builder().title("Lectern · Interactive HTML").transient_for(parent).modal(true).destroy_with_parent(true).default_width(1000).default_height(700).child(&box_).build();
        let this=Rc::new(Self{window,view,closed:Cell::new(false),wake:RefCell::new(None)});
        let weak=Rc::downgrade(&this);close.connect_clicked(move |_|{if let Some(s)=weak.upgrade(){s.end();}});
        let weak=Rc::downgrade(&this);this.window.connect_close_request(move |_|{if let Some(s)=weak.upgrade(){s.end();}glib::Propagation::Stop});
        let keys=gtk::EventControllerKey::new();keys.set_name(Some("lectern-html-escape"));keys.set_propagation_phase(gtk::PropagationPhase::Capture);let weak=Rc::downgrade(&this);keys.connect_key_pressed(move |_,key,_,_|{if key==gtk::gdk::Key::Escape{if let Some(s)=weak.upgrade(){s.end();}glib::Propagation::Stop}else{glib::Propagation::Proceed}});this.window.add_controller(keys);
        this.view.connect_context_menu(|_,_,_|true);Ok(this)
    }
    pub fn end(&self){if self.closed.replace(true){return;}self.view.stop_loading();self.view.load_html("<!doctype html><title>Interaction ended</title>",None);self.window.destroy();if let Some(w)=self.wake.borrow_mut().take(){w.wake();}}
    pub async fn run(self:&Rc<Self>){self.window.present();std::future::poll_fn(|cx|if self.closed.get(){Poll::Ready(())}else{*self.wake.borrow_mut()=Some(cx.waker().clone());Poll::Pending}).await;}
}
