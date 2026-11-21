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
