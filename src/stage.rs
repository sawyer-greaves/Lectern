use std::{cell::{Cell, RefCell}, collections::{BTreeSet,BTreeMap}, path::PathBuf, rc::Rc};
use adw::{gdk, gio, glib, gtk};
use webkit6::prelude::*;
use lectern::{model::Deck, render};

const ORIGIN: &str = "lectern://app/";

#[derive(Debug, PartialEq)]
enum Route<'a> {
    Slide(usize),
    Figure(&'a str, &'a str),
    Media(&'a str,&'a str,&'a str),
    Asset(&'a str, &'static str),
}

fn route(uri: &str, count: usize) -> Option<Route<'_>> {
    let path = uri.strip_prefix(ORIGIN)?;
    if let Some(media)=path.strip_prefix("media/") {
        let (id,file)=media.split_once('/')?;let id=id.strip_prefix("asset-")?;let (revision,extension)=file.rsplit_once('.')?;
        return (!id.is_empty()&&id.len()<=128&&id.bytes().all(|ch|ch.is_ascii_alphanumeric()||b"-_.".contains(&ch))&&revision.len()==64&&revision.bytes().all(|ch|ch.is_ascii_hexdigit())&&["mp4","gif","webm"].contains(&extension)).then_some(Route::Media(id,revision,extension));
    }
    if let Some(figure) = path.strip_prefix("figures/") {
        let (id, revision) = figure.split_once('/')?;
        let id = id.strip_prefix("asset-")?;
        let revision = revision.strip_suffix(".png")?;
        return (!id.is_empty() && id.len() <= 128 && id.bytes().all(|ch| ch.is_ascii_alphanumeric() || b"-_.".contains(&ch))
            && revision.len() == 64 && revision.bytes().all(|ch| ch.is_ascii_hexdigit())).then_some(Route::Figure(id,revision));
    }
    if let Some(number) = path.strip_prefix("slides/") {
        let index = number.parse::<usize>().ok()?;
        return (index < count && number == index.to_string())
            .then_some(Route::Slide(index));
    }
    let mime = match path {
        "icons/candidates/podium-contrasting-edge.svg" => "image/svg+xml",
        "stage/stage.css" | "vendor/katex/katex.min.css" => "text/css",
        "stage/stage.js" | "stage/geometry.js" | "stage/math.js" | "stage/inline-editor.js" | "vendor/katex/katex.min.js" => "application/javascript",
        _ => {
            let name = path.strip_prefix("vendor/katex/fonts/KaTeX_")?;
            if name.contains("..") || !name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) {
                return None;
            }
            if name.ends_with(".woff2") { "font/woff2" }
            else if name.ends_with(".woff") { "font/woff" }
            else if name.ends_with(".ttf") { "font/ttf" }
            else { return None; }
        }
    };
    Some(Route::Asset(path, mime))
}

fn respond(request: &webkit6::URISchemeRequest, deck: &Deck, session: &str, figures: &lectern::figures::Views, media_sources:&BTreeMap<String,PathBuf>) {
    let uri = request.uri().unwrap_or_default();
    if let Some(Route::Media(id,revision,extension))=route(&uri,deck.slides.len()) {
        let asset=deck.assets.iter().find(|asset|asset.id==id&&asset.media_type.is_video()&&asset.media_type.extension()==extension&&deck.slides.iter().flat_map(|slide|&slide.elements).any(|element|matches!(&element.content,lectern::model::Content::Video{asset_id,..} if asset_id==id)));
        if let (Some(asset),Some(path))=(asset,media_sources.get(id)) {
            if figures.get(id).and_then(|view|view.image.as_ref()).is_some_and(|image|image.revision==revision) {
                respond_media(request,path.clone(),asset.media_type,revision.to_string());return;
            }
        }
        request.finish_error(&mut glib::Error::new(gio::IOErrorEnum::NotFound,"Video source is unavailable or changed."));return;
    }
    let result = match route(&uri, deck.slides.len()) {
        Some(Route::Slide(index)) => render::document_with_figures(deck, index, figures)
            .map(|html| (glib::Bytes::from_owned(html.replace("class=\"slide\"", &format!("class=\"slide\" data-session=\"{session}\"")).into_bytes()), "text/html")),
        Some(Route::Asset(path, mime)) => gio::resources_lookup_data(
            &format!("/org/lectern/app/{path}"), gio::ResourceLookupFlags::NONE,
        ).ok().map(|bytes| (bytes, mime)),
        Some(Route::Figure(id,revision)) => figures.get(id).and_then(|view| view.image.as_ref())
            .filter(|image| image.revision == revision).map(|image| (glib::Bytes::from_owned(image.png.clone()),"image/png")),
        None | Some(Route::Media(..)) => None,
    };
    if let Some((bytes, mime)) = result {
        let stream = gio::MemoryInputStream::from_bytes(&bytes);
        request.finish(&stream, bytes.len() as i64, Some(mime));
    } else {
        request.finish_error(&mut glib::Error::new(gio::IOErrorEnum::NotFound, "Bundled slide resource not found"));
    }
}

