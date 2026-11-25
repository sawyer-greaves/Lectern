//! Cache real slide images using the existing stage; no extra web processes.
use std::{cell::Cell, rc::Rc, time::Duration};
use adw::{glib, gtk, prelude::*};
use crate::stage::Stage;

pub fn prepare(stage: &Stage, pictures: Vec<gtk::Picture>, list: &gtk::ListBox,
    cover: &impl IsA<gtk::Widget>, complete: Rc<Cell<bool>>) {
    let stage = stage.clone();
    let epoch = stage.epoch();
    let list = list.clone();
    let cover = cover.as_ref().clone();
    complete.set(false);
    let next = Rc::new(Cell::new(0));
    let busy = Rc::new(Cell::new(false));
    let retries = Rc::new(Cell::new(0));
    let mut ticks = 0;
    list.set_sensitive(false);
    glib::timeout_add_local(Duration::from_millis(100), move || {
        if stage.epoch() != epoch || stage.view.root().is_none() { return glib::ControlFlow::Break; }
        ticks += 1;
        if ticks > 300 + pictures.len() * 30 {
            eprintln!("Slide preview preparation timed out (slide={}, next={}, capture_busy={}, ready={}, failed={})",stage.index(),next.get(),busy.get(),stage.is_ready(),stage.has_failed());
            complete.set(true);
            cover.set_visible(false);
            list.set_sensitive(true);
            stage.show(0);
            return glib::ControlFlow::Break;
        }
        if busy.get() { return glib::ControlFlow::Continue; }
        let index = next.get();
        if index == pictures.len() {
            complete.set(true);
            cover.set_visible(false);
            list.set_sensitive(true);
            return glib::ControlFlow::Break;
        }
        if stage.index() != index { stage.show(index); return glib::ControlFlow::Continue; }
        if stage.has_failed() {
            eprintln!("Slide {} could not be previewed", index + 1);
            next.set(index + 1);
            stage.show(if index + 1 < pictures.len() { index + 1 } else { 0 });
            return glib::ControlFlow::Continue;
        }
        if !stage.is_ready() { return glib::ControlFlow::Continue; }
        busy.set(true);
        let capture = stage.clone();
        let picture = pictures[index].clone();
        let next = next.clone();
        let busy = busy.clone();
        let retries = retries.clone();
        let count = pictures.len();
        let list = list.clone();
        stage.verify(move |ready| {
            glib::spawn_future_local(async move {
            if capture.epoch() != epoch { return; }
            let result = match ready { Ok(_) => capture.thumbnail_async().await, Err(error) => Err(error) };
            if capture.epoch() != epoch { return; }
            match result {
                Ok(texture) => picture.set_paintable(Some(&texture)),
                Err(_) if retries.get() < 10 => {
                    retries.set(retries.get() + 1);
                    busy.set(false);
                    capture.view.queue_draw();
                    return;
                }
                Err(error) => eprintln!("Slide {} preview failed after retries: {error}", index + 1),
            }
            retries.set(0);
            next.set(index + 1);
            busy.set(false);
            capture.show(if index + 1 < count { index + 1 } else { list.selected_row().map_or(0, |row| row.index().max(0) as usize) });
            });
        });
        glib::ControlFlow::Continue
    });
}
