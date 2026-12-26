//! The native notes buffer never enters the slide DOM or public exports.
use adw::{gtk, prelude::*};
use lectern::model::{Deck, MAX_NOTES_BYTES, MAX_SLIDE_NOTES_BYTES};
use std::{cell::{Cell, RefCell}, rc::Rc};

#[derive(Clone)]
pub struct Panel {
    pub split: gtk::Paned,
    pub editor: gtk::TextView,
    pub error: gtk::Label,
    syncing: Rc<Cell<bool>>,
    body: gtk::Box,
    heading: gtk::Label,
    slide: Rc<RefCell<String>>,
    pub height: Rc<Cell<i32>>,
}

impl Panel {
    pub fn new(canvas: &gtk::Overlay) -> Self {
        let split = gtk::Paned::new(gtk::Orientation::Vertical);
        split.set_wide_handle(true);
        split.set_vexpand(true);
        canvas.set_height_request(160);
        split.set_start_child(Some(canvas));
        split.set_resize_start_child(true);
        split.set_shrink_start_child(false);
        let body = gtk::Box::new(gtk::Orientation::Vertical, 0);
        body.set_visible(false);
        body.add_css_class("notes-panel");
        let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let heading = gtk::Label::new(None);
        heading.add_css_class("heading");
        heading.set_xalign(0.);
        heading.set_hexpand(true);
        let close = gtk::Button::from_icon_name("pan-down-symbolic");
        close.add_css_class("flat");
        close.set_tooltip_text(Some("Hide presenter notes"));
        close.set_action_name(Some("win.notes"));
        bar.append(&heading);
        bar.append(&close);
        body.append(&bar);
        let editor = gtk::TextView::builder().wrap_mode(gtk::WrapMode::WordChar)
            .left_margin(18).right_margin(18).top_margin(6).bottom_margin(12)
            .accepts_tab(false).build();
        editor.update_property(&[gtk::accessible::Property::Label("Private presenter notes")]);
        editor.buffer().set_enable_undo(false); // One document history for notes and slides.
        let scroll = gtk::ScrolledWindow::builder().child(&editor)
            .hscrollbar_policy(gtk::PolicyType::Never).min_content_height(56).vexpand(true).build();
        body.append(&scroll);
        let error = gtk::Label::new(None);
        error.set_visible(false);
        error.set_wrap(true);
        error.add_css_class("error");
        body.append(&error);
        split.set_end_child(Some(&body));
        split.set_resize_end_child(false);
        split.set_shrink_end_child(false);
        Self { split, editor, error, body, heading, syncing: Default::default(),
            slide: Default::default(), height: Rc::new(Cell::new(184)) }
    }

    pub fn toggle(&self) {
        if self.body.is_visible() {
            self.height.set(self.body.height().max(96));
            self.body.set_visible(false);
            if let Some(canvas) = self.split.start_child().and_then(|w| w.downcast::<gtk::Overlay>().ok())
                .and_then(|o| o.child()) { canvas.grab_focus(); }
        } else {
            self.body.set_visible(true);
            self.split.set_position((self.split.height() - self.height.get() - 6).max(160));
            self.editor.grab_focus();
        }
    }

    pub fn sync(&self, deck: &Deck, index: usize) {
        let Some(slide) = deck.slides.get(index) else { return };
        self.heading.set_label(&format!("Private notes · Slide {}", index + 1));
        let buffer = self.editor.buffer();
        if *self.slide.borrow() == slide.id &&
            buffer.text(&buffer.start_iter(), &buffer.end_iter(), true).as_str() == slide.notes { return; }
        self.syncing.set(true);
        self.slide.replace(slide.id.clone());
        buffer.set_text(&slide.notes);
        buffer.place_cursor(&buffer.start_iter());
        self.error.set_visible(false);
        self.syncing.set(false);
    }

    pub fn connect(&self, deck: Rc<RefCell<Deck>>, edit: impl Fn(String, String) + 'static) {
        let buffer = self.editor.buffer();
        // GTK can delete a selection before delivering the replacement paste.
        // Publish only the completed user action. Roll it back on a size error.
        let active = Rc::new(Cell::new(false));
        let rejected = Rc::new(Cell::new(false));
        let begin = active.clone();
        let reset = rejected.clone();
        buffer.connect_begin_user_action(move |_| {
            begin.set(true);
            reset.set(false);
        });
        let (guard, error) = (self.syncing.clone(), self.error.clone());
        let invalid = rejected.clone();
        let id = self.slide.clone();
        let model = deck.clone();
        buffer.connect_insert_text(move |buffer, _, text| {
            if guard.get() { return; }
            let other: usize = model.borrow().slides.iter()
                .filter(|s| s.id != *id.borrow()).map(|s| s.notes.len()).sum();
            let current = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true).len();
            let message = if current + text.len() > MAX_SLIDE_NOTES_BYTES {
                "Text exceeds the 32 KiB per-slide limit."
            } else if other + current + text.len() > MAX_NOTES_BYTES {
                "Text exceeds the 1 MiB presentation limit."
            } else { return };
            invalid.set(true);
            buffer.stop_signal_emission_by_name("insert-text");
            error.set_label(message);
            error.set_visible(true);
        });
        let (guard, id, error) = (self.syncing.clone(), self.slide.clone(), self.error.clone());
        let publish = Rc::new(move |buffer: &gtk::TextBuffer| {
            error.set_visible(false);
            let slide = id.borrow().clone();
            edit(slide, buffer.text(&buffer.start_iter(), &buffer.end_iter(), true).to_string());
        });
        let pending = active.clone();
        let changed = publish.clone();
        buffer.connect_changed(move |buffer| {
            if !guard.get() && !pending.get() { changed(buffer); }
        });
        let id = self.slide.clone();
        buffer.connect_end_user_action(move |buffer| {
            if rejected.get() {
                if let Some(slide) = deck.borrow().slides.iter().find(|s| s.id == *id.borrow()) {
                    buffer.delete(&mut buffer.start_iter(), &mut buffer.end_iter());
                    buffer.insert_at_cursor(&slide.notes);
                }
            } else {
                publish(buffer);
            }
            active.set(false);
        });
    }
}
