use adw::{gtk, prelude::*};
use std::{cell::{Cell, RefCell}, rc::Rc};
use crate::stage::Stage;
use lectern::model::Deck;

#[derive(Clone)]
pub struct Workspace {
    slide_controls: crate::slide_controls::Controls,
    pub root: gtk::Paned,
    pub panes: [adw::ToolbarView; 3],
    pub inner: gtk::Paned,
    pub slides: gtk::ListBox,
    pub stage: Stage,
    pub previews: Vec<gtk::Picture>,
    pub inspector: crate::inspector::Inspector,
    pub prepared: Rc<Cell<bool>>,
    pub cover: adw::StatusPage,
    pub counter: gtk::Label,
    pub move_up: gtk::Button,
    pub move_down: gtk::Button,
    pub frozen: gtk::Box,
    pub frozen_picture: gtk::Picture,
}

fn heading(title: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(title));
    label.set_xalign(0.0);
    label.add_css_class("panel-heading");
    label
}

fn slide_list(deck: &Deck) -> (gtk::Box, gtk::ListBox, Vec<gtk::Picture>, gtk::Button, gtk::Button, crate::slide_controls::Controls) {
    let panel = gtk::Box::new(gtk::Orientation::Vertical, 0);
    panel.add_css_class("slides-panel");
    panel.set_size_request(190, -1);
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    header.add_css_class("slides-heading");
    let title = heading("Slides"); header.append(&title);
    let up = gtk::Button::from_icon_name("go-up-symbolic"); up.set_tooltip_text(Some("Move selected slide up"));
    let down = gtk::Button::from_icon_name("go-down-symbolic"); down.set_tooltip_text(Some("Move selected slide down"));
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    actions.set_valign(gtk::Align::Center);
    for button in [&up, &down] { button.add_css_class("flat"); button.set_valign(gtk::Align::Center); actions.append(button); }
    header.append(&actions); panel.append(&header);
    let list = gtk::ListBox::new();
    list.add_css_class("slide-list");
    list.set_selection_mode(gtk::SelectionMode::Single);
    list.set_valign(gtk::Align::Start);
    let controls = crate::slide_controls::Controls::new(&list);
    let mut pictures = Vec::new();
    for (index, slide) in deck.slides.iter().enumerate() {
        pictures.push(append_slide(&list, index, slide, &controls, deck.slides.len()));
    }
    let scroll = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true).child(&list).build();
    panel.append(&scroll);
    (panel, list, pictures, up, down, controls)
}

fn append_slide(list: &gtk::ListBox, index: usize, slide: &lectern::model::Slide, controls: &crate::slide_controls::Controls, count: usize) -> gtk::Picture {
    let picture = gtk::Picture::new();
    picture.set_can_shrink(true);
    picture.set_content_fit(gtk::ContentFit::Contain);
    let aspect = gtk::AspectFrame::new(0.5, 0.5, 16.0 / 9.0, false);
    aspect.add_css_class("slide-thumbnail");
    aspect.set_overflow(gtk::Overflow::Hidden);
    aspect.set_child(Some(&picture));
    aspect.set_vexpand(false); aspect.set_valign(gtk::Align::Start);
    // A vertical viewport must scroll natural rows, never compress the papers.
    aspect.add_tick_callback(|aspect, _| {
        let width = aspect.width().max(100);
        let height = ((width as f64 / (16.0/9.0)).ceil() as i32).max(56);
        if aspect.height_request() != height { aspect.set_height_request(height); }
        adw::glib::ControlFlow::Continue
    });

    let caption = gtk::Label::new(Some(&slide.title));
    caption.set_xalign(0.0);
    caption.set_ellipsize(gtk::pango::EllipsizeMode::End);
    caption.add_css_class("slide-caption");
    let preview = gtk::Box::new(gtk::Orientation::Vertical, 0);
    preview.set_hexpand(true);
    preview.append(&aspect);
    preview.append(&caption);
    let number = gtk::Label::new(Some(&format!("{:02}", index + 1)));
    number.set_valign(gtk::Align::Start); number.set_width_chars(3); number.set_xalign(0.0);
    number.add_css_class("dim-label");
    number.add_css_class("slide-number");
    let row_content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    row_content.append(&number);
    row_content.append(&preview);
    let row = gtk::ListBoxRow::new();
    row.set_child(Some(&row_content));
    row.set_tooltip_text(Some(&slide.title));
    controls.row(&row,&slide.id,count);
    list.append(&row);
    picture
}

