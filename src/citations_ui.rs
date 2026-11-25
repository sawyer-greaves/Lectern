//! Local bibliography settings. File selection and Apply never execute BibTeX.
use adw::{gio, glib, gtk, prelude::*};
use lectern::{
    citations::{self, Bibliography, Style},
    model::{AssetSource, Deck, LinkedAsset},
};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
};
pub struct Draft {
    pub bibliography: Option<Bibliography>,
    pub asset: Option<LinkedAsset>,
    pub copy: bool,
    pub references: bool,
    pub insert: Option<String>,
}
fn rows(list: &gtk::ListBox, source: &Option<Bibliography>, query: &str) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
    let Some(b) = source else {
        return;
    };
    let query = query.to_lowercase();
    for e in b
        .entries
        .iter()
        .filter(|e| {
            format!(
                "{} {} {}",
                e.key,
                e.fields.get("title").map(String::as_str).unwrap_or(""),
                e.fields.get("author").map(String::as_str).unwrap_or("")
            )
            .to_lowercase()
            .contains(&query)
        })
        .take(50)
    {
        let row = gtk::ListBoxRow::new();
        row.set_widget_name(&e.key);
        let text = format!(
            "{} · {}",
            e.key,
            citations::plain(
                e.fields
                    .get("title")
                    .map(String::as_str)
                    .unwrap_or("Untitled reference")
            )
        );
        let label = gtk::Label::new(Some(&text));
        label.set_xalign(0.0);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        label.set_max_width_chars(65);
        label.set_margin_top(6);
        label.set_margin_bottom(6);
        label.set_margin_start(6);
        row.set_child(Some(&label));
        list.append(&row);
    }
}
pub async fn edit(
    window: &adw::ApplicationWindow,
    deck: &Deck,
    directory: Option<PathBuf>,
    source_error: String,
) -> Option<Draft> {
    let dialog = adw::Dialog::new();
    dialog.set_title("Citations");
    dialog.set_content_width(640);
    dialog.set_content_height(700);
    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_show_end_title_buttons(false);
    header.set_show_start_title_buttons(false);
    header.set_title_widget(Some(&adw::WindowTitle::new("Citations", "")));
    let cancel = gtk::Button::with_label("Cancel");
    let apply = gtk::Button::with_label("Apply");
    let insert = gtk::Button::with_label("Insert citation");
    apply.add_css_class("raised");
    insert.add_css_class("raised");
    insert.set_sensitive(false);
    insert.set_tooltip_text(Some(
        "Apply settings and append to the selected text object, or create a new text object",
    ));
    header.pack_start(&cancel);
    header.pack_end(&insert);
    header.pack_end(&apply);
    toolbar.add_top_bar(&header);
    let result = Rc::new(Cell::new(None::<&'static str>));
    let closed = result.clone();
    dialog.connect_closed(move |_| {
        if closed.get().is_none() {
            closed.set(Some("cancel"));
        }
    });
    for (button, response) in [(&cancel, "cancel"), (&apply, "apply"), (&insert, "insert")] {
        let result = result.clone();
        let weak = dialog.downgrade();
        button.connect_clicked(move |_| {
            result.set(Some(response));
            if let Some(d) = weak.upgrade() {
                d.close();
            }
        });
    }
    let body = gtk::Box::new(gtk::Orientation::Vertical, 12);
    body.set_margin_start(16);
    body.set_margin_end(16);
    body.set_margin_top(16);
    body.set_margin_bottom(16);
    let help = gtk::Label::new(Some(
        "Use \\cite{key} in ordinary text outside math/code. Linked files refresh automatically.",
    ));
    help.set_wrap(true);
    help.set_xalign(0.0);
    body.append(&help);
    let form = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&form)
        .build();
    body.append(&scroll);
    toolbar.set_content(Some(&body));
    dialog.set_child(Some(&toolbar));
    let source = Rc::new(RefCell::new(deck.bibliography.clone()));
    let asset = Rc::new(RefCell::new(
        deck.bibliography
            .as_ref()
            .and_then(|b| deck.assets.iter().find(|a| a.id == b.asset_id))
            .cloned(),
    ));
    let status = gtk::Label::new(None);
    status.set_wrap(true);
    status.set_xalign(0.0);
    status.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    status.set_max_width_chars(65);
    status.set_widget_name("citations-source-status");
    if !source_error.is_empty() {
        status.add_css_class("error");
    }
    let path = asset
        .borrow()
        .as_ref()
        .map(|a| match &a.source {
            AssetSource::Project { path }
            | AssetSource::External { path }
            | AssetSource::Owned { path } => path.clone(),
        })
        .unwrap_or("No bibliography selected".into());
    status.set_tooltip_text(Some(&path));
    let shown = std::path::Path::new(&path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&path);
    status.set_text(&if !source_error.is_empty() {
        format!(
            "{source_error}\nLast validated references are retained. Choose / relink to recover."
        )
    } else if asset.borrow().is_none() {
        "No bibliography selected".into()
    } else {
        format!(
            "{} · {shown}",
            if asset
                .borrow()
                .as_ref()
                .is_some_and(|a| matches!(a.source, AssetSource::Owned { .. }))
            {
                "Project copy"
            } else {
                "Linked bibliography"
            }
        )
    });
    form.append(&status);
    let choose = gtk::Button::with_label("Choose / relink BibTeX");
    choose.set_widget_name("citations-choose");
    form.append(&choose);
    let copy = gtk::CheckButton::with_label("Keep a project copy");
    copy.set_widget_name("citations-copy");
    let owned = asset
        .borrow()
        .as_ref()
        .is_some_and(|a| matches!(a.source, AssetSource::Owned { .. }));
    copy.set_active(owned);
    copy.set_sensitive(!owned);
    copy.set_tooltip_text(Some("Copy the selected original into this project. Unsaved presentations will be saved first. To replace an existing project copy with a link, choose the external file again."));
    form.append(&copy);
    let style = gtk::DropDown::from_strings(&["IEEE · numbered", "APA 7 · author–year"]);
    style.set_widget_name("citations-style");
    style.set_selected(
        if source
            .borrow()
            .as_ref()
            .is_some_and(|b| b.style == Style::Apa)
        {
            1
        } else {
            0
        },
    );
    form.append(&style);
    let generate = gtk::CheckButton::with_label("Generate References slide");
    generate.set_widget_name("citations-generate");
    generate.set_active(
        source
            .borrow()
            .as_ref()
            .is_some_and(|b| b.references_slide.is_some()),
    );
    generate.set_tooltip_text(Some("Creates a derived slide at the end, and keeps only cited references up to date. A very long list must fit one slide; export reports overflow."));
    form.append(&generate);
    let remove = gtk::Button::with_label("Remove bibliography");
    remove.add_css_class("destructive-action");
    form.append(&remove);
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some(
        "Find citation key, title or author · first 50 matches",
    ));
    search.set_widget_name("citations-search");
    form.append(&search);
    let list = gtk::ListBox::new();
    list.set_widget_name("citations-entries");
    list.set_selection_mode(gtk::SelectionMode::Single);
    list.add_css_class("boxed-list");
    let matches = gtk::ScrolledWindow::builder()
        .min_content_height(110)
        .max_content_height(160)
        .propagate_natural_height(true)
        .child(&list)
        .build();
    form.append(&matches);
    let preview = gtk::Label::new(Some("Select an entry to preview its reference."));
    preview.set_widget_name("citations-preview");
    preview.set_wrap(true);
    preview.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    preview.set_xalign(0.0);
    preview.set_selectable(true);
    preview.set_max_width_chars(65);
    body.append(&preview);
    let issue = citations::Context::new(deck, None).missing;
    if !issue.is_empty() {
        let error = gtk::Label::new(Some(&format!(
            "Unknown citation keys: {}",
            issue.join(", ")
        )));
        error.set_wrap(true);
        error.set_xalign(0.0);
        error.add_css_class("error");
        form.append(&error);
    }
    rows(&list, &source.borrow(), "");
    let (entries, l) = (source.clone(), list.downgrade());
    search.connect_search_changed(move |s| {
        if let Some(l) = l.upgrade() {
            rows(&l, &entries.borrow(), &s.text());
        }
    });
    let selected = Rc::new(RefCell::new(None::<String>));
    let (data, selected_key, p, parent, deck_for_preview, style_control) = (
        source.clone(),
        selected.clone(),
        preview.downgrade(),
        insert.downgrade(),
        deck.clone(),
        style.downgrade(),
    );
    let update: Rc<dyn Fn()> = Rc::new(move || {
        let (Some(parent), Some(p)) = (parent.upgrade(), p.upgrade()) else {
            return;
        };
        let b = data.borrow().clone();
        let key = selected_key.borrow().clone();
        parent.set_sensitive(b.is_some() && key.is_some());
        if let (Some(mut b), Some(key)) = (b, key) {
            b.style = if style_control.upgrade().is_some_and(|s| s.selected() == 1) {
                Style::Apa
            } else {
                Style::Ieee
            };
            let mut deck = deck_for_preview.clone();
            deck.bibliography = Some(b.clone());
            let mut context = citations::Context::new(&deck, Some(&b.entries));
            if !context.cited.contains(&key) {
                context.cited.push(key.clone());
            }
            if let Some(e) = b.entries.iter().find(|e| e.key == key) {
                let html = citations::reference(e, b.style, "")
                    .replace("<em>", "<i>")
                    .replace("</em>", "</i>");
                p.set_markup(&format!(
                    "{} {html}",
                    lectern::render::escape(&context.label(&[key]))
                ));
            }
        } else {
            p.set_text("Select an entry to preview its reference.");
        }
    });
    let (select, u) = (selected.clone(), update.clone());
    list.connect_row_selected(move |_, row| {
        *select.borrow_mut() = row.map(|r| r.widget_name().to_string());
        u();
    });
    let u = update.clone();
    style.connect_selected_notify(move |_| u());
    let (s, a, l, p, c) = (
        source.clone(),
        asset.clone(),
        list.downgrade(),
        status.downgrade(),
        copy.downgrade(),
    );
    remove.connect_clicked(move |_| {
        s.borrow_mut().take();
        a.borrow_mut().take();
        if let Some(l) = l.upgrade() {
            rows(&l, &None, "");
        }
        if let Some(p) = p.upgrade() {
            p.remove_css_class("error");
            p.set_text("No bibliography selected");
        }
        if let Some(c) = c.upgrade() {
            c.set_sensitive(true);
        }
    });
    let (data, a, parent, w, l, label, mode, search) = (
        source.clone(),
        asset.clone(),
        apply.downgrade(),
        window.downgrade(),
        list.downgrade(),
        status.downgrade(),
        copy.downgrade(),
        search.downgrade(),
    );
    let insert_control = insert.downgrade();
    let finish = update.clone();
    choose.connect_clicked(move |button| {
        let (Some(parent), Some(window)) = (parent.upgrade(), w.upgrade()) else {
            return;
        };
        parent.set_sensitive(false);
        if let Some(insert) = insert_control.upgrade() {
            insert.set_sensitive(false);
        }
        button.set_sensitive(false);
        let (data, a, l, label, mode, search, button, directory) = (
            data.clone(),
            a.clone(),
            l.clone(),
            label.clone(),
            mode.clone(),
            search.clone(),
            button.downgrade(),
            directory.clone(),
        );
        let finish = finish.clone();
        glib::spawn_future_local(async move {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some("BibTeX · .bib, .bibtex"));
            filter.add_suffix("bib");
            filter.add_suffix("bibtex");
            let filters = gio::ListStore::new::<gtk::FileFilter>();
            filters.append(&filter);
            let picker = gtk::FileDialog::builder()
                .title("Choose bibliography")
                .modal(true)
                .filters(&filters)
                .build();
            match picker.open_future(Some(&window)).await {
                Ok(file) => {
                    let result = if let Some(path) = file.path() {
                        gio::spawn_blocking(move || {
                            let asset = citations::asset_for_path(&path, directory.as_deref())?;
                            let entries = citations::load(&path)?;
                            Ok::<_, String>((asset, entries, path))
                        })
                        .await
                        .unwrap_or_else(|_| Err("Bibliography loading stopped.".into()))
                    } else {
                        Err("Choose a local BibTeX file.".into())
                    };
                    match result {
                        Ok((asset, entries, path)) => {
                            *data.borrow_mut() = Some(Bibliography {
                                asset_id: asset.id.clone(),
                                style: Style::Ieee,
                                entries,
                                references_slide: None,
                            });
                            *a.borrow_mut() = Some(asset);
                            if let Some(l) = l.upgrade() {
                                rows(
                                    &l,
                                    &data.borrow(),
                                    search
                                        .upgrade()
                                        .as_ref()
                                        .map(|s| s.text())
                                        .as_deref()
                                        .unwrap_or(""),
                                );
                            }
                            if let Some(label) = label.upgrade() {
                                label.remove_css_class("error");
                                label.set_tooltip_text(Some(&path.display().to_string()));
                                label.set_text(&format!(
                                    "Selected bibliography · {}",
                                    path.file_name()
                                        .and_then(|s| s.to_str())
                                        .unwrap_or("BibTeX")
                                ));
                            }
                            if let Some(mode) = mode.upgrade() {
                                mode.set_sensitive(true);
                            }
                        }
                        Err(e) => {
                            if let Some(label) = label.upgrade() {
                                label.add_css_class("error");
                                label.set_text(&e);
                            }
                        }
                    }
                }
                Err(e)
                    if e.matches(gtk::DialogError::Cancelled)
                        || e.matches(gtk::DialogError::Dismissed) =>
                {
                    ()
                }
                Err(e) => {
                    if let Some(label) = label.upgrade() {
                        label.add_css_class("error");
                        label.set_text(&e.to_string());
                    }
                }
            }
            parent.set_sensitive(true);
            finish();
            if let Some(b) = button.upgrade() {
                b.set_sensitive(true);
            }
        });
    });
    dialog.present(Some(window));
    while result.get().is_none() {
        glib::timeout_future(std::time::Duration::from_millis(50)).await;
    }
    let response = result.get().unwrap_or("cancel");
    if response != "apply" && response != "insert" {
        return None;
    }
    let mut bibliography = source.borrow().clone();
    if let Some(b) = &mut bibliography {
        b.style = if style.selected() == 1 {
            Style::Apa
        } else {
            Style::Ieee
        };
    }
    Some(Draft {
        bibliography,
        asset: asset.borrow().clone(),
        copy: copy.is_active(),
        references: generate.is_active(),
        insert: if response == "insert" {
            selected.borrow().clone()
        } else {
            None
        },
    })
}
