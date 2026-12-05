//! Group presentation design choices without adding a selectable separator item.
use adw::{gtk, prelude::*};
use lectern::customization::{Designs, Imported, THEMES, display_names};
use std::{cell::RefCell, rc::Rc};

pub fn refill(
    choice: &gtk::DropDown,
    catalog: &Rc<RefCell<Designs>>,
    palette: bool,
    selected_id: &str,
) {
    let (names, boundary, selected) = {
        let mut data = catalog.borrow_mut();
        let (names, boundary, selected) = if palette {
            data.palettes
                .sort_by_key(|p| !Imported::Palette(p.clone()).is_bundled());
            let builtin = data
                .palettes
                .iter()
                .take_while(|p| Imported::Palette((*p).clone()).is_bundled())
                .count();
            let names = THEMES
                .iter()
                .map(|(_, name)| name.to_string())
                .chain(data.palettes.iter().map(|p| p.name.clone()))
                .collect();
            let selected = THEMES
                .iter()
                .position(|(id, _)| *id == selected_id)
                .or_else(|| {
                    data.palettes
                        .iter()
                        .position(|p| p.id == selected_id)
                        .map(|i| i + 2)
                })
                .unwrap_or(0);
            (names, builtin + 2, selected)
        } else {
            data.templates
                .sort_by_key(|t| !Imported::Template(t.clone()).is_bundled());
            let builtin = data
                .templates
                .iter()
                .take_while(|t| Imported::Template((*t).clone()).is_bundled())
                .count();
            let names = ["Blank".into(), "Lectern".into()]
                .into_iter()
                .chain(data.templates.iter().map(|t| t.name.clone()))
                .collect();
            let selected = data
                .templates
                .iter()
                .position(|t| t.id == selected_id)
                .map_or(usize::from(selected_id == "academic"), |i| i + 2);
            (names, builtin + 2, selected)
        };
        (display_names(names), boundary, selected)
    }; // Release the mutable catalog before GTK notifies selection listeners.
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, object| {
        let Some(item) = object.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let row = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let line = gtk::Separator::new(gtk::Orientation::Horizontal);
        line.set_widget_name("design-group-divider");
        line.set_margin_top(6);
        line.set_margin_bottom(6);
        let label = gtk::Label::new(None);
        label.set_xalign(0.0);
        label.set_hexpand(true);
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let check = gtk::Image::from_icon_name("object-select-symbolic");
        item.bind_property("selected", &check, "visible")
            .sync_create()
            .build();
        content.append(&label);
        content.append(&check);
        row.append(&line);
        row.append(&content);
        item.set_child(Some(&row));
    });
    factory.connect_bind(move |_, object| {
        let Some(item) = object.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let Some(row) = item.child() else {
            return;
        };
        if let Some(line) = row.first_child() {
            line.set_visible(item.position() as usize == boundary);
        }
        if let (Some(label), Some(value)) = (
            row.last_child()
                .and_then(|w| w.first_child())
                .and_then(|w| w.downcast::<gtk::Label>().ok()),
            item.item()
                .and_then(|v| v.downcast::<gtk::StringObject>().ok()),
        ) {
            label.set_label(&value.string());
        }
    });
    // Keep the closed control's standard GTK renderer; only popup rows have a line.
    let _notifications = choice.freeze_notify();
    choice.set_list_factory(Some(&factory));
    choice.set_model(Some(&gtk::StringList::new(
        &names.iter().map(String::as_str).collect::<Vec<_>>(),
    )));
    choice.set_selected(selected as u32);
}
