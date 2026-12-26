//! Native startup chooser. Paths stay in the local profile, outside the deck.
use adw::{gtk, prelude::*};
use lectern::startup::Recent;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

pub enum Choice {
    New,
    Open,
    Recent(PathBuf),
    Forget(PathBuf),
}

pub async fn choose(window: &adw::ApplicationWindow, entries: Vec<Recent>) -> Choice {
    let dialog = adw::AlertDialog::new(Some("Lectern"), None);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 10);
    content.set_size_request(400, -1);
    let title = gtk::Label::new(Some("Recent projects"));
    title.set_xalign(0.);
    title.add_css_class("heading");
    content.append(&title);
    let result = Rc::new(RefCell::new(None));
    if entries.is_empty() {
        let empty = gtk::Label::new(Some("Projects you open or save will appear here."));
        empty.add_css_class("dim-label");
        empty.set_wrap(true);
        empty.set_margin_top(16);
        empty.set_margin_bottom(16);
        content.append(&empty);
    } else {
        let list = gtk::ListBox::new();
        list.add_css_class("boxed-list");
        list.set_selection_mode(gtk::SelectionMode::None);
        for entry in entries {
            let row = adw::ActionRow::new();
            row.set_use_markup(false);
            row.set_title(if entry.title.trim().is_empty() { "Untitled presentation" } else { &entry.title });
            row.set_title_lines(1);
            let folder = entry.directory.to_string_lossy();
            let display = entry.directory.strip_prefix(adw::glib::home_dir())
                .map(|relative| format!("~/{}", relative.display()))
                .unwrap_or_else(|_| folder.to_string());
            row.set_subtitle(&display);
            row.set_subtitle_lines(1);
            row.set_tooltip_text(Some(&folder));
            row.set_activatable(true);
            row.add_prefix(&gtk::Image::from_icon_name("folder-symbolic"));
            let remove = gtk::Button::from_icon_name("window-close-symbolic");
            remove.set_valign(gtk::Align::Center);
            remove.add_css_class("flat");
            remove.set_tooltip_text(Some("Remove from recent projects"));
            row.add_suffix(&remove);
            let weak = dialog.downgrade();
            let selected = result.clone();
            let path = entry.directory;
            let forget = path.clone();
            remove.connect_clicked(move |_| {
                selected.replace(Some(Choice::Forget(forget.clone())));
                if let Some(d) = weak.upgrade() { d.close(); }
            });
            let weak = dialog.downgrade();
            let selected = result.clone();
            row.connect_activated(move |_| {
                selected.replace(Some(Choice::Recent(path.clone())));
                if let Some(d) = weak.upgrade() { d.close(); }
            });
            list.append(&row);
        }
        let scroll = gtk::ScrolledWindow::builder().child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true).max_content_height(320).build();
        content.append(&scroll);
    }
    dialog.set_extra_child(Some(&content));
    dialog.add_responses(&[("new", "New"), ("open", "Open…")]);
    dialog.set_response_appearance("open", adw::ResponseAppearance::Suggested);
    dialog.set_close_response("new");
    let response = dialog.choose_future(Some(window)).await;
    result.take().unwrap_or(if response == "open" { Choice::Open } else { Choice::New })
}
