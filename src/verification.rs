//! Opt-in integration check. Captures this app's widget tree, never the desktop.
// A portal directory can be usable by absolute path while Rust getcwd returns
// ENOENT. Keep the process cwd app-private and explicitly select diagnostic data.
pub fn directory() -> std::io::Result<std::path::PathBuf> {
    if let Some(path) = std::env::var_os("LECTERN_VERIFY_DIRECTORY") {
        let path = std::path::PathBuf::from(path);
        if path.is_absolute() && path.is_dir() { return Ok(path); }
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput,
            "LECTERN_VERIFY_DIRECTORY must name an existing absolute directory"));
    }
    std::env::current_dir()
}

use std::{cell::Cell, collections::HashSet, rc::Rc, time::Duration};
use adw::{glib, gtk, prelude::*};
use crate::workspace::Workspace;

fn snapshot(window: &adw::ApplicationWindow, filename: &str) -> Result<(), String> {
    std::fs::create_dir_all(".cache/screenshots").map_err(|error| error.to_string())?;
    let paintable = gtk::WidgetPaintable::new(Some(window));
    let image = gtk::Snapshot::new();
    paintable.snapshot(&image, window.width() as f64, window.height() as f64);
    // A background toplevel can lack a cached node while its native content
    // remains rendered. Capture that real app subtree before retrying frames.
    let node = image.to_node().or_else(|| {
        let content = window.content()?;
        let paintable = gtk::WidgetPaintable::new(Some(&content));
        let snapshot = gtk::Snapshot::new();
        paintable.snapshot(&snapshot,content.width() as f64,content.height() as f64);
        snapshot.to_node().or_else(|| {
            let parent = content.parent()?;
            let snapshot = gtk::Snapshot::new();
            parent.snapshot_child(&content,&snapshot);
            snapshot.to_node()
        })
    }).ok_or("The window has no rendered content")?;
    let renderer = window.renderer().ok_or("The window has no renderer")?;
    renderer.render_texture(&node, None)
        .save_to_png(format!(".cache/screenshots/{filename}.png"))
        .map_err(|error| error.to_string())
}

// GTK may invalidate the widget snapshot before the next frame is drawn.
// Retry only that transient state; keep missing renderers and I/O failures fatal.
pub(crate) async fn snapshot_after_frame(window: &adw::ApplicationWindow, filename: &str) -> Result<(),String> {
    for attempt in 0..50 {
        match snapshot(window,filename) {
            Err(error) if error=="The window has no rendered content" => {
                if attempt == 0 { window.present(); }
                window.queue_allocate();
                if let Some(content)=window.content(){content.queue_allocate();}
                window.queue_draw();
                if let Some(clock)=window.frame_clock(){clock.request_phase(gtk::gdk::FrameClockPhase::LAYOUT|gtk::gdk::FrameClockPhase::PAINT);}
                glib::timeout_future(Duration::from_millis(100)).await;
            }
            result => return result,
        }
    }
    Err(format!("The window has no rendered content after waiting for frames (visible={}, mapped={}, active={})",
        window.is_visible(),window.is_mapped(),window.is_active()))
}

/// Installed diagnostics cannot use the repository's Python/X11 helper.
pub(crate) async fn snapshot_to_path(window:&adw::ApplicationWindow,path:&std::path::Path)->Result<(),String>{
    let name=format!("installed-{}",lectern::model::new_id());
    snapshot_after_frame(window,&name).await?;
    std::fs::copy(format!(".cache/screenshots/{name}.png"),path).map_err(|e|e.to_string())?;Ok(())
}

/// Launch through the real unsaved constructor and check the release workspace.
pub fn run_startup(controller: &Rc<crate::project_ui::ProjectWindow>, failed: Rc<Cell<bool>>) {
    let controller=controller.clone();
    glib::spawn_future_local(async move {
        let result:Result<(),String>=async {
            for _ in 0..600 {
                if controller.workspace.borrow().prepared.get() && controller.workspace.borrow().stage.is_ready() { break; }
                glib::timeout_future(Duration::from_millis(100)).await;
            }
            let deck=controller.deck_snapshot();
            if deck.slides.len()!=1 || !deck.slides[0].elements.is_empty() || !deck.assets.is_empty() || deck.template.id!="academic" {
                return Err("Expected one empty slide with the default Lectern template".into());
            }
            if !controller.workspace.borrow().prepared.get() || !controller.workspace.borrow().stage.is_ready() {return Err("Blank startup rendering timed out".into());}
            fn collect(widget:&gtk::Widget,buttons:&mut Vec<gtk::Button>,menus:&mut Vec<gtk::MenuButton>) {
                if let Some(b)=widget.downcast_ref::<gtk::Button>(){buttons.push(b.clone());}
                if let Some(m)=widget.downcast_ref::<gtk::MenuButton>(){menus.push(m.clone());}
                let mut child=widget.first_child();while let Some(w)=child{collect(&w,buttons,menus);child=w.next_sibling();}
            }
            let mut buttons=Vec::new();let mut menus=Vec::new();collect(controller.window.upcast_ref(),&mut buttons,&mut menus);
            if buttons.iter().any(|b|b.action_name().as_deref()==Some("win.new")){return Err("New still has a toolbar button".into());}
            for (action,icon) in [("win.open","document-open-symbolic"),("win.undo","edit-undo-symbolic"),("win.redo","edit-redo-symbolic")] {
                if !buttons.iter().any(|b|b.action_name().as_deref()==Some(action) && b.icon_name().as_deref()==Some(icon) && b.tooltip_text().is_some()){return Err(format!("Missing accessible icon: {action}"));}
            }
            let notes=buttons.iter().find(|b|b.action_name().as_deref()==Some("win.notes") && b.label().as_deref()==Some("Presenter notes")).ok_or("Notes button missing")?;
            if notes.ancestor(adw::HeaderBar::static_type()).is_none(){return Err("Notes button is not in the header".into());}
            for label in ["Add Slide","Assign section"] {if !buttons.iter().any(|b|b.label().as_deref()==Some(label)){return Err(format!("Missing {label}"));}}
            let menu=menus.iter().find_map(|m|m.menu_model().filter(|model|(0..model.n_items()).any(|i|model.item_attribute_value(i,"action",None).and_then(|v|v.get::<String>()).as_deref()==Some("win.new")))).ok_or("New menu action missing")?;
            if !(0..menu.n_items()).any(|i|menu.item_attribute_value(i,"action",None).and_then(|v|v.get::<String>()).as_deref()==Some("win.open")){return Err("Open menu action missing".into());}
            fn find_save(widget:&gtk::Widget)->Option<adw::SplitButton>{
                if let Some(button)=widget.downcast_ref::<adw::SplitButton>(){if button.label().as_deref()==Some("Save"){return Some(button.clone());}}
                let mut child=widget.first_child();while let Some(w)=child{if let Some(b)=find_save(&w){return Some(b);}child=w.next_sibling();}None
            }
            let save=find_save(controller.window.upcast_ref()).ok_or("Save split button missing")?;
            if save.action_name().as_deref()!=Some("win.save"){return Err("Save primary action changed".into());}
            let saves=save.menu_model().ok_or("Save dropdown missing")?;
            if saves.n_items()!=1 || saves.item_attribute_value(0,"action",None).and_then(|v|v.get::<String>()).as_deref()!=Some("win.save-as"){return Err("Save As dropdown action missing".into());}
            if (0..menu.n_items()).any(|i|menu.item_attribute_value(i,"action",None).and_then(|v|v.get::<String>()).as_deref()==Some("win.save-as")){return Err("Save As duplicated in presentation menu".into());}
            if controller.window.application().is_none_or(|app| app.accels_for_action("win.save").is_empty() || app.accels_for_action("win.save-as").is_empty()){return Err("Save shortcuts missing".into());}
            snapshot_after_frame(&controller.window,"v1-startup").await?;
            eprintln!("STARTUP CHECK PASSED: one rendered blank slide, New/Open menu, Open icon, Undo/Redo icons, header notes, Add Slide/Assign section");Ok(())
        }.await;
        match result {Ok(())=>failed.set(false),Err(error)=>eprintln!("STARTUP CHECK FAILED: {error}")}
        controller.finish_diagnostic();
    });
}

pub fn run(window: &adw::ApplicationWindow, workspace: Workspace, failed: Rc<Cell<bool>>) {
    if let Err(error) = std::fs::create_dir_all(".cache/screenshots") {
        eprintln!("WORKSPACE CHECK FAILED: screenshot directory: {error}");
        window.close();
        return;
    }
    let phase = Rc::new(Cell::new(0));
    let busy = Rc::new(Cell::new(false));
    let original_width = Rc::new(Cell::new(0));
    let weak = window.downgrade();
    let mut ticks = 0;
    glib::timeout_add_local(Duration::from_millis(500), move || {
        let Some(window) = weak.upgrade() else { return glib::ControlFlow::Break; };
        ticks += 1;
        if ticks > 60 {
            eprintln!("WORKSPACE CHECK FAILED: timed out waiting for the renderer");
            window.close();
            return glib::ControlFlow::Break;
        }
        if busy.get() || !workspace.prepared.get() || !workspace.stage.is_ready() {
            return glib::ControlFlow::Continue;
        }
        let count = workspace.previews.len();
        let step = phase.get();
        if step >= 4 { return glib::ControlFlow::Break; }
        if step == 0 {
            let mut images = HashSet::new();
            for (index, picture) in workspace.previews.iter().enumerate() {
                let texture = picture.paintable().and_then(|paintable| paintable.downcast::<gtk::gdk::Texture>().ok());
                let Some(texture) = texture else {
                    eprintln!("WORKSPACE CHECK FAILED: slide {} has no rendered preview", index + 1);
                    window.close();
                    return glib::ControlFlow::Break;
                };
                if texture.width() != 640 || texture.height() != 360 {
                    eprintln!("WORKSPACE CHECK FAILED: thumbnail dimensions");
                    window.close();
                    return glib::ControlFlow::Break;
                }
                images.insert(texture.save_to_png_bytes().as_ref().to_vec());
                if let Err(error) = texture.save_to_png(format!(".cache/screenshots/thumbnail-{}.png", index + 1)) {
                    eprintln!("WORKSPACE CHECK FAILED: thumbnail capture: {error}");
                    window.close();
                    return glib::ControlFlow::Break;
                }
            }
            if images.len() != workspace.previews.len() {
                eprintln!("WORKSPACE CHECK FAILED: different slides have duplicate previews");
                window.close();
                return glib::ControlFlow::Break;
            }
        }
        if step == 1 && original_width.get() == workspace.stage.view.width() {
            eprintln!("WORKSPACE CHECK FAILED: divider movement did not resize the stage");
            window.close();
            return glib::ControlFlow::Break;
        }
        busy.set(true);
        let phase = phase.clone();
        let busy = busy.clone();
        let original_width = original_width.clone();
        let failed = failed.clone();
        let root = workspace.root.clone();
        let inner = workspace.inner.clone();
        let slides = workspace.slides.clone();
        let view = workspace.stage.view.clone();
        workspace.stage.verify(move |result| {
            busy.set(false);
            let report = match result {
                Ok(report) => report,
                Err(error) => {
                    eprintln!("WORKSPACE CHECK FAILED: {error}");
                    window.close();
                    return;
                }
            };
            eprintln!("WORKSPACE CHECK {step}: {report}");
            if step <= 1 {
                let filename = if step == 0 { "milestone2" } else { "milestone2-resized" };
                if let Err(error) = snapshot(&window, filename) {
                    eprintln!("WORKSPACE CHECK FAILED: snapshot: {error}");
                    window.close();
                    return;
                }
            }
            match step {
                0 => {
                    original_width.set(view.width());
                    root.set_position(310);
                    inner.set_position(510);
                }
                1 => {
                    root.set_position(244);
                    inner.set_position(744);
                    view.grab_focus();
                    crate::navigation::select(&slides, gtk::gdk::Key::Down,
                        gtk::gdk::ModifierType::empty(), count);
                }
                2 => {
                    crate::navigation::select(&slides, gtk::gdk::Key::End,
                        gtk::gdk::ModifierType::empty(), count);
                }
                _ => {
                    failed.set(false);
                    eprintln!("WORKSPACE CHECK PASSED: equations, fonts, distinct rendered thumbnails, navigation, 16:9 geometry, and panel resizing");
                    window.close();
                }
            }
            phase.set(step + 1);
        });
        glib::ControlFlow::Continue
    });
}


