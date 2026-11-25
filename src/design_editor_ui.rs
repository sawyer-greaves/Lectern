//! Native draft editors. Nothing reaches a document or library until the parent Apply.
use adw::{glib, gtk, prelude::*};
use lectern::{
    customization::*,
    model::{Deck, Rect},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
fn label(fields: &gtk::Box, text: &str) {
    let l = gtk::Label::new(Some(text));
    l.set_xalign(0.0);
    fields.append(&l);
}
fn entry(fields: &gtk::Box, title: &str, value: &str, max: i32) -> gtk::Entry {
    label(fields, title);
    let e = gtk::Entry::builder().text(value).max_length(max).build();
    fields.append(&e);
    e
}
fn spin(
    fields: &gtk::Box,
    title: &str,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
) -> gtk::SpinButton {
    label(fields, title);
    let s = gtk::SpinButton::with_range(min, max, step);
    s.set_digits(if step < 1.0 { 3 } else { 0 });
    s.set_value(value);
    crate::inspector::focus_only_scroll(&s);
    fields.append(&s);
    s
}
fn roles(fields: &gtk::Box, title: &str, value: &str) -> gtk::DropDown {
    label(fields, title);
    let c = gtk::DropDown::from_strings(&ROLES);
    c.set_selected(ROLES.iter().position(|r| *r == value).unwrap_or(1) as u32);
    fields.append(&c);
    c
}
#[derive(Clone)]
enum Draft {
    Theme(Palette),
    Template(Layout),
}
impl Draft {
    fn validate(&self) -> Result<(), String> {
        match self {
            Self::Theme(p) => p.validate(),
            Self::Template(t) => t.validate(),
        }
    }
    fn imported(&self) -> Imported {
        match self {
            Self::Theme(p) => Imported::Palette(p.clone()),
            Self::Template(t) => Imported::Template(t.clone()),
        }
    }
    fn deck(&self, base: &Deck) -> Deck {
        let mut d = base.clone();
        match self {
            Self::Theme(p) => {
                d.designs.palettes.retain(|v| v.id != p.id);
                d.designs.palettes.push(p.clone());
                d.theme_id = p.id.clone();
            }
            Self::Template(t) => {
                d.designs.templates.retain(|v| v.id != t.id);
                d.designs.templates.push(t.clone());
                d.template.id = t.id.clone();
            }
        }
        d.designs.palettes.retain(|p| p.id == d.theme_id);
        d.designs.templates.retain(|t| t.id == d.template.id);
        d
    }
}
/// Public to the app-only diagnostic; all normal use goes through the selector.
pub async fn edit(
    window: &adw::ApplicationWindow,
    base: &Deck,
    palette: bool,
    directory: Option<std::path::PathBuf>,
) -> Option<Imported> {
    let draft = Rc::new(RefCell::new(if palette {
        Draft::Theme(lectern::design_authoring::theme(base))
    } else {
        Draft::Template(lectern::design_authoring::template(base))
    }));
    let dialog = adw::Dialog::new();
    dialog.set_title(if palette {
        "Edit theme copy"
    } else {
        "Edit template copy"
    });
    dialog.set_content_width(1080);
    dialog.set_content_height(680);
    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_show_end_title_buttons(false);
    header.set_title_widget(Some(&adw::WindowTitle::new(
        if palette {
            "Edit theme copy"
        } else {
            "Edit template copy"
        },
        "Custom revision",
    )));
    let cancel = gtk::Button::with_label("Cancel");
    let save = gtk::Button::with_label("Save");
    save.add_css_class("suggested-action");
    header.pack_start(&cancel);
    header.pack_end(&save);
    toolbar.add_top_bar(&header);
    let result = Rc::new(Cell::new(None::<bool>));
    let outcome = result.clone();
    dialog.connect_closed(move |_| {
        if outcome.get().is_none() {
            outcome.set(Some(false));
        }
    });
    for (button, value) in [(&save, true), (&cancel, false)] {
        let weak = dialog.downgrade();
        let result = result.clone();
        button.connect_clicked(move |_| {
            result.set(Some(value));
            if let Some(d) = weak.upgrade() {
                d.close();
            }
        });
    }
    let root = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    root.set_widget_name("design-editor-root");
    let fields = gtk::Box::new(gtk::Orientation::Vertical, 6);
    fields.set_width_request(290);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_width(300)
        .max_content_width(330)
        .vexpand(true)
        .child(&fields)
        .build();
    root.append(&scroll);
    let right = gtk::Box::new(gtk::Orientation::Vertical, 8);
    right.set_hexpand(true);
    right.set_vexpand(true);
    root.append(&right);
    let status = gtk::Label::new(None);
    status.set_widget_name("design-status");
    status.set_wrap(true);
    status.set_xalign(0.0);
    right.append(&status);
    let measure = !palette
        && base.template.id != "blank"
        && layout(base).is_none_or(|t| t.placements.is_none());
    let initial = if measure {
        base.clone()
    } else {
        draft.borrow().deck(base)
    };
    let preview_deck = Rc::new(RefCell::new(lectern::design_authoring::representative(
        &initial,
    )));
    let logo = base
        .template
        .logo_asset_id
        .as_ref()
        .and_then(|id| base.assets.iter().find(|a| &a.id == id))
        .cloned();
    let logo_view = if let Some(a) = logo {
        adw::gio::spawn_blocking(move || {
            let image = lectern::figures::resolve(&a, directory.as_deref())
                .and_then(|p| lectern::figures::load(&p, a.media_type));
            (
                a.id,
                match image {
                    Ok(image) => lectern::figures::View {
                        image: Some(image),
                        message: String::new(),
                    },
                    Err(message) => lectern::figures::View {
                        image: None,
                        message,
                    },
                },
            )
        })
        .await
        .ok()
    } else {
        None
    };
    let preview = crate::stage::Stage::new(&gtk::Label::new(None), preview_deck.clone());
    preview.view.set_widget_name("design-preview");
    preview.set_editing_enabled(false);
    if let Some((id, view)) = logo_view {
        preview.figures.borrow_mut().insert(id, view);
    }
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&preview.view));
    let aspect = gtk::AspectFrame::builder()
        .ratio(16.0 / 9.0)
        .obey_child(false)
        .child(&overlay)
        .build();
    aspect.set_hexpand(true);
    right.append(&aspect);
    let caption = gtk::Label::new(Some(if palette {
        "Representative slide from the selected template. Each named text style inherits its theme defaults."
    } else {
        "Select a component, then drag to move it; drag its lower-right handle to resize. Numeric controls provide precise placement. The content area is shown dashed."
    }));
    caption.set_wrap(true);
    caption.set_max_width_chars(65);
    caption.set_xalign(0.0);
    right.append(&caption);

    let dirty = Rc::new(Cell::new(true));
    let measuring = Rc::new(Cell::new(measure));
    let measuring_tick = measuring.clone();
    let tick_dirty = dirty.clone();
    let weak = dialog.downgrade();
    let save_weak = save.downgrade();
    let tick_draft = draft.clone();
    let tick_status = status.clone();
    let tick_base = base.clone();
    let tick_preview = preview.clone();
    let pd = preview_deck.clone();
    let draw = root.downgrade();
    // Coalesce text edits and pointer movement; never update a WebKit page before it is ready.
    let timer = glib::timeout_add_local(std::time::Duration::from_millis(120), move || {
        let Some(_dialog) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        if tick_dirty.get() {
            if let Some(r) = draw.upgrade() {
                r.queue_draw();
            }
            let result = tick_draft.borrow().validate();
            if let Some(save) = save_weak.upgrade() {
                save.set_sensitive(result.is_ok() && !measuring_tick.get());
            }
            tick_status.set_label(
                result
                    .as_ref()
                    .err()
                    .map(String::as_str)
                    .unwrap_or("Preview · draft changes only"),
            );
            if result.is_ok() && tick_preview.is_ready() && !measuring_tick.get() {
                *pd.borrow_mut() = lectern::design_authoring::representative(
                    &tick_draft.borrow().deck(&tick_base),
                );
                tick_preview.update();
                tick_dirty.set(false);
            }
        }
        glib::ControlFlow::Continue
    });
    let (name, description) = match &*draft.borrow() {
        Draft::Theme(p) => (p.name.clone(), p.description.clone()),
        Draft::Template(t) => (t.name.clone(), t.description.clone()),
    };
    for (title, value, is_name, max) in [
        ("Name", name, true, 128),
        ("Description", description, false, 2048),
    ] {
        let e = entry(&fields, title, &value, max);
        let data = draft.clone();
        let dirty = dirty.clone();
        e.connect_changed(move |e| {
            match &mut *data.borrow_mut() {
                Draft::Theme(p) => {
                    if is_name {
                        p.name = e.text().into()
                    } else {
                        p.description = e.text().into()
                    }
                }
                Draft::Template(t) => {
                    if is_name {
                        t.name = e.text().into()
                    } else {
                        t.description = e.text().into()
                    }
                }
            }
            dirty.set(true);
        });
    }
    let refresh: Rc<dyn Fn()> = if palette {
        theme_fields(&fields, draft.clone(), dirty.clone());
        Rc::new(|| {})
    } else {
        template_fields(
            &fields,
            &overlay,
            draft.clone(),
            dirty.clone(),
            base.clone(),
        )
    };
    let blur = gtk::GestureClick::new();
    blur.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = toolbar.downgrade();
    blur.connect_pressed(move |_, _, x, y| {
        let Some(root) = weak.upgrade() else {
            return;
        };
        let mut target = root.pick(x, y, gtk::PickFlags::DEFAULT);
        while let Some(w) = target {
            if w == root {
                if let Some(surface) = root.root() {
                    surface.set_focus(None::<&gtk::Widget>);
                }
                break;
            }
            if w.is_focusable()
                || w.is::<gtk::Editable>()
                || w.is::<gtk::Button>()
                || w.is::<gtk::CheckButton>()
                || w.is::<gtk::DropDown>()
                || w.is::<gtk::FontDialogButton>()
            {
                break;
            }
            target = w.parent();
        }
    });
    toolbar.add_controller(blur);
    for side in [&root] {
        side.set_margin_start(16);
        side.set_margin_end(16);
        side.set_margin_top(12);
        side.set_margin_bottom(16);
    }
    toolbar.set_content(Some(&root));
    dialog.set_child(Some(&toolbar));
    root.set_sensitive(!measure);
    dialog.present(Some(window));
    preview.show(0);
    if measure {
        save.set_sensitive(false);
        for _ in 0..150 {
            if preview.is_ready() || preview.has_failed() || result.get().is_some() {
                break;
            }
            glib::timeout_future(std::time::Duration::from_millis(50)).await;
        }
        use webkit6::prelude::*;
        let measured = preview
            .view
            .call_async_javascript_function_future(
                include_str!("design_measurement.js"),
                None,
                None,
                None,
            )
            .await
            .map_err(|e| e.to_string())
            .and_then(|v| {
                serde_json::from_str::<Vec<lectern::design_authoring::MeasuredComponent>>(
                    &v.to_str(),
                )
                .map_err(|e| e.to_string())
            });
        match measured.and_then(|m| {
            if let Draft::Template(t) = &mut *draft.borrow_mut() {
                lectern::design_authoring::measured_template(base, t, m)
            } else {
                Ok(())
            }
        }) {
            Ok(()) => {
                refresh();
            }
            Err(e) => {
                status.set_label(&format!("Cannot copy rendered template: {e}"));
                result.set(Some(false));
                dialog.close();
            }
        }
        root.set_sensitive(true);
        measuring.set(false);
        dirty.set(true);
    }
    while result.get().is_none() {
        glib::timeout_future(std::time::Duration::from_millis(50)).await;
    }
    timer.remove();
    if result.get() == Some(true) && draft.borrow().validate().is_ok() {
        Some(draft.borrow().imported())
    } else {
        None
    }
}
fn theme_fields(fields: &gtk::Box, data: Rc<RefCell<Draft>>, dirty: Rc<Cell<bool>>) {
    let Draft::Theme(p) = data.borrow().clone() else {
        return;
    };
    label(fields, "Named colors");
    for role in ROLES {
        let c = crate::color_control::ColorControl::new(&role.replace('_', " "));
        c.source.set_visible(false);
        c.status.set_visible(false);
        c.entry.set_text(&p.colors[role]);
        if let Ok(rgba) = gtk::gdk::RGBA::parse(&p.colors[role]) {
            c.picker.set_rgba(&rgba);
        }
        c.connect(Rc::new(Cell::new(false)), Rc::new(|| {}), Rc::new(|| {}));
        fields.append(&c.root);
        let d = data.clone();
        let dirty = dirty.clone();
        c.entry.connect_changed(move |e| {
            if let Draft::Theme(p) = &mut *d.borrow_mut() {
                p.colors.insert(role.into(), e.text().into());
            }
            dirty.set(true);
        });
    }
    for kind in ["title", "heading", "body", "caption"] {
        label(fields, &format!("{} text style", kind));
        let p = &p.text_styles[kind];
        let inherit = gtk::CheckButton::with_label("Use presentation default font");
        inherit.set_active(p.font_family.is_none());
        fields.append(&inherit);
        let font = gtk::FontDialogButton::new(Some(gtk::FontDialog::new()));
        font.set_level(gtk::FontLevel::Family);
        font.set_font_desc(&gtk::pango::FontDescription::from_string(
            p.font_family.as_deref().unwrap_or("Sans"),
        ));
        font.set_sensitive(!inherit.is_active());
        fields.append(&font);
        let d = data.clone();
        let dirty1 = dirty.clone();
        let f = font.clone();
        inherit.connect_toggled(move |b| {
            f.set_sensitive(!b.is_active());
            if let Draft::Theme(p) = &mut *d.borrow_mut() {
                p.text_styles.get_mut(kind).unwrap().font_family = if b.is_active() {
                    None
                } else {
                    f.font_desc()
                        .and_then(|f| f.family())
                        .map(|s| s.to_string())
                };
            }
            dirty1.set(true);
        });
        let d = data.clone();
        let dirty1 = dirty.clone();
        font.connect_font_desc_notify(move |f| {
            if let Draft::Theme(p) = &mut *d.borrow_mut() {
                p.text_styles.get_mut(kind).unwrap().font_family = f
                    .font_desc()
                    .and_then(|f| f.family())
                    .map(|s| s.to_string());
            }
            dirty1.set(true);
        });
        let size = spin(fields, "Font size", p.font_size, 4.0, 512.0, 1.0);
        let d = data.clone();
        let dirty1 = dirty.clone();
        size.connect_value_changed(move |s| {
            if let Draft::Theme(p) = &mut *d.borrow_mut() {
                p.text_styles.get_mut(kind).unwrap().font_size = s.value();
            }
            dirty1.set(true);
        });
        let role = roles(fields, "Text color role", &p.color_role);
        let d = data.clone();
        let dirty1 = dirty.clone();
        role.connect_selected_notify(move |c| {
            if let Draft::Theme(p) = &mut *d.borrow_mut() {
                p.text_styles.get_mut(kind).unwrap().color_role =
                    ROLES[c.selected() as usize].into();
            }
            dirty1.set(true);
        });
    }
}
fn paper_size(width: f64, height: f64) -> (f64, f64, f64, f64) {
    let scale = ((width - 48.0) / 1280.0)
        .min((height - 64.0) / 720.0)
        .max(0.01);
    let (w, h) = (1280.0 * scale, 720.0 * scale);
    ((width + 36.0 - w) / 2.0, (height - h) / 2.0, w, h)
}
fn template_fields(
    fields: &gtk::Box,
    overlay: &gtk::Overlay,
    data: Rc<RefCell<Draft>>,
    dirty: Rc<Cell<bool>>,
    base: Deck,
) -> Rc<dyn Fn()> {
    label(fields, "Component library");
    let choice = gtk::DropDown::from_strings(&ComponentKind::ALL.map(|k| k.label()));
    fields.append(&choice);
    let include = gtk::CheckButton::with_label("Include this component");
    fields.append(&include);
    let properties = gtk::Box::new(gtk::Orientation::Vertical, 6);
    properties.set_widget_name("component-properties");
    fields.append(&properties);
    let coords: Vec<_> = ["X", "Y", "Width", "Height"]
        .into_iter()
        .map(|s| spin(&properties, s, 0.0, 0.0, 1.0, 0.005))
        .collect();
    let typography = gtk::Box::new(gtk::Orientation::Vertical, 6);
    properties.append(&typography);
    let size = spin(&typography, "Font size", 14.0, 4.0, 512.0, 1.0);
    let foreground = gtk::Box::new(gtk::Orientation::Vertical, 6);
    properties.append(&foreground);
    let color = crate::color_control::ColorControl::new("Color");
    foreground.append(&color.root);
    let justify = gtk::Box::new(gtk::Orientation::Vertical, 6);
    properties.append(&justify);
    label(&justify, "Justification");
    let align = gtk::DropDown::from_strings(&["Left", "Center", "Right"]);
    justify.append(&align);
    let vertical_group = gtk::Box::new(gtk::Orientation::Vertical, 6);
    properties.append(&vertical_group);
    label(&vertical_group, "Vertical alignment");
    let vertical = gtk::DropDown::from_strings(&["Top", "Center", "Bottom"]);
    vertical_group.append(&vertical);
    let surface = gtk::CheckButton::with_label("Background surface");
    properties.append(&surface);
    let background = crate::color_control::ColorControl::new("Surface color");
    background.entry.set_widget_name("template-surface-color");
    background.inherit.set_visible(false);
    properties.append(&background.root);
    let selection = Rc::new(Cell::new(false));
    let canvas = gtk::DrawingArea::new();
    canvas.set_widget_name("template-canvas");
    canvas.set_hexpand(true);
    canvas.set_vexpand(true);
    canvas.set_can_target(true);
    overlay.add_overlay(&canvas);
    let syncing = Rc::new(Cell::new(false));
    let selected = Rc::new(Cell::new(ComponentKind::Logo));
    let sync: Rc<dyn Fn()> = {
        let (data, coords, size, color, include, syncing, selected, canvas) = (
            data.clone(),
            coords.clone(),
            size.clone(),
            color.clone(),
            include.downgrade(),
            syncing.clone(),
            selected.clone(),
            canvas.downgrade(),
        );
        let (
            properties,
            typography,
            foreground,
            justify,
            selection,
            align,
            vertical,
            surface,
            background,
            base,
        ) = (
            properties.downgrade(),
            typography.downgrade(),
            foreground.downgrade(),
            justify.downgrade(),
            selection.clone(),
            align.clone(),
            vertical.clone(),
            surface.downgrade(),
            background.clone(),
            base.clone(),
        );
        let vertical_group = vertical_group.downgrade();
        Rc::new(move || {
            let (Some(include), Some(canvas)) = (include.upgrade(), canvas.upgrade()) else {
                return;
            };
            let (
                Some(properties),
                Some(typography),
                Some(foreground),
                Some(justify),
                Some(surface),
            ) = (
                properties.upgrade(),
                typography.upgrade(),
                foreground.upgrade(),
                justify.upgrade(),
                surface.upgrade(),
            )
            else {
                return;
            };
            syncing.set(true);
            if let Draft::Template(t) = &*data.borrow() {
                let p = t
                    .placements
                    .as_ref()
                    .unwrap()
                    .iter()
                    .find(|p| p.kind == selected.get());
                include.set_active(p.is_some());
                properties.set_visible(selection.get() && p.is_some());
                typography.set_visible(!matches!(
                    selected.get(),
                    ComponentKind::Logo | ComponentKind::Divider
                ));
                foreground.set_visible(selected.get() != ComponentKind::Logo);
                if let Some(group) = vertical_group.upgrade() {
                    group.set_visible(selected.get() != ComponentKind::Logo);
                }
                justify.set_visible(!matches!(
                    selected.get(),
                    ComponentKind::Logo | ComponentKind::Divider
                ));
                for c in &coords {
                    c.set_sensitive(p.is_some());
                }
                size.set_sensitive(p.is_some());
                color.root.set_sensitive(p.is_some());
                if let Some(p) = p {
                    for (c, v) in
                        coords
                            .iter()
                            .zip([p.rect.x, p.rect.y, p.rect.width, p.rect.height])
                    {
                        c.set_value(v);
                    }
                    size.set_value(p.font_size);
                    align.set_selected(match p.align {
                        lectern::model::Alignment::Left => 0,
                        lectern::model::Alignment::Center => 1,
                        lectern::model::Alignment::Right => 2,
                    });
                    vertical.set_selected(match p.vertical_align {
                        VerticalAlign::Top => 0,
                        VerticalAlign::Center => 1,
                        VerticalAlign::Bottom => 2,
                    });
                    surface.set_active(p.background.is_some());
                    background.root.set_visible(p.background.is_some());
                    background
                        .entry
                        .set_text(p.background.as_deref().unwrap_or("role:surface"));
                    background.sync(&base, false, false);
                    color.entry.set_text(&if p.color_role.starts_with('#') {
                        p.color_role.clone()
                    } else {
                        format!("role:{}", p.color_role)
                    });
                    color.sync(&base, false, false);
                }
            }
            syncing.set(false);
            canvas.queue_draw();
        })
    };
    let s = selected.clone();
    let update = sync.clone();
    let active = selection.clone();
    choice.connect_selected_notify(move |c| {
        active.set(true);
        s.set(ComponentKind::ALL[c.selected() as usize]);
        update();
    });
    let (d, s, lock, change, update) = (
        data.clone(),
        selected.clone(),
        syncing.clone(),
        dirty.clone(),
        sync.clone(),
    );
    let active = selection.clone();
    include.connect_toggled(move |b| {
        if lock.get() {
            return;
        }
        active.set(true);
        if let Draft::Template(t) = &mut *d.borrow_mut() {
            let parts = t.placements.as_mut().unwrap();
            parts.retain(|p| p.kind != s.get());
            if b.is_active() {
                parts.push(lectern::design_authoring::component(s.get()));
            }
        }
        change.set(true);
        update();
    });
    for (i, c) in coords.iter().enumerate() {
        let (d, s, lock, change, canvas) = (
            data.clone(),
            selected.clone(),
            syncing.clone(),
            dirty.clone(),
            canvas.downgrade(),
        );
        c.connect_value_changed(move |c| {
            if lock.get() {
                return;
            }
            if let Draft::Template(t) = &mut *d.borrow_mut() {
                if let Some(p) = t
                    .placements
                    .as_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|p| p.kind == s.get())
                {
                    match i {
                        0 => p.rect.x = c.value(),
                        1 => p.rect.y = c.value(),
                        2 => p.rect.width = c.value(),
                        _ => p.rect.height = c.value(),
                    }
                }
            }
            change.set(true);
            if let Some(canvas) = canvas.upgrade() {
                canvas.queue_draw();
            }
        });
    }
    let (d, s, lock, change) = (
        data.clone(),
        selected.clone(),
        syncing.clone(),
        dirty.clone(),
    );
    size.connect_value_changed(move |c| {
        if lock.get() {
            return;
        }
        if let Draft::Template(t) = &mut *d.borrow_mut() {
            if let Some(p) = t
                .placements
                .as_mut()
                .unwrap()
                .iter_mut()
                .find(|p| p.kind == s.get())
            {
                p.font_size = c.value();
            }
        }
        change.set(true);
    });
    let (d, s, lock, change) = (
        data.clone(),
        selected.clone(),
        syncing.clone(),
        dirty.clone(),
    );
    color.connect_draft(syncing.clone(), &base);
    color.entry.connect_changed(move |c| {
        if lock.get() {
            return;
        }
        if let Draft::Template(t) = &mut *d.borrow_mut() {
            if let Some(p) = t
                .placements
                .as_mut()
                .unwrap()
                .iter_mut()
                .find(|p| p.kind == s.get())
            {
                p.color_role = c
                    .text()
                    .strip_prefix("role:")
                    .unwrap_or(&c.text())
                    .to_string();
            }
        }
        change.set(true);
    });
    for (control, is_vertical) in [(align, false), (vertical, true)] {
        let (d, s, lock, change) = (
            data.clone(),
            selected.clone(),
            syncing.clone(),
            dirty.clone(),
        );
        control.connect_selected_notify(move |c| {
            if lock.get() {
                return;
            }
            if let Draft::Template(t) = &mut *d.borrow_mut() {
                if let Some(p) = t
                    .placements
                    .as_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|p| p.kind == s.get())
                {
                    if is_vertical {
                        p.vertical_align = [
                            VerticalAlign::Top,
                            VerticalAlign::Center,
                            VerticalAlign::Bottom,
                        ][c.selected() as usize];
                    } else {
                        p.align = [
                            lectern::model::Alignment::Left,
                            lectern::model::Alignment::Center,
                            lectern::model::Alignment::Right,
                        ][c.selected() as usize];
                    }
                }
            }
            change.set(true);
        });
    }
    background.connect_draft(syncing.clone(), &base);
    let (d, s, lock, change, bg, update) = (
        data.clone(),
        selected.clone(),
        syncing.clone(),
        dirty.clone(),
        background.clone(),
        sync.clone(),
    );
    surface.connect_toggled(move |b| {
        if lock.get() {
            return;
        }
        if let Draft::Template(t) = &mut *d.borrow_mut() {
            if let Some(p) = t
                .placements
                .as_mut()
                .unwrap()
                .iter_mut()
                .find(|p| p.kind == s.get())
            {
                p.background = if b.is_active() {
                    Some(bg.entry.text().into())
                } else {
                    None
                };
            }
        }
        change.set(true);
        update();
    });
    let (d, s, lock, change) = (
        data.clone(),
        selected.clone(),
        syncing.clone(),
        dirty.clone(),
    );
    background.entry.connect_changed(move |e| {
        if lock.get() {
            return;
        }
        if let Draft::Template(t) = &mut *d.borrow_mut() {
            if let Some(p) = t
                .placements
                .as_mut()
                .unwrap()
                .iter_mut()
                .find(|p| p.kind == s.get())
            {
                if p.background.is_some() {
                    p.background = Some(e.text().into());
                }
            }
        }
        change.set(true);
    });
    let (d, s) = (data.clone(), selected.clone());
    canvas.set_draw_func(move |_, cr, w, h| {
        let Draft::Template(t) = &*d.borrow() else {
            return;
        };
        let (left, top, w, h) = paper_size(w as f64, h as f64);
        cr.translate(left, top);
        cr.set_source_rgba(0.5, 0.5, 0.5, 0.8);
        cr.set_line_width(1.0);
        cr.set_dash(&[4.0, 4.0], 0.0);
        let r = t.content_area;
        cr.rectangle(r.x * w, r.y * h, r.width * w, r.height * h);
        let _ = cr.stroke();
        cr.set_dash(&[], 0.0);
        for p in t.placements.as_ref().unwrap() {
            let r = p.rect;
            let active = p.kind == s.get();
            cr.set_source_rgba(0.0, 0.65, 0.55, if active { 1.0 } else { 0.5 });
            cr.set_line_width(if active { 2.0 } else { 1.0 });
            cr.rectangle(r.x * w, r.y * h, r.width * w, r.height * h);
            let _ = cr.stroke();
            if active {
                cr.rectangle(
                    (r.x + r.width) * w - 5.0,
                    (r.y + r.height) * h - 5.0,
                    10.0,
                    10.0,
                );
                let _ = cr.fill();
            }
        }
    });
    let drag = gtk::GestureDrag::new();
    let start = Rc::new(Cell::new(None::<(Rect, bool)>));
    let (d, s, ch, st, ca, update) = (
        data.clone(),
        selected.clone(),
        choice.clone(),
        start.clone(),
        canvas.downgrade(),
        sync.clone(),
    );
    let active = selection.clone();
    drag.connect_drag_begin(move |_, x, y| {
        let Some(ca) = ca.upgrade() else {
            return;
        };
        let (left, top, w, h) = paper_size(ca.width() as f64, ca.height() as f64);
        let (x, y) = (x - left, y - top);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let hit = if let Draft::Template(t) = &*d.borrow() {
            let parts = t.placements.as_ref().unwrap();
            // A selected resize handle is above intersecting components.
            parts
                .iter()
                .find(|p| {
                    p.kind == s.get()
                        && (x - (p.rect.x + p.rect.width) * w).abs() < 8.0
                        && (y - (p.rect.y + p.rect.height) * h).abs() < 8.0
                })
                .or_else(|| {
                    parts.iter().rev().find(|p| {
                        let r = p.rect;
                        x >= r.x * w - 5.0
                            && x <= (r.x + r.width) * w + 5.0
                            && y >= r.y * h - 5.0
                            && y <= (r.y + r.height) * h + 5.0
                    })
                })
                .cloned()
        } else {
            None
        };
        if let Some(p) = hit {
            active.set(true);
            s.set(p.kind);
            ch.set_selected(
                ComponentKind::ALL
                    .iter()
                    .position(|k| *k == p.kind)
                    .unwrap() as u32,
            );
            let resize = (x - (p.rect.x + p.rect.width) * w).abs() < 8.0
                && (y - (p.rect.y + p.rect.height) * h).abs() < 8.0;
            st.set(Some((p.rect, resize)));
            update();
        } else {
            active.set(false);
            st.set(None);
            update();
        }
    });
    let (d, s, st, ca, change, update) = (
        data.clone(),
        selected.clone(),
        start.clone(),
        canvas.downgrade(),
        dirty.clone(),
        sync.clone(),
    );
    drag.connect_drag_update(move |_, dx, dy| {
        let Some(ca) = ca.upgrade() else {
            return;
        };
        if let Some((r, resize)) = st.get() {
            if ca.width() <= 0 || ca.height() <= 0 {
                return;
            }
            if let Draft::Template(t) = &mut *d.borrow_mut() {
                if let Some(p) = t
                    .placements
                    .as_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|p| p.kind == s.get())
                {
                    let (_, _, w, h) = paper_size(ca.width() as f64, ca.height() as f64);
                    p.rect = lectern::design_authoring::drag(r, dx / w, dy / h, resize);
                }
            }
            change.set(true);
            update();
        }
    });
    canvas.add_controller(drag);
    sync();
    let advanced = gtk::Expander::builder()
        .label("Layout and new-object defaults")
        .expanded(false)
        .build();
    let settings = gtk::Box::new(gtk::Orientation::Vertical, 6);
    advanced.set_child(Some(&settings));
    fields.append(&advanced);
    label(&settings, "Content area · fractional slide coordinates");
    let Draft::Template(t) = data.borrow().clone() else {
        return sync;
    };
    for (i, (title, v)) in ["Content X", "Content Y", "Content width", "Content height"]
        .into_iter()
        .zip([
            t.content_area.x,
            t.content_area.y,
            t.content_area.width,
            t.content_area.height,
        ])
        .enumerate()
    {
        let c = spin(&settings, title, v, 0.0, 1.0, 0.005);
        let (d, change, ca) = (data.clone(), dirty.clone(), canvas.clone());
        c.connect_value_changed(move |c| {
            if let Draft::Template(t) = &mut *d.borrow_mut() {
                match i {
                    0 => t.content_area.x = c.value(),
                    1 => t.content_area.y = c.value(),
                    2 => t.content_area.width = c.value(),
                    _ => t.content_area.height = c.value(),
                }
            }
            change.set(true);
            ca.queue_draw();
        });
    }
    label(
        &settings,
        "Initial object defaults · existing objects stay in place",
    );
    let defaults = &t.new_object_defaults;
    for (i, title, value, min, max, step) in [
        (0, "Text width", defaults.text.width, 0.01, 1.0, 0.005),
        (1, "Text height", defaults.text.height, 0.01, 1.0, 0.005),
        (
            2,
            "Text font size",
            defaults.text.font_size,
            4.0,
            512.0,
            1.0,
        ),
        (
            3,
            "Equation width",
            defaults.equation.width,
            0.01,
            1.0,
            0.005,
        ),
        (
            4,
            "Equation height",
            defaults.equation.height,
            0.01,
            1.0,
            0.005,
        ),
        (
            5,
            "Equation font size",
            defaults.equation.font_size,
            4.0,
            512.0,
            1.0,
        ),
        (
            6,
            "Figure maximum width",
            defaults.figure.max_width,
            0.01,
            1.0,
            0.005,
        ),
        (
            7,
            "Figure maximum height",
            defaults.figure.max_height,
            0.01,
            1.0,
            0.005,
        ),
        (
            8,
            "Video maximum width",
            defaults.video.max_width,
            0.01,
            1.0,
            0.005,
        ),
        (
            9,
            "Video maximum height",
            defaults.video.max_height,
            0.01,
            1.0,
            0.005,
        ),
    ] {
        let c = spin(&settings, title, value, min, max, step);
        let (d, change) = (data.clone(), dirty.clone());
        c.connect_value_changed(move |c| {
            if let Draft::Template(t) = &mut *d.borrow_mut() {
                let v = c.value();
                let d = &mut t.new_object_defaults;
                match i {
                    0 => d.text.width = v,
                    1 => d.text.height = v,
                    2 => d.text.font_size = v,
                    3 => d.equation.width = v,
                    4 => d.equation.height = v,
                    5 => d.equation.font_size = v,
                    6 => d.figure.max_width = v,
                    7 => d.figure.max_height = v,
                    8 => d.video.max_width = v,
                    _ => d.video.max_height = v,
                }
            }
            change.set(true);
        });
    }
    for (i, title, value) in [
        (0, "New text color role", defaults.text.color_role.as_str()),
        (
            1,
            "New equation color role",
            defaults.equation.color_role.as_str(),
        ),
        (
            2,
            "New equation background role",
            defaults.equation.background_role.as_str(),
        ),
    ] {
        let c = roles(&settings, title, value);
        let (d, change) = (data.clone(), dirty.clone());
        c.connect_selected_notify(move |c| {
            if let Draft::Template(t) = &mut *d.borrow_mut() {
                let v = ROLES[c.selected() as usize].to_string();
                match i {
                    0 => t.new_object_defaults.text.color_role = v,
                    1 => t.new_object_defaults.equation.color_role = v,
                    _ => t.new_object_defaults.equation.background_role = v,
                }
            }
            change.set(true);
        });
    }
    sync
}
