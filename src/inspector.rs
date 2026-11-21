use adw::{gtk, prelude::*};
use std::{cell::Cell, rc::Rc};
use lectern::model::{Content, Element, Rect};

#[derive(Clone)]
pub struct Inspector {
    pub root: gtk::Box,
    pub pending: Rc<Cell<bool>>,
    pub revision: Rc<Cell<u64>>,
    syncing: Rc<Cell<bool>>,
    pub error: gtk::Label,
    pub label: gtk::Label,
    pub fields: gtk::Box,
    pub rect: [gtk::SpinButton; 4],
    pub text: gtk::TextView,
    pub text_fields: gtk::Box,
    pub font: gtk::SpinButton,
    pub color: gtk::Entry,
    pub color_picker: gtk::ColorDialogButton,
    pub delete: gtk::Button,
    pub add: gtk::Button,
    pub add_slide: gtk::Button,
}
impl Inspector {
    pub fn new() -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
        root.add_css_class("inspector-content");
        let title = gtk::Label::new(Some("Inspector")); title.add_css_class("heading"); root.append(&title);
        let add_slide = gtk::Button::with_label("Add blank slide"); root.append(&add_slide);
        let add = gtk::Button::with_label("Add text object"); root.append(&add);
        let label = gtk::Label::new(Some("Select an object on the slide")); label.set_wrap(true); root.append(&label);
        let fields = gtk::Box::new(gtk::Orientation::Vertical, 8); root.append(&fields);
        let rect = std::array::from_fn(|index| {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let label = gtk::Label::new(Some(["X", "Y", "Width", "Height"][index])); label.set_hexpand(true); label.set_xalign(0.0);
            let input = gtk::SpinButton::with_range(if index < 2 { 0.0 } else { 1.0 }, 16384.0, 1.0);
            input.set_digits(3); input.set_width_chars(8);
            row.append(&label); row.append(&input); fields.append(&row); input
        });
        let text_fields = gtk::Box::new(gtk::Orientation::Vertical, 8); fields.append(&text_fields);
        let text_label = gtk::Label::new(Some("Text")); text_label.set_xalign(0.0); text_fields.append(&text_label);
        let help = gtk::Label::new(None);
        help.set_markup("<b>Bold</b> · <i>Italic</i> · <tt>Code</tt>");
        help.set_tooltip_text(Some("Use **bold**, *italic* or `code` in the text field. Double-click slide text to edit on the canvas."));
        help.set_xalign(0.0); text_fields.append(&help);
        let text = gtk::TextView::new(); text.set_wrap_mode(gtk::WrapMode::WordChar);
        text.set_left_margin(8); text.set_right_margin(8); text.set_top_margin(8); text.set_bottom_margin(8);
        let scroll = gtk::ScrolledWindow::builder().has_frame(true).min_content_height(110).child(&text).build(); text_fields.append(&scroll);
        let font_label = gtk::Label::new(Some("Font size")); font_label.set_xalign(0.0); text_fields.append(&font_label);
        let font = gtk::SpinButton::with_range(4.0, 512.0, 1.0); font.set_digits(1); text_fields.append(&font);
        let color = gtk::Entry::builder().placeholder_text("Color · #223a3c").hexpand(true).build();
        let dialog = gtk::ColorDialog::new(); dialog.set_with_alpha(false);
        let color_picker = gtk::ColorDialogButton::new(Some(dialog));
        color_picker.set_tooltip_text(Some("Choose text color"));
        let color_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        color_row.append(&color_picker); color_row.append(&color); text_fields.append(&color_row);
        let error = gtk::Label::new(None); error.set_wrap(true); error.set_xalign(0.0); error.add_css_class("error"); fields.append(&error);
        let delete = gtk::Button::with_label("Delete object"); fields.append(&delete);
        fields.set_visible(false);
        Self { root, pending: Rc::new(Cell::new(false)), revision: Rc::new(Cell::new(0)), syncing: Rc::new(Cell::new(false)), error, label, fields, rect, text, text_fields, font, color, color_picker, delete, add, add_slide }
    }
    pub fn connect_commits(&self, commit: impl Fn() + 'static) {
        let commit: Rc<dyn Fn()> = Rc::new(commit);
        let notify: Rc<dyn Fn()> = {
            let syncing = self.syncing.clone(); let pending = self.pending.clone();
            Rc::new(move || { if !syncing.get() { pending.set(true); } })
        };
        for spin in self.rect.iter().chain(std::iter::once(&self.font)) {
            let changed = notify.clone(); spin.connect_changed(move |_| changed());
            let changed = notify.clone(); spin.connect_value_changed(move |_| changed());
        }
        let changed = notify.clone(); self.text.buffer().connect_changed(move |_| changed());
        let changed = notify.clone(); self.color.connect_changed(move |_| changed());
        for widget in self.rect.iter().chain(std::iter::once(&self.font)).map(|spin| spin.clone().upcast::<gtk::Widget>())
            .chain([self.color.clone().upcast(), self.text.clone().upcast()]) {
            let focus = gtk::EventControllerFocus::new();
            let commit = commit.clone();
            focus.connect_leave(move |_| commit());
            widget.add_controller(focus);
        }
        for widget in self.rect.iter().chain(std::iter::once(&self.font)).map(|spin| spin.clone().upcast::<gtk::Widget>())
            .chain([self.color.clone().upcast()]) {
            let keys = gtk::EventControllerKey::new(); keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            let commit = commit.clone();
            keys.connect_key_pressed(move |_, key, _, _| {
                if [gtk::gdk::Key::Return, gtk::gdk::Key::KP_Enter].contains(&key) { commit(); return adw::glib::Propagation::Stop; }
                adw::glib::Propagation::Proceed
            });
            widget.add_controller(keys);
        }
        let color = self.color.downgrade(); let syncing = self.syncing.clone(); let choose = commit.clone();
        self.color_picker.connect_rgba_notify(move |picker| {
            if syncing.get() { return; }
            let Some(color) = color.upgrade() else { return; };
            let rgba = picker.rgba();
            color.set_text(&format!("#{:02x}{:02x}{:02x}", (rgba.red()*255.0).round() as u8,
                (rgba.green()*255.0).round() as u8, (rgba.blue()*255.0).round() as u8));
            choose();
        });
        let picker = self.color_picker.downgrade(); let syncing = self.syncing.clone();
        self.color.connect_changed(move |color| {
            let Some(picker) = picker.upgrade() else { return; };
            if !lectern::model::valid_color(&color.text()) { return; }
            if let Ok(rgba) = gtk::gdk::RGBA::parse(color.text()) {
                let old = syncing.replace(true); picker.set_rgba(&rgba); syncing.set(old);
            }
        });
        let keys = gtk::EventControllerKey::new(); keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let buffer = self.text.buffer();
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            if !modifiers.contains(gtk::gdk::ModifierType::CONTROL_MASK) { return adw::glib::Propagation::Proceed; }
            let marker = if key == gtk::gdk::Key::b { "**" } else if key == gtk::gdk::Key::i { "*" } else { return adw::glib::Propagation::Proceed; };
            let source = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true);
            let (start, end) = buffer.selection_bounds().map(|(a,b)| (a.offset(), b.offset()))
                .unwrap_or((buffer.cursor_position(), buffer.cursor_position()));
            let (text, a, b) = lectern::editor::toggle_format(&source, start as usize, end as usize, marker);
            buffer.begin_user_action();
            let mut first = buffer.start_iter(); let mut last = buffer.end_iter();
            buffer.delete(&mut first, &mut last); buffer.insert(&mut first, &text);
            buffer.select_range(&buffer.iter_at_offset(a as i32), &buffer.iter_at_offset(b as i32)); buffer.end_user_action();
            adw::glib::Propagation::Stop
        });
        self.text.add_controller(keys);
    }
    pub fn show(&self, element: Option<&Element>) {
        self.syncing.set(true);
        self.pending.set(false);
        self.revision.set(self.revision.get().wrapping_add(1));
        self.error.set_label("");
        self.populate(element);
        self.syncing.set(false);
    }
    fn populate(&self, element: Option<&Element>) {
        self.fields.set_visible(element.is_some());
        let Some(element) = element else { self.label.set_label("Select an object on the slide"); return; };
        self.label.set_label(match element.content { Content::Text { .. } => "Text object", Content::Math { .. } => "Equation", Content::Diagram { .. } => "Diagram", Content::Figure { .. } => "Figure" });
        let r = element.rect;
        for (input, value) in self.rect.iter().zip([r.x, r.y, r.width, r.height]) { input.set_value(value); }
        self.text_fields.set_visible(matches!(element.content, Content::Text { .. }));
        if let Content::Text { text, style } = &element.content {
            self.text.buffer().set_text(text); self.font.set_value(style.font_size); self.color.set_text(&style.color);
            if let Ok(rgba) = gtk::gdk::RGBA::parse(&style.color) { self.color_picker.set_rgba(&rgba); }
        }
    }
    pub fn update(&self, element: &mut Element) {
        let syncing = self.syncing.replace(true);
        for spin in self.rect.iter().chain(std::iter::once(&self.font)) { spin.update(); }
        self.syncing.set(syncing);
        element.rect = Rect { x: self.rect[0].value(), y: self.rect[1].value(), width: self.rect[2].value(), height: self.rect[3].value() };
        if let Content::Text { text, style } = &mut element.content {
            let buffer = self.text.buffer(); *text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true).to_string();
            style.font_size = self.font.value(); style.color = self.color.text().to_string();
        }
    }
}