/// Exercise the actual New/Open handlers without keeping old renderer objects alive.
pub fn run_switches(controller: &Rc<crate::project_ui::ProjectWindow>, failed: Rc<Cell<bool>>) {
    let Some(path) = std::env::var_os("LECTERN_VERIFY_PROJECT") else {
        eprintln!("SWITCH CHECK FAILED: set LECTERN_VERIFY_PROJECT to a three-slide fixture");
        controller.window.close();
        return;
    };
    let weak = Rc::downgrade(controller);
    let original_view = controller.workspace.borrow().stage.view.downgrade();
    let phase = Rc::new(Cell::new(0));
    let pending = Rc::new(Cell::new(false));
    let mut ticks = 0;
    glib::timeout_add_local(Duration::from_millis(150), move || {
        let Some(controller) = weak.upgrade() else { return glib::ControlFlow::Break; };
        ticks += 1;
        if ticks > 400 {
            eprintln!("SWITCH CHECK FAILED: timed out");
            controller.window.close();
            return glib::ControlFlow::Break;
        }
        if pending.get() || controller.is_busy() { return glib::ControlFlow::Continue; }
        let workspace = controller.workspace.borrow().clone();
        if !workspace.prepared.get() || !workspace.stage.is_ready() { return glib::ControlFlow::Continue; }
        let step = phase.get();
        if step > 6 { return glib::ControlFlow::Break; }
        let expected = if step % 2 == 0 { 3 } else { 1 };
        if workspace.previews.len() != expected || !original_view.upgrade().is_some_and(|view| view == workspace.stage.view) {
            eprintln!("SWITCH CHECK FAILED: New/Open replaced the renderer or loaded the wrong deck at step {step}");
            controller.window.close();
            return glib::ControlFlow::Break;
        }
        pending.set(true);
        let phase = phase.clone();
        let pending = pending.clone();
        let path = path.clone();
        let failed = failed.clone();
        workspace.stage.verify(move |result| {
            pending.set(false);
            match result {
                Err(error) => { eprintln!("SWITCH CHECK FAILED: {error}"); controller.window.close(); }
                Ok(report) => {
                    eprintln!("SWITCH CHECK {step}: same renderer; {expected} slides; {report}");
                    phase.set(step + 1);
                    if step == 6 {
                        failed.set(false);
                        eprintln!("SWITCH CHECK PASSED: three New/Open cycles reused the renderer and preserved geometry");
                        controller.window.close();
                    } else if step % 2 == 0 {
                        controller.window.lookup_action("new").expect("New action").activate(None);
                    } else { controller.open_path(path.into()); }
                }
            }
        });
        glib::ControlFlow::Continue
    });
}

