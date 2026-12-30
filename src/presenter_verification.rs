//! App-only, windowed native checks; never reconfigure displays or use a physical printer.
use std::{cell::Cell,rc::Rc,time::Duration};
use adw::{gtk,prelude::*};
use webkit6::prelude::*;
use crate::{project_ui::ProjectWindow,presenter_ui::Session};
const SECRET:&str="PRIVATE_NOTES_SENTINEL_lectern_20261121 <script>not executable</script>\nPause here. Describe the result.";
pub(crate) async fn wait(c:&ProjectWindow)->Result<(),String>{for _ in 0..800{adw::glib::timeout_future(Duration::from_millis(100)).await;let w=c.workspace.borrow();if !c.is_busy() && !c.figures_busy() && w.prepared.get() && w.stage.is_ready(){return Ok(());}}Err("Presenter diagnostic did not settle".into())}
pub(crate) fn collect<T:IsA<gtk::Widget>+adw::glib::object::ObjectType>(w:&gtk::Widget,out:&mut Vec<T>){if let Ok(v)=w.clone().downcast::<T>(){out.push(v);}let mut child=w.first_child();while let Some(w)=child{collect(&w,out);child=w.next_sibling();}}
pub(crate) async fn dialog(c:&ProjectWindow)->Result<adw::AlertDialog,String>{for _ in 0..100{adw::glib::timeout_future(Duration::from_millis(50)).await;if let Some(d)=c.window.visible_dialog().and_then(|d|d.downcast::<adw::AlertDialog>().ok()){if d.extra_child().is_some(){return Ok(d);}}}Err("Presenter dialog missing".into())}
pub(crate) async fn start(c:&Rc<ProjectWindow>,current:bool)->Result<Rc<Session>,String>{
    let mut starts=vec![];collect::<adw::SplitButton>(&c.window.content().ok_or("Editor content missing")?,&mut starts);let present=starts.into_iter().find(|b|b.label().as_deref()==Some("Present")).ok_or("Present split button missing")?;
    if current{let model=present.menu_model().ok_or("Present options missing")?;let action=model.item_attribute_value(1,"action",None).and_then(|v|v.get::<String>()).ok_or("Current-slide menu action missing")?;if action!="win.present-current"{return Err("Wrong current-slide action".into());}gtk::prelude::WidgetExt::activate_action(&present,&action,None).map_err(|e|e.to_string())?;}else{let mut buttons=vec![];collect::<gtk::Button>(present.upcast_ref(),&mut buttons);buttons.into_iter().find(|b|b.action_name().as_deref()==Some("win.present")).ok_or("Present primary action button missing")?.emit_clicked();}
    let d=dialog(c).await?;let mut checks=vec![];collect::<gtk::CheckButton>(&d.extra_child().unwrap(),&mut checks);if checks.first().is_none_or(|b|b.is_active()==current){return Err("Present button/menu chose wrong starting option".into());}
    let mut choices=vec![];collect::<gtk::DropDown>(&d.extra_child().unwrap(),&mut choices);choices.first().ok_or("Audience chooser missing")?.set_selected(0);d.emit_by_name::<()>("response",&[&"present"]);d.close();
    for _ in 0..800{adw::glib::timeout_future(Duration::from_millis(100)).await;if let Some(s)=c.presentation.borrow().clone(){if s.audience.is_visible(){return Ok(s);}}if let Some(d)=c.window.visible_dialog().and_then(|d|d.downcast::<adw::AlertDialog>().ok()){return Err(format!("Presentation preparation failed: {}",d.body()));}}
    Err("Presenter did not open".into())
}
pub(crate) async fn js(view:&webkit6::WebView,source:&str)->Result<(),String>{view.call_async_javascript_function_future(source,None,None,None).await.map(|_|()).map_err(|e|e.to_string())}
pub(crate) fn button(c:&ProjectWindow,label:&str)->Result<gtk::Button,String>{let mut found=vec![];collect::<gtk::Button>(&c.window.content().ok_or("Missing console")?,&mut found);found.into_iter().find(|b|b.label().as_deref()==Some(label)||b.tooltip_text().as_deref()==Some(label)).ok_or_else(||format!("Presenter button missing: {label}"))}
pub fn fixture()->lectern::project::Loaded{
    let mut d=lectern::samples::deck();d.slides[1].notes="Second slide private notes".into();
    let source=crate::verification::directory().unwrap().join("tests/fixtures/video.mp4");let asset=lectern::video::asset_for_path(&source,None).unwrap();let asset_id=asset.id.clone();d.assets.push(asset);d.slides[0].elements.push(lectern::model::Element{id:lectern::model::new_id(),rect:lectern::model::Rect{x:820.0,y:430.0,width:340.0,height:180.0},content:lectern::model::Content::Video{asset_id,playback:Default::default()}});
    if let Some(paths) = std::env::var_os("LECTERN_VERIFY_PDFS") {
        let mut slides = Vec::new();
        for path in std::env::split_paths(&paths) {
            let asset = lectern::figures::asset_for_path(&path, None).unwrap();
            for (width, height) in [(1280., 720.), (1102., 620.)] {
                let mut slide = lectern::model::Deck::blank().slides.remove(0);
                slide.elements.push(lectern::model::Element {
                    id: lectern::model::new_id(),
                    rect: lectern::model::Rect { x: (1280.-width)/2., y: (720.-height)/2., width, height },
                    content: lectern::model::Content::Figure { asset_id: asset.id.clone() },
                });
                slides.push(slide);
            }
            d.assets.push(asset);
        }
        d.slides.splice(0..0, slides);
    }
    let root=crate::verification::directory().unwrap().join(format!(".cache/presenter-source-{}",lectern::model::new_id()));std::fs::create_dir(&root).unwrap();lectern::project::save(&root,&d,None).unwrap();lectern::project::load(&root).unwrap()
}
// Inspect GTK's last painted frame, without asking WebKit to render a snapshot
// (which could wake an otherwise stalled background page).
fn audience_pixel(s: &Session) -> Option<[u8; 4]> {
    let view = s.audience_view();
    let snapshot = gtk::Snapshot::new();
    gtk::WidgetPaintable::new(Some(view)).snapshot(
        &snapshot, view.width() as f64, view.height() as f64,
    );
    let texture = s.audience.renderer()?.render_texture(&snapshot.to_node()?, None);
    let stride = texture.width() as usize * 4;
    let mut pixels = vec![0; stride * texture.height() as usize];
    texture.download(&mut pixels, stride);
    let mid = texture.height() as usize / 2 * stride + texture.width() as usize / 2 * 4;
    pixels[mid..mid + 4].try_into().ok()
}

