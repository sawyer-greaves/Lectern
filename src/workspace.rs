use adw::{gtk, prelude::*};
use std::{cell::{Cell, RefCell}, rc::Rc};
use crate::stage::Stage;
use lectern::model::Deck;

#[derive(Clone)]
pub struct Workspace {
    pub root: gtk::Paned,
    pub inner: gtk::Paned,
    pub slides: gtk::ListBox,
    pub stage: Stage,
    pub previews: Vec<gtk::Picture>,
    pub prepared: Rc<Cell<bool>>,
}

fn heading(title: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(title));
    label.set_xalign(0.0);
    label.add_css_class("panel-heading");
    label
}

fn slide_list(deck: &Deck) -> (gtk::Box, gtk::ListBox, Vec<gtk::Picture>) {
    let panel = gtk::Box::new(gtk::Orientation::Vertical, 0);
    panel.add_css_class("slides-panel");
    panel.set_size_request(190, -1);
    panel.append(&heading("Slides"));
    let list = gtk::ListBox::new();
    list.add_css_class("slide-list");
    list.set_selection_mode(gtk::SelectionMode::Single);
    let mut pictures = Vec::new();
    for (index, slide) in deck.slides.iter().enumerate() {
        let picture = gtk::Picture::new();
        picture.set_can_shrink(true);
        picture.set_content_fit(gtk::ContentFit::Contain);
        let aspect = gtk::AspectFrame::new(0.5, 0.5, 16.0 / 9.0, false);
        aspect.add_css_class("slide-thumbnail");
        aspect.set_overflow(gtk::Overflow::Hidden);
        aspect.set_child(Some(&picture));
        pictures.push(picture);
        let caption = gtk::Label::new(Some(&slide.title));
        caption.set_xalign(0.0);
        caption.set_ellipsize(gtk::pango::EllipsizeMode::End);
        caption.add_css_class("slide-caption");
        let preview = gtk::Box::new(gtk::Orientation::Vertical, 0);
        preview.set_hexpand(true);
        preview.append(&aspect);
        preview.append(&caption);
        let number = gtk::Label::new(Some(&format!("{:02}", index + 1)));
        number.set_valign(gtk::Align::Start);
        number.add_css_class("dim-label");
        number.add_css_class("slide-number");
        let row_content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        row_content.append(&number);
        row_content.append(&preview);
        let row = gtk::ListBoxRow::new();
        row.set_child(Some(&row_content));
        row.set_tooltip_text(Some(&slide.title));
        list.append(&row);
    }
    let scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true).child(&list).build();
    panel.append(&scroll);
    (panel, list, pictures)
}

fn inspector(deck: &Deck) -> (gtk::Box, gtk::Label) {
    let panel = gtk::Box::new(gtk::Orientation::Vertical, 0);
    panel.add_css_class("inspector-panel");
    panel.set_size_request(232, -1);
    panel.append(&heading("Inspector"));
    let body = gtk::Box::new(gtk::Orientation::Vertical, 20);
    body.add_css_class("inspector-content");
    let group = adw::PreferencesGroup::new();
    group.set_title("Slide");
    let title = gtk::Label::new(Some(&deck.slides[0].title));
    title.set_wrap(true);
    title.set_xalign(0.0);
    title.add_css_class("heading");
    body.append(&title);
    let format = adw::ActionRow::builder().title("Format").subtitle("Widescreen · 16:9").build();
    group.add(&format);
    let size = adw::ActionRow::builder().title("Dimensions").subtitle(format!("{} × {}", deck.dimensions.width, deck.dimensions.height)).build();
    group.add(&size);
    body.append(&group);
    let placeholder = gtk::Box::new(gtk::Orientation::Vertical, 10);
    placeholder.add_css_class("inspector-placeholder");
    placeholder.append(&gtk::Image::from_icon_name("edit-select-all-symbolic"));
    let empty = gtk::Label::new(Some("No object selected"));
    empty.add_css_class("heading");
    placeholder.append(&empty);
    let detail = gtk::Label::new(Some("Object properties will appear here."));
    detail.set_wrap(true);
    detail.set_justify(gtk::Justification::Center);
    detail.add_css_class("dim-label");
    placeholder.append(&detail);
    body.append(&placeholder);
    let scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true).child(&body).build();
    panel.append(&scroll);
    (panel, title)
}