/// Native integration using the real inspector, DOM event handlers and bridge.
/// Synthetic DOM events do not establish physical mouse/keyboard delivery.
pub fn run_editor(controller: &Rc<crate::project_ui::ProjectWindow>, failed: Rc<Cell<bool>>) {
    use webkit6::prelude::*;
    use lectern::model::Content;
    const LAYOUT_CHECK: &str = r#"
                window.checkLayoutAids = () => {
                    const overlay = document.querySelector('.layout-aids'), paper = document.querySelector('.slide').getBoundingClientRect();
                    if (document.querySelector('.slide .layout-aids')) throw Error('Rulers are inside slide content');
                    if (getComputedStyle(overlay).pointerEvents !== 'none') throw Error('Rulers intercept input');
                    const rulers = overlay.querySelectorAll('.rulers rect');
                    if (rulers.length !== 2 || Math.abs(+rulers[0].getAttribute('x')-paper.left)>.1 || Math.abs(+rulers[0].getAttribute('width')-paper.width)>.1) throw Error('Ruler zoom alignment');
                    const lines=[...overlay.querySelectorAll('.selection-guides line')], element=document.querySelector('.element.selected');
                    if (lines.length !== (element ? 6 : 0)) throw Error('Selection guide visibility');
                    if (element) {
                        const box=element.getBoundingClientRect(), xs=[box.left,(box.left+box.right)/2,box.right], ys=[box.top,(box.top+box.bottom)/2,box.bottom];
                        lines.slice(0,3).forEach((line,i)=>{if(Math.abs(+line.getAttribute('x1')-xs[i])>.1 || Math.abs(+line.getAttribute('y1')-(paper.top-28))>.1)throw Error('Vertical guide');});
                        lines.slice(3).forEach((line,i)=>{if(Math.abs(+line.getAttribute('y1')-ys[i])>.1 || Math.abs(+line.getAttribute('x1')-(paper.left-28))>.1)throw Error('Horizontal guide');});
                    }
                    document.body.classList.add('capturing');
                    if(getComputedStyle(overlay).visibility!=='hidden')throw Error('Guides visible in thumbnail capture');
                    document.body.classList.remove('capturing');
                };
    "#;
    async fn wait(controller: &crate::project_ui::ProjectWindow) -> Result<(), String> {
        for _ in 0..300 {
            glib::timeout_future(Duration::from_millis(100)).await;
            let workspace = controller.workspace.borrow();
            if !controller.is_busy() && workspace.prepared.get() && workspace.stage.is_ready() && !workspace.inspector.pending.get() { return Ok(()); }
        }
        let workspace = controller.workspace.borrow();
        Err(format!("Editor did not become ready: busy={}, prepared={}, ready={}, pending={}, error={}", controller.is_busy(), workspace.prepared.get(), workspace.stage.is_ready(), workspace.inspector.pending.get(), workspace.inspector.error.label()))
    }
    async fn script(controller: &crate::project_ui::ProjectWindow, source: &str) -> Result<(), String> {
        let view = controller.workspace.borrow().stage.view.clone();
        view.call_async_javascript_function_future(&format!("{LAYOUT_CHECK}\n{source}"), None, None, Some("lectern://app/editor-check"))
            .await.map_err(|error| error.to_string())?;
        // Let ordered bridge messages reach the GTK main loop before inspecting state.
        glib::timeout_future(Duration::from_millis(200)).await;
        Ok(())
    }
    fn find_widget<T: IsA<gtk::Widget> + glib::object::ObjectType>(widget: &gtk::Widget) -> Option<T> {
        if let Ok(found) = widget.clone().downcast::<T>() { return Some(found); }
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Some(found) = find_widget::<T>(&widget) { return Some(found); }
            child = widget.next_sibling();
        }
        None
    }
    fn controller_of<T: IsA<gtk::EventController> + glib::object::ObjectType>(widget: &impl IsA<gtk::Widget>) -> Option<T> {
        let controllers = widget.observe_controllers();
        (0..controllers.n_items()).filter_map(|index|controllers.item(index)?.downcast::<gtk::EventController>().ok()?.downcast::<T>().ok()).next()
    }
    fn button_named(widget: &gtk::Widget, label: &str) -> Option<gtk::Button> {
        if let Some(button) = widget.downcast_ref::<gtk::Button>().filter(|button|button.label().as_deref()==Some(label)) { return Some(button.clone()); }
        let mut child=widget.first_child();
        while let Some(widget)=child { if let Some(button)=button_named(&widget,label) {return Some(button);} child=widget.next_sibling(); }
        None
    }
    let controller = controller.clone();
    glib::spawn_future_local(async move {
        let result: Result<(), String> = async {
            wait(&controller).await?;
            if controller.workspace.borrow().previews.iter().any(|picture| picture.paintable().is_none()) {
                return Err("An initial slide thumbnail is missing".into());
            }
            if std::env::var_os("LECTERN_VERIFY_POLISH").is_some() {
                let inspector=controller.workspace.borrow().inspector.clone();inspector.add_slide.emit_clicked();wait(&controller).await?;inspector.add.emit_clicked();wait(&controller).await?;
                inspector.text.grab_focus();inspector.text.buffer().set_text("Inline `x < limit && ready` stays literal.\n- [ ] Pending task\n- [x] Completed task\n**Strong text** with $x^2$.");
                inspector.color.grab_focus();wait(&controller).await?;
                inspector.rect[2].grab_focus();inspector.rect[2].set_text("940");inspector.rect[3].set_text("290");inspector.color.grab_focus();wait(&controller).await?;
                script(&controller,r#"
                    const code=document.querySelector('code');if(!code||parseFloat(getComputedStyle(code).borderRadius)<4)throw Error('Code rounding');
                    const boxes=[...document.querySelectorAll('.task-check')];if(boxes.length!==2||boxes[0].getAttribute('aria-checked')!=='false'||boxes[1].getAttribute('aria-checked')!=='true'||boxes.some(box=>parseFloat(getComputedStyle(box).borderRadius)<4))throw Error('Task box styling');
                    if(document.querySelector('input[type=checkbox]'))throw Error('Interactive task input');return true;
                "#).await?;
                let manager=adw::StyleManager::default();let previous=manager.color_scheme();
                for (scheme,name) in [(adw::ColorScheme::ForceLight,"light"),(adw::ColorScheme::ForceDark,"dark")] {
                    manager.set_color_scheme(scheme);glib::timeout_future(Duration::from_millis(200)).await;snapshot_after_frame(&controller.window,&format!("text-polish-{name}")).await?;
                }manager.set_color_scheme(previous);
                let before=controller.deck_snapshot();
                script(&controller,"const object=document.querySelector('.element .text-element');object.dispatchEvent(new MouseEvent('dblclick',{bubbles:true,clientX:object.getBoundingClientRect().x+10,clientY:object.getBoundingClientRect().y+10}));return true;").await?;
                script(&controller,"const editor=window.activeTextEditor;if(!editor)throw Error('Inline editor missing');editor.select(editor.value.length);return true;").await?;
                script(&controller,"const root=document.querySelector('.inline-editor');if(root.querySelectorAll('.task-check').length!==2||parseFloat(getComputedStyle(root.querySelector('code')).borderRadius)<4)throw Error('Live styling differs');return true;").await?;
                snapshot_after_frame(&controller.window,"text-polish-editing").await?;
                script(&controller,"document.querySelector('.inline-editor').dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));return true;").await?;wait(&controller).await?;
                if controller.deck_snapshot()!=before || controller.workspace.borrow().stage.editing.get(){return Err("Style/editor cancellation changed source or remained active".into());}
                let folder=crate::verification::directory().map_err(|e|format!("Figure diagnostic working directory: {e}"))?.join(".cache").join(format!("text-polish-{}",lectern::model::new_id()));std::fs::create_dir(&folder).map_err(|e|e.to_string())?;
                controller.export_path(folder.join("polish.html"),false).await?;controller.export_path(folder.join("polish.pdf"),true).await?;
                eprintln!("POLISH CHECK PASSED: rounded code/tasks, live source/cancel, light/dark captures and exports; {}",folder.display());return Ok(());
            }
            if std::env::var_os("LECTERN_VERIFY_SLIDES").is_some() {
            let manager=adw::StyleManager::default();let previous=manager.color_scheme();
            for (scheme,name) in [(adw::ColorScheme::ForceLight,"light"),(adw::ColorScheme::ForceDark,"dark")] {
                manager.set_color_scheme(scheme);glib::timeout_future(Duration::from_millis(250)).await;
                script(&controller,&format!("const rect=getComputedStyle(document.querySelector('.rulers rect')),text=getComputedStyle(document.querySelector('.rulers text'));if(document.documentElement.dataset.editorAppearance!=='{name}' || rect.fill!=='none' || rect.stroke!=='none' || +text.fontWeight<600)throw Error('Ruler appearance');return true;")).await?;
                let view=controller.workspace.borrow().stage.view.clone();
                view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|error|error.to_string())?.save_to_png(format!(".cache/screenshots/rulers-stage-{name}.png")).map_err(|error|error.to_string())?;
                snapshot_after_frame(&controller.window,&format!("rulers-{name}")).await?;
            }
            manager.set_color_scheme(previous);glib::timeout_future(Duration::from_millis(250)).await;
            let baseline = controller.deck_snapshot();
            let list = controller.workspace.borrow().slides.clone();
            let row = list.row_at_index(0).ok_or("First thumbnail missing")?;
            let context = controller_of::<gtk::GestureClick>(&row).ok_or("Thumbnail context gesture missing")?;
            context.emit_by_name::<()>("pressed", &[&1i32,&20.0f64,&20.0f64]);
            glib::timeout_future(Duration::from_millis(250)).await;
            button_named(row.upcast_ref(),"Duplicate slide").ok_or("Duplicate menu action missing")?.emit_clicked();
            wait(&controller).await?;
            let duplicated=controller.deck_snapshot();
            if duplicated.slides.len()!=baseline.slides.len()+1 || duplicated.slides[1].id==baseline.slides[0].id {return Err("Native duplicate failed".into());}
            script(&controller,"if (!document.querySelector('.slide-footer').textContent.includes('02 / 04')) throw Error('Duplicate numbering'); return true;").await?;
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot()!=baseline {return Err("Duplicate undo differs".into());}
            let row=list.row_at_index(0).unwrap();
            let source=controller_of::<gtk::DragSource>(&row).ok_or("Thumbnail drag source missing")?;
            let provider=source.emit_by_name::<Option<gtk::gdk::ContentProvider>>("prepare", &[&0.0f64,&0.0f64]).ok_or("Drag data missing")?;
            let payload=provider.value(String::static_type()).map_err(|error|error.to_string())?;
            let target=controller_of::<gtk::DropTarget>(&list).ok_or("Thumbnail drop target missing")?;
            let last=list.row_at_index(2).unwrap();let drop_y=(last.allocation().y()+last.height()-1) as f64;
            if !target.emit_by_name::<bool>("drop", &[&glib::BoxedValue(payload),&0.0f64,&drop_y]) {return Err("Local thumbnail drop rejected".into());}
            wait(&controller).await?;
            if controller.deck_snapshot().slides[2].id!=baseline.slides[0].id {return Err("Thumbnail drop order differs".into());}
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            let row=list.row_at_index(0).unwrap();
            controller_of::<gtk::GestureClick>(&row).unwrap().emit_by_name::<()>("pressed", &[&1i32,&20.0f64,&20.0f64]);
            glib::timeout_future(Duration::from_millis(250)).await;
            button_named(row.upcast_ref(),"Delete slide").ok_or("Delete menu action missing")?.emit_clicked(); wait(&controller).await?;
            if controller.deck_snapshot().slides.len()!=baseline.slides.len()-1 {return Err("Native slide delete failed".into());}
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot()!=baseline {return Err("Slide delete/drop history differs".into());}
            script(&controller,"const element=document.querySelector('.element'); element.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,button:0,pointerId:64})); document.querySelector('.slide').dispatchEvent(new PointerEvent('pointerup',{bubbles:true,pointerId:64})); return true;").await?;
            controller.workspace.borrow().inspector.alignment.set_selected(2);wait(&controller).await?;
            script(&controller,"if(getComputedStyle(document.querySelector('.text-element')).textAlign!=='right')throw Error('Inspector text alignment');return true;").await?;
            controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
            script(&controller,"document.querySelector('.text-element').dispatchEvent(new MouseEvent('dblclick',{bubbles:true,clientX:100,clientY:100}));return true;").await?;
            script(&controller,"document.querySelector('.direct-editor [data-align=center]').click();if(document.querySelector('.inline-editor').style.textAlign!=='center')throw Error('Live alignment');window.finishTextEditing();return true;").await?;
            wait(&controller).await?;
            if !matches!(&controller.deck_snapshot().slides[0].elements[0].content,Content::Text {style,..} if style.align==lectern::model::Alignment::Center) {return Err("Inline alignment did not reach Rust".into());}
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot()!=baseline {return Err("Inline alignment session undo differs".into());}
            eprintln!("SLIDE CHECK PASSED: native drag/drop, duplicate/delete menu, derived numbering, alignment and exact history");
                snapshot_after_frame(&controller.window,"slide-controls").await?;
                return Ok(());
            }

            if std::env::var_os("LECTERN_VERIFY_MATH").is_none() {
            {
                let workspace = controller.workspace.borrow();
                let up = &workspace.move_up; let down = &workspace.move_down;
                let header = up.parent().and_then(|actions|actions.parent()).ok_or("Reorder control header missing")?;
                if header.halign()!=gtk::Align::Center || header.first_child().and_then(|child|child.next_sibling()).is_some() || up.height()>38 || down.height()>38 {
                    return Err("Reorder controls are not compact and centered without a heading".into());
                }
            }
            script(&controller, r#"
                window.checkLayoutAids(); return true;
            "#).await?;
            let original = controller.deck_snapshot();
            // Use the real private-MIME clipboard and atomic history operation.
            script(&controller, "const element=document.querySelector('.element'); element.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,button:0,pointerId:65})); document.querySelector('.slide').dispatchEvent(new PointerEvent('pointerup',{bubbles:true,pointerId:65})); return true;").await?;
            if std::env::var_os("LECTERN_VERIFY_CUT").is_some() {
                let controls = controller.window.observe_controllers();
                let keys = (0..controls.n_items())
                    .filter_map(|i| controls.item(i)?.downcast::<gtk::EventControllerKey>().ok())
                    .find(|k| k.name().as_deref() == Some("lectern-object-clipboard"))
                    .ok_or("Missing clipboard controller")?;
                use gtk::gdk::ModifierType as M;
                let cut = |m: M| keys.emit_by_name::<bool>("key-pressed", &[&gtk::gdk::Key::x, &0u32, &m]);
                let text = controller.workspace.borrow().inspector.text.clone();
                if !text.grab_focus() || cut(M::CONTROL_MASK) {
                    return Err("Cut intercepted text editing".into());
                }
                let view = controller.workspace.borrow().stage.view.clone();
                view.grab_focus();
                if cut(M::CONTROL_MASK | M::SHIFT_MASK) || !cut(M::CONTROL_MASK) {
                    return Err("Incorrect Ctrl+X handling".into());
                }
                wait(&controller).await?;
                let mut expected = original.clone();
                let object = expected.slides[0].elements.remove(0);
                if controller.deck_snapshot() != expected { return Err("Cut changed unrelated content".into()); }
                let activate = |name| controller.window.lookup_action(name).unwrap().activate(None);
                activate("undo"); wait(&controller).await?;
                if controller.deck_snapshot() != original { return Err("Cut undo failed".into()); }
                activate("redo"); wait(&controller).await?;
                if controller.deck_snapshot() != expected { return Err("Cut redo failed".into()); }
                let list = controller.workspace.borrow().slides.clone();
                list.select_row(list.row_at_index(1).as_ref());
                wait(&controller).await?;
                activate("paste-object"); wait(&controller).await?;
                let mut pasted = controller.deck_snapshot();
                let copy = pasted.slides[1].elements.pop().ok_or("Cut paste missing")?;
                if copy.id == object.id || copy.content != object.content || pasted != expected {
                    return Err("Cross-slide cut paste failed".into());
                }
                activate("undo"); wait(&controller).await?;
                activate("undo"); wait(&controller).await?;
                if controller.deck_snapshot() != original { return Err("Cut/paste undo failed".into()); }
                eprintln!("EDITOR CHECK: Ctrl+X, text focus, cross-slide paste and history passed");
                return Ok(());
            }
            if std::env::var_os("LECTERN_VERIFY_INPUT").is_some() {
                let baseline=controller.deck_snapshot();let rect=baseline.slides[0].elements[0].rect;
                script(&controller,"document.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true}));return true;").await?;wait(&controller).await?;
                if controller.workspace.borrow().stage.index()!=0 || controller.deck_snapshot().slides[0].elements[0].rect.x!=rect.x+1.0 {return Err("Canvas arrow did not nudge selection".into());}
                controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
                if controller.deck_snapshot()!=baseline {return Err("Nudge undo differed".into());}
                let inspector=controller.workspace.borrow().inspector.clone();
                // Focus a non-editing control so the native window's key route runs.
                inspector.add_slide.grab_focus();
                let controllers=controller.window.observe_controllers();
                let handled=(0..controllers.n_items()).filter_map(|index|controllers.item(index)?.downcast::<gtk::EventControllerKey>().ok()).any(|keys|
                    keys.emit_by_name::<bool>("key-pressed",&[&gtk::gdk::Key::Down,&0u32,&gtk::gdk::ModifierType::LOCK_MASK]));
                if !handled {return Err("Native arrow not handled".into());}wait(&controller).await?;
                if controller.workspace.borrow().stage.index()!=0 || controller.deck_snapshot().slides[0].elements[0].rect.y!=rect.y+1.0 {return Err("Native arrow did not nudge selection".into());}
                controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
                for spin in inspector.rect.iter().chain(std::iter::once(&inspector.font)) {
                    inspector.add_slide.grab_focus();glib::timeout_future(Duration::from_millis(100)).await;
                    let wheel=controller_of::<gtk::EventControllerScroll>(spin).ok_or("Spin wheel controller missing")?;
                    if wheel.propagation_phase()!=gtk::PropagationPhase::None {return Err("Inactive numeric wheel enabled".into());}
                    spin.grab_focus();glib::timeout_future(Duration::from_millis(100)).await;
                    if wheel.propagation_phase()==gtk::PropagationPhase::None {return Err("Focused numeric wheel disabled".into());}
                }
                inspector.add_slide.grab_focus();
                let selected=controller.workspace.borrow().stage.selection.borrow().clone();
                for (value,escape) in [("0.31",true),("0.32",false)] {
                    inspector.rect[0].grab_focus();inspector.rect[0].set_text(value);
                    if escape {
                        let keys=controller_of::<gtk::EventControllerKey>(&inspector.root).ok_or("Inspector keys missing")?;
                        keys.emit_by_name::<bool>("key-pressed",&[&gtk::gdk::Key::Escape,&0u32,&gtk::gdk::ModifierType::empty()]);
                    } else {
                        controller_of::<gtk::GestureClick>(&inspector.root).ok_or("Blank-area handler missing")?.emit_by_name::<()>("pressed",&[&1i32,&1.0f64,&1.0f64]);
                    }
                    wait(&controller).await?;
                    if gtk::prelude::RootExt::focus(&controller.window).is_some() || controller.workspace.borrow().stage.selection.borrow().clone()!=selected {return Err("Inspector focus release lost focus target or selection".into());}
                    let actual=lectern::editor::fractional_center(controller.deck_snapshot().slides[0].elements[0].rect,baseline.dimensions)[0];
                    if (actual-value.parse::<f64>().unwrap()).abs()>0.000001 {return Err("Focus release did not commit typed property".into());}
                    controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
                }
                let scroller=inspector.root.ancestor(gtk::ScrolledWindow::static_type()).and_then(|widget|widget.downcast::<gtk::ScrolledWindow>().ok()).ok_or("Inspector scroller missing")?;
                let adjustment=scroller.vadjustment();
                for escape in [true,false] {
                    inspector.font.grab_focus();glib::timeout_future(Duration::from_millis(200)).await;
                    let font_size=inspector.font.value()+1.0;inspector.font.set_text(&font_size.to_string());
                    adjustment.set_value((adjustment.upper()-adjustment.page_size()).max(0.0));
                    let before=adjustment.value();if before<50.0{return Err("Inspector scroll fixture has no lower content".into());}
                    if escape {controller_of::<gtk::EventControllerKey>(&inspector.root).unwrap().emit_by_name::<bool>("key-pressed",&[&gtk::gdk::Key::Escape,&0u32,&gtk::gdk::ModifierType::empty()]);}
                    else {controller_of::<gtk::GestureClick>(&inspector.root).unwrap().emit_by_name::<()>("pressed",&[&1i32,&1.0f64,&(before+20.0)]);}
                    glib::timeout_future(Duration::from_millis(250)).await;
                    if (adjustment.value()-before).abs()>1.0 || gtk::prelude::RootExt::focus(&controller.window).is_some(){return Err(format!("Focus release scrolled inspector: {before} -> {}",adjustment.value()));}
                    if !matches!(&controller.deck_snapshot().slides[0].elements[0].content,lectern::model::Content::Text{style,..} if style.font_size==font_size){return Err("Scrolled field did not commit".into());}
                    controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
                }
                let row=controller.workspace.borrow().slides.row_at_index(0).unwrap();
                fn chrome(widget:&gtk::Widget)->Result<(),String>{
                    if widget.has_css_class("slide-caption") || widget.downcast_ref::<gtk::Label>().is_some_and(|label|label.label()=="Inspector"){return Err("Redundant sidebar caption/heading remains".into());}
                    let mut child=widget.first_child();while let Some(widget)=child {chrome(&widget)?;child=widget.next_sibling();}Ok(())
                }
                chrome(inspector.root.upcast_ref())?;chrome(row.upcast_ref())?;
                snapshot_after_frame(&controller.window,"input-refinements").await?;
                script(&controller,"document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));document.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true}));return true;").await?;wait(&controller).await?;
                if controller.workspace.borrow().stage.index()!=1 {return Err("Deselected arrow did not navigate".into());}
                eprintln!("INPUT CHECK PASSED: canvas/native nudges, history, navigation, focus-gated wheel controllers and sidebar chrome");return Ok(());
            }
            controller.window.lookup_action("copy-object").unwrap().activate(None);
            controller.window.lookup_action("paste-object").unwrap().activate(None);
            wait(&controller).await?;
            let pasted = controller.deck_snapshot();
            if pasted.slides[0].elements.len()!=original.slides[0].elements.len()+1
                || pasted.slides[0].elements.last().unwrap().content!=original.slides[0].elements[0].content {
                return Err("Native object clipboard did not preserve object content".into());
            }
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot()!=original { return Err("Paste was not one undo step".into()); }
            controller.window.lookup_action("redo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot()!=pasted { return Err("Paste redo changed its identity".into()); }
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            eprintln!("EDITOR CHECK: native clipboard round-trip and atomic undo/redo passed");

            let root = controller.workspace.borrow().root.clone();
            script(&controller, "window.diagnosticDocument = 'same document'; return true;").await?;
            let down = controller.workspace.borrow().move_down.clone(); down.emit_clicked();
            wait(&controller).await?;
            if controller.deck_snapshot().slides[1].id != original.slides[0].id || controller.workspace.borrow().stage.index() != 1 {
                return Err("Move Down changed the selected slide identity".into());
            }
            script(&controller, "if (!document.querySelector('.slide-footer').textContent.includes('02 / 03')) throw new Error('Moved slide number is stale'); return true;").await?;
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot() != original || controller.workspace.borrow().stage.index() != 0 {
                return Err("Undo reordering did not preserve selected identity".into());
            }
            // Structural preview regeneration reuses the view; object edits below
            // must retain the resulting page without navigation.
            script(&controller, "window.diagnosticDocument = 'same document'; return true;").await?;
            controller.workspace.borrow().inspector.add.emit_clicked();
            wait(&controller).await?;
            let selected_font_object = controller.workspace.borrow().stage.selection.borrow().clone();
            {
                let inspector = controller.workspace.borrow().inspector.clone();
                inspector.presentation_font.set_font_desc(&gtk::pango::FontDescription::from_string("DejaVu Serif"));
            }
            wait(&controller).await?;
            if *controller.workspace.borrow().stage.selection.borrow()!=selected_font_object || !controller.workspace.borrow().inspector.fields.is_visible() {
                return Err("Default font change lost the inheriting selection".into());
            }
            controller.workspace.borrow().inspector.family.set_font_desc(&gtk::pango::FontDescription::from_string("DejaVu Sans Mono"));
            wait(&controller).await?;
            let presentation_font = controller.workspace.borrow().inspector.presentation_font.clone();
            presentation_font.set_font_desc(&gtk::pango::FontDescription::from_string("DejaVu Sans"));
            wait(&controller).await?;
            script(&controller, "window.diagnosticDocument = 'same document'; return true;").await?;
            if *controller.workspace.borrow().stage.selection.borrow()!=selected_font_object || !controller.workspace.borrow().inspector.fields.is_visible() {
                return Err("Default font change lost the inspector selection".into());
            }
            let chosen = controller.deck_snapshot();
            if chosen.default_font != "DejaVu Sans" || !matches!(&chosen.slides[0].elements.last().unwrap().content, Content::Text { style, .. } if style.font_family.as_deref() == Some("DejaVu Sans Mono")) {
                return Err("Presentation font changed an explicit text-box override".into());
            }
            let created = controller.deck_snapshot();
            created.slides[0].elements.last().ok_or("No added object")?;
            if created.slides[0].elements.len() != original.slides[0].elements.len() + 1 { return Err("Add did not update the deck".into()); }
            eprintln!("EDITOR CHECK: native Add created a validated text object");
            let layer_id = created.slides[0].elements.last().unwrap().id.clone();
            let last = created.slides[0].elements.len()-1;
            for (button_index, target) in [(2,0),(1,1),(3,last),(0,last-1),(3,last)] {
                let button = controller.workspace.borrow().inspector.layers[button_index].clone();
                if !button.is_sensitive() { return Err("Arrange button unexpectedly disabled".into()); }
                button.emit_clicked(); wait(&controller).await?;
                if controller.deck_snapshot().slides[0].elements[target].id!=layer_id
                    || controller.workspace.borrow().stage.selection.borrow().as_deref()!=Some(layer_id.as_str()) {
                    return Err("Arrange lost object order or selection".into());
                }
                script(&controller,&format!("if(document.querySelectorAll('.element')[{target}].dataset.id!=={}) throw new Error('Canvas layer order stale'); return true;",serde_json::to_string(&layer_id).unwrap())).await?;
                let inspector = controller.workspace.borrow().inspector.clone();
                if target==0 && (inspector.layers[0].is_sensitive() || inspector.layers[2].is_sensitive()) {
                    return Err("Back controls enabled for backmost object".into());
                }
                if target==last && (inspector.layers[1].is_sensitive() || inspector.layers[3].is_sensitive()) {
                    return Err("Front controls enabled for frontmost object".into());
                }
            }
            if controller.deck_snapshot()!=created { return Err("Arranging changed object content or geometry".into()); }
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot().slides[0].elements[last-1].id!=layer_id { return Err("Arrange undo failed".into()); }
            controller.window.lookup_action("redo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot()!=created { return Err("Arrange redo failed".into()); }
            eprintln!("EDITOR CHECK: all four Arrange controls, boundaries, selection and undo/redo passed");

            {
                let inspector = controller.workspace.borrow().inspector.clone();
                inspector.rect[0].grab_focus(); inspector.rect[0].set_text("0.5"); inspector.rect[1].set_text("0.5");
                glib::timeout_future(Duration::from_millis(400)).await;
                if controller.deck_snapshot() != created { return Err("Fractional position typing committed early".into()); }
                inspector.color.grab_focus();
            }
            eprintln!("LAYOUT CHECK: fractional draft left focus");
            wait(&controller).await?;
            let centered = controller.deck_snapshot();
            let center = lectern::editor::fractional_center(centered.slides[0].elements.last().unwrap().rect, centered.dimensions);
            if center != [0.5, 0.5] { return Err(format!("Fractional center did not commit: {center:?}")); }
            let x = controller.workspace.borrow().inspector.rect[0].clone();
            x.spin(gtk::SpinType::StepForward, 0.01); eprintln!("LAYOUT CHECK: fractional step requested"); wait(&controller).await?;
            let stepped = controller.deck_snapshot();
            let center = lectern::editor::fractional_center(stepped.slides[0].elements.last().unwrap().rect, stepped.dimensions);
            if (center[0] - 0.51).abs() > 0.000001 { return Err("Fractional stepper did not commit immediately".into()); }
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot() != created { return Err("Fractional position undo drifted geometry".into()); }
            eprintln!("LAYOUT CHECK: center fractions, deferred typing, immediate stepper and exact undo passed");

            {
                let inspector = controller.workspace.borrow().inspector.clone();
                inspector.font.grab_focus();
                inspector.font.set_text("3");
                glib::timeout_future(Duration::from_millis(600)).await;
                if controller.deck_snapshot() != created { return Err("A partially typed property committed before focus loss".into()); }
                inspector.text.buffer().set_text("**Milestone 3**\n*Visual editing* and `code`");
                inspector.rect[0].set_text(&format!("{:.5}", (91.125 + 240.0) / 1280.0));
                inspector.rect[1].set_text(&format!("{:.5}", (210.5 + 80.0) / 720.0));
                inspector.font.set_text("30.0"); inspector.color.set_text("#205040");
                inspector.text.grab_focus();
            }
            wait(&controller).await?;
            let font = controller.workspace.borrow().inspector.font.clone();
            for expected in [31.0,32.0,33.0] {
                font.spin(gtk::SpinType::StepForward,1.0);
                if !matches!(&controller.deck_snapshot().slides[0].elements.last().unwrap().content,Content::Text {style,..} if style.font_size==expected) {
                    return Err("Font stepper did not immediately commit".into());
                }
            }
            for _ in 0..3 { font.spin(gtk::SpinType::StepBackward,1.0); }
            wait(&controller).await?;
            let inspected = controller.deck_snapshot();
            let object = inspected.slides[0].elements.last().unwrap();
            if (object.rect.x - 91.125).abs() > 0.02 || !matches!(&object.content, Content::Text { text, style } if text.starts_with("**Milestone 3**") && style.font_size == 30.0 && style.color == "#205040") {
                return Err("Inspector properties differ from the model".into());
            }
            script(&controller, r#"
                const paper = document.querySelector('.slide');
                paper.dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, button:0, pointerId:69}));
                window.checkLayoutAids();
                const element = [...document.querySelectorAll('.element')].at(-1);
                element.dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, button:0, pointerId:70, clientX:100, clientY:100}));
                paper.dispatchEvent(new PointerEvent('pointerup', {bubbles:true, pointerId:70}));
                return true;
            "#).await?;
            if controller.workspace.borrow().inspector.font.value() != 30.0 || controller.deck_snapshot() != inspected {
                return Err("Automatic properties reverted after deselect/reselect".into());
            }
            let inspector = controller.workspace.borrow().inspector.clone();
            inspector.color.grab_focus(); inspector.color.set_text("red"); inspector.font.grab_focus();
            glib::timeout_future(Duration::from_millis(500)).await;
            if inspector.error.label().is_empty() || controller.deck_snapshot() != inspected {
                return Err("Invalid live properties failed to preserve the model or show an error".into());
            }
            if inspector.error.label() != "Invalid color code" { return Err("Color error is not concise".into()); }
            inspector.color.grab_focus(); inspector.color.set_text("#205040"); inspector.font.grab_focus();
            wait(&controller).await?;
            if !inspector.error.label().is_empty() { return Err("Corrected property did not clear its error".into()); }
            inspector.color_picker.set_rgba(&gtk::gdk::RGBA::parse("#225588").unwrap());
            wait(&controller).await?;
            if !matches!(&controller.deck_snapshot().slides[0].elements.last().unwrap().content, Content::Text { style, .. } if style.color == "#225588") {
                return Err("Color picker selection did not reach the model".into());
            }
            inspector.color_picker.set_rgba(&gtk::gdk::RGBA::parse("#205040").unwrap()); wait(&controller).await?;
            // Synthetic pointer events exercise scale conversion and the actual bridge.
            script(&controller, r#"
                const element = [...document.querySelectorAll('.element')].at(-1);
                const paper = document.querySelector('.slide');
                const scale = paper.getBoundingClientRect().width / paper.offsetWidth;
                element.dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, button:0, pointerId:71, clientX:100, clientY:100}));
                paper.dispatchEvent(new PointerEvent('pointermove', {bubbles:true, pointerId:71, clientX:100+24*scale, clientY:100+18*scale}));
                window.checkLayoutAids();
                paper.dispatchEvent(new PointerEvent('pointerup', {bubbles:true, pointerId:71}));
                return true;
            "#).await?;
            wait(&controller).await?;
            let moved = controller.deck_snapshot();
            let r = moved.slides[0].elements.last().unwrap().rect;
            if (r.x - 115.125).abs() > 0.01 || (r.y - 228.5).abs() > 0.01 { return Err(format!("Drag conversion failed: {r:?}")); }
            script(&controller, r#"
                const handle = [...document.querySelectorAll('.resize-handle')].at(-1);
                const paper = document.querySelector('.slide');
                const scale = paper.getBoundingClientRect().width / paper.offsetWidth;
                handle.dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, button:0, pointerId:72, clientX:100, clientY:100}));
                paper.dispatchEvent(new PointerEvent('pointermove', {bubbles:true, pointerId:72, clientX:100+40*scale, clientY:100+20*scale}));
                window.checkLayoutAids();
                paper.dispatchEvent(new PointerEvent('pointerup', {bubbles:true, pointerId:72}));
                return true;
            "#).await?;
            wait(&controller).await?;
            let resized = controller.deck_snapshot();
            let r = resized.slides[0].elements.last().unwrap().rect;
            if (r.width - 520.0).abs() > 0.01 || (r.height - 180.0).abs() > 0.01 { return Err(format!("Resize conversion failed: {r:?}")); }
            script(&controller, r#"
                const element = [...document.querySelectorAll('.element')].at(-1);
                const paper = document.querySelector('.slide');
                const geometry = () => ['left', 'top', 'width', 'height'].map(key => parseFloat(element.style[key])).join(',');
                const before = geometry();
                for (const [pointerId, delta, end] of [[74, 0.5, 'pointerup'], [75, 20, 'pointercancel']]) {
                    element.dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, button:0, pointerId, clientX:100, clientY:100}));
                    paper.dispatchEvent(new PointerEvent('pointermove', {bubbles:true, pointerId, clientX:100+delta, clientY:100+delta}));
                    paper.dispatchEvent(new PointerEvent(end, {bubbles:true, pointerId}));
                }
                if (geometry() !== before) throw new Error('Click jitter or cancelled drag changed geometry');
                return true;
            "#).await?;
            if controller.deck_snapshot() != resized { return Err("Click jitter or cancelled drag mutated the deck".into()); }
            for (dx,dy) in [(60.0,0.0),(0.0,60.0),(5000.0,5000.0),(-5000.0,-5000.0)] {
                script(&controller,&format!(r#"
                    const element = [...document.querySelectorAll('.element')].at(-1);
                    const paper = document.querySelector('.slide');
                    const scale = paper.getBoundingClientRect().width / paper.offsetWidth;
                    element.querySelector('.resize-handle').dispatchEvent(new PointerEvent('pointerdown',{{bubbles:true,button:0,pointerId:76,clientX:100,clientY:100}}));
                    paper.dispatchEvent(new PointerEvent('pointermove',{{bubbles:true,pointerId:76,shiftKey:true,clientX:100+{dx}*scale,clientY:100+{dy}*scale}}));
                    paper.dispatchEvent(new PointerEvent('pointerup',{{bubbles:true,pointerId:76}})); return true;
                "#)).await?;
                wait(&controller).await?;
                let changed = controller.deck_snapshot();
                let before = resized.slides[0].elements.last().unwrap().rect;
                let after = changed.slides[0].elements.last().unwrap().rect;
                if after==before || after.x!=before.x || after.y!=before.y
                    || (after.width/after.height-before.width/before.height).abs()>0.000001 {
                    return Err(format!("Shift resize lost proportions or anchor: {after:?}"));
                }
                changed.validate()?;
                controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
                if controller.deck_snapshot()!=resized { return Err("Constrained resize was not one undo step".into()); }
                controller.window.lookup_action("redo").unwrap().activate(None); wait(&controller).await?;
                if controller.deck_snapshot()!=changed { return Err("Constrained resize redo changed geometry".into()); }
                controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            }
            script(&controller,r#"
                const element=[...document.querySelectorAll('.element')].at(-1), paper=document.querySelector('.slide');
                const before=['width','height'].map(key=>parseFloat(element.style[key]));
                element.querySelector('.resize-handle').dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,button:0,pointerId:77,clientX:100,clientY:100}));
                paper.dispatchEvent(new PointerEvent('pointermove',{bubbles:true,pointerId:77,clientX:140,clientY:100}));
                paper.dispatchEvent(new PointerEvent('pointermove',{bubbles:true,pointerId:77,shiftKey:true,clientX:140,clientY:100}));
                if(Math.abs(parseFloat(element.style.width)/parseFloat(element.style.height)-before[0]/before[1])>0.000001) throw new Error('Shift did not restore starting ratio');
                paper.dispatchEvent(new PointerEvent('pointercancel',{bubbles:true,pointerId:77}));return true;
            "#).await?;
            if controller.deck_snapshot()!=resized { return Err("Cancelled constrained resize changed model".into()); }
            eprintln!("EDITOR CHECK: Shift resize preserved ratio/anchor at both bounds; modifier switching, cancellation and undo/redo passed");
            eprintln!("EDITOR CHECK: inspector, scaled drag and resize reached the Rust model");
            // Begin with focus in a native field, as after a real inspector edit.
            controller.workspace.borrow().inspector.font.grab_focus();
            if std::env::var_os("LECTERN_VERIFY_KEYBOARD").is_some() {
                let view = controller.workspace.borrow().stage.view.clone();
                let point = view.call_async_javascript_function_future(
                    "const b = [...document.querySelectorAll('.text-element')].at(-1).getBoundingClientRect(); return JSON.stringify({x:b.x+b.width/2,y:b.y+b.height/2});",
                    None, None, None).await.map_err(|error| error.to_string())?;
                let point: serde_json::Value = serde_json::from_str(&point.to_str()).map_err(|error| error.to_string())?;
                let bounds = view.compute_bounds(&controller.window).ok_or("No native stage bounds")?;
                let (tx, ty) = controller.window.surface_transform();
                let surface = controller.window.surface().ok_or("No native window surface")?;
                let x = (bounds.x() as f64 + point["x"].as_f64().unwrap() - tx).round() as i32;
                let y = (bounds.y() as f64 + point["y"].as_f64().unwrap() - ty).round() as i32;
                let pid = std::process::id().to_string();
                let width = surface.width().to_string();
                let height = surface.height().to_string();
                let outcome = adw::gio::spawn_blocking(move || std::process::Command::new("python3")
                    .args(["dev/test-editor-input.py", &pid, "double-click", &x.to_string(), &y.to_string(), &width, &height]).output())
                    .await.map_err(|_| "Input helper stopped")?.map_err(|error| error.to_string())?;
                if !outcome.status.success() { return Err(format!("Double-click helper failed: {}", String::from_utf8_lossy(&outcome.stderr))); }
                glib::timeout_future(Duration::from_millis(300)).await;
            } else {
                script(&controller, "[...document.querySelectorAll('.text-element')].at(-1).dispatchEvent(new MouseEvent('dblclick', {bubbles:true})); return true;").await?;
            }
            script(&controller, "const input = document.querySelector('.inline-editor'); if (!input || document.activeElement !== input || !document.hasFocus()) throw new Error(`Canvas focus: textarea=${!!input}, active=${document.activeElement.tagName}, documentFocus=${document.hasFocus()}`); window.trustedInput = false; input.addEventListener('beforeinput', event => { window.trustedInput ||= event.isTrusted; }); return true;").await?;
            if gtk::prelude::RootExt::focus(&controller.window).as_ref() != Some(controller.workspace.borrow().stage.view.upcast_ref::<gtk::Widget>()) {
                return Err("Native keyboard focus is outside the WebView".into());
            }
            if std::env::var_os("LECTERN_VERIFY_KEYBOARD").is_some() {
                let pid = std::process::id().to_string();
                let outcome = adw::gio::spawn_blocking(move || std::process::Command::new("python3")
                    .args(["dev/test-editor-input.py", &pid, "type"]).output())
                    .await.map_err(|_| "Input helper stopped")?.map_err(|error| error.to_string())?;
                if !outcome.status.success() { return Err(format!("Keyboard helper failed: {}", String::from_utf8_lossy(&outcome.stderr))); }
                script(&controller, "if (!window.trustedInput || window.activeTextEditor.value !== 'typed by keyboard') throw new Error('Trusted keyboard input did not reach the textarea'); return true;").await?;
                eprintln!("EDITOR CHECK: real X11 double-click and trusted keyboard input reached the canvas textarea");
            }
            script(&controller, r#"
                const editor = window.activeTextEditor, input = editor.root;
                editor.value = 'Heading'; editor.select(0,7);
                input.dispatchEvent(new KeyboardEvent('keydown',{key:'b',ctrlKey:true,bubbles:true}));
                if (editor.value !== '**Heading**') throw new Error('Ctrl+B failed');
                input.dispatchEvent(new KeyboardEvent('keydown',{key:'i',ctrlKey:true,bubbles:true}));
                if (editor.value !== '***Heading***') throw new Error('Ctrl+I failed');
                if (!input.querySelector('.md-syntax')) throw new Error('Active markers missing');
                editor.select(editor.value.length);
                return true;
            "#).await?;
            script(&controller, "const root = window.activeTextEditor.root; if (root.querySelector('.md-syntax') || !root.querySelector('strong em')) throw new Error('Inactive span is not rendered'); const text = document.querySelector('.element.selected > .text-element'); if (getComputedStyle(root).fontSize !== getComputedStyle(text).fontSize || getComputedStyle(root).fontFamily !== getComputedStyle(text).fontFamily) throw new Error('Inline typography differs from selected text'); return true;").await?;
            script(&controller, r#"
                const editor = window.activeTextEditor;
                editor.value = 'before **bold** after'; editor.select(11);
                getSelection().modify('move','forward','character');
                await new Promise(resolve=>setTimeout(resolve,50));
                if (!editor.root.querySelector('.md-syntax')) throw new Error('Caret lost active markers');
                editor.select(15);
                editor.root.dispatchEvent(new InputEvent('beforeinput',{inputType:'insertText',data:'!',bubbles:true,cancelable:true}));
                if (editor.value !== 'before **bold**! after') throw new Error('Boundary typing changed the wrong source position');
                editor.root.dispatchEvent(new KeyboardEvent('keydown',{key:'a',ctrlKey:true,bubbles:true}));
                editor.root.dispatchEvent(new InputEvent('beforeinput',{inputType:'insertText',data:'replacement',bubbles:true,cancelable:true}));
                if (editor.value !== 'replacement') throw new Error('Ctrl+A left hidden Markdown behind');
                return true;
            "#).await?;
            script(&controller, r#"
                const editor = window.activeTextEditor;
                editor.value = 'Tasks\n- A bullet\n- [ ] Pending\n- [x] Done'; editor.select(editor.value.length);
                return true;
            "#).await?;
            script(&controller, "const root = window.activeTextEditor.root; if (root.querySelectorAll('.md-list-line').length !== 1 || root.querySelectorAll('.md-task-line').length !== 2) throw new Error('Inline lists/tasks failed'); return true;").await?;
            snapshot_after_frame(&controller.window, "milestone3-live").await?;
            script(&controller, r#"
                const editor = window.activeTextEditor;
                editor.value = '**Direct edit** café <script>bad()</script>'; editor.select(editor.value.length);
                editor.root.dispatchEvent(new InputEvent('beforeinput',{inputType:'insertText',data:'!',bubbles:true,cancelable:true}));
                if (!editor.value.endsWith('!')) throw new Error('beforeinput typing failed');
                editor.root.dispatchEvent(new InputEvent('beforeinput',{inputType:'deleteContentBackward',bubbles:true,cancelable:true}));
                return true;
            "#).await?;
            if !matches!(&controller.deck_snapshot().slides[0].elements.last().unwrap().content, Content::Text { text, .. } if text.starts_with("**Direct edit**")) {
                return Err("Live typing has not reached Rust before finishing".into());
            }
            script(&controller, "if (!document.querySelector('.inline-editor strong')) throw new Error('Live Markdown preview missing'); return true;").await?;
            if !controller.workspace.borrow().stage.editing.get() || controller.workspace.borrow().stage.index() != 0 {
                return Err("Text editing did not protect navigation".into());
            }
            if controller.window.lookup_action("save").unwrap().is_enabled() { return Err("Save enabled with an uncommitted direct draft".into()); }
            script(&controller, "document.querySelector('.slide').dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, button:0})); return true;").await?;
            wait(&controller).await?;
            let edited = controller.deck_snapshot();
            if !matches!(&edited.slides[0].elements.last().unwrap().content, Content::Text { text, .. } if text == "**Direct edit** café <script>bad()</script>") {
                return Err("Direct edit was not committed".into());
            }
            script(&controller, "if (!document.querySelector('.element.selected strong')) throw new Error('Missing Markdown preview'); if (document.querySelector('.element.selected script')) throw new Error('Unescaped HTML'); return true;").await?;
            // Stale document messages must not change selection or state.
            script(&controller, "window.webkit.messageHandlers.editor.postMessage(JSON.stringify({session:'stale',kind:'delete'})); return true;").await?;
            if controller.deck_snapshot() != edited { return Err("Stale bridge message mutated the deck".into()); }
            controller.window.lookup_action("undo").unwrap().activate(None);
            wait(&controller).await?;
            if controller.deck_snapshot() != resized { return Err("Undo differs from the pre-edit deck".into()); }
            controller.window.lookup_action("redo").unwrap().activate(None);
            wait(&controller).await?;
            if controller.deck_snapshot() != edited { return Err("Redo differs from the edited deck".into()); }
            if controller.workspace.borrow().root != root || controller.workspace.borrow().cover.is_visible() {
                return Err("Undo/redo rebuilt the workspace or showed the preparation cover".into());
            }
            script(&controller, "if (window.diagnosticDocument !== 'same document') throw new Error('Undo/redo navigated the WebView'); return true;").await?;
            script(&controller, "[...document.querySelectorAll('.element')].at(-1).dispatchEvent(new MouseEvent('dblclick', {bubbles:true})); return true;").await?;
            script(&controller, "window.activeTextEditor.value = 'Cancelled session'; return true;").await?;
            script(&controller, "document.querySelector('.inline-editor').dispatchEvent(new KeyboardEvent('keydown', {key:'Escape',bubbles:true})); return true;").await?;
            wait(&controller).await?;
            if controller.deck_snapshot() != edited { return Err("Cancel did not restore the live-edit baseline".into()); }
            // Add-slide uses a rebuilt native list and the same renderer; undo it.
            let add_slide = controller.workspace.borrow().inspector.add_slide.clone();
            add_slide.emit_clicked();
            wait(&controller).await?;
            if controller.deck_snapshot().slides.len() != edited.slides.len() + 1
                || controller.workspace.borrow().stage.index() != edited.slides.len() {
                return Err("Add slide did not select the appended blank slide".into());
            }
            controller.window.lookup_action("undo").unwrap().activate(None);
            wait(&controller).await?;
            if controller.deck_snapshot() != edited { return Err("Undo slide creation changed other content".into()); }
            if controller.workspace.borrow().root != root || controller.workspace.borrow().cover.is_visible() {
                return Err("Slide history rebuilt the workspace or showed the preparation cover".into());
            }
            // Arrange the diagnostic text in unused space for the review capture.
            { let workspace = controller.workspace.borrow(); workspace.slides.select_row(workspace.slides.row_at_index(0).as_ref()); }
            wait(&controller).await?;
            script(&controller, r#"
                const element = [...document.querySelectorAll('.element')].at(-1);
                element.dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, button:0, pointerId:73, clientX:100, clientY:100}));
                document.querySelector('.slide').dispatchEvent(new PointerEvent('pointerup', {bubbles:true, pointerId:73}));
                return true;
            "#).await?;
            {
                let inspector = controller.workspace.borrow().inspector.clone();
                inspector.color.grab_focus();
                inspector.rect[0].set_text(&format!("{:.5}", (80.0 + 550.0) / 1280.0)); inspector.rect[1].set_text(&format!("{:.5}", (620.0 + 30.0) / 720.0));
                inspector.rect[2].set_text("1100"); inspector.rect[3].set_text("60");
                inspector.font.set_text("24"); inspector.text.grab_focus();
            }
            wait(&controller).await?;
            eprintln!("EDITOR CHECK: add-slide selection, cross-slide undo and preview refresh passed");
            // The same atomic persistence used by native Save, reopened in a fresh process.
            let parent = std::path::Path::new(".cache");
            let mut deck = controller.deck_snapshot();
            deck.title = format!("milestone3-check-{}", lectern::model::new_id());
            let saved = lectern::project::create_named(parent, &deck)?;
            let reopened = lectern::project::load(&saved.location.directory)?;
            if reopened.deck != deck { return Err("Editor save/reopen differs".into()); }
            let checked = std::process::Command::new(std::env::current_exe().map_err(|error| error.to_string())?)
                .arg("--check-project").arg(&saved.location.directory).output().map_err(|error| error.to_string())?;
            if !checked.status.success() { return Err("Fresh-process validation failed".into()); }
            eprintln!("EDITOR CHECK: direct text, literal HTML, stale-message rejection, undo/redo and fresh-process reopen passed; fixture {}", saved.location.directory.display());
            let workspace = controller.workspace.borrow().clone();
            // Full model-to-DOM geometry verification after redo/reload.
            let (sender, receiver) = std::sync::mpsc::channel();
            workspace.stage.verify(move |result| { let _ = sender.send(result); });
            let mut verified = false;
            for _ in 0..100 {
                if let Ok(result) = receiver.try_recv() { result?; verified = true; break; }
                glib::timeout_future(Duration::from_millis(100)).await;
            }
            if !verified { return Err("Geometry verification timed out".into()); }
            snapshot_after_frame(&controller.window, "milestone3").await?;

                if std::env::var_os("LECTERN_VERIFY_EDITOR_ONLY").is_some() { return Ok(()); }
            }
            let parent = std::path::Path::new(".cache");
            // Milestone 4: real native creation/property controls and bundled renderer.
            let add_slide = controller.workspace.borrow().inspector.add_slide.clone(); add_slide.emit_clicked(); wait(&controller).await?;
            let add_equation = controller.workspace.borrow().inspector.add_equation.clone(); add_equation.emit_clicked(); wait(&controller).await?;
            let equation_id = controller.workspace.borrow().stage.selection.borrow().clone();
            controller.workspace.borrow().inspector.alignment.set_selected(0);wait(&controller).await?;
            script(&controller,"const math=document.querySelector('.math-element');if(getComputedStyle(math).textAlign!=='left'||getComputedStyle(math.querySelector('.katex-display > .katex')).textAlign!=='left')throw Error('Equation alignment');return true;").await?;
            controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;

            let macros_button = controller.workspace.borrow().inspector.macros.clone(); macros_button.emit_clicked();
            glib::timeout_future(Duration::from_millis(300)).await;
            let dialog = controller.window.visible_dialog().and_then(|dialog| dialog.downcast::<adw::AlertDialog>().ok()).ok_or("Macro dialog did not open")?;
            let fields = dialog.extra_child().ok_or("Macro fields missing")?;
            let source = find_widget::<gtk::TextView>(&fields).ok_or("Macro editor missing")?;
            let baseline = controller.deck_snapshot();
            source.buffer().set_text("R = broken");
            if dialog.is_response_enabled("apply") || controller.deck_snapshot() != baseline { return Err("Malformed macro draft changed the model or allowed Apply".into()); }
            source.buffer().set_text("\\R = \\mathbb{R}\n\\vect = \\mathbf{#1}");
            if !dialog.is_response_enabled("apply") { return Err("Corrected macro draft did not recover".into()); }
            dialog.emit_by_name::<()>("response", &[&"apply"]); dialog.close(); wait(&controller).await?;
            if *controller.workspace.borrow().stage.selection.borrow() != equation_id {
                return Err("Macro preview refresh lost equation selection".into());
            }
            macros_button.emit_clicked();glib::timeout_future(Duration::from_millis(250)).await;
            let saved_dialog=controller.window.visible_dialog().and_then(|dialog|dialog.downcast::<adw::AlertDialog>().ok()).ok_or("Saved macro dialog missing")?;
            let saved_source=find_widget::<gtk::TextView>(&saved_dialog.extra_child().ok_or("Saved macro fields missing")?).ok_or("Saved macro editor missing")?;
            let buffer=saved_source.buffer();let definitions=buffer.text(&buffer.start_iter(),&buffer.end_iter(),true);
            if !definitions.contains("\\R = \\mathbb{R}") || !definitions.contains("\\vect = \\mathbf{#1}") {return Err("Saved deck macros were not displayed".into());}
            saved_dialog.emit_by_name::<()>("response", &[&"cancel"]);saved_dialog.close();wait(&controller).await?;
            {
                let inspector = controller.workspace.borrow().inspector.clone();
                if !inspector.math_fields.is_visible() || inspector.text_fields.is_visible() { return Err("Equation inspector fields missing".into()); }
                inspector.latex.grab_focus(); inspector.latex.buffer().set_text(r"\vect{x} \in \R^n");
                inspector.caption.grab_focus();
            }
            wait(&controller).await?;
            script(&controller, "if (!document.querySelector('[data-equation] .katex-mathml math') || document.querySelector('.math-error')) throw new Error('Custom macro did not render'); return true;").await?;
            let valid = controller.deck_snapshot();
            {
                let inspector = controller.workspace.borrow().inspector.clone();
                inspector.latex.grab_focus(); inspector.latex.buffer().set_text(""); inspector.caption.grab_focus();
            }
            wait(&controller).await?;
            script(&controller,"if (document.documentElement.dataset.renderState !== 'ready' || document.querySelector('.math-error')) throw new Error('Empty equation blocked editing'); return true;").await?;
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot() != valid { return Err("Undo empty source did not restore equation".into()); }
            {
                let inspector = controller.workspace.borrow().inspector.clone();
                inspector.latex.grab_focus(); inspector.latex.buffer().set_text(r"\frac{"); inspector.caption.grab_focus();
            }
            wait(&controller).await?;
            script(&controller, "if (!/expected/i.test(document.querySelector('.math-error')?.textContent || '') || document.documentElement.dataset.renderState !== 'ready') throw new Error('Bad math blocked editing or lacked useful feedback'); return true;").await?;
            let mut broken = controller.deck_snapshot(); broken.title = format!("milestone4-invalid-{}",lectern::model::new_id());
            let broken_saved = lectern::project::create_named(parent,&broken)?;
            if lectern::project::load(&broken_saved.location.directory)?.deck != broken { return Err("Invalid equation source was lost on reopen".into()); }
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot() != valid { return Err("Undo did not recover valid equation".into()); }
            controller.window.lookup_action("redo").unwrap().activate(None); wait(&controller).await?;
            script(&controller,"if (!document.querySelector('.math-error')) throw new Error('Redo lost invalid equation feedback'); return true;").await?;
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            controller.window.lookup_action("copy-object").unwrap().activate(None);
            controller.window.lookup_action("paste-object").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot().slides.last().unwrap().elements.len() != 2 { return Err("Equation clipboard failed".into()); }
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            let add_text = controller.workspace.borrow().inspector.add.clone(); add_text.emit_clicked(); wait(&controller).await?;
            {
                let inspector = controller.workspace.borrow().inspector.clone();
                inspector.text.grab_focus(); inspector.text.buffer().set_text(r"**Space** $\R^n$ and $\vect{x}$; `literal $code$`");
                inspector.rect[1].grab_focus();
            }
            wait(&controller).await?;
            {
                let inspector = controller.workspace.borrow().inspector.clone();
                inspector.rect[1].set_text(&format!("{:.5}", (410.0 + 80.0) / 720.0)); inspector.color.grab_focus();
            }
            wait(&controller).await?;
            script(&controller, r#"
                const text = document.querySelector('.text-element');
                if (text.querySelectorAll('.inline-math .katex').length !== 2 || text.querySelector('code').textContent !== 'literal $code$') throw new Error('Inline macro rendering/code protection failed');
                text.dispatchEvent(new MouseEvent('dblclick',{bubbles:true,clientX:250,clientY:250}));
                return true;
            "#).await?;
            script(&controller, r#"
                const editor = window.activeTextEditor, source = editor.value, start = source.indexOf('$')+1;
                editor.select(start-1);
                editor.root.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true,cancelable:true}));
                if (!editor.root.textContent.includes(source.slice(start-1,source.indexOf('$',start)+1))) throw new Error('Active math source did not appear');
                editor.select(source.indexOf('$',start)+1);
                editor.root.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowLeft',bubbles:true,cancelable:true}));
                if (!editor.root.textContent.includes(source.slice(start-1,source.indexOf('$',start)+1))) throw new Error('Left arrow skipped inline math');
                editor.select(source.length);
                if (editor.root.querySelectorAll('.math-preview .katex').length !== 2 || editor.root.querySelector('.md-syntax')) throw new Error('Inactive math/Markdown markers did not hide');
                editor.select(start);
                editor.root.dispatchEvent(new InputEvent('beforeinput',{bubbles:true,cancelable:true,inputType:'insertText',data:'x+'}));
                window.finishTextEditing(); return true;
            "#).await?;
            wait(&controller).await?;
            let inline_edited = controller.deck_snapshot();
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot() == inline_edited { return Err("Inline math edit lacked undo".into()); }
            controller.window.lookup_action("redo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot() != inline_edited { return Err("Inline math redo differed".into()); }
            let before_macros = controller.deck_snapshot();
            controller.apply_math_macros("\\R = \\mathbb{C}\n\\vect = \\mathbf{#1}")?; wait(&controller).await?;
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot() != before_macros { return Err("Macro change was not one undo step".into()); }
            let mut deck = controller.deck_snapshot(); deck.title = format!("milestone4-check-{}",lectern::model::new_id());
            let saved = lectern::project::create_named(parent,&deck)?;
            if lectern::project::load(&saved.location.directory)?.deck != deck { return Err("Math save/reopen differed".into()); }
            let checked = std::process::Command::new(std::env::current_exe().map_err(|error| error.to_string())?)
                .arg("--check-project").arg(&saved.location.directory).output().map_err(|error| error.to_string())?;
            if !checked.status.success() { return Err("Math fresh-process validation failed".into()); }
            script(&controller,"if (document.querySelector('.math-error') || document.querySelectorAll('[data-equation] .katex').length !== 3) throw new Error('Recovered math not rendered'); return true;").await?;
            snapshot_after_frame(&controller.window,"milestone4").await?;
            eprintln!("MATH CHECK PASSED: equation insertion/editing, inline active spans, errors/recovery, macros, clipboard, history and save/reopen; valid fixture {}; invalid fixture {}",saved.location.directory.display(),broken_saved.location.directory.display());
            Ok(())
        }.await;
        match result {
            Ok(()) => { failed.set(false); eprintln!("EDITOR CHECK PASSED"); }
            Err(error) => { let _ = snapshot(&controller.window, "milestone3-failure"); eprintln!("EDITOR CHECK FAILED: {error}"); } ,
        }
        controller.finish_diagnostic();
    });
}

