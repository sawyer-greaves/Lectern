use adw::{gtk, prelude::*};
use lectern::model::{Content, Element, Rect};

#[derive(Clone)]
pub struct Inspector {
    pub root: gtk::Box,
    pub label: gtk::Label,
    pub fields: gtk::Box,
    pub rect: [gtk::SpinButton; 4],
    pub text: gtk::TextView,
    pub text_fields: gtk::Box,
    pub font: gtk::SpinButton,
    pub color: gtk::Entry,
    pub apply: gtk::Button,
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
        let help = gtk::Label::new(Some("Text source · **bold**, *italic*, `code`\nDouble-click text on the slide to edit there."));
        help.set_wrap(true); help.set_xalign(0.0); text_fields.append(&help);
        let text = gtk::TextView::new(); text.set_wrap_mode(gtk::WrapMode::WordChar);
        let scroll = gtk::ScrolledWindow::builder().min_content_height(140).child(&text).build(); text_fields.append(&scroll);
        let font_label = gtk::Label::new(Some("Font size")); font_label.set_xalign(0.0); text_fields.append(&font_label);
        let font = gtk::SpinButton::with_range(4.0, 512.0, 1.0); font.set_digits(1); text_fields.append(&font);
        let color = gtk::Entry::builder().placeholder_text("Color · #223a3c").build(); text_fields.append(&color);
        let apply = gtk::Button::with_label("Apply properties"); fields.append(&apply);
        let delete = gtk::Button::with_label("Delete object"); fields.append(&delete);
        fields.set_visible(false);
        Self { root, label, fields, rect, text, text_fields, font, color, apply, delete, add, add_slide }
    }
    pub fn show(&self, element: Option<&Element>) {
        self.fields.set_visible(element.is_some());
        let Some(element) = element else { self.label.set_label("Select an object on the slide"); return; };
        self.label.set_label(match element.content { Content::Text { .. } => "Text object", Content::Math { .. } => "Equation", Content::Diagram { .. } => "Diagram", Content::Figure { .. } => "Figure" });
        let r = element.rect;
        for (input, value) in self.rect.iter().zip([r.x, r.y, r.width, r.height]) { input.set_value(value); }
        self.text_fields.set_visible(matches!(element.content, Content::Text { .. }));
        if let Content::Text { text, style } = &element.content {
            self.text.buffer().set_text(text); self.font.set_value(style.font_size); self.color.set_text(&style.color);
        }
    }
    pub fn update(&self, element: &mut Element) {
        element.rect = Rect { x: self.rect[0].value(), y: self.rect[1].value(), width: self.rect[2].value(), height: self.rect[3].value() };
        if let Content::Text { text, style } = &mut element.content {
            let buffer = self.text.buffer(); *text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true).to_string();
            style.font_size = self.font.value(); style.color = self.color.text().to_string();
        }
    }
}
