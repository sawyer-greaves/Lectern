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
#[derive(Clone, PartialEq)]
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
    let original = if palette {
        base.designs
            .palettes
            .iter()
            .find(|p| p.id == base.theme_id)
            .cloned()
            .map(Imported::Palette)
    } else {
        layout(base).cloned().map(Imported::Template)
    }
    .filter(|d| !d.is_bundled());
    let draft = Rc::new(RefCell::new(if palette {
        Draft::Theme(lectern::design_authoring::theme(base))
    } else {
        Draft::Template(lectern::design_authoring::template(base))
    }));
    if let Some(old) = &original {
        match (&mut *draft.borrow_mut(), old) {
            (Draft::Theme(p), Imported::Palette(old)) => {
                p.name = old.name.clone();
                p.description = old.description.clone();
            }
            (Draft::Template(t), Imported::Template(old)) => t.name = old.name.clone(),
            _ => (),
        }
    }
    let dialog = adw::Dialog::new();
    dialog.set_title(if palette {
        "Edit theme"
    } else {
        "Edit template"
    });
    dialog.set_content_width(1080);
    dialog.set_content_height(680);
    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_show_end_title_buttons(false);
    header.set_title_widget(Some(&adw::WindowTitle::new(
        if palette {
            "Edit theme"
        } else {
            "Edit template"
        },
        if original.is_some() {
            "Custom design"
        } else {
            "Custom copy"
        },
    )));
    let cancel = gtk::Button::with_label("Cancel");
    let save = gtk::Button::with_label("Save");
    save.add_css_class("raised");
    header.pack_start(&cancel);
    let inspector_toolbar = adw::ToolbarView::new();
    inspector_toolbar.add_css_class("inspector-pane");
    let inspector_header = adw::HeaderBar::new();
    inspector_header.set_show_start_title_buttons(false);
    inspector_header.set_show_end_title_buttons(false);
    inspector_header.set_title_widget(Some(&gtk::Box::new(gtk::Orientation::Horizontal, 0)));
    inspector_header.pack_start(&save);
    inspector_toolbar.add_top_bar(&inspector_header);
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
    let root = gtk::Paned::new(gtk::Orientation::Horizontal);
    root.add_css_class("design-paned");
    root.add_css_class("design-editor");
    root.set_position(764);
    root.set_resize_start_child(true);
    root.set_resize_end_child(false);
    root.set_shrink_start_child(false);
    root.set_shrink_end_child(false);
    root.set_widget_name("design-editor-root");
    let fields = gtk::Box::new(gtk::Orientation::Vertical, 6);
    fields.set_width_request(240);
    fields.set_margin_start(16);
    fields.set_margin_end(16);
    fields.set_margin_top(12);
    fields.set_margin_bottom(16);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_width(272)
        .vexpand(true)
        .child(&fields)
        .build();
    scroll.add_css_class("inspector-pane");
    inspector_toolbar.set_content(Some(&scroll));
    root.set_end_child(Some(&inspector_toolbar));
    let right = gtk::Box::new(gtk::Orientation::Vertical, 8);
    right.set_hexpand(true);
    right.set_vexpand(true);
    right.set_width_request(280);
    toolbar.set_content(Some(&right));
    root.set_start_child(Some(&toolbar));
    let status = gtk::Label::new(None);
    status.set_widget_name("design-status");
    status.set_wrap(true);
    status.set_xalign(0.0);
    status.set_margin_start(12);
    status.set_margin_top(12);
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
    let assets = base
        .assets
        .iter()
        .filter(|a| {
            base.template.logo_asset_id.as_ref() == Some(&a.id)
                || base.template.background_asset_id.as_ref() == Some(&a.id)
        })
        .cloned()
        .collect::<Vec<_>>();
    let branding_views = adw::gio::spawn_blocking(move || {
        assets
            .into_iter()
            .map(|a| {
                let view = match lectern::figures::resolve(&a, directory.as_deref())
                    .and_then(|p| lectern::figures::load(&p, a.media_type))
                {
                    Ok(image) => lectern::figures::View {
                        bibliography: None,
                        image: Some(image),
                        message: String::new(),
                    },
                    Err(message) => lectern::figures::View {
                        bibliography: None,
                        image: None,
                        message,
                    },
                };
                (a.id, view)
            })
            .collect::<lectern::figures::Views>()
    })
    .await
    .unwrap_or_default();
    let preview = crate::stage::Stage::new(&gtk::Label::new(None), preview_deck.clone());
    preview.view.set_widget_name("design-preview");
    preview.set_editing_enabled(false);
    preview.figures.borrow_mut().extend(branding_views);
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&preview.view));
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);
    right.append(&overlay);
    let caption = gtk::Label::new(Some(if palette {
        "Representative slide from the selected template. Each named text style inherits its theme defaults."
    } else {
        "Select a component, then drag to move it; drag its lower-right handle to resize. Numeric controls provide precise placement. The content area is shown dashed."
    }));
    caption.set_wrap(true);
    caption.set_max_width_chars(65);
    caption.set_xalign(0.0);
    caption.set_margin_start(12);
    caption.set_margin_end(12);
    caption.set_margin_bottom(12);
    right.append(&caption);

    let dirty = Rc::new(Cell::new(true));
    let dragging = Rc::new(Cell::new(false));
    let bindings: Rc<RefCell<Vec<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(vec![]));
    let history = Rc::new(RefCell::new(lectern::draft_history::History::new(
        draft.borrow().clone(),
    )));
    let undo = gtk::Button::from_icon_name("edit-undo-symbolic");
    undo.set_widget_name("design-undo");
    undo.set_tooltip_text(Some("Undo · Ctrl+Z"));
    undo.set_sensitive(false);
    header.pack_start(&undo);
    let redo = gtk::Button::from_icon_name("edit-redo-symbolic");
    redo.set_widget_name("design-redo");
    redo.set_tooltip_text(Some("Redo · Ctrl+Shift+Z"));
    redo.set_sensitive(false);
    header.pack_start(&redo);
    let restoring = Rc::new(Cell::new(false));
    let capture_restoring = restoring.clone();
    let last_group = Rc::new(Cell::new((0usize, std::time::Instant::now())));
    let capture: Rc<dyn Fn()> = {
        let (data, h, u, r, dialog, last_group, dragging) = (
            draft.clone(),
            history.clone(),
            undo.downgrade(),
            redo.downgrade(),
            dialog.downgrade(),
            last_group.clone(),
            dragging.clone(),
        );
        Rc::new(move || {
            if dragging.get() || capture_restoring.get() {
                return;
            }
            let group = dialog
                .upgrade()
                .and_then(|d| d.focus())
                .filter(|w| w.is::<gtk::Editable>() || w.is::<gtk::TextView>())
                .map_or(0, |w| w.as_ptr() as usize);
            let previous = last_group.get();
            let now = std::time::Instant::now();
            let merge = group != 0
                && group == previous.0
                && now.duration_since(previous.1).as_millis() < 750;
            if h.borrow_mut().record(data.borrow().clone(), merge) {
                last_group.set((group, now));
            }
            let (can_undo, can_redo) = {
                let history = h.borrow();
                (history.can_undo(), history.can_redo())
            };
            if let Some(u) = u.upgrade() {
                u.set_sensitive(can_undo);
            }
            if let Some(r) = r.upgrade() {
                r.set_sensitive(can_redo);
            }
        })
    };
    let capture_tick = capture.clone();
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
            if !measuring_tick.get() {
                capture_tick();
            }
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
        let (data, input) = (draft.clone(), e.downgrade());
        bindings.borrow_mut().push(Rc::new(move || {
            let value = match &*data.borrow() {
                Draft::Theme(p) => {
                    if is_name {
                        p.name.clone()
                    } else {
                        p.description.clone()
                    }
                }
                Draft::Template(t) => {
                    if is_name {
                        t.name.clone()
                    } else {
                        t.description.clone()
                    }
                }
            };
            if let Some(input) = input.upgrade() {
                input.set_text(&value);
            }
        }));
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
        theme_fields(&fields, draft.clone(), dirty.clone(), &bindings);
        Rc::new(|| {})
    } else {
        template_fields(
            &fields,
            &overlay,
            draft.clone(),
            dirty.clone(),
            base.clone(),
            &preview.view,
            dragging.clone(),
            capture.clone(),
        )
    };
    let restoring_travel = restoring.clone();
    let travel: Rc<dyn Fn(bool)> = {
        let (h, data, dirty, refresh, bindings, capture, dragging, last_group, u, r) = (
            history.clone(),
            draft.clone(),
            dirty.clone(),
            refresh.clone(),
            bindings.clone(),
            capture.clone(),
            dragging.clone(),
            last_group.clone(),
            undo.downgrade(),
            redo.downgrade(),
        );
        Rc::new(move |redo| {
            if dragging.get() {
                return;
            }
            capture();
            let value = if redo {
                h.borrow_mut().redo()
            } else {
                h.borrow_mut().undo()
            };
            if let Some(value) = value {
                restoring_travel.set(true);
                *data.borrow_mut() = value.clone();
                for bind in bindings.borrow().iter() {
                    bind();
                }
                *data.borrow_mut() = value.clone();
                refresh();
                *data.borrow_mut() = value;
                restoring_travel.set(false);
                dirty.set(true);
            }
            last_group.set((0, std::time::Instant::now()));
            let (can_undo, can_redo) = {
                let history = h.borrow();
                (history.can_undo(), history.can_redo())
            };
            if let Some(u) = u.upgrade() {
                u.set_sensitive(can_undo);
            }
            if let Some(r) = r.upgrade() {
                r.set_sensitive(can_redo);
            }
        })
    };
    let t = travel.clone();
    undo.connect_clicked(move |_| t(false));
    let t = travel.clone();
    redo.connect_clicked(move |_| t(true));
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |_, key, _, mods| {
        use gtk::gdk::{Key, ModifierType as M};
        if mods.intersects(M::CONTROL_MASK | M::META_MASK) && !mods.intersects(M::ALT_MASK) {
            if key == Key::z || key == Key::Z {
                travel(mods.contains(M::SHIFT_MASK));
                return glib::Propagation::Stop;
            }
            if key == Key::y || key == Key::Y {
                travel(true);
                return glib::Propagation::Stop;
            }
        }
        glib::Propagation::Proceed
    });
    root.add_controller(keys);
    let (observe, group, measuring_focus, restoring_focus) = (
        capture.clone(),
        last_group.clone(),
        measuring.clone(),
        restoring.clone(),
    );
    dialog.connect_focus_widget_notify(move |_| {
        if !measuring_focus.get() && !restoring_focus.get() {
            observe();
            group.set((0, std::time::Instant::now()));
        }
    });
    let blur = gtk::GestureClick::new();
    blur.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = root.downgrade();
    let focus_dialog = dialog.downgrade();
    blur.connect_pressed(move |_, _, x, y| {
        let Some(root) = weak.upgrade() else {
            return;
        };
        let mut target = root.pick(x, y, gtk::PickFlags::DEFAULT);
        while let Some(w) = target {
            if w == root {
                if let Some(dialog) = focus_dialog.upgrade() {
                    dialog.set_focus(None::<&gtk::Widget>);
                }
                if let Some(surface) = root.root() {
                    surface.set_focus(None::<&gtk::Widget>);
                }
                break;
            }
            if (w.is_focusable()
                && !w.is::<gtk::Paned>()
                && !w.is::<gtk::ScrolledWindow>()
                && !w.is::<adw::ToolbarView>()
                && !w.is::<gtk::Box>()
                && !w.is::<gtk::Grid>()
                && !w.is::<gtk::Overlay>())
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
    root.add_controller(blur);
    dialog.set_child(Some(&root));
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
        history.borrow_mut().reset(draft.borrow().clone());
        measuring.set(false);
        dirty.set(true);
    }
    while result.get().is_none() {
        glib::timeout_future(std::time::Duration::from_millis(50)).await;
    }
    timer.remove();
    if result.get() == Some(true) && draft.borrow().validate().is_ok() {
        let mut saved = draft.borrow().imported();
        if let Some(old) = original {
            if old.name() == saved.name() {
                match &mut saved {
                    Imported::Palette(p) => p.id = old.id().into(),
                    Imported::Template(t) => t.id = old.id().into(),
                }
            }
        }
        Some(saved)
    } else {
        None
    }
}
fn theme_fields(
    fields: &gtk::Box,
    data: Rc<RefCell<Draft>>,
    dirty: Rc<Cell<bool>>,
    bindings: &Rc<RefCell<Vec<Rc<dyn Fn()>>>>,
) {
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
        let (d, input) = (data.clone(), c.entry.downgrade());
        bindings.borrow_mut().push(Rc::new(move || {
            let value = if let Draft::Theme(p) = &*d.borrow() {
                p.colors[role].clone()
            } else {
                return;
            };
            if let Some(input) = input.upgrade() {
                input.set_text(&value);
            }
        }));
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
        let (d, font, inherit, size, role) = (
            data.clone(),
            font.downgrade(),
            inherit.downgrade(),
            size.downgrade(),
            role.downgrade(),
        );
        bindings.borrow_mut().push(Rc::new(move || {
            let p = if let Draft::Theme(p) = &*d.borrow() {
                p.text_styles[kind].clone()
            } else {
                return;
            };
            if let Some(font) = font.upgrade() {
                font.set_font_desc(&gtk::pango::FontDescription::from_string(
                    p.font_family.as_deref().unwrap_or("Sans"),
                ));
                font.set_sensitive(p.font_family.is_some());
            }
            if let Some(inherit) = inherit.upgrade() {
                inherit.set_active(p.font_family.is_none());
            }
            if let Some(size) = size.upgrade() {
                size.set_value(p.font_size);
            }
            if let Some(role) = role.upgrade() {
                role.set_selected(ROLES.iter().position(|r|*r==p.color_role).unwrap_or(1) as u32);
            }
        }));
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
    view: &webkit6::WebView,
    dragging: Rc<Cell<bool>>,
    capture_before_drag: Rc<dyn Fn()>,
) -> Rc<dyn Fn()> {
    label(fields, "Component library");
    let choice = gtk::DropDown::from_strings(&ComponentKind::ALL.map(|k| k.label()));
    fields.append(&choice);
    let component_action = gtk::Button::new();
    component_action.set_widget_name("template-component-action");
    fields.append(&component_action);
    let snapping = gtk::CheckButton::with_label("Snap to objects and slide");
    snapping.set_active(true);
    snapping.set_tooltip_text(Some(
        "Snap the chosen reference point; hold Alt while dragging to bypass.",
    ));
    fields.append(&snapping);
    let snap_enabled = Rc::new(Cell::new(true));
    let toggle = snap_enabled.clone();
    snapping.connect_toggled(move |b| toggle.set(b.is_active()));
    let reference = Rc::new(Cell::new(4usize));
    let properties = gtk::Box::new(gtk::Orientation::Vertical, 6);
    properties.set_widget_name("component-properties");
    fields.append(&properties);
    label(&properties, "Position reference");
    let (reference_picker, reference_buttons) = crate::inspector::reference_control();
    reference_picker.set_widget_name("template-reference");
    for (i, b) in reference_buttons.iter().enumerate() {
        b.set_widget_name(&format!("template-reference-{i}"));
    }
    properties.append(&reference_picker);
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
    align.set_widget_name("template-horizontal-align");
    justify.append(&align);
    let vertical_group = gtk::Box::new(gtk::Orientation::Vertical, 6);
    properties.append(&vertical_group);
    label(&vertical_group, "Vertical alignment");
    let vertical = gtk::DropDown::from_strings(&["Top", "Center", "Bottom"]);
    vertical.set_widget_name("template-vertical-align");
    vertical_group.append(&vertical);
    let surface = gtk::CheckButton::with_label("Background surface");
    properties.append(&surface);
    let background = crate::color_control::ColorControl::new("Surface color");
    background.entry.set_widget_name("template-surface-color");
    background.inherit.set_visible(false);
    properties.append(&background.root);
    let selection = Rc::new(Cell::new(false));
    let guides = Rc::new(RefCell::new(Vec::<(bool, f64)>::new()));
    let canvas = gtk::DrawingArea::new();
    canvas.set_widget_name("template-canvas");
    canvas.set_hexpand(true);
    canvas.set_vexpand(true);
    canvas.set_can_target(true);
    canvas.set_focusable(true);
    overlay.add_overlay(&canvas);
    let syncing = Rc::new(Cell::new(false));
    let selected = Rc::new(Cell::new(ComponentKind::Logo));
    let sync: Rc<dyn Fn()> = {
        let (data, coords, size, color, action, syncing, selected, canvas) = (
            data.clone(),
            coords.clone(),
            size.clone(),
            color.clone(),
            component_action.downgrade(),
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
        let (view, guides, reference) = (view.downgrade(), guides.clone(), reference.clone());
        let vertical_group = vertical_group.downgrade();
        Rc::new(move || {
            let (Some(action), Some(_canvas)) = (action.upgrade(), canvas.upgrade()) else {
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
                if p.is_some() {
                    action.set_label("Delete component");
                    action.add_css_class("destructive-action");
                } else {
                    action.set_label("Add component");
                    action.remove_css_class("destructive-action");
                }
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
                    for (c, v) in coords.iter().zip([
                        p.rect.x + p.rect.width * (reference.get() % 3) as f64 / 2.0,
                        p.rect.y + p.rect.height * (reference.get() / 3) as f64 / 2.0,
                        p.rect.width,
                        p.rect.height,
                    ]) {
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
            if let (Some(view), Draft::Template(t)) = (view.upgrade(), &*data.borrow()) {
                let state = serde_json::json!({"area":t.content_area,"parts":t.placements.as_ref().unwrap().iter().map(|p|serde_json::json!({"name":p.kind.label(),"rect":p.rect})).collect::<Vec<_>>(),"selected":if selection.get(){Some(selected.get().label())}else{None},"guides":*guides.borrow()});
                use webkit6::prelude::*;
                view.evaluate_javascript(
                    &format!("window.templatePreview?.({state});"),
                    None,
                    None,
                    adw::gio::Cancellable::NONE,
                    |_| {},
                );
            }
        })
    };
    for (i, button) in reference_buttons.iter().enumerate() {
        let r = reference.clone();
        let redraw = sync.clone();
        let buttons = reference_buttons
            .iter()
            .map(|b| b.downgrade())
            .collect::<Vec<_>>();
        button.connect_clicked(move |_| {
            r.set(i);
            for (j, b) in buttons.iter().enumerate() {
                if let Some(b) = b.upgrade() {
                    b.set_active(j == i);
                }
            }
            redraw();
        });
    }
    let s = selected.clone();
    let update = sync.clone();
    let active = selection.clone();
    choice.connect_selected_notify(move |c| {
        active.set(true);
        s.set(ComponentKind::ALL[c.selected() as usize]);
        update();
    });
    let (d, s, active, change, update) = (
        data.clone(),
        selected.clone(),
        selection.clone(),
        dirty.clone(),
        sync.clone(),
    );
    // Keep removed placements only for the lifetime of this draft. Their
    // geometry, style and layer position survive a deliberate re-add.
    let removed = RefCell::new(std::collections::HashMap::new());
    let capture = capture_before_drag.clone();
    let in_drag = dragging.clone();
    let lines = guides.clone();
    let focus = canvas.downgrade();
    component_action.connect_clicked(move |_| {
        if in_drag.get() {
            return;
        }
        if let Some(canvas) = focus.upgrade() {
            canvas.grab_focus();
        }
        capture();
        let kind = s.get();
        if let Draft::Template(t) = &mut *d.borrow_mut() {
            let parts = t.placements.as_mut().unwrap();
            if let Some(index) = parts.iter().position(|p| p.kind == kind) {
                removed.borrow_mut().insert(kind, (index, parts.remove(index)));
            } else if let Some((index, part)) = removed.borrow().get(&kind).cloned() {
                parts.insert(index.min(parts.len()), part);
            } else {
                parts.push(lectern::design_authoring::component(kind));
            }
        }
        active.set(true);
        lines.borrow_mut().clear();
        change.set(true);
        capture();
        update();
    });
    for (i, c) in coords.iter().enumerate() {
        let (d, s, lock, change) = (
            data.clone(),
            selected.clone(),
            syncing.clone(),
            dirty.clone(),
        );
        let reference = reference.clone();
        let redraw = Rc::downgrade(&sync);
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
                        0 => {
                            p.rect.x = c.value() - p.rect.width * (reference.get() % 3) as f64 / 2.0
                        }
                        1 => {
                            p.rect.y =
                                c.value() - p.rect.height * (reference.get() / 3) as f64 / 2.0
                        }
                        2 => {
                            let anchor =
                                p.rect.x + p.rect.width * (reference.get() % 3) as f64 / 2.0;
                            p.rect.width = c.value();
                            p.rect.x = anchor - p.rect.width * (reference.get() % 3) as f64 / 2.0;
                        }
                        _ => {
                            let anchor =
                                p.rect.y + p.rect.height * (reference.get() / 3) as f64 / 2.0;
                            p.rect.height = c.value();
                            p.rect.y = anchor - p.rect.height * (reference.get() / 3) as f64 / 2.0;
                        }
                    }
                }
            }
            change.set(true);
            if let Some(redraw) = redraw.upgrade() {
                redraw();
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
    let keys = gtk::EventControllerKey::new();
    let (d, s, active, change, update, lines) = (
        data.clone(),
        selected.clone(),
        selection.clone(),
        dirty.clone(),
        sync.clone(),
        guides.clone(),
    );
    let dimensions = base.dimensions;
    let action = component_action.downgrade();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        use gtk::gdk::{Key, ModifierType as M};
        if !active.get()
            || modifiers.intersects(
                M::CONTROL_MASK | M::META_MASK | M::ALT_MASK | M::SHIFT_MASK | M::SUPER_MASK,
            )
        {
            return adw::glib::Propagation::Proceed;
        }
        if matches!(key, Key::Delete | Key::KP_Delete) {
            // Repeated Delete must never toggle an absent component back on.
            let present = matches!(&*d.borrow(), Draft::Template(t)
                if t.placements.as_ref().unwrap().iter().any(|p| p.kind == s.get()));
            if present && let Some(button) = action.upgrade() {
                button.emit_clicked();
                return adw::glib::Propagation::Stop;
            }
            return adw::glib::Propagation::Proceed;
        }
        use lectern::editor::NudgeDirection as N;
        let direction = match key {
            Key::Left => N::Left,
            Key::Right => N::Right,
            Key::Up => N::Up,
            Key::Down => N::Down,
            _ => return adw::glib::Propagation::Proceed,
        };
        if let Draft::Template(t) = &mut *d.borrow_mut() {
            if let Some(p) = t
                .placements
                .as_mut()
                .unwrap()
                .iter_mut()
                .find(|p| p.kind == s.get())
            {
                let next = lectern::design_authoring::nudge(p.rect, dimensions, direction);
                if p.rect != next {
                    p.rect = next;
                    change.set(true);
                }
            }
        }
        lines.borrow_mut().clear();
        update();
        adw::glib::Propagation::Stop
    });
    canvas.add_controller(keys);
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
    let drag_active = dragging.clone();
    drag.connect_drag_begin(move |_, x, y| {
        capture_before_drag();
        drag_active.set(true);
        let Some(ca) = ca.upgrade() else {
            return;
        };
        ca.grab_focus();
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
    let (snap_enabled, reference, snap_guides) =
        (snap_enabled.clone(), reference.clone(), guides.clone());
    drag.connect_drag_update(move |gesture, dx, dy| {
        let Some(ca) = ca.upgrade() else {
            return;
        };
        if let Some((r, resize)) = st.get() {
            if ca.width() <= 0 || ca.height() <= 0 {
                return;
            }
            if let Draft::Template(t) = &mut *d.borrow_mut() {
                let others = t
                    .placements
                    .as_ref()
                    .unwrap()
                    .iter()
                    .filter(|p| p.kind != s.get())
                    .map(|p| p.rect)
                    .collect::<Vec<_>>();
                if let Some(p) = t
                    .placements
                    .as_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|p| p.kind == s.get())
                {
                    let (_, _, w, h) = paper_size(ca.width() as f64, ca.height() as f64);
                    let (next, lines) = lectern::design_authoring::drag_snapped(
                        r,
                        dx / w,
                        dy / h,
                        resize,
                        &others,
                        reference.get(),
                        [6.0 / w, 6.0 / h],
                        snap_enabled.get(),
                        gesture
                            .current_event_state()
                            .contains(gtk::gdk::ModifierType::ALT_MASK),
                    );
                    *snap_guides.borrow_mut() = lines;
                    p.rect = next;
                }
            }
            change.set(true);
            update();
        }
    });
    let cancelled = dragging.clone();
    drag.connect_cancel(move |_, _| cancelled.set(false));
    let lines = guides.clone();
    let redraw = sync.clone();
    drag.connect_drag_end(move |_, _, _| {
        dragging.set(false);
        lines.borrow_mut().clear();
        redraw();
    });
    canvas.add_controller(drag);
    use webkit6::prelude::*;
    let redraw = sync.clone();
    view.connect_load_changed(move |_, event| {
        if event == webkit6::LoadEvent::Finished {
            redraw();
        }
    });
    sync();

    sync
}