/// A 24-slide document tests viewport scrolling independently of editing.
pub fn many_deck() -> lectern::model::Deck {
    let mut deck = lectern::samples::deck();
    let sample = deck.slides[0].clone();
    deck.slides = (0..24).map(|index| {
        let mut slide = sample.clone(); slide.id = lectern::model::new_id(); slide.title = format!("Slide {}", index+1);
        for element in &mut slide.elements { element.id = lectern::model::new_id(); }
        slide
    }).collect();
    deck
}

pub fn run_many(controller: &Rc<crate::project_ui::ProjectWindow>, failed: Rc<Cell<bool>>) {
    use webkit6::prelude::*;
    let controller = controller.clone();
    glib::spawn_future_local(async move {
        let result: Result<(), String> = async {
            for _ in 0..600 {
                glib::timeout_future(Duration::from_millis(100)).await;
                if controller.workspace.borrow().prepared.get() && controller.workspace.borrow().stage.is_ready() { break; }
            }
            glib::timeout_future(Duration::from_millis(300)).await;
            let workspace = controller.workspace.borrow().clone();
            if !workspace.prepared.get() { return Err("Many-slide preview preparation timed out".into()); }
            for pane in &workspace.panes {
                let bounds=pane.compute_bounds(&controller.window).ok_or("Pane bounds missing")?;
                if bounds.y().abs()>2.0 || (bounds.height()-controller.window.height() as f32).abs()>4.0 || pane.top_bar_height()<30 {
                    return Err("Sidebar/header surface does not extend to the top of the window".into());
                }
            }
            let mut heights = Vec::new(); let mut images = HashSet::new();
            for picture in &workspace.previews {
                let frame = picture.parent().ok_or("No thumbnail frame")?;
                if frame.height() < 80 || frame.width() < 120 || picture.paintable().is_none() {
                    return Err(format!("Thumbnail compressed or missing: {}x{}",frame.width(),frame.height()));
                }
                let texture = picture.paintable().unwrap().downcast::<gtk::gdk::Texture>().map_err(|_| "Thumbnail is not a texture")?;
                images.insert(texture.save_to_png_bytes().as_ref().to_vec());
                heights.push(frame.height());
            }
            if images.len() != heights.len() { return Err("Many-slide thumbnails contain duplicate stale captures".into()); }
            if heights.iter().max().unwrap() - heights.iter().min().unwrap() > 2 { return Err(format!("Thumbnail heights differ across rows: {heights:?}")); }
            let scroll = workspace.slides.ancestor(gtk::ScrolledWindow::static_type()).and_then(|widget| widget.downcast::<gtk::ScrolledWindow>().ok()).ok_or("No overview scroller")?;
            let adjustment = scroll.vadjustment();
            if adjustment.upper() <= adjustment.page_size()*2.0 { return Err("Overview does not scroll through its slides".into()); }
            adjustment.set_value(adjustment.upper()-adjustment.page_size());
            glib::timeout_future(Duration::from_millis(200)).await;
            let mode = std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_else(|_| "system".into());
            // Request a web-process snapshot to flush current slide painting even
            // when the compositor throttles this diagnostic's background window.
            let stage_image=workspace.stage.view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|error|error.to_string())?;
            stage_image.save_to_png(format!(".cache/screenshots/milestone3-stage-{mode}.png")).map_err(|error|error.to_string())?;
            workspace.stage.view.queue_draw();controller.window.queue_draw();
            glib::timeout_future(Duration::from_millis(300)).await;
            snapshot_after_frame(&controller.window,&format!("milestone3-many-{mode}")).await?;
            eprintln!("MANY SLIDES CHECK PASSED: {} equal-size thumbnails, height {}, scroll range {}",heights.len(),heights[0],adjustment.upper());
            Ok(())
        }.await;
        match result { Ok(()) => failed.set(false), Err(error) => { let _ = snapshot(&controller.window,"milestone3-many-failure"); eprintln!("MANY SLIDES CHECK FAILED: {error}"); } }
        controller.finish_diagnostic();
    });
}