impl Workspace {
    pub fn set_slide_handler(&self, handler: impl Fn(crate::slide_controls::Action) + 'static) { self.slide_controls.set_handler(handler); }
    pub fn sync_rows(&mut self, before: &Deck, after: &Deck) {
        let cached: std::collections::HashMap<_, _> = before.slides.iter().zip(&self.previews)
            .map(|(slide, picture)| (slide.id.clone(), picture.paintable())).collect();
        while let Some(row) = self.slides.row_at_index(0) { self.slides.remove(&row); }
        self.previews = after.slides.iter().enumerate().map(|(index, slide)| {
            let picture = append_slide(&self.slides, index, slide, &self.slide_controls, after.slides.len());
            if let Some(Some(paintable)) = cached.get(&slide.id) { picture.set_paintable(Some(paintable)); }
            picture
        }).collect();
    }

    pub fn new(deck: Rc<RefCell<Deck>>) -> Self { Self::with_stage(deck, None) }

    pub fn with_stage(deck: Rc<RefCell<Deck>>, existing: Option<Stage>) -> Self {
        let (left, slides, previews, move_up, move_down, slide_controls) = slide_list(&deck.borrow());
        let inspector = crate::inspector::Inspector::new(deck.borrow().dimensions);
        let right = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never)
            .child(&inspector.root).width_request(250).build();
        right.add_css_class("inspector-panel");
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
        let frozen = gtk::Box::new(gtk::Orientation::Vertical, 0); frozen.add_css_class("stage-area");
        let frozen_picture = gtk::Picture::new(); frozen_picture.set_content_fit(gtk::ContentFit::Contain);
        frozen_picture.set_hexpand(true); frozen_picture.set_vexpand(true);
        frozen_picture.set_margin_start(32); frozen_picture.set_margin_end(32);
        frozen_picture.set_margin_top(32); frozen_picture.set_margin_bottom(32);
        frozen.append(&frozen_picture); frozen.set_visible(false); canvas.add_overlay(&frozen);
        center.append(&canvas);
        center.append(&status_bar);
        // Separate toolbar views make each pane's surface continuous through
        // its header, while GtkPaned retains the accepted draggable dividers.
        let panes = std::array::from_fn(|_| adw::ToolbarView::new());
        panes[0].add_css_class("slides-pane"); panes[1].add_css_class("content-pane"); panes[2].add_css_class("inspector-pane");
        panes[0].set_content(Some(&left)); panes[1].set_content(Some(&center)); panes[2].set_content(Some(&right));
        let inner = gtk::Paned::new(gtk::Orientation::Horizontal);
        inner.set_wide_handle(false);
        inner.set_start_child(Some(&panes[1]));
        inner.set_end_child(Some(&panes[2]));
        inner.set_resize_start_child(true);
        inner.set_resize_end_child(false);
        inner.set_shrink_start_child(false);
        inner.set_shrink_end_child(false);
        inner.set_position(744);
        let root = gtk::Paned::new(gtk::Orientation::Horizontal);
        root.set_wide_handle(false);
        root.set_start_child(Some(&panes[0]));
        root.set_end_child(Some(&inner));
        root.set_resize_start_child(false);
        root.set_resize_end_child(true);
        root.set_shrink_start_child(false);
        root.set_shrink_end_child(false);
        root.set_position(244);
        let selected_stage = stage.clone();
        let inspected = inspector.clone();
        let selected_counter = counter.clone();
        let up = move_up.clone(); let down = move_down.clone();
        slides.connect_row_selected(move |_, row| {
            let Some(index) = row.and_then(|row| usize::try_from(row.index()).ok()) else { return; };
            let data = deck.borrow();
            if data.slides.get(index).is_none() { return; }
            if selected_stage.show(index) {
                selected_counter.set_label(&format!("Slide {} of {}", index + 1, data.slides.len()));
                inspected.show(None);
                up.set_sensitive(index > 0); down.set_sensitive(index + 1 < data.slides.len());
            }
        });
        slides.select_row(slides.row_at_index(0).as_ref());
        let prepared = Rc::new(Cell::new(false));
        crate::thumbnails::prepare(&stage, previews.clone(), &slides, &cover, prepared.clone());
        Self { slide_controls, root, panes, inner, slides, stage, previews, prepared, inspector, cover, counter, move_up, move_down, frozen, frozen_picture }
    }
}
