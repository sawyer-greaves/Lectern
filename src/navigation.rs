use std::{cell::Cell, rc::Rc};
use adw::{gdk, glib, gtk, prelude::*};

fn target(key: gdk::Key, modifiers: gdk::ModifierType, current: usize, count: usize) -> Option<usize> {
    let modified = gdk::ModifierType::SHIFT_MASK | gdk::ModifierType::CONTROL_MASK
        | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK | gdk::ModifierType::META_MASK;
    if current >= count || modifiers.intersects(modified) { return None; }
    match key {
        gdk::Key::Right | gdk::Key::Down | gdk::Key::Page_Down => Some((current + 1).min(count - 1)),
        gdk::Key::Left | gdk::Key::Up | gdk::Key::Page_Up => Some(current.saturating_sub(1)),
        gdk::Key::Home => Some(0),
        gdk::Key::End => Some(count - 1),
        _ => None,
    }
}

/// Reveal the selected paper with the smallest scroll; never transfer keyboard focus.
fn reveal_selected(slides:&gtk::ListBox) {
    let Some(row)=slides.selected_row() else{return;};
    let Some(scroll)=slides.ancestor(gtk::ScrolledWindow::static_type()).and_then(|w|w.downcast::<gtk::ScrolledWindow>().ok()) else{return;};
    let Some(bounds)=row.compute_bounds(slides) else{return;};
    scroll.vadjustment().clamp_page(bounds.y() as f64,(bounds.y()+bounds.height()) as f64);
}
pub fn select_index(slides:&gtk::ListBox,index:usize) {
    slides.select_row(slides.row_at_index(index as i32).as_ref());
    reveal_selected(slides);
    // A structural edit can select a row before GTK allocates its final height.
    let weak=slides.downgrade();
    glib::idle_add_local_once(move||{if let Some(slides)=weak.upgrade(){reveal_selected(&slides);}});
}

pub fn select(slides: &gtk::ListBox, key: gdk::Key, modifiers: gdk::ModifierType, count: usize) -> glib::Propagation {
    let Some(current) = slides.selected_row().and_then(|row| usize::try_from(row.index()).ok()) else {
        return glib::Propagation::Proceed;
    };
    let Some(next) = target(key, modifiers, current, count) else { return glib::Propagation::Proceed; };
    select_index(slides,next);
    glib::Propagation::Stop
}

pub fn install(window: &adw::ApplicationWindow, slides: &gtk::ListBox, prepared: Rc<Cell<bool>>, count: usize, stage: crate::stage::Stage) -> gtk::EventControllerKey {
    let keys = gtk::EventControllerKey::new();
    keys.set_name(Some("lectern-editor-navigation"));
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let slides = slides.clone();
    let weak = window.downgrade();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        if !prepared.get() || stage.previewing.get() || stage.editing.get() { return glib::Propagation::Proceed; }
        let Some(window) = weak.upgrade() else { return glib::Propagation::Proceed; };
        if gtk::prelude::RootExt::focus(&window).is_some_and(|widget|
            widget.is::<gtk::Editable>() || widget.is::<gtk::TextView>() || widget.is::<webkit6::WebView>()) {
            return glib::Propagation::Proceed;
        }
        let selected = stage.selection.borrow().is_some();
        let modified = gdk::ModifierType::SHIFT_MASK | gdk::ModifierType::CONTROL_MASK
            | gdk::ModifierType::ALT_MASK | gdk::ModifierType::SUPER_MASK | gdk::ModifierType::META_MASK;
        if !modifiers.intersects(modified) && selected {
            use lectern::editor::NudgeDirection::*;
            let direction = match key {gdk::Key::Left=>Some(Left),gdk::Key::Right=>Some(Right),gdk::Key::Up=>Some(Up),gdk::Key::Down=>Some(Down),_=>None};
            if let Some(direction)=direction {stage.nudge_selection(direction);return glib::Propagation::Stop;}
        }
        select(&slides, key, modifiers, count)
    });
    window.add_controller(keys.clone());
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrows_and_page_keys_move_one_slide_without_wrapping() {
        for key in [gdk::Key::Right, gdk::Key::Down, gdk::Key::Page_Down] {
            assert_eq!(target(key, gdk::ModifierType::empty(), 0, 3), Some(1));
            assert_eq!(target(key, gdk::ModifierType::empty(), 2, 3), Some(2));
        }
        for key in [gdk::Key::Left, gdk::Key::Up, gdk::Key::Page_Up] {
            assert_eq!(target(key, gdk::ModifierType::empty(), 2, 3), Some(1));
            assert_eq!(target(key, gdk::ModifierType::empty(), 0, 3), Some(0));
        }
    }
    #[test]
    fn home_end_and_invalid_selection_are_handled() {
        assert_eq!(target(gdk::Key::Home, gdk::ModifierType::empty(), 2, 3), Some(0));
        assert_eq!(target(gdk::Key::End, gdk::ModifierType::empty(), 0, 3), Some(2));
        assert_eq!(target(gdk::Key::Right, gdk::ModifierType::empty(), 0, 0), None);
    }
    #[test]
    fn modified_and_unrelated_keys_remain_available_to_other_controls() {
        assert_eq!(target(gdk::Key::Right, gdk::ModifierType::CONTROL_MASK, 0, 3), None);
        assert_eq!(target(gdk::Key::Left, gdk::ModifierType::SHIFT_MASK, 1, 3), None);
        assert_eq!(target(gdk::Key::a, gdk::ModifierType::empty(), 0, 3), None);
    }
}