/// Background preview loads cannot replace an active operation's status.
#[derive(Clone)]
pub struct StageStatus {label:gtk::Label,activity:Rc<Cell<bool>>}
impl StageStatus {
    fn new(label:&gtk::Label)->Self{Self{label:label.clone(),activity:Rc::new(Cell::new(false))}}
    pub fn text(&self)->glib::GString{self.label.text()}
    fn display(&self,text:&str){if self.label.text()!=text{self.label.set_label(text);}}
    pub fn set_label(&self,text:&str){
        if self.activity.get()&&matches!(text,"Ready"|"Loading slide…"){return;}
        self.activity.set(false);self.display(text);
    }
    pub fn begin_activity(&self,text:&str){self.activity.set(true);self.display(text);}
    pub fn finish_activity(&self){if self.activity.replace(false){self.display("Ready");}}
    pub fn activity_active(&self)->bool{self.activity.get()}
}

#[derive(Clone,Copy,PartialEq,serde::Serialize)]
pub struct CanvasOptions {pub active:bool,pub snapping:bool,pub reference:usize}
impl Default for CanvasOptions {fn default()->Self{Self{active:false,snapping:true,reference:4}}}

#[derive(Clone)]
pub struct Stage {
    pub canvas:Rc<Cell<CanvasOptions>>,
    pub figures: Rc<RefCell<lectern::figures::Views>>,
    pub media_sources:Rc<RefCell<BTreeMap<String,PathBuf>>>,
    pub previewing:Rc<Cell<bool>>,
    pub view: webkit6::WebView,
    pub editing: Rc<Cell<bool>>,
    pub selection: Rc<RefCell<Option<String>>>,
    enabled: Rc<Cell<bool>>,
    session: Rc<RefCell<String>>,
    handler: Rc<RefCell<Option<Rc<dyn Fn(lectern::editor::Request)>>>>,
    selected: Rc<Cell<usize>>,
    ready: Rc<Cell<bool>>,
    navigating: Rc<Cell<bool>>,
    failed: Rc<Cell<bool>>,
    epoch: Rc<Cell<u64>>,
    requests: Rc<RefCell<BTreeSet<String>>>,
    status: StageStatus,
    deck: Rc<RefCell<Deck>>,
}