/// Generated local files only. Exercises real watches, rendering and shared link operations.
pub fn run_figures(controller: &Rc<crate::project_ui::ProjectWindow>, failed: Rc<Cell<bool>>) {
    use webkit6::prelude::*;
    use lectern::model::Content;
    async fn wait(controller: &crate::project_ui::ProjectWindow) -> Result<(),String> {
        for _ in 0..400 {
            glib::timeout_future(Duration::from_millis(100)).await;
            let workspace=controller.workspace.borrow();
            if !controller.is_busy() && !controller.figures_busy() && workspace.prepared.get() && workspace.stage.is_ready() && workspace.inspector.root.is_sensitive() && !workspace.inspector.pending.get() { return Ok(()); }
        }
        Err("Figure editor did not settle.".into())
    }
    async fn script(controller: &crate::project_ui::ProjectWindow, source: &str) -> Result<(),String> {
        let view=controller.workspace.borrow().stage.view.clone();
        view.call_async_javascript_function_future(source,None,None,Some("lectern://app/figure-check")).await.map_err(|error|error.to_string())?;
        glib::timeout_future(Duration::from_millis(150)).await;Ok(())
    }
    async fn eventually(controller:&crate::project_ui::ProjectWindow,source:&str)->Result<(),String>{
        let mut last="Figure update did not arrive".to_string();
        for _ in 0..60 {
            match script(controller,source).await {Ok(())=>return Ok(()),Err(e)=>last=e}
            glib::timeout_future(Duration::from_millis(100)).await;
        }Err(last)
    }
    fn image(color:u32,width:i32,height:i32,kind:&str) -> Result<Vec<u8>,String> {
        let pixbuf=gtk::gdk_pixbuf::Pixbuf::new(gtk::gdk_pixbuf::Colorspace::Rgb,kind=="png",8,width,height).ok_or("Cannot create test image")?;
        pixbuf.fill(color);pixbuf.save_to_bufferv(kind,&[]).map_err(|error|error.to_string())
    }
    fn texture(controller:&crate::project_ui::ProjectWindow,index:usize) -> Result<Vec<u8>,String> {
        controller.workspace.borrow().previews[index].paintable().and_then(|paintable|paintable.downcast::<gtk::gdk::Texture>().ok())
            .map(|texture|texture.save_to_png_bytes().as_ref().to_vec()).ok_or("Figure thumbnail missing".into())
    }
    async fn verify(controller:&crate::project_ui::ProjectWindow) -> Result<(),String> {
        let (sender,receiver)=std::sync::mpsc::channel();
        controller.workspace.borrow().stage.verify(move |result|{let _=sender.send(result);});
        for _ in 0..100 {
            if let Ok(result)=receiver.try_recv() { eprintln!("FIGURES RENDER CHECK: {}",result?);return Ok(()); }
            glib::timeout_future(Duration::from_millis(100)).await;
        }
        Err("Figure geometry/resource verification timed out".into())
    }
    let controller=controller.clone();
    glib::spawn_future_local(async move {
        let result:Result<(),String>=async {
            // Give the initial file reconciliation a chance to start on reopen.
            glib::timeout_future(Duration::from_millis(900)).await;wait(&controller).await?;
            if let Some(source) = std::env::var_os("LECTERN_VERIFY_PORTAL_WATCH") {
                let replacement=std::env::var_os("LECTERN_VERIFY_PORTAL_RELINK").ok_or("Supply a separately granted relink figure")?;
                let add=controller.workspace.borrow().inspector.add_slide.clone();add.emit_clicked();wait(&controller).await?;
                controller.set_figure_path(source.into(),false).await?;wait(&controller).await?;
                let original=controller.deck_snapshot();let object=original.slides.last().and_then(|s|s.elements.last()).ok_or("Portal figure missing")?;
                let id=object.content.asset_ids()[0].to_string();let rect=object.rect;let object_id=object.id.clone();
                let revision=|c:&crate::project_ui::ProjectWindow|c.workspace.borrow().stage.figures.borrow().get(&id).and_then(|v|v.image.as_ref()).map(|i|i.revision.clone());
                for phase in ["in-place","atomic"] {
                    let before=revision(&controller).ok_or("Portal image missing before replacement")?;
                    eprintln!("PORTAL WATCH READY: {phase}");let mut changed=false;
                    for _ in 0..600 {glib::timeout_future(Duration::from_millis(100)).await;if revision(&controller).is_some_and(|r|r!=before){changed=true;break;}}
                    if !changed{return Err(format!("Host {phase} source change did not refresh"));}
                    wait(&controller).await?;
                    if controller.deck_snapshot()!=original{return Err("Source refresh changed deck geometry/content".into());}
                    eprintln!("PORTAL WATCH OBSERVED: {phase}");
                }
                eprintln!("PORTAL WATCH READY: missing");let mut missing=false;
                for _ in 0..600 {glib::timeout_future(Duration::from_millis(100)).await;if revision(&controller).is_none(){missing=true;break;}}
                if !missing{return Err("Host source removal was not detected".into());}wait(&controller).await?;
                if controller.deck_snapshot()!=original{return Err("Missing source edited deck".into());}
                controller.set_figure_path(replacement.into(),true).await?;wait(&controller).await?;
                let mut linked=controller.deck_snapshot();let e=linked.slides.last().and_then(|s|s.elements.last()).ok_or("Relinked object missing")?;
                let relinked_id=e.content.asset_ids()[0];
                let loaded=controller.workspace.borrow().stage.figures.borrow().get(relinked_id).is_some_and(|v|v.image.is_some());
                if e.id!=object_id || e.rect!=rect || !loaded{return Err("Portal relink changed geometry or failed to load".into());}
                snapshot_after_frame(&controller.window,"portal-source-relinked").await?;
                linked.title=format!("Portal watched project {}",lectern::model::new_id());
                let saved=lectern::project::create_named(&crate::verification::directory().map_err(|e|e.to_string())?,&linked)?;
                if lectern::project::load(&saved.location.directory)?.deck!=linked{return Err("Portal watched project reload differs".into());}
                eprintln!("PORTAL WATCH PROJECT: {}",saved.location.directory.display());
                eprintln!("PORTAL WATCH CHECK PASSED: host edits, atomic replacement, missing/relink and stable geometry");
                return Ok(());
            }
            if std::env::var_os("LECTERN_VERIFY_FIGURES_REOPEN").is_some() {
                let last=controller.deck_snapshot().slides.len()-1;
                let list=controller.workspace.borrow().slides.clone();list.select_row(list.row_at_index(last as i32).as_ref());wait(&controller).await?;
                if controller.workspace.borrow().stage.figures.borrow().values().any(|view|view.image.is_none()) { return Err("Reopened figure link did not load".into()); }
                script(&controller,"if (!document.querySelector('img.linked-figure') || [...document.querySelectorAll('img.linked-figure')].some(image=>!image.complete || !image.naturalWidth)) throw new Error('Reopened figures not rendered'); return true;").await?;
                verify(&controller).await?;snapshot_after_frame(&controller.window,"milestone5-reopened").await?;return Ok(());
            }
            let parent=crate::verification::directory().map_err(|error|format!("Figure diagnostic working directory: {error}"))?.join(".cache").join(format!("milestone5-check-{}",lectern::model::new_id()));
            std::fs::create_dir(&parent).map_err(|error|error.to_string())?;
            let source=parent.join("source image.png");std::fs::write(&source,image(0x3584e4ff,80,40,"png")?).map_err(|error|error.to_string())?;
            let jpeg=parent.join("replacement.jpg");std::fs::write(&jpeg,image(0xe5a50aff,40,80,"jpeg")?).map_err(|error|error.to_string())?;
            let svg=parent.join("vector.svg");std::fs::write(&svg,br##"<svg xmlns="http://www.w3.org/2000/svg" width="300" height="180"><script>alert('untrusted')</script><rect width="300" height="180" fill="#f6f5f4"/><circle cx="150" cy="90" r="70" fill="#9141ac"/></svg>"##).map_err(|error|error.to_string())?;
            let add_slide=controller.workspace.borrow().inspector.add_slide.clone();add_slide.emit_clicked();wait(&controller).await?;
            let last=controller.deck_snapshot().slides.len()-1;
            controller.set_figure_path(source.clone(),false).await?;wait(&controller).await?;
            if !controller.workspace.borrow().inspector.figure_fields.is_visible() { return Err("Figure inspector is hidden".into()); }
            let original=controller.deck_snapshot();let original_id=original.slides[last].elements[0].id.clone();let rect=original.slides[last].elements[0].rect;
            script(&controller,"if (document.querySelector('img.linked-figure')?.naturalWidth !== 80) throw new Error('PNG did not render'); return true;").await?;
            controller.window.lookup_action("copy-object").unwrap().activate(None);
            let list=controller.workspace.borrow().slides.clone();list.select_row(list.row_at_index(0).as_ref());wait(&controller).await?;
            controller.window.lookup_action("paste-object").unwrap().activate(None);wait(&controller).await?;
            let before=controller.deck_snapshot();let first_thumb=texture(&controller,0)?;let last_thumb=texture(&controller,last)?;
            let events=controller.figure_event_count();
            // In-place overwrite, then atomic replacement, both with changed aspect ratio.
            std::fs::write(&source,image(0x26a269ff,40,80,"png")?).map_err(|error|error.to_string())?;
            glib::timeout_future(Duration::from_millis(1000)).await;wait(&controller).await?;
            eventually(&controller,"if (document.querySelector('img.linked-figure')?.naturalWidth !== 40) throw new Error('In-place overwrite did not refresh'); return true;").await?;
            let staged=parent.join("atomic.png");std::fs::write(&staged,image(0xc01c28ff,120,40,"png")?).map_err(|error|error.to_string())?;
            std::fs::rename(&staged,&source).map_err(|error|error.to_string())?;
            glib::timeout_future(Duration::from_millis(1000)).await;wait(&controller).await?;
            eventually(&controller,"if (document.querySelector('img.linked-figure')?.naturalWidth !== 120) throw new Error('Atomic replacement did not refresh'); return true;").await?;
            if controller.deck_snapshot()!=before { return Err("Figure refresh changed deck state".into()); }
            if controller.figure_event_count()<=events {
                if lectern::portal::is_document_path(&crate::verification::directory().map_err(|e|e.to_string())?){eprintln!("Portal source refresh verified through periodic reconciliation (no native watch event)");}
                else{return Err("No native watch event arrived".into());}
            }
            if texture(&controller,0)?==first_thumb || texture(&controller,last)?==last_thumb { return Err("An off-slide figure thumbnail stayed stale".into()); }
            let held=parent.join("source-held.png");std::fs::rename(&source,&held).map_err(|error|error.to_string())?;
            glib::timeout_future(Duration::from_millis(1000)).await;wait(&controller).await?;
            eventually(&controller,"if (!document.querySelector('.figure-placeholder')?.textContent.includes('missing')) throw new Error('Missing figure placeholder absent'); return true;").await?;
            if controller.deck_snapshot()!=before { return Err("Missing file changed saved geometry or links".into()); }
            std::fs::write(&source,b"incomplete PNG").map_err(|error|error.to_string())?;
            glib::timeout_future(Duration::from_millis(1000)).await;wait(&controller).await?;
            eventually(&controller,"if (!document.querySelector('.figure-placeholder')?.textContent.includes('decode')) throw new Error('Invalid replacement did not remain recoverable'); return true;").await?;
            std::fs::rename(&held,&source).map_err(|error|error.to_string())?;
            glib::timeout_future(Duration::from_millis(1000)).await;wait(&controller).await?;
            controller.set_figure_path(jpeg,false).await?;wait(&controller).await?;
            let added=controller.deck_snapshot();
            controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
            if controller.deck_snapshot()!=before { return Err("Figure insertion was not one undo step".into()); }
            controller.window.lookup_action("redo").unwrap().activate(None);wait(&controller).await?;
            if controller.deck_snapshot()!=added { return Err("Figure insertion redo differed".into()); }
            // Portrait figure canvas resizing is proportional without Shift.
            script(&controller,r#"
                const element=[...document.querySelectorAll('.element')].at(-1), paper=document.querySelector('.slide');
                const image=element.querySelector('img'), before=element.getBoundingClientRect();
                element.querySelector('.resize-handle').dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,button:0,pointerId:93,clientX:before.right,clientY:before.bottom}));
                paper.dispatchEvent(new PointerEvent('pointermove',{bubbles:true,pointerId:93,clientX:before.right+100,clientY:before.bottom+5}));
                if (Math.abs(parseFloat(element.style.width)/parseFloat(element.style.height)-image.naturalWidth/image.naturalHeight)>0.00001) throw new Error('Figure canvas resize introduced padding');
                paper.dispatchEvent(new PointerEvent('pointerup',{bubbles:true,pointerId:93}));return true;
            "#).await?;wait(&controller).await?;
            controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
            if controller.deck_snapshot()!=added { return Err("Portrait resize undo differed".into()); }
            {
                let inspector=controller.workspace.borrow().inspector.clone();
                inspector.rect[2].grab_focus();inspector.rect[2].set_text("400");inspector.rect[3].set_text("400");inspector.relink.grab_focus();
            }
            wait(&controller).await?;let padded=controller.deck_snapshot();
            let fit=controller.workspace.borrow().inspector.fit_figure.clone();
            if !fit.is_visible() {return Err("Padded figure lacks Fit box recovery".into());}
            fit.emit_clicked();wait(&controller).await?;
            let fitted=controller.deck_snapshot();let fit_rect=fitted.slides[0].elements.last().unwrap().rect;
            if (fit_rect.width/fit_rect.height-0.5).abs()>0.00001 {return Err("Fit box did not tighten portrait bounds".into());}
            controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
            if controller.deck_snapshot()!=padded {return Err("Fit box undo differed".into());}
            controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
            if controller.deck_snapshot()!=added {return Err("Independent inspector geometry undo differed".into());}
            // Relink the original figure to SVG, retaining identity and exact bounds.
            let list=controller.workspace.borrow().slides.clone();list.select_row(list.row_at_index(last as i32).as_ref());wait(&controller).await?;
            let select=format!("const element=document.querySelector('[data-id=\\\"{}\\\"]'); element.dispatchEvent(new PointerEvent('pointerdown',{{bubbles:true,button:0,pointerId:91}})); document.querySelector('.slide').dispatchEvent(new PointerEvent('pointerup',{{bubbles:true,pointerId:91}})); return true;",original_id);
            script(&controller,&select).await?;
            controller.set_figure_path(svg,true).await?;wait(&controller).await?;
            let relinked=controller.deck_snapshot();
            if relinked.slides[last].elements[0].id!=original_id || relinked.slides[last].elements[0].rect!=rect { return Err("Relink changed figure identity or geometry".into()); }
            script(&controller,"if (document.querySelector('img.linked-figure')?.naturalWidth !== 300 || document.querySelector('img.linked-figure').src.includes('.svg')) throw new Error('SVG was not rasterized/rendered'); return true;").await?;
            controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
            controller.window.lookup_action("redo").unwrap().activate(None);wait(&controller).await?;
            if controller.deck_snapshot()!=relinked { return Err("Relink history differed".into()); }
            let bad=parent.join("bad.png");std::fs::write(&bad,b"not an image").map_err(|error|error.to_string())?;
            if controller.set_figure_path(bad,false).await.is_ok() || controller.deck_snapshot()!=relinked { return Err("Invalid figure insertion changed the deck".into()); }
            let pdf=parent.join("portrait.pdf");std::fs::write(&pdf,include_bytes!("../tests/fixtures/figure.pdf")).map_err(|error|error.to_string())?;
            controller.set_figure_path(pdf,false).await?;wait(&controller).await?;
            script(&controller,"if ([...document.querySelectorAll('img.linked-figure')].at(-1).naturalHeight !== 2048) throw new Error('PDF did not render');return true;").await?;
            let before_rejected=controller.deck_snapshot();let multi=parent.join("multipage.pdf");std::fs::write(&multi,include_bytes!("../tests/fixtures/multipage.pdf")).map_err(|error|error.to_string())?;
            let error=controller.set_figure_path(multi,false).await.unwrap_err();
            if !error.contains("2 pages") || controller.deck_snapshot()!=before_rejected {return Err("Multipage PDF was not rejected atomically".into());}
            let mut deck=controller.deck_snapshot();deck.title="Linked figure project".into();
            let saved=lectern::project::create_named(&parent,&deck)?;
            if lectern::project::load(&saved.location.directory)?.deck!=deck { return Err("Figure save/reopen differed".into()); }
            let checked=std::process::Command::new(std::env::current_exe().map_err(|error|error.to_string())?).arg("--check-project").arg(&saved.location.directory).output().map_err(|error|error.to_string())?;
            if !checked.status.success() { return Err("Fresh-process figure validation failed".into()); }
            verify(&controller).await?;snapshot_after_frame(&controller.window,"milestone5").await?;
            eprintln!("FIGURES FIXTURE: {}; native watch events: {}",saved.location.directory.display(),controller.figure_event_count());
            // Every current figure asset remains linked metadata, never persisted PNG/HTML.
            if !deck.slides.iter().flat_map(|slide|&slide.elements).any(|element|matches!(element.content,Content::Figure{..})) { return Err("No saved figures".into()); }
            Ok(())
        }.await;
        match result {
            Ok(())=>{failed.set(false);eprintln!("FIGURES CHECK PASSED");}
            Err(error)=>{let _=snapshot(&controller.window,"milestone5-failure");eprintln!("FIGURES CHECK FAILED: {error}");}
        }
        controller.finish_diagnostic();
    });
}