impl Workspace {
    pub fn new(deck: Rc<RefCell<Deck>>) -> Self { Self::with_stage(deck, None) }

    pub fn with_stage(deck: Rc<RefCell<Deck>>, existing: Option<Stage>) -> Self {
        let (left, slides, previews) = slide_list(&deck.borrow());
        let (right, inspected_title) = inspector(&deck.borrow());
        let status = existing.as_ref().map(Stage::status).unwrap_or_else(|| gtk::Label::new(Some("Loading slide…")));
        if let Some(parent) = status.parent().and_then(|parent| parent.downcast::<gtk::Box>().ok()) {
            parent.remove(&status);
        }
        status.add_css_class("dim-label");
        let counter = gtk::Label::new(Some(&format!("Slide 1 of {}", deck.borrow().slides.len())));
        let shape = gtk::Label::new(Some("16:9"));
        shape.set_hexpand(true);
        shape.set_halign(gtk::Align::End);
        shape.add_css_class("dim-label");
        let status_bar = gtk::Box::new(gtk::Orientation::Horizontal, 18);
        status_bar.add_css_class("stage-status");
        status_bar.append(&counter);
        status_bar.append(&status);
        status_bar.append(&shape);
        let stage = existing.unwrap_or_else(|| Stage::new(&status, deck.clone()));
        let center = gtk::Box::new(gtk::Orientation::Vertical, 0);
        center.add_css_class("stage-area");
        center.set_size_request(320, 280);
        let canvas = gtk::Overlay::new();
        canvas.set_child(Some(&stage.view));
        canvas.set_vexpand(true);
        let spinner = gtk::Spinner::new();
        spinner.set_spinning(true);
        spinner.set_size_request(32, 32);
        let cover = adw::StatusPage::builder().title("Preparing slides…").child(&spinner).build();
        cover.add_css_class("stage-area");
        canvas.add_overlay(&cover);
        center.append(&canvas);
        center.append(&status_bar);
        let inner = gtk::Paned::new(gtk::Orientation::Horizontal);
        inner.set_wide_handle(true);
        inner.set_start_child(Some(&center));
        inner.set_end_child(Some(&right));
        inner.set_resize_start_child(true);
        inner.set_resize_end_child(false);
        inner.set_shrink_start_child(false);
        inner.set_shrink_end_child(false);
        inner.set_position(744);
        let root = gtk::Paned::new(gtk::Orientation::Horizontal);
        root.set_wide_handle(true);
        root.set_start_child(Some(&left));
        root.set_end_child(Some(&inner));
        root.set_resize_start_child(false);
        root.set_resize_end_child(true);
        root.set_shrink_start_child(false);
        root.set_shrink_end_child(false);
        root.set_position(244);
        let selected_stage = stage.clone();
        slides.connect_row_selected(move |_, row| {
            let Some(index) = row.and_then(|row| usize::try_from(row.index()).ok()) else { return; };
            let data = deck.borrow();
            let Some(slide) = data.slides.get(index) else { return; };
            if selected_stage.show(index) {
                counter.set_label(&format!("Slide {} of {}", index + 1, data.slides.len()));
                inspected_title.set_label(&slide.title);
            }
        });
        slides.select_row(slides.row_at_index(0).as_ref());
        let prepared = Rc::new(Cell::new(false));
        crate::thumbnails::prepare(&stage, previews.clone(), &slides, &cover, prepared.clone());
        Self { root, inner, slides, stage, previews, prepared }
    }
}