#[link(name="libgio-2.0.so.0",kind="dylib",modifiers="+verbatim")]
unsafe extern "C" {fn g_unix_input_stream_new(fd:i32,close_fd:i32)->*mut gio::ffi::GInputStream;}
fn respond_media(request:&webkit6::URISchemeRequest,path:PathBuf,media:lectern::model::MediaType,revision:String) {
    use std::os::fd::IntoRawFd;use glib::translate::from_glib_full;
    enum Body { File(std::fs::File,u64), Range(Vec<u8>,u64,u64,u64,bool) }
    let range=request.http_headers().and_then(|headers|headers.one("Range")).map(|value|value.to_string());let request=request.clone();
    glib::spawn_future_local(async move {
        let result=gio::spawn_blocking(move ||->Result<Body,String>{
            if lectern::video::revision(&lectern::video::stamp(&path)?)?!=revision{return Err("Video changed — refresh its preview.".into());}
            if let Some(range)=range {let (bytes,start,end,total,partial)=lectern::video::read_range(&path,Some(&range))?;Ok(Body::Range(bytes,start,end,total,partial))}
            else{let file=lectern::video::open(&path)?;let length=file.metadata().map_err(|_|"Cannot inspect video.")?.len();Ok(Body::File(file,length))}
        }).await;
        let result=match result{Ok(value)=>value,Err(_)=>Err("Video reading task stopped.".into())};
        let body=match result{Ok(body)=>body,Err(error)=>{request.finish_error(&mut glib::Error::new(gio::IOErrorEnum::NotFound,&error));return;}};
        let headers=webkit6::soup::MessageHeaders::new(webkit6::soup::MessageHeadersType::Response);
        headers.append("Accept-Ranges","bytes");headers.append("Cache-Control","no-store");
        let (stream,length,partial)=match body {
            Body::File(file,length)=>{let stream:gio::InputStream=unsafe{from_glib_full(g_unix_input_stream_new(file.into_raw_fd(),1))};(stream,length,false)},
            Body::Range(bytes,start,end,total,partial)=>{let length=bytes.len() as u64;headers.append("Content-Range",&format!("bytes {start}-{end}/{total}"));(gio::MemoryInputStream::from_bytes(&glib::Bytes::from_owned(bytes)).upcast(),length,partial)},
        };
        headers.append("Content-Length",&length.to_string());
        let response=webkit6::URISchemeResponse::new(&stream,length as i64);response.set_content_type(media.mime());response.set_status(if partial{206}else{200},None);response.set_http_headers(headers);request.finish_with_response(&response);
    });
}

pub(crate) fn sync_appearance(view: &webkit6::WebView) {
    let manager=adw::StyleManager::default();
    // Named-color lookup supports the pre-accent-property runtime without new dependencies.
    #[allow(deprecated)]
    let accent=if manager.find_property("accent-color-rgba").is_some(){Some(manager.property::<gdk::RGBA>("accent-color-rgba"))}else{view.style_context().lookup_color("accent_bg_color")}.unwrap_or_else(||gdk::RGBA::parse("#3584e4").unwrap());
    let color=serde_json::to_string(&accent.to_string()).unwrap();
    let rgb=serde_json::to_string(&[accent.red()*255.,accent.green()*255.,accent.blue()*255.]).unwrap();
    let mode = if manager.is_dark() { "dark" } else { "light" };
    view.evaluate_javascript(&format!("document.documentElement.dataset.editorAppearance = '{mode}';window.setEditorAccent?.({color},{rgb})"),None,None,gio::Cancellable::NONE, |_| {});
}