async fn check_windowed(c: &Rc<ProjectWindow>) -> Result<(), String> {
    adw::glib::timeout_future(Duration::from_millis(1000)).await;
    wait(c).await?;
    let s = start(c, false).await?;
    adw::glib::timeout_future(Duration::from_millis(600)).await;
    if s.audience.is_decorated() { return Err("Windowed audience has a title bar".into()); }
    js(s.audience_view(), r#"
        document.querySelectorAll('.slide').forEach((slide,i) => {
            const marker = document.createElement('div');
            marker.style.cssText = 'position:absolute;inset:40%;z-index:9999;background:' + (i ? 'lime' : 'magenta');
            slide.append(marker);
        });
        return true;
    "#).await?;
    adw::glib::timeout_future(Duration::from_millis(500)).await;
    c.window.present();
    adw::glib::timeout_future(Duration::from_millis(500)).await;
    if audience_pixel(&s) != Some([255, 0, 255, 255]) {
        return Err("First audience slide was not painted".into());
    }
    let keys = c.window.observe_controllers();
    let keyboard = (0..keys.n_items())
        .filter_map(|i| keys.item(i)?.downcast::<gtk::EventControllerKey>().ok())
        .find(|k| k.name().as_deref() == Some("lectern-presenter-keys"))
        .ok_or("Presenter key controller missing")?;
    for i in 0..10 {
        let (action, key, expected) = if i % 2 == 0 {
            ("Next", gtk::gdk::Key::Right, [0, 255, 0, 255])
        } else {
            ("Previous", gtk::gdk::Key::Left, [255, 0, 255, 255])
        };
        if i < 4 {
            button(c, action)?.emit_clicked();
        } else if !keyboard.emit_by_name::<bool>("key-pressed", &[&key, &0u32, &gtk::gdk::ModifierType::empty()]) {
            return Err("Console did not handle navigation key".into());
        }
        for attempt in 1..=20 {
            adw::glib::timeout_future(Duration::from_millis(75)).await;
            if !c.window.is_active() || s.audience.is_active() {
                return Err("Presenter console must retain focus during frame check".into());
            }
            let pixel = audience_pixel(&s);
            if pixel == Some(expected) {
                eprintln!("Unfocused audience {action} painted in {attempt} checks");
                break;
            }
            if attempt == 20 {
                return Err(format!("Stale audience frame after {action}: {pixel:?}, expected {expected:?}"));
            }
        }
    }
    for fullscreen in [true, false] {
        button(c, "Toggle audience fullscreen")?.emit_clicked();
        for attempt in 1..=30 {
            adw::glib::timeout_future(Duration::from_millis(100)).await;
            if s.audience.is_fullscreen() == fullscreen
                && s.audience.transient_for().is_none() == fullscreen && !s.audience.is_decorated()
            {
                break;
            }
            if attempt == 30 {
                return Err(format!("Requested fullscreen={fullscreen}, got fullscreen={}, parent={}, decorated={}",
                    s.audience.is_fullscreen(), s.audience.transient_for().is_some(), s.audience.is_decorated()));
            }
        }
    }
    s.end();
    wait(c).await?;
    eprintln!("WINDOWED AUDIENCE CHECK PASSED");
    Ok(())
}

pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){let c=controller.clone();adw::glib::spawn_future_local(async move{
    let result:Result<(),String>=async{
        wait(&c).await?;let root=crate::verification::directory().unwrap().join(format!(".cache/presenter-check-{}",lectern::model::new_id()));std::fs::create_dir(&root).map_err(|e|e.to_string())?;
        if std::env::var_os("LECTERN_VERIFY_WINDOWED").is_some() {
            return check_windowed(&c).await;
        }
        if let Some(paths) = std::env::var_os("LECTERN_VERIFY_PDFS") {
            let editor = c.workspace.borrow().stage.view.clone();
            editor.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE)
                .await.map_err(|e|e.to_string())?.save_to_png(root.join("editor.png")).map_err(|e|e.to_string())?;
            let began = std::time::Instant::now();
            let session = start(&c, false).await?;
            eprintln!("Windowed presenter startup including chooser: {:?}", began.elapsed());
            for index in 0..2*std::env::split_paths(&paths).count() {
                if index > 0 { session.navigate(lectern::presenter::Navigation::Next); }
                let view = session.audience_view();
                adw::glib::timeout_future(Duration::from_millis(450)).await;
                js(view, "const img=document.querySelector('.slide:not([hidden]) .linked-figure'); await img.decode(); if(!img.naturalWidth)throw Error('Missing PDF'); return true;").await?;
                view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE)
                    .await.map_err(|e|e.to_string())?.save_to_png(root.join(format!("pdf-{index}.png"))).map_err(|e|e.to_string())?;
            }
            session.audience.fullscreen();
            adw::glib::timeout_future(Duration::from_millis(850)).await;
            if !session.audience.is_fullscreen() { return Err("Audience did not enter fullscreen".into()); }
            session.audience_view().snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE)
                .await.map_err(|e|e.to_string())?.save_to_png(root.join("fullscreen.png")).map_err(|e|e.to_string())?;
            session.end();
            wait(&c).await?;
            c.export_path(root.join("figures.html"), false).await?;
            c.export_path(root.join("figures.pdf"), true).await?;
            eprintln!("PDF PRESENTER CHECK PASSED: {}",root.display());
            return Ok(());
        }
        let before_about=c.deck_snapshot();c.window.lookup_action("about").ok_or("About action missing")?.activate(None);let about=dialog(&c).await?;let mut links=vec![];collect::<gtk::LinkButton>(&about.extra_child().ok_or("About content missing")?,&mut links);if about.heading().as_deref()!=Some("About Lectern") || !about.body().contains("100% AI-generated") || links.first().is_none_or(|b|b.uri()!=crate::about_ui::REPOSITORY){return Err("About content or repository link incorrect".into());}adw::glib::timeout_future(Duration::from_millis(400)).await;crate::verification::snapshot_after_frame(&c.window,"about-lectern").await?;about.close();wait(&c).await?;adw::glib::timeout_future(Duration::from_millis(400)).await;if c.deck_snapshot()!=before_about{return Err("About changed presentation".into());}
        crate::verification::snapshot_after_frame(&c.window,"presenter-editor-controls").await?;
        let panel = c.workspace.borrow().notes.clone();
        let canvas = c.workspace.borrow().stage.view.clone();
        let original_height = canvas.height();
        button(&c,"Presenter notes")?.emit_clicked();
        adw::glib::timeout_future(Duration::from_millis(400)).await;
        if !panel.editor.is_mapped() || !canvas.is_mapped() || canvas.height() >= original_height {
            return Err("Notes did not share space with the canvas".into());
        }
        let b = panel.editor.buffer();
        b.insert_at_cursor(&"n".repeat(32769));
        if !panel.error.is_visible() || b.char_count()!=0 { return Err("Notes size guard failed".into()); }
        b.begin_user_action();
        b.insert_at_cursor(&SECRET[..12]);
        b.end_user_action();
        b.insert_at_cursor(&SECRET[12..]);
        let edited = c.deck_snapshot();
        if edited.slides[0].notes != SECRET || panel.error.is_visible() { return Err("Notes did not reach the model".into()); }
        b.begin_user_action();
        b.select_range(&b.start_iter(), &b.end_iter());
        b.delete_selection(true, true);
        b.insert_at_cursor(&"🦆".repeat(8193));
        b.end_user_action();
        if b.text(&b.start_iter(), &b.end_iter(), true).as_str()!=SECRET || c.deck_snapshot()!=edited {
            return Err("Rejected paste removed selected notes".into());
        }
        panel.error.set_visible(false);
        panel.split.set_position(panel.split.position()-50);
        adw::glib::timeout_future(Duration::from_millis(300)).await;
        let height = panel.editor.height();
        crate::verification::snapshot_after_frame(&c.window,"notes-panel").await?;
        for index in [1,0] {
            crate::navigation::select_index(&c.workspace.borrow().slides,index);
            wait(&c).await?;
            if b.text(&b.start_iter(),&b.end_iter(),true).as_str()!=edited.slides[index].notes {
                return Err("Notes did not follow the slide".into());
            }
        }
        for _ in 0..2 {
            c.window.lookup_action("notes").unwrap().activate(None);
            adw::glib::timeout_future(Duration::from_millis(200)).await;
        }
        if (panel.editor.height()-height).abs()>8 || c.deck_snapshot()!=edited {
            return Err("Notes panel did not retain size and content".into());
        }
        c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if !c.deck_snapshot().slides[0].notes.is_empty(){return Err("Notes undo failed".into());}c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;
        lectern::project::save(&root,&edited,None)?;if lectern::project::load(&root)?.deck!=edited{return Err("Notes save/reopen failed".into());}
        {let w=c.workspace.borrow();w.slides.select_row(w.slides.row_at_index(1).as_ref());}wait(&c).await?;
        let original=c.window.content().unwrap();let original_index=c.workspace.borrow().stage.index();let original_selection=c.workspace.borrow().stage.selection.borrow().clone();
        let controllers=c.window.observe_controllers();let editor_keys=(0..controllers.n_items()).filter_map(|i|controllers.item(i)?.downcast::<gtk::EventControllerKey>().ok()).find(|k|k.name().as_deref()==Some("lectern-editor-navigation")).ok_or("Editor navigation controller missing")?;
        let s=start(&c,false).await?;adw::glib::timeout_future(Duration::from_millis(300)).await;if editor_keys.propagation_phase()!=gtk::PropagationPhase::None{return Err("Editor navigation remained active during presentation".into());}
        if s.state.borrow().clock.running(){return Err("Timer started just by opening presenter".into());}
        let timer_control=button(&c,"Start timer")?;if timer_control.icon_name().as_deref()!=Some("media-playback-start-symbolic")||timer_control.label().is_some(){return Err("Timer start is not an accessible icon control".into());}
        {let mut state=s.state.borrow_mut();state.clock.start(Duration::ZERO);state.clock.pause(Duration::from_secs(3600));}s.sync_timer();
        let mut labels=vec![];collect::<gtk::Label>(&c.window.content().unwrap(),&mut labels);let hour=labels.into_iter().find(|l|l.text()=="1:00:00").ok_or("One-hour timer display is missing")?;
        if hour.ellipsize()!=gtk::pango::EllipsizeMode::None||hour.width_chars()<8{return Err("One-hour timer could be truncated".into());}
        adw::glib::timeout_future(Duration::from_millis(250)).await;crate::verification::snapshot_after_frame(&c.window,"presenter-one-hour-timer").await?;
        s.state.borrow_mut().clock.reset();s.sync_timer();let b=s.notes.buffer();if b.text(&b.start_iter(),&b.end_iter(),true)!=SECRET{return Err("Private console notes missing".into());}
        js(s.audience_view(),"if(document.documentElement.outerHTML.includes('PRIVATE_NOTES_SENTINEL'))throw Error('notes leaked to audience');if([...document.querySelectorAll('.slide')].findIndex(s=>!s.hidden)!==0)throw Error('audience index');return true;").await?;
        js(&s.next,"if(document.documentElement.outerHTML.includes('PRIVATE_NOTES_SENTINEL'))throw Error('notes leaked to preview');if(Object.keys(window.lecternMedia).length)throw Error('preview contains playable media');if([...document.querySelectorAll('.slide')].findIndex(s=>!s.hidden)!==1)throw Error('next preview index');return true;").await?;
        adw::glib::timeout_future(Duration::from_millis(700)).await;
        let geometry=s.next.call_async_javascript_function_future("return JSON.stringify({width:innerWidth,height:innerHeight,index:[...document.querySelectorAll('.slide')].findIndex(s=>!s.hidden),paper:document.querySelector('.slide:not([hidden])').getBoundingClientRect().toJSON()})",None,None,None).await.map_err(|e|e.to_string())?;eprintln!("PRESENTER PREVIEW: widget={}x{}, {}",s.next.width(),s.next.height(),geometry.to_str());
        s.next.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|e|e.to_string())?.save_to_png(root.join("next-preview.png")).map_err(|e|e.to_string())?;
        crate::verification::snapshot_after_frame(&c.window,"presenter-console").await?;let p=s.audience_view().snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|e|e.to_string())?;p.save_to_png(root.join("audience.png")).map_err(|e|e.to_string())?;
        button(&c,"Next")?.emit_clicked();adw::glib::timeout_future(Duration::from_millis(250)).await;if s.state.borrow().index!=1 || !s.state.borrow().clock.running(){return Err(format!("Forward navigation did not start the stopwatch: {:?}; closed={}",s.state.borrow(),s.is_closed()));}let b=s.notes.buffer();if b.text(&b.start_iter(),&b.end_iter(),true)!="Second slide private notes"{return Err("Notes did not follow slide navigation".into());}
        if button(&c,"Pause timer")?.icon_name().as_deref()!=Some("media-playback-pause-symbolic"){return Err("Timer pause icon is missing".into());}
        button(&c,"Pause timer")?.emit_clicked();button(&c,"Next")?.emit_clicked();adw::glib::timeout_future(Duration::from_millis(200)).await;if s.state.borrow().clock.running() || s.state.borrow().upcoming().is_some(){return Err("Pause or end-of-deck preview failed".into());}
        // Exercise the actual native Escape signal installed on the presenter root.
        let keys=c.window.observe_controllers();let key=(0..keys.n_items()).filter_map(|i|keys.item(i)?.downcast::<gtk::EventControllerKey>().ok()).find(|k|k.name().as_deref()==Some("lectern-presenter-keys")).ok_or("Presenter Escape controller missing")?;
        key.emit_by_name::<bool>("key-pressed",&[&gtk::gdk::Key::Escape,&0u32,&gtk::gdk::ModifierType::empty()]);wait(&c).await?;if !s.is_closed() || s.state.borrow().clock.running() || c.window.content().as_ref()!=Some(&original) || c.deck_snapshot()!=edited{return Err("Presenter Escape did not restore the unchanged editor".into());}
        if editor_keys.propagation_phase()!=gtk::PropagationPhase::Capture{return Err("Editor navigation was not restored".into());}
        let s=start(&c,true).await?;if s.state.borrow().index!=original_index{return Err("Current-slide option did not start from selected slide".into());}button(&c,"Start timer")?.emit_clicked();if !s.state.borrow().clock.running(){return Err("Manual timer start failed".into());}button(&c,"Pause timer")?.emit_clicked();button(&c,"Reset timer")?.emit_clicked();if s.state.borrow().clock.started(){return Err("Timer reset failed".into());}
        js(s.audience_view(),"window.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true}));return true;").await?;adw::glib::timeout_future(Duration::from_millis(200)).await;if s.state.borrow().index!=2{return Err("Audience keyboard navigation did not reach Rust".into());}
        js(s.audience_view(),"window.dispatchEvent(new KeyboardEvent('keydown',{key:'Home',bubbles:true}));return true;").await?;adw::glib::timeout_future(Duration::from_millis(200)).await;
        js(s.audience_view(),"document.querySelector('.play-media').click();return true;").await?;for i in 0..100{adw::glib::timeout_future(Duration::from_millis(100)).await;let result=js(s.audience_view(),"const p=document.querySelector('.reveal-media-fullscreen video');if(!p||!p.muted||p.paused||p.readyState<2||document.querySelector('.reveal-media-close')?.textContent!=='Close video')throw Error('muted media not ready');return true;").await;if result.is_ok(){break;}if i==99{return Err("Muted audience media did not start".into());}}
        js(s.audience_view(),"window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));return true;").await?;wait(&c).await?;if !s.is_closed() || s.audience.is_visible() || c.window.content().as_ref()!=Some(&original){return Err("Audience Escape did not end the whole presentation".into());}
        if c.deck_snapshot()!=edited || c.workspace.borrow().stage.index()!=original_index || *c.workspace.borrow().stage.selection.borrow()!=original_selection{return Err("Presentation changed editing state".into());}
        let s=start(&c,false).await?;s.audience.close();wait(&c).await?;if !s.is_closed() || !c.window.is_visible() || c.window.content().as_ref()!=Some(&original){return Err("Closing audience did not restore the editor".into());}
        c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if !c.deck_snapshot().slides[0].notes.is_empty(){return Err("Presentation polluted document history".into());}c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;
        c.export_path(root.join("notes-private.html"),false).await?;c.export_path(root.join("notes-private.pdf"),true).await?;let html=std::fs::read_to_string(root.join("notes-private.html")).map_err(|e|e.to_string())?;if html.contains("PRIVATE_NOTES_SENTINEL"){return Err("Export leaked notes".into());}
        eprintln!("PRESENTER CHECK PASSED: {}",root.display());Ok(())
    }.await;
    match result{Ok(())=>failed.set(false),Err(e)=>{eprintln!("PRESENTER CHECK FAILED: {e}");if let Some(s)=c.presentation.borrow().as_ref(){s.end();}}}c.finish_diagnostic();
});}
