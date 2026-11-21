//! Opt-in integration check. Captures this app's widget tree, never the desktop.
use std::{cell::Cell, collections::HashSet, rc::Rc, time::Duration};
use adw::{glib, gtk, prelude::*};
use crate::workspace::Workspace;

fn snapshot(window: &adw::ApplicationWindow, filename: &str) -> Result<(), String> {
    std::fs::create_dir_all(".cache/screenshots").map_err(|error| error.to_string())?;
    let paintable = gtk::WidgetPaintable::new(Some(window));
    let image = gtk::Snapshot::new();
    paintable.snapshot(&image, window.width() as f64, window.height() as f64);
    let node = image.to_node().ok_or("The window has no rendered content")?;
    let renderer = window.renderer().ok_or("The window has no renderer")?;
    renderer.render_texture(&node, None)
        .save_to_png(format!(".cache/screenshots/{filename}.png"))
        .map_err(|error| error.to_string())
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
                    crate::navigation::select(&slides, gtk::gdk::Key::Right,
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
    async fn wait(controller: &crate::project_ui::ProjectWindow) -> Result<(), String> {
        for _ in 0..300 {
            glib::timeout_future(Duration::from_millis(100)).await;
            let workspace = controller.workspace.borrow();
            if workspace.prepared.get() && workspace.stage.is_ready() && !workspace.inspector.pending.get() { return Ok(()); }
        }
        Err("Editor did not become ready.".into())
    }
    async fn script(controller: &crate::project_ui::ProjectWindow, source: &str) -> Result<(), String> {
        let view = controller.workspace.borrow().stage.view.clone();
        view.call_async_javascript_function_future(source, None, None, Some("lectern://app/editor-check"))
            .await.map_err(|error| error.to_string())?;
        // Let ordered bridge messages reach the GTK main loop before inspecting state.
        glib::timeout_future(Duration::from_millis(200)).await;
        Ok(())
    }
    let controller = controller.clone();
    glib::spawn_future_local(async move {
        let result: Result<(), String> = async {
            wait(&controller).await?;
            if controller.workspace.borrow().previews.iter().any(|picture| picture.paintable().is_none()) {
                return Err("An initial slide thumbnail is missing".into());
            }
            let original = controller.deck_snapshot();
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
            let created = controller.deck_snapshot();
            created.slides[0].elements.last().ok_or("No added object")?;
            if created.slides[0].elements.len() != original.slides[0].elements.len() + 1 { return Err("Add did not update the deck".into()); }
            eprintln!("EDITOR CHECK: native Add created a validated text object");
            {
                let inspector = controller.workspace.borrow().inspector.clone();
                inspector.font.grab_focus();
                inspector.font.set_text("3");
                glib::timeout_future(Duration::from_millis(600)).await;
                if controller.deck_snapshot() != created { return Err("A partially typed property committed before focus loss".into()); }
                inspector.text.buffer().set_text("**Milestone 3**\n*Visual editing* and `code`");
                inspector.rect[0].set_value(91.125); inspector.rect[1].set_value(210.5);
                inspector.font.set_text("30.0"); inspector.color.set_text("#205040");
                inspector.text.grab_focus();
            }
            wait(&controller).await?;
            let inspected = controller.deck_snapshot();
            let object = inspected.slides[0].elements.last().unwrap();
            if object.rect.x != 91.125 || !matches!(&object.content, Content::Text { text, style } if text.starts_with("**Milestone 3**") && style.font_size == 30.0 && style.color == "#205040") {
                return Err("Inspector properties differ from the model".into());
            }
            script(&controller, r#"
                const paper = document.querySelector('.slide');
                paper.dispatchEvent(new PointerEvent('pointerdown', {bubbles:true, button:0, pointerId:69}));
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
            script(&controller, "const input = document.querySelector('.direct-editor textarea'); if (!input || document.activeElement !== input || !document.hasFocus()) throw new Error(`Canvas focus: textarea=${!!input}, active=${document.activeElement.tagName}, documentFocus=${document.hasFocus()}`); window.trustedInput = false; input.addEventListener('input', event => { window.trustedInput ||= event.isTrusted; }); return true;").await?;
            if gtk::prelude::RootExt::focus(&controller.window).as_ref() != Some(controller.workspace.borrow().stage.view.upcast_ref::<gtk::Widget>()) {
                return Err("Native keyboard focus is outside the WebView".into());
            }
            if std::env::var_os("LECTERN_VERIFY_KEYBOARD").is_some() {
                let pid = std::process::id().to_string();
                let outcome = adw::gio::spawn_blocking(move || std::process::Command::new("python3")
                    .args(["dev/test-editor-input.py", &pid, "type"]).output())
                    .await.map_err(|_| "Input helper stopped")?.map_err(|error| error.to_string())?;
                if !outcome.status.success() { return Err(format!("Keyboard helper failed: {}", String::from_utf8_lossy(&outcome.stderr))); }
                script(&controller, "if (!window.trustedInput || document.querySelector('.direct-editor textarea').value !== 'typed by keyboard') throw new Error('Trusted keyboard input did not reach the textarea'); return true;").await?;
                eprintln!("EDITOR CHECK: real X11 double-click and trusted keyboard input reached the canvas textarea");
            }
            script(&controller, r#"
                const input = document.querySelector('.direct-editor textarea'); input.value = 'Heading'; input.setSelectionRange(0,7);
                input.dispatchEvent(new KeyboardEvent('keydown', {key:'b',ctrlKey:true,bubbles:true}));
                if (input.value !== '**Heading**') throw new Error('Ctrl+B failed');
                input.dispatchEvent(new KeyboardEvent('keydown', {key:'i',ctrlKey:true,bubbles:true}));
                if (input.value !== '***Heading***') throw new Error('Ctrl+I failed');
                return true;
            "#).await?;
            script(&controller, "if (!document.querySelector('.live-preview strong em')) throw new Error('Combined live formatting failed'); return true;").await?;
            script(&controller, r#"
                const input = document.querySelector('.direct-editor textarea');
                input.value = 'Tasks\n- A bullet\n- [ ] Pending\n- [x] Done';
                input.dispatchEvent(new InputEvent('input', {bubbles:true})); return true;
            "#).await?;
            script(&controller, "if (document.querySelectorAll('.live-preview li').length !== 3 || document.querySelectorAll('.live-preview [role=checkbox]').length !== 2) throw new Error('Live lists/tasks failed'); return true;").await?;
            snapshot(&controller.window, "milestone3-live")?;
            script(&controller, r#"
                const input = document.querySelector('.direct-editor textarea');
                input.value = '**Direct edit** café <script>bad()</script>';
                input.dispatchEvent(new InputEvent('input', {bubbles:true}));
                input.dispatchEvent(new KeyboardEvent('keydown', {key:'ArrowRight', bubbles:true}));
                return true;
            "#).await?;
            if !matches!(&controller.deck_snapshot().slides[0].elements.last().unwrap().content, Content::Text { text, .. } if text.starts_with("**Direct edit**")) {
                return Err("Live typing has not reached Rust before finishing".into());
            }
            script(&controller, "if (!document.querySelector('.live-preview strong')) throw new Error('Live Markdown preview missing'); return true;").await?;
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
            script(&controller, "const input = document.querySelector('.direct-editor textarea'); input.value = 'Cancelled session'; input.dispatchEvent(new InputEvent('input', {bubbles:true})); return true;").await?;
            script(&controller, "document.querySelector('.direct-editor textarea').dispatchEvent(new KeyboardEvent('keydown', {key:'Escape',bubbles:true})); return true;").await?;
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
                inspector.rect[0].set_value(80.0); inspector.rect[1].set_value(620.0);
                inspector.rect[2].set_value(1100.0); inspector.rect[3].set_value(60.0);
                inspector.font.set_value(24.0); inspector.text.grab_focus();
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
            snapshot(&controller.window, "milestone3")?;
            Ok(())
        }.await;
        match result {
            Ok(()) => { failed.set(false); eprintln!("EDITOR CHECK PASSED"); }
            Err(error) => { let _ = snapshot(&controller.window, "milestone3-failure"); eprintln!("EDITOR CHECK FAILED: {error}"); } ,
        }
        controller.finish_diagnostic();
    });
}