impl Stage {
    pub fn new(status: &gtk::Label, deck: Rc<RefCell<Deck>>) -> Self {
        let context = webkit6::WebContext::new();
        let content = deck.clone();
        let session = Rc::new(RefCell::new(lectern::model::new_id()));
        let resource_session = session.clone();
        let figures = Rc::new(RefCell::new(lectern::figures::Views::new()));
        let resource_figures = figures.clone();
        let media_sources=Rc::new(RefCell::new(BTreeMap::new()));let resource_media=media_sources.clone();
        context.register_uri_scheme("lectern", move |request| respond(request, &content.borrow(), &resource_session.borrow(), &resource_figures.borrow(),&resource_media.borrow()));
        if let Some(security) = context.security_manager() {
            security.register_uri_scheme_as_secure("lectern");
            security.register_uri_scheme_as_cors_enabled("lectern");
            security.register_uri_scheme_as_display_isolated("lectern");
        }
        let network_session = webkit6::NetworkSession::new_ephemeral();
        network_session.connect_download_started(|_, download| download.cancel());
        let settings = webkit6::Settings::builder()
            .enable_javascript(true)
            .allow_file_access_from_file_urls(false)
            .allow_universal_access_from_file_urls(false)
            .allow_modal_dialogs(false)
            .enable_html5_local_storage(false)
            .enable_dns_prefetching(false)
            .enable_media(true)
            .media_playback_requires_user_gesture(false)
            .enable_media_stream(false)
            .enable_webaudio(false)
            .enable_webgl(false)
            .javascript_can_access_clipboard(false)
            .javascript_can_open_windows_automatically(false)
            .build();
        let manager = webkit6::UserContentManager::new();
        assert!(manager.register_script_message_handler("editor", None));
        let view = webkit6::WebView::builder().user_content_manager(&manager)
            .web_context(&context).network_session(&network_session).settings(&settings)
            .hexpand(true).vexpand(true).build();
        let weak = view.downgrade();
        adw::StyleManager::default().connect_dark_notify(move |_| { if let Some(view) = weak.upgrade() { sync_appearance(&view); } });
        let style_manager=adw::StyleManager::default();
        if style_manager.find_property("accent-color").is_some(){let weak=view.downgrade();style_manager.connect_notify_local(Some("accent-color"),move |_,_|{if let Some(view)=weak.upgrade(){sync_appearance(&view);}});}
        view.set_background_color(&gdk::RGBA::new(0.0, 0.0, 0.0, 0.0));
        view.connect_permission_request(|_, request| { request.deny(); true });
        view.connect_context_menu(|_, _, _| true);
        let selected = Rc::new(Cell::new(0));
        let ready = Rc::new(Cell::new(false));
        let failed = Rc::new(Cell::new(false));
        let current = selected.clone();
        view.connect_decide_policy(move |_, decision, kind| {
            if kind == webkit6::PolicyDecisionType::NavigationAction {
                let allowed = decision.downcast_ref::<webkit6::NavigationPolicyDecision>()
                    .and_then(|navigation| navigation.navigation_action())
                    .and_then(|action| action.request())
                    .and_then(|request| request.uri())
                    .is_some_and(|uri| uri == format!("{ORIGIN}slides/{}", current.get()));
                if allowed { decision.use_(); } else { decision.ignore(); }
                return true;
            }
            if kind == webkit6::PolicyDecisionType::NewWindowAction {
                decision.ignore();
                return true;
            }
            false
        });
        let requests = Rc::new(RefCell::new(BTreeSet::new()));
        let observed = requests.clone();
        view.connect_resource_load_started(move |_, _, request| {
            if let Some(uri) = request.uri() { observed.borrow_mut().insert(uri.to_string()); }
        });
        let stage = Self { canvas:Rc::new(Cell::new(CanvasOptions::default())),figures, media_sources, previewing:Rc::new(Cell::new(false)), view, editing: Rc::new(Cell::new(false)), selection: Rc::new(RefCell::new(None)),
            enabled: Rc::new(Cell::new(false)), session, handler: Rc::new(RefCell::new(None)), selected, ready, navigating: Rc::new(Cell::new(false)), failed, epoch: Rc::new(Cell::new(0)), requests, status: StageStatus::new(status), deck };
        let weak_view = stage.view.downgrade();
        let session = stage.session.clone();
        let handler = stage.handler.clone();
        manager.connect_script_message_received(Some("editor"), move |_, value| {
            let Some(view) = weak_view.upgrade() else { return; };
            if !view.uri().is_some_and(|uri| uri.starts_with("lectern://app/slides/")) || !value.is_string() { return; }
            let Ok(message) = lectern::editor::parse_message(&value.to_str()) else { return; };
            if message.session != *session.borrow() { return; }
            let callback = handler.borrow().clone();
            if let Some(callback) = callback { callback(message.request); }
        });
        let status = stage.status.clone();
        let ready = stage.ready.clone();
        let navigating = stage.navigating.clone();
        let failed = stage.failed.clone();
        let epoch = stage.epoch.clone();
        let selection = stage.selection.clone();
        let canvas=stage.canvas.clone();
        let enabled = stage.enabled.clone();
        let session = stage.session.clone();
        stage.view.connect_load_changed(move |view, event| {
            if event != webkit6::LoadEvent::Finished { return; }
            sync_appearance(view);
            let enabled = enabled.clone();
            let canvas=canvas.clone();
            let selection = selection.clone();
            let status = status.clone();
            let ready = ready.clone();
            let navigating = navigating.clone();
            let failed = failed.clone();
            let expected_epoch = epoch.get();
            let epoch = epoch.clone();
            let expected_uri = view.uri();
            let expected_session = session.borrow().clone();
            let session = session.clone();
            let weak = view.downgrade();
            view.call_async_javascript_function(
                "await window.slideReady; return document.documentElement.dataset.renderState === 'ready';",
                None, None, Some("lectern://app/readiness"), gio::Cancellable::NONE,
                move |result| {
                    let Some(view) = weak.upgrade() else { return; };
                    if view.uri() != expected_uri || epoch.get() != expected_epoch || *session.borrow() != expected_session { return; }
                    match result {
                        Ok(value) if value.to_boolean() => {
                            ready.set(true); navigating.set(false); status.set_label("Ready");
                            let id = serde_json::to_string(&*selection.borrow()).unwrap();
                            let options=serde_json::to_string(&canvas.get()).unwrap();
                            view.evaluate_javascript(&format!("window.setCanvasOptions({options});window.editorSelect({id}); window.editorEnabled = {}", enabled.get()), None, None, gio::Cancellable::NONE, |_| {});
                        }
                        other => {
                            failed.set(true);
                            status.set_label("Slide could not be rendered");
                            eprintln!("Slide rendering failed: {other:?}");
                        }
                    }
                },
            );
        });
        let status = stage.status.clone();
        let failed = stage.failed.clone();
        stage.view.connect_load_failed(move |_, _, _, error| {
            if !error.matches(webkit6::NetworkError::Cancelled) {
                failed.set(true);
                status.set_label("Slide could not be loaded");
                eprintln!("Slide load failed: {error}");
            }
            true
        });
        let status = stage.status.clone();
        let failed = stage.failed.clone();
        stage.view.connect_web_process_terminated(move |_, reason| {
            failed.set(true);
            status.set_label("Slide renderer stopped. Reopen the window to retry.");
            eprintln!("WebKit process terminated: {reason:?}");
        });
        stage
    }

