//! Draft design selection actions and explicit personal-library deletion.
use adw::{gio, gtk, prelude::*};
use lectern::model::Deck;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

fn selected_design(
    data: &lectern::customization::Designs,
    choice: &gtk::DropDown,
    palette: bool,
) -> lectern::customization::Imported {
    use lectern::{customization::Imported, design_authoring};
    let i = choice.selected() as usize;
    let mut d = Deck::blank();
    d.designs = data.clone();
    if palette {
        if i < 2 {
            d.theme_id = lectern::customization::THEMES[i].0.into();
            Imported::Palette(design_authoring::theme(&d))
        } else {
            Imported::Palette(data.palettes[i - 2].clone())
        }
    } else if i < 2 {
        d.template.id = if i == 0 { "blank" } else { "academic" }.into();
        Imported::Template(design_authoring::template(&d))
    } else {
        Imported::Template(data.templates[i - 2].clone())
    }
}
fn refresh_choices(
    choice: &gtk::DropDown,
    data: &lectern::customization::Designs,
    palette: bool,
    id: &str,
) {
    let names: Vec<String> = if palette {
        lectern::customization::THEMES
            .iter()
            .map(|(_, n)| n.to_string())
            .chain(data.palettes.iter().map(|p| p.name.clone()))
            .collect()
    } else {
        ["Blank".into(), "Academic".into()]
            .into_iter()
            .chain(data.templates.iter().map(|p| p.name.clone()))
            .collect()
    };
    let names = lectern::customization::display_names(names);
    choice.set_model(Some(&gtk::StringList::new(
        &names.iter().map(String::as_str).collect::<Vec<_>>(),
    )));
    choice.set_selected(if palette {
        data.palettes
            .iter()
            .position(|p| p.id == id)
            .map_or(0, |i| i as u32 + 2)
    } else {
        data.templates
            .iter()
            .position(|p| p.id == id)
            .map_or(u32::from(id == "academic"), |i| i as u32 + 2)
    });
}
fn bundled(design: &lectern::customization::Imported) -> bool {
    use lectern::customization::Imported;
    let b = lectern::customization::bundled_designs();
    match design {
        Imported::Palette(p) => b.palettes.contains(p),
        Imported::Template(t) => b.templates.contains(t),
    }
}
pub(crate) fn management(
    fields: &gtk::Box,
    window: &adw::ApplicationWindow,
    parent: &adw::AlertDialog,
    deck: &Deck,
    palette: bool,
    data: Rc<RefCell<lectern::customization::Designs>>,
    imports: Rc<RefCell<Vec<lectern::customization::DesignChange>>>,
    choice: gtk::DropDown,
    status: gtk::Label,
    directory: Option<PathBuf>,
) {
    use lectern::customization::{DesignChange, Imported};
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    fields.append(&row);
    for (title, new) in [("New", true), ("Edit", false)] {
        let button = gtk::Button::with_label(title);
        row.append(&button);
        let (window, parent, deck, data, imports, choice, status, directory) = (
            window.clone(),
            parent.clone(),
            deck.clone(),
            data.clone(),
            imports.clone(),
            choice.clone(),
            status.clone(),
            directory.clone(),
        );
        button.connect_clicked(move |_| {
            let (window,parent,mut preview,data,imports,choice,status,directory)=(
                window.clone(),parent.clone(),deck.clone(),data.clone(),imports.clone(),
                choice.clone(),status.clone(),directory.clone(),
            );
            let embedded=deck.designs.clone();
            parent.set_response_enabled("apply",false);
            adw::glib::spawn_future_local(async move {
                if new {
                    if palette {preview.theme_id="lectern-default".into();}
                    else {preview.template.id="blank".into();}
                } else {
                    preview.designs=data.borrow().clone();
                    if choice.selected()<2 {
                        if palette {preview.theme_id=lectern::customization::THEMES[choice.selected()as usize].0.into();}
                        else {preview.template.id=if choice.selected()==0{"blank"}else{"academic"}.into();}
                    } else {match selected_design(&data.borrow(),&choice,palette) {
                        Imported::Palette(p)=>{
                            preview.theme_id=p.id.clone();
                            if !preview.designs.palettes.iter().any(|v|v.id==p.id) {
                                preview.designs.palettes.push(p);
                            }
                        }
                        Imported::Template(t)=>{
                            preview.template.id=t.id.clone();
                            if !preview.designs.templates.iter().any(|v|v.id==t.id) {
                                preview.designs.templates.push(t);
                            }
                        }
                    }}
                }
                let original=if !new&&choice.selected()>=2 {let d=selected_design(&data.borrow(),&choice,palette);(!d.is_bundled()).then_some(d)}else{None};
                if let Some(design)=crate::design_editor_ui::edit(&window,&preview,palette,directory).await {
                    // The selector catalog may exceed project limits because it combines
                    // embedded, personal and bundled sources. Validate the actual project.
                    let change=DesignChange{expected:original.filter(|old|old.id()==design.id()),value:design.clone()};
                    let result=(|| {
                        let mut checked=embedded;
                        for staged in imports.borrow().iter() {staged.apply(&mut checked)?;}
                        change.apply(&mut checked)?;Ok::<_,String>(design.id().to_string())
                    })();
                    match result {
                        Ok(id)=>{
                            match &design {
                                Imported::Palette(p)=>{let mut all=data.borrow_mut();if let Some(old)=all.palettes.iter_mut().find(|v|v.id==p.id){*old=p.clone();}else{all.palettes.push(p.clone());}},
                                Imported::Template(t)=>{let mut all=data.borrow_mut();if let Some(old)=all.templates.iter_mut().find(|v|v.id==t.id){*old=t.clone();}else{all.templates.push(t.clone());}},
                            }
                            imports.borrow_mut().push(change);
                            refresh_choices(&choice,&data.borrow(),palette,&id);
                            status.set_label("Design ready. Apply saves it to this presentation and your library; Cancel discards it.");
                        }
                        Err(e)=>status.set_label(&e),
                    }
                }
                parent.set_response_enabled("apply",true);
            });
        });
    }
    let export = gtk::Button::with_label("Export");
    row.append(&export);
    let (window1, data1, choice1, status1) =
        (window.clone(), data.clone(), choice.clone(), status.clone());
    export.connect_clicked(move |_| {
        let (window, status) = (window1.clone(), status1.clone());
        let design = selected_design(&data1.borrow(), &choice1, palette);
        adw::glib::spawn_future_local(async move {
            let (id, bytes) = match design {
                Imported::Palette(p) => (p.id.clone(), serde_json::to_vec_pretty(&p)),
                Imported::Template(t) => (t.id.clone(), serde_json::to_vec_pretty(&t)),
            };
            let result = async {
                let bytes = bytes.map_err(|e| e.to_string())?;
                let picker = gtk::FileDialog::builder()
                    .title("Export design")
                    .initial_name(format!("{id}.json"))
                    .build();
                let file = match picker.save_future(Some(&window)).await {
                    Ok(f) => f,
                    Err(e)
                        if e.matches(gtk::DialogError::Dismissed)
                            || e.matches(gtk::DialogError::Cancelled) =>
                    {
                        return Ok(false);
                    }
                    Err(e) => return Err(e.to_string()),
                };
                let path = file.path().ok_or("Choose a local destination")?;
                gio::spawn_blocking(move || {
                    lectern::export::Destination::inspect(&path)?.write(&bytes)
                })
                .await
                .map_err(|_| "Export stopped")??;
                Ok::<_, String>(true)
            }
            .await;
            match result {
                Ok(true) => {
                    status.set_label("Design exported. Original definitions are unchanged.")
                }
                Ok(false) => (),
                Err(e) => status.set_label(&e),
            }
        });
    });
    let delete = gtk::Button::with_label("Delete");
    row.append(&delete);
    delete.add_css_class("destructive-action");
    delete.set_tooltip_text(Some("Removes only your personal library entry. Saved and open presentations keep their embedded definition. Bundled designs cannot be deleted."));
    let refresh: Rc<dyn Fn()> = {
        let (choice, data, delete) = (choice.downgrade(), data.clone(), delete.downgrade());
        Rc::new(move || {
            let (Some(choice), Some(delete)) = (choice.upgrade(), delete.upgrade()) else {
                return;
            };
            let active = choice.selected() >= 2 && choice.selected() != gtk::INVALID_LIST_POSITION;
            delete.set_sensitive(
                active && !bundled(&selected_design(&data.borrow(), &choice, palette)),
            );
        })
    };
    let refresh2 = refresh.clone();
    choice.connect_selected_notify(move |_| refresh2());
    refresh();
    let embedded = deck.designs.clone();
    let (window, data, imports, choice, status) = (
        window.clone(),
        data.clone(),
        imports.clone(),
        choice.clone(),
        status.clone(),
    );
    delete.connect_clicked(move |_| {
        let (window,data,imports,choice,status,embedded)=(window.clone(),data.clone(),imports.clone(),choice.clone(),status.clone(),embedded.clone());
        let design=selected_design(&data.borrow(),&choice,palette);
        adw::glib::spawn_future_local(async move {
            if choice.selected()<2 || bundled(&design) {return;}
            let confirm=adw::AlertDialog::new(Some("Delete from personal library?"),Some("This takes effect immediately. Open and saved presentations keep their embedded design; Apply can remember it again. Cancel in the parent dialog does not restore a deleted library entry."));
            confirm.add_responses(&[("cancel","Cancel"),("delete","Delete")]);
            confirm.set_response_appearance("delete",adw::ResponseAppearance::Destructive);
            confirm.set_close_response("cancel");
            if confirm.choose_future(Some(&window)).await!="delete" {return;}
            let reviewed=design.clone();
            let expected=imports.borrow().iter().find(|d|d.value.id()==design.id()).and_then(|d|d.expected.clone()).unwrap_or(design);
            let result=gio::spawn_blocking(move ||lectern::design_library::forget(&lectern::design_library::path(),expected))
                .await.unwrap_or_else(|_|Err("Library deletion stopped".into()));
            match result {
                Ok(())=>{
                    let id=match &reviewed {Imported::Palette(p)=>&p.id,Imported::Template(t)=>&t.id};
                    imports.borrow_mut().retain(|d|d.value.id()!=reviewed.id());
                    let retained=embedded.palettes.iter().any(|p|&p.id==id)||embedded.templates.iter().any(|t|&t.id==id);
                    if retained {let mut all=data.borrow_mut();if let Some(original)=embedded.palettes.iter().find(|p|&p.id==id){if let Some(row)=all.palettes.iter_mut().find(|p|&p.id==id){*row=original.clone();}}if let Some(original)=embedded.templates.iter().find(|t|&t.id==id){if let Some(row)=all.templates.iter_mut().find(|t|&t.id==id){*row=original.clone();}}}
                    if !retained {
                        {let mut all=data.borrow_mut();all.palettes.retain(|p|&p.id!=id);all.templates.retain(|t|&t.id!=id);}
                        refresh_choices(&choice,&data.borrow(),palette,"");
                    }
                    status.set_label(if retained {"Removed from your library. This presentation retains its design; Apply remembers it again."}else{"Removed from your library and draft choices. Saved presentations retain their own definitions."});
                }
                Err(e)=>status.set_label(&e),
            }
        });
    });
}