    pub fn configure_canvas(&self,options:CanvasOptions){
        if self.canvas.replace(options)==options{return;}
        let options=serde_json::to_string(&options).unwrap();
        self.view.evaluate_javascript(&format!("window.setCanvasOptions?.({options})"),None,None,gio::Cancellable::NONE,|_|{});
    }

    pub fn nudge_selection(&self, direction: lectern::editor::NudgeDirection) {
        if !self.enabled.get() || !self.is_ready() || self.selection.borrow().is_none() { return; }
        let callback = self.handler.borrow().clone();
        if let Some(callback) = callback { callback(lectern::editor::Request::Nudge {direction}); }
    }
    pub fn set_handler(&self, handler: impl Fn(lectern::editor::Request) + 'static) {
        *self.handler.borrow_mut() = Some(Rc::new(handler));
    }
    pub fn set_editing_enabled(&self, enabled: bool) {
        self.enabled.set(enabled);
        self.view.evaluate_javascript(&format!("window.editorEnabled = {enabled}"), None, None, gio::Cancellable::NONE, |_| {});
    }
    pub fn index(&self) -> usize { self.selected.get() }
    /// Update the current paper without rebuilding widgets or navigating WebKit.
    pub fn update(&self) {
        let Some(html) = render::document_with_figures(&self.deck.borrow(), self.index(), &self.figures.borrow()) else { return; };
        let session = lectern::model::new_id();
        *self.session.borrow_mut() = session.clone();
        self.ready.set(false);
        self.failed.set(false);
        let args = glib::VariantDict::new(None);
        args.insert("html", html); args.insert("session", &session);
        let stage = self.clone();
        self.view.call_async_javascript_function(
            "return await window.editorRender(html, session);", Some(&args.end()), None, None,
            gio::Cancellable::NONE, move |result| {
                if *stage.session.borrow() != session { return; }
                match result {
                    Ok(value) if value.to_boolean() => {
                        stage.ready.set(true); stage.status.set_label("Ready");
                        let id = serde_json::to_string(&*stage.selection.borrow()).unwrap();
                        stage.view.evaluate_javascript(&format!("window.editorSelect({id})"), None, None, gio::Cancellable::NONE, |_| {});
                    }
                    error => {
                        stage.failed.set(true); stage.status.set_label("Slide could not be updated");
                        eprintln!("Slide update failed: {error:?}");
                    }
                }
            });
    }
    pub fn preview_text(&self, id: &str, text: &str) {
        let args = glib::VariantDict::new(None);
        args.insert("id", id); args.insert("source", text); let context=lectern::citations::Context::new(&self.deck.borrow(),lectern::citations::resolved(&self.deck.borrow(),&self.figures.borrow()));
        args.insert("html", lectern::rich_text::render_citations(text,Some(&context)));
        let labels=lectern::citations::labels_for(&self.deck.borrow(),&context);
        args.insert("labels",serde_json::to_string(&labels).unwrap());
        self.view.call_async_javascript_function("document.querySelector('.slide').dataset.citationLabels=labels; window.activeTextEditor?.refresh();window.editorPreview(id, source, html); return true;", Some(&args.end()), None, None, gio::Cancellable::NONE, |_| {});
    }
    pub fn focus_text(&self) {
        self.view.grab_focus();
        self.view.evaluate_javascript("window.activeTextEditor?.focus()", None, None, gio::Cancellable::NONE, |_| {});
    }
    pub fn finish_inline(&self) {
        self.view.evaluate_javascript("window.finishTextEditing?.()", None, None, gio::Cancellable::NONE, |_| {});
    }
    pub fn reload(&self) { self.show(self.index()); }

    pub fn status(&self) -> StageStatus { self.status.clone() }
    pub fn status_widget(&self)->gtk::Label{self.status.label.clone()}
    pub fn session_id(&self) -> String { self.session.borrow().clone() }
    pub fn epoch(&self) -> u64 { self.epoch.get() }

    pub fn begin_document(&self) {
        self.selection.borrow_mut().take();
        self.editing.set(false);self.previewing.set(false);self.media_sources.borrow_mut().clear();
        self.epoch.set(self.epoch.get().wrapping_add(1));
        self.view.stop_loading();
        self.ready.set(false);
        self.failed.set(false);
    }

    pub fn show(&self, index: usize) -> bool {
        if index >= self.deck.borrow().slides.len() { return false; }
        if self.selected.get() != index { self.selection.borrow_mut().take(); }
        self.editing.set(false);self.previewing.set(false);
        *self.session.borrow_mut() = lectern::model::new_id();
        self.selected.set(index);
        self.navigating.set(true);
        self.ready.set(false);
        self.failed.set(false);
        self.requests.borrow_mut().clear();
        self.status.set_label("Loading slide…");
        self.view.load_uri(&format!("{ORIGIN}slides/{index}"));
        true
    }

    pub fn is_navigating(&self) -> bool { self.navigating.get() }
    pub fn select_object(&self, id: Option<String>) {
        *self.selection.borrow_mut() = id.clone();
        let id = serde_json::to_string(&id).unwrap();
        self.view.evaluate_javascript(&format!("window.editorSelect({id})"), None, None, gio::Cancellable::NONE, |_| {});
    }
    pub fn is_ready(&self) -> bool { self.ready.get() }
    pub fn has_failed(&self) -> bool { self.failed.get() }

    /// Refresh the edited slide's derived preview, excluding editing affordances.
    pub fn refresh_preview(&self, picture: gtk::Picture, done: impl FnOnce() + 'static) {
        let stage = self.clone();
        let session = self.session.borrow().clone();
        let mut ticks = 0;
        let mut done = Some(done);
        glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
            ticks += 1;
            if *stage.session.borrow() != session || ticks > 100 || stage.has_failed() {
                if let Some(done) = done.take() { done(); }
                return glib::ControlFlow::Break;
            }
            if !stage.is_ready() { return glib::ControlFlow::Continue; }
            let done = done.take().unwrap();
            let capture = stage.clone();
            let picture = picture.clone();
            let session = session.clone();
            stage.view.call_async_javascript_function(
                "document.body.classList.add('capturing'); await window.afterPaint(); return true;",
                None, None, None, gio::Cancellable::NONE, move |result| {
                    if *capture.session.borrow() != session { done(); return; }
                    glib::spawn_future_local(async move {
                        if result.is_ok() {
                            if let Ok(texture) = capture.thumbnail_async().await {
                                if *capture.session.borrow() == session { picture.set_paintable(Some(&texture)); }
                            }
                        }
                        if *capture.session.borrow() == session { capture.view.evaluate_javascript("document.body.classList.remove('capturing')", None, None, gio::Cancellable::NONE, |_| {}); }
                        done();
                    });
                });
            glib::ControlFlow::Break
        });
    }

    /// GTK can omit a background window's cached node. Fall back to WebKit's
    /// actual rendered surface; the same crop keeps editor chrome out of previews.
    pub async fn thumbnail_async(&self) -> Result<gdk::Texture, String> {
        if let Ok(texture) = self.thumbnail() { return Ok(texture); }
        // Dropping the timed-out GioFuture cancels the pending WebKit snapshot.
        let texture = glib::future_with_timeout(std::time::Duration::from_secs(2),self.view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE)).await
            .map_err(|_|"Slide snapshot timed out; retry capture.".to_string())?.map_err(|error|error.to_string())?;
        let snapshot = gtk::Snapshot::new();
        snapshot.append_texture(&texture,&gtk::graphene::Rect::new(0.0,0.0,self.view.width() as f32,self.view.height() as f32));
        self.crop_snapshot(snapshot)
    }
    pub fn thumbnail(&self) -> Result<gdk::Texture, String> {
        let paintable = gtk::WidgetPaintable::new(Some(&self.view));
        let snapshot = gtk::Snapshot::new();
        paintable.snapshot(&snapshot,self.view.width() as f64,self.view.height() as f64);
        self.crop_snapshot(snapshot)
    }
    fn paper_bounds(&self) -> gtk::graphene::Rect {
        let width = self.view.width() as f32;
        let height = self.view.height() as f32;
        let dimensions = self.deck.borrow().dimensions;
        // Keep this crop identical to fitSlide in assets/stage/stage.js.
        let scale = ((width - 48.0) / dimensions.width as f32).min((height - 64.0) / dimensions.height as f32).max(0.01);
        let paper_width = dimensions.width as f32 * scale;
        let paper_height = dimensions.height as f32 * scale;
        gtk::graphene::Rect::new((width + 36.0 - paper_width) / 2.0,
            (height - paper_height) / 2.0, paper_width, paper_height)
    }
    fn crop_snapshot(&self, snapshot: gtk::Snapshot) -> Result<gdk::Texture, String> {
        let paper = self.paper_bounds();
        let node = snapshot.to_node().ok_or("Slide has no rendered content")?;
        let renderer = self.view.native().and_then(|native| native.renderer()).ok_or("Slide has no renderer")?;
        let cropped = renderer.render_texture(&node, Some(&paper));
        let normalized = gtk::Snapshot::new();
        let dimensions = gtk::graphene::Rect::new(0.0, 0.0, 640.0, 360.0);
        normalized.append_texture(&cropped, &dimensions);
        let node = normalized.to_node().ok_or("Slide preview is empty")?;
        Ok(renderer.render_texture(&node, Some(&dimensions)))
    }

    /// Fixed native diagnostic, never an imported script.
    pub fn verify(&self, callback: impl FnOnce(Result<String, String>) + 'static) {
        let requests = self.requests.clone();
        let data = self.deck.borrow();
        let count = data.slides.len();
        let crop=self.paper_bounds();
        let expected = serde_json::json!({
            "crop": [crop.x(),crop.y(),crop.width(),crop.height()],
            "width": data.dimensions.width, "height": data.dimensions.height,
            "elements": data.slides[self.selected.get()].elements.iter()
                .map(|element| serde_json::json!({"id": element.id, "rect": element.rect,
                    "figure": if let lectern::model::Content::Figure {asset_id} = &element.content {Some(asset_id)} else {None}})).collect::<Vec<_>>()
        });
        let arguments = glib::VariantDict::new(None);
        arguments.insert("expectedJson", expected.to_string());
        let arguments = arguments.end();
        drop(data);
        let epoch = self.epoch.clone();
        let expected_epoch = epoch.get();
        let cancellable=gio::Cancellable::new();let deadline=cancellable.clone();
        glib::timeout_add_local_once(std::time::Duration::from_secs(3),move||deadline.cancel());
        self.view.call_async_javascript_function(
            include_str!("../assets/stage/verify.js"), Some(&arguments), None,
            Some("lectern://app/verification"), Some(&cancellable),
            move |result| {
                let result = if epoch.get() != expected_epoch { Err("The document changed during verification.".into()) }
                    else { result.map(|value| value.to_str().to_string()).map_err(|error| error.to_string()) };
                let checked = {
                    let requested = requests.borrow();
                    if requested.is_empty() || requested.iter().any(|uri| route(uri, count).is_none()) {
                        Err("Unexpected or missing native resource requests".into())
                    } else {
                        result.map(|report| format!("{report}; {} internal resource requests", requested.len()))
                    }
                };
                // The callback can synchronously select another slide and clear requests.
                callback(checked);
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routing_rejects_files_network_and_noncanonical_paths() {
        for uri in ["file:///etc/passwd", "https://example.com", "lectern://elsewhere/slides/0",
            "lectern://app/../ui.css", "lectern://app/slides/99", "lectern://app/slides/00",
            "lectern://app/slides/0?url=file:///etc/passwd", "lectern://app/%2e%2e/secret",
            "lectern://app/vendor/katex/fonts/KaTeX_../../secret.woff2"] {
            assert_eq!(route(uri, 3), None, "{uri}");
        }
    }

    #[test]
    fn routing_allows_only_the_known_stage_assets_and_sample_indices() {
        assert_eq!(route("lectern://app/slides/0", 3), Some(Route::Slide(0)));
        assert_eq!(route(render::DEFAULT_LOGO_URI,3),Some(Route::Asset("icons/candidates/podium-contrasting-edge.svg","image/svg+xml")));
        assert!(route("lectern://app/icons/other.svg",3).is_none());
        assert_eq!(route("lectern://app/slides/0", 0), None);
        assert_eq!(route("lectern://app/slides/1", 1), None);
        assert_eq!(route("lectern://app/slides/3", 4), Some(Route::Slide(3)));
        assert_eq!(route("lectern://app/vendor/katex/fonts/KaTeX_Main-Regular.woff2", 3),
            Some(Route::Asset("vendor/katex/fonts/KaTeX_Main-Regular.woff2", "font/woff2")));
        assert_eq!(route("lectern://app/stage/stage.js", 3), Some(Route::Asset("stage/stage.js", "application/javascript")));
        assert_eq!(route("lectern://app/stage/verify.js", 3), None);
        let uri = format!("lectern://app/figures/asset-figure-id/{}.png","a".repeat(64));
        assert!(matches!(route(&uri,3),Some(Route::Figure("figure-id",_))));
        let media=format!("lectern://app/media/asset-video-id/{}.mp4","b".repeat(64));
        assert!(matches!(route(&media,3),Some(Route::Media("video-id",_,"mp4"))));
        for path in ["asset-id/bad.mp4","asset-id/file:///etc/passwd","asset-id/../secret.mp4","asset-id/abc.mp4?path=/etc/passwd"] {assert_eq!(route(&format!("lectern://app/media/{path}"),3),None);}
        for path in ["../secret/a.png","id/file:///etc/passwd","id/bad.png","/bad.png"] {
            assert_eq!(route(&format!("lectern://app/figures/{path}"),3),None);
        }
    }
}
