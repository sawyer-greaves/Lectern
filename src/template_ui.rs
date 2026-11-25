//! Native draft dialogs. Only Apply returns a validated document operation.
use std::{cell::RefCell, path::PathBuf, rc::Rc};
use adw::{gio, gtk, prelude::*};
use lectern::model::{Deck, LinkedAsset, Operation, Section, new_id};

fn entry(fields: &gtk::Box, label: &str, value: &str) -> gtk::Entry {
    let title = gtk::Label::new(Some(label)); title.set_xalign(0.0); fields.append(&title);
    let input = gtk::Entry::builder().text(value).max_length(512).build(); fields.append(&input); input
}
fn section_rows(list: &gtk::Box, draft: Rc<RefCell<Vec<Section>>>) {
    while let Some(child) = list.first_child() { list.remove(&child); }
    for (index, section) in draft.borrow().iter().enumerate() {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let title = gtk::Entry::builder().text(&section.title).max_length(512).hexpand(true).build();
        let id = section.id.clone(); let data = draft.clone();
        title.connect_changed(move |entry| { if let Some(section) = data.borrow_mut().iter_mut().find(|section| section.id == id) { section.title = entry.text().into(); } });
        row.append(&title);
        for (label, action) in [("↑", 0), ("↓", 1), ("−", 2)] {
            let button = gtk::Button::with_label(label);
            button.set_tooltip_text(Some(["Move section up", "Move section down", "Remove section and clear its slide assignments"][action]));
            button.set_sensitive(match action { 0 => index > 0, 1 => index + 1 < draft.borrow().len(), _ => true });
            let data = draft.clone(); let weak = list.downgrade();
            button.connect_clicked(move |_| {
                { let mut sections = data.borrow_mut();
                    match action { 0 => sections.swap(index,index-1), 1 => sections.swap(index,index+1), _ => { sections.remove(index); } }
                }
                if let Some(list) = weak.upgrade() { section_rows(&list,data.clone()); }
            });
            row.append(&button);
        }
        list.append(&row);
    }
}

struct DesignDraft {
    choice:gtk::DropDown,
    available:Rc<RefCell<lectern::customization::Designs>>,
    imported:Rc<RefCell<Vec<lectern::customization::DesignChange>>>,
}
impl DesignDraft {
    fn selected(&self,palette:bool)->String{
        let i=self.choice.selected() as usize;let data=self.available.borrow();
        if palette {if i<2 {lectern::customization::THEMES[i].0.into()}else{data.palettes[i-2].id.clone()}}
        else {match i{0=>"blank".into(),1=>"academic".into(),_=>data.templates[i-2].id.clone()}}
    }
    fn definitions(&self,deck:&Deck,id:&str,palette:bool)->Result<(lectern::customization::Designs,Vec<lectern::customization::DesignChange>),String>{
        use lectern::customization::Imported;
        let mut added=self.imported.borrow().clone();let data=self.available.borrow();
        if palette {if let Some(p)=data.palettes.iter().find(|p|p.id==id){added.push(lectern::customization::DesignChange::new(Imported::Palette(p.clone())));}}
        else if let Some(t)=data.templates.iter().find(|t|t.id==id){added.push(lectern::customization::DesignChange::new(Imported::Template(t.clone())));}
        let mut definitions=deck.designs.clone();for d in &added{d.apply(&mut definitions)?;}Ok((definitions,added))
    }
}
/// All reads populate a draft; only successful Apply writes the personal library.
fn design_selector(fields:&gtk::Box,window:&adw::ApplicationWindow,dialog:&adw::AlertDialog,deck:&Deck,palette:bool,library:lectern::customization::Designs,warning:String,directory:Option<PathBuf>)->DesignDraft{
    let (catalog,conflict)=lectern::design_library::selection_catalog(&deck.designs,&library);
    let data=Rc::new(RefCell::new(catalog));let imported=Rc::new(RefCell::new(Vec::<lectern::customization::DesignChange>::new()));
    let choice=gtk::DropDown::new(None::<gtk::StringList>,None::<gtk::Expression>);
    let refill=move |choice:&gtk::DropDown,d:&lectern::customization::Designs|{
        let names=lectern::customization::display_names(if palette {lectern::customization::THEMES.iter().map(|(_,name)|name.to_string()).chain(d.palettes.iter().map(|p|p.name.clone())).collect()}else{["Blank".into(),"Lectern".into()].into_iter().chain(d.templates.iter().map(|t|t.name.clone())).collect()});
        choice.set_model(Some(&gtk::StringList::new(&names.iter().map(String::as_str).collect::<Vec<_>>())));
    };refill(&choice,&data.borrow());
    choice.set_selected(if palette {lectern::customization::THEMES.iter().position(|(id,_)|*id==deck.theme_id).map(|i|i as u32).unwrap_or_else(||data.borrow().palettes.iter().position(|p|p.id==deck.theme_id).map_or(0,|i|i as u32+2))}else{data.borrow().templates.iter().position(|t|t.id==deck.template.id).map_or(u32::from(deck.template.id=="academic"),|i|i as u32+2)});
    fields.append(&choice);let import=gtk::Button::with_label(if palette {"Import theme"}else{"Import template"});fields.append(&import);
    let info=if !warning.is_empty(){warning}else if conflict{"A library design differs from this presentation's embedded version. The presentation version is retained; rename an edit to keep both.".into()}else{"Apply remembers imported/selected custom designs for future presentations and restarts. Save keeps this project self-contained.".into()};
    let status=gtk::Label::new(Some(&info));status.set_wrap(true);status.set_max_width_chars(55);fields.append(&status);
    crate::design_manager_ui::management(fields,window,dialog,deck,palette,data.clone(),imported.clone(),choice.clone(),status.clone(),directory);
    let data2=data.clone();let imports2=imported.clone();let base=deck.designs.clone();let staged_library=Rc::new(RefCell::new(library));let choice2=choice.clone();let window=window.clone();let parent=dialog.clone();
    import.connect_clicked(move |button|{
        let (data,imports,base,library,choice,window,parent,status,button)=(data2.clone(),imports2.clone(),base.clone(),staged_library.clone(),choice2.clone(),window.clone(),parent.clone(),status.clone(),button.clone());
        button.set_sensitive(false);parent.set_response_enabled("apply",false);
        adw::glib::spawn_future_local(async move{
            let filter=gtk::FileFilter::new();filter.set_name(Some("Lectern design · JSON"));filter.add_suffix("json");let filters=gio::ListStore::new::<gtk::FileFilter>();filters.append(&filter);
            let picker=gtk::FileDialog::builder().title(if palette {"Import color palette / theme"}else{"Import template"}).modal(true).filters(&filters).build();
            match picker.open_future(Some(&window)).await{
                Ok(file)=>{
                    let result=match file.path(){Some(path)=>gio::spawn_blocking(move||lectern::customization::read(&path)).await.unwrap_or_else(|_|Err("Design loading stopped.".into())),None=>Err("Choose a local design file.".into())};
                    let result=result.and_then(|design|{
                        use lectern::customization::Imported;
                        if matches!(&design,Imported::Palette(_))!=palette{return Err("Wrong design kind for this dialog.".into());}
                        let mut project=base;for d in imports.borrow().iter(){d.apply(&mut project)?;}let(id,_)=project.import(design.clone())?;
                        let mut saved=library.borrow().clone();saved.import(design.clone())?;
                        let (all,conflict)=lectern::design_library::catalog(&data.borrow(),&project);
                        if conflict{return Err("Design ID conflicts with a saved definition; change the imported ID.".into());}
                        *data.borrow_mut()=all;*library.borrow_mut()=saved;imports.borrow_mut().push(lectern::customization::DesignChange::new(design));Ok(id)
                    });
                    match result{Ok(id)=>{refill(&choice,&data.borrow());let d=data.borrow();choice.set_selected(if palette {d.palettes.iter().position(|p|p.id==id).unwrap() as u32+2}else{d.templates.iter().position(|t|t.id==id).unwrap() as u32+2});status.set_label("Validated. Apply saves to this presentation and your personal library.");},Err(e)=>status.set_label(&e)}
                },Err(e) if e.matches(gtk::DialogError::Dismissed)||e.matches(gtk::DialogError::Cancelled)=>(),Err(e)=>status.set_label(&e.to_string())
            }button.set_sensitive(true);parent.set_response_enabled("apply",true);
        });
    });DesignDraft{choice,available:data,imported}
}
async fn finish_design(window:&adw::ApplicationWindow,deck:&Deck,result:Result<(Operation,Vec<lectern::customization::DesignChange>),String>)->Option<Operation>{
    let result=match result{Ok((operation,added))=>{
        let mut check=deck.clone();match check.apply(operation.clone()){
            Ok(())=>gio::spawn_blocking(move||lectern::design_library::remember_changes(&lectern::design_library::path(),added).map(|_|operation)).await.unwrap_or_else(|_|Err("Saving the design library stopped.".into())),Err(e)=>Err(e)
        }
    },Err(e)=>Err(e)};
    match result{Ok(op)=>Some(op),Err(e)=>{let d=adw::AlertDialog::new(Some("Settings were not applied"),Some(&e));d.add_response("ok","OK");d.choose_future(Some(window)).await;None}}
}

fn branding_image(
    fields: &gtk::Box,
    window: &adw::ApplicationWindow,
    dialog: &adw::AlertDialog,
    deck: &Deck,
    current: &Option<String>,
    directory: Option<PathBuf>,
    name: &'static str,
) -> (
    Rc<RefCell<Option<LinkedAsset>>>,
    Rc<RefCell<Option<String>>>,
) {
    let logo = Rc::new(RefCell::new(None::<LinkedAsset>));
    let logo_id = Rc::new(RefCell::new(current.clone()));
    let source = current
        .as_ref()
        .and_then(|id| deck.assets.iter().find(|asset| &asset.id == id))
        .map(|asset| match &asset.source {
            lectern::model::AssetSource::Owned { path }
            | lectern::model::AssetSource::Project { path }
            | lectern::model::AssetSource::External { path } => path.as_str(),
        })
        .unwrap_or("No image selected");
    let status = gtk::Label::new(Some(source));
    status.set_wrap(true);
    status.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    status.set_xalign(0.0);
    fields.append(&status);
    let choose = gtk::Button::with_label(&format!("Choose / relink {name}"));
    fields.append(&choose);
    let clear = gtk::Button::with_label(&format!("Remove {name}"));
    fields.append(&clear);
    let data = logo.clone();
    let id = logo_id.clone();
    let label = status.clone();
    clear.connect_clicked(move |_| {
        data.borrow_mut().take();
        id.borrow_mut().take();
        label.set_label(&format!("No {name}"));
    });
    let data = logo.clone();
    let id = logo_id.clone();
    let weak = window.downgrade();
    let parent = dialog.downgrade();
    choose.connect_clicked(move |button| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let Some(parent) = parent.upgrade() else {
            return;
        };
        let data = data.clone();
        let id = id.clone();
        let label = status.clone();
        let directory = directory.clone();
        let button = button.clone();
        button.set_sensitive(false);
        parent.set_response_enabled("apply", false);
        adw::glib::spawn_future_local(async move {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some("Image · PNG, JPEG, SVG, single-page PDF"));
            for suffix in ["png", "jpg", "jpeg", "svg", "pdf"] {
                filter.add_suffix(suffix);
            }
            let filters = gio::ListStore::new::<gtk::FileFilter>();
            filters.append(&filter);
            let picker = gtk::FileDialog::builder()
                .title(&format!("Choose {name}"))
                .modal(true)
                .filters(&filters)
                .build();
            match picker.open_future(Some(&window)).await {
                Ok(file) => {
                    let result = match file.path() {
                        Some(path) => gio::spawn_blocking(move || {
                            let asset =
                                lectern::figures::asset_for_path(&path, directory.as_deref())?;
                            if !asset.media_type.is_static() {
                                return Err(
                                    "Choose a static PNG, JPEG, SVG or single-page PDF.".into()
                                );
                            }
                            lectern::figures::load(&path, asset.media_type)?;
                            Ok::<_, String>(asset)
                        })
                        .await
                        .unwrap_or_else(|_| Err("Image loading stopped.".into())),
                        None => Err("Choose a local image file.".into()),
                    };
                    match result {
                        Ok(asset) => {
                            *id.borrow_mut() = Some(asset.id.clone());
                            *data.borrow_mut() = Some(asset);
                            label.set_label(&format!("New {name} selected"));
                        }
                        Err(error) => label.set_label(&error),
                    }
                }
                Err(error)
                    if error.matches(gtk::DialogError::Dismissed)
                        || error.matches(gtk::DialogError::Cancelled) =>
                {
                    ()
                }
                Err(error) => label.set_label(&error.to_string()),
            }
            button.set_sensitive(true);
            parent.set_response_enabled("apply", true);
        });
    });
    (logo, logo_id)
}


pub async fn edit(window: &adw::ApplicationWindow, deck: &Deck, index: usize, directory: Option<PathBuf>, kind: u8) -> Option<Operation> {
    let (heading, body) = match kind {
        0 => ("Template & branding", "Lectern adds shared branding, date, presentation title and a bottom section roadmap. Blank hides these decorations. Slide objects stay in place; keep content clear of the header and footer."),
        1 => ("Presentation sections", "Rename and reorder sections below. Removing a section clears its slide assignments. Apply is one undo step."),
        3 => ("Theme", "Themes supply slide colors and Title, Heading, Body and Caption text defaults. Only explicitly bound properties follow theme text styles; existing overrides and object geometry stay intact."),
        _ => ("Slide section", "Assign the current slide to a section. Roadmaps highlight this section; unassigned slides have no highlighted step."),
    };
    let dialog = adw::AlertDialog::new(Some(heading), Some(body));
    let fields = gtk::Box::new(gtk::Orientation::Vertical, 8);
    if kind!=0 {dialog.set_extra_child(Some(&fields));}
    dialog.add_responses(&[("cancel","Cancel"),("apply","Apply")]);
    dialog.set_default_response(Some("cancel")); dialog.set_close_response("cancel");
    let (library,warning)=if kind==0 || kind==3 {match gio::spawn_blocking(||lectern::design_library::load(&lectern::design_library::path())).await {Ok(Ok(d))=>(d,String::new()),Ok(Err(e))=>(Default::default(),e),Err(_)=>(Default::default(),"Personal library loading stopped.".into())}}else{(Default::default(),String::new())};
    if kind == 0 {
        let scroll=gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).min_content_width(440).max_content_height(480).propagate_natural_height(true).child(&fields).build();
        dialog.set_extra_child(Some(&scroll));
        let draft = design_selector(&fields,window,&dialog,deck,false,library,warning,directory.clone());
        let institution = entry(&fields,"Institution",&deck.template.institution);
        let department = entry(&fields,"Department",&deck.template.department);
        let date=entry(&fields,"Presentation date",&deck.template.date);date.set_widget_name("template-date");
        let (logo,logo_id)=branding_image(&fields,window,&dialog,deck,&deck.template.logo_asset_id,directory.clone(),"logo");
        let help=gtk::Label::new(Some("Presentation background · fills every slide; images are cropped to fit. Saved with this presentation, separately from reusable designs."));help.set_wrap(true);help.set_xalign(0.0);fields.append(&help);
        let (background,background_id)=branding_image(&fields,window,&dialog,deck,&deck.template.background_asset_id,directory.clone(),"background");
        if dialog.choose_future(Some(window)).await != "apply" { return None; }
        let mut value = deck.template.clone(); value.id = draft.selected(false);
        value.institution = institution.text().into(); value.department = department.text().into(); value.date=date.text().into(); value.logo_asset_id = logo_id.borrow().clone();value.background_asset_id=background_id.borrow().clone();
        finish_design(window,deck,draft.definitions(deck,&value.id,false).map(|(designs,added)|(Operation::SetCustomization {designs,theme_id:deck.theme_id.clone(),template:value,logo:logo.borrow().clone(),background:background.borrow().clone()},added))).await
    } else if kind == 3 {
        let draft=design_selector(&fields,window,&dialog,deck,true,library,warning,directory.clone());
        if dialog.choose_future(Some(window)).await != "apply" {return None;}
        let theme_id=draft.selected(true);
        finish_design(window,deck,draft.definitions(deck,&theme_id,true).map(|(designs,added)|(Operation::SetDesigns{designs,theme_id,template_id:deck.template.id.clone()},added))).await
    } else if kind == 1 {
        let draft = Rc::new(RefCell::new(deck.sections.clone()));
        let list = gtk::Box::new(gtk::Orientation::Vertical,6); section_rows(&list,draft.clone());
        let scroll = gtk::ScrolledWindow::builder().min_content_height(200).min_content_width(400).max_content_height(400).child(&list).build(); fields.append(&scroll);
        let add = gtk::Button::with_label("Add section"); fields.append(&add);
        let data = draft.clone();
        add.connect_clicked(move |_| {
            if data.borrow().len() >= lectern::model::MAX_SLIDES { return; }
            data.borrow_mut().push(Section {id:new_id(),title:"New section".into()}); section_rows(&list,data.clone());
        });
        if dialog.choose_future(Some(window)).await != "apply" { return None; }
        Some(Operation::SetSections {sections:draft.borrow().clone()})
    } else {
        let names: Vec<_> = std::iter::once("No section").chain(deck.sections.iter().map(|section|section.title.as_str())).collect();
        let choice = gtk::DropDown::from_strings(&names);
        choice.set_selected(deck.sections.iter().position(|section|Some(&section.id) == deck.slides[index].section_id.as_ref()).map_or(0,|i|i as u32+1)); fields.append(&choice);
        if dialog.choose_future(Some(window)).await != "apply" { return None; }
        Some(Operation::AssignSection {slide_id:deck.slides[index].id.clone(),section_id:choice.selected().checked_sub(1).and_then(|i|deck.sections.get(i as usize)).map(|section|section.id.clone())})
    }
}

/// Opt-in native dialog and DOM diagnostic; uses only a disposable session.
pub fn verify(controller: &Rc<crate::project_ui::ProjectWindow>, failed: Rc<std::cell::Cell<bool>>) {
    use webkit6::prelude::*;
    fn collect<T: IsA<gtk::Widget> + adw::glib::object::ObjectType>(widget: &gtk::Widget, output: &mut Vec<T>) {
        if let Ok(found) = widget.clone().downcast::<T>() { output.push(found); }
        let mut child = widget.first_child();
        while let Some(widget) = child { collect(&widget,output); child = widget.next_sibling(); }
    }
    fn widgets<T: IsA<gtk::Widget> + adw::glib::object::ObjectType>(dialog: &adw::AlertDialog) -> Vec<T> {
        let mut output = vec![]; collect(&dialog.extra_child().unwrap(),&mut output); output
    }
    async fn wait(controller: &crate::project_ui::ProjectWindow) -> Result<(),String> {
        for _ in 0..400 {
            adw::glib::timeout_future(std::time::Duration::from_millis(100)).await;
            let workspace = controller.workspace.borrow();
            if !controller.is_busy() && !controller.figures_busy() && workspace.prepared.get() && workspace.stage.is_ready() && workspace.inspector.root.is_sensitive() { return Ok(()); }
        }
        Err(format!("Template diagnostic did not settle: busy={} figures={} prepared={} stage={}",controller.is_busy(),controller.figures_busy(),controller.workspace.borrow().prepared.get(),controller.workspace.borrow().stage.is_ready()))
    }
    async fn history_action(controller:&crate::project_ui::ProjectWindow,name:&str)->Result<(),String>{
        for _ in 0..100 {
            let action=controller.window.lookup_action(name).ok_or("History action missing")?;
            if action.is_enabled(){action.activate(None);return wait(controller).await;}
            adw::glib::timeout_future(std::time::Duration::from_millis(50)).await;
        }Err(format!("History action {name} stayed disabled"))
    }
    async fn dialog(controller: &crate::project_ui::ProjectWindow, button: gtk::Button) -> Result<adw::AlertDialog,String> {
        button.emit_clicked(); adw::glib::timeout_future(std::time::Duration::from_millis(200)).await;
        controller.window.visible_dialog().and_then(|dialog|dialog.downcast::<adw::AlertDialog>().ok()).ok_or("Template dialog missing".into())
    }
    let controller = controller.clone();
    adw::glib::spawn_future_local(async move {
        let result: Result<(),String> = async {
            wait(&controller).await?;
            let slides = controller.deck_snapshot().slides;
            let button = controller.workspace.borrow().inspector.template.clone();
            let settings = dialog(&controller,button).await?;
            widgets::<gtk::DropDown>(&settings)[0].set_selected(1);
            widgets::<gtk::Entry>(&settings)[0].set_text("Milestone Six University");
            widgets::<gtk::Entry>(&settings)[1].set_text("Research department");
            settings.emit_by_name::<()>("response", &[&"apply"]); settings.close(); wait(&controller).await?;
            if controller.deck_snapshot().slides != slides { return Err("Branding changed slide objects".into()); }
            let button = controller.workspace.borrow().inspector.template.clone();
            let settings = dialog(&controller,button).await?;
            if widgets::<gtk::Entry>(&settings)[0].text() != "Milestone Six University" { return Err("Branding draft was not prefilled".into()); }
            widgets::<gtk::Entry>(&settings)[0].set_text("Discard this"); settings.emit_by_name::<()>("response", &[&"cancel"]); settings.close(); wait(&controller).await?;
            let button = controller.workspace.borrow().inspector.sections.clone();
            let sections = dialog(&controller,button).await?;
            for _ in 0..2 {
                widgets::<gtk::Button>(&sections).iter().find(|button|button.label().as_deref()==Some("Add section")).unwrap().emit_clicked();
            }
            let inputs = widgets::<gtk::Entry>(&sections); let count = inputs.len();
            inputs[count-2].set_text("Six first"); inputs[count-1].set_text("Six second");
            // Exercise row rebuilding and stable identity with a real move button.
            widgets::<gtk::Button>(&sections).iter().filter(|button|button.label().as_deref()==Some("↑")).last().unwrap().emit_clicked();
            sections.emit_by_name::<()>("response", &[&"apply"]); sections.close(); wait(&controller).await?;
            let state = controller.deck_snapshot();
            if state.sections[count-2].title != "Six second" || state.sections[count-1].title != "Six first" { return Err("Section reorder failed".into()); }
            let button = controller.workspace.borrow().inspector.section.clone();
            let assignment = dialog(&controller,button).await?;
            widgets::<gtk::DropDown>(&assignment)[0].set_selected(count as u32);
            assignment.emit_by_name::<()>("response", &[&"apply"]); assignment.close(); wait(&controller).await?;
            let view = controller.workspace.borrow().stage.view.clone();
            view.call_async_javascript_function_future("if(document.querySelector('.wordmark').textContent.trim()!=='Milestone Six University')throw Error('brand'); if(document.querySelector('[aria-current=step]').textContent!=='Six first')throw Error('roadmap'); return true;",None,None,Some("lectern://app/template-check")).await.map_err(|error|error.to_string())?;
            controller.window.lookup_action("undo").unwrap().activate(None); wait(&controller).await?;
            controller.window.lookup_action("redo").unwrap().activate(None); wait(&controller).await?;
            if controller.deck_snapshot().slides[0].section_id.as_ref() != Some(&state.sections[count-1].id) { return Err("Assignment history failed".into()); }
            if controller.workspace.borrow().previews.iter().any(|picture|picture.paintable().is_none()) { return Err("Template thumbnail missing".into()); }
            let stage = controller.workspace.borrow().stage.clone();
            stage.view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|error|error.to_string())?
                .save_to_png(".cache/screenshots/milestone6-stage.png").map_err(|error|error.to_string())?;
            if std::env::var_os("LECTERN_VERIFY_CUSTOMIZATION").is_some() {
                let original=controller.deck_snapshot();
                let stage=controller.workspace.borrow().stage.clone();let initial_selection=Some(original.slides[0].elements[0].id.clone());stage.select_object(initial_selection.clone());
                let button=controller.workspace.borrow().inspector.palette.clone();let settings=dialog(&controller,button).await?;
                widgets::<gtk::DropDown>(&settings)[0].set_selected(2);settings.emit_by_name::<()>("response", &[&"apply"]);settings.close();wait(&controller).await?;
                let button=controller.workspace.borrow().inspector.template.clone();let settings=dialog(&controller,button).await?;
                widgets::<gtk::DropDown>(&settings)[0].set_selected(2);settings.emit_by_name::<()>("response", &[&"apply"]);settings.close();wait(&controller).await?;
                adw::glib::timeout_future(std::time::Duration::from_millis(200)).await;
                if controller.workspace.borrow().stage.selection.borrow().clone()!=initial_selection{return Err("Design switch lost selection".into());}
                let custom=controller.deck_snapshot();if custom.slides!=original.slides || custom.default_font!=original.default_font{return Err("Design switch changed objects/fonts".into());}
                let button=controller.workspace.borrow().inspector.palette.clone();let settings=dialog(&controller,button).await?;
                widgets::<gtk::DropDown>(&settings)[0].set_selected(0);settings.emit_by_name::<()>("response", &[&"cancel"]);settings.close();wait(&controller).await?;
                if controller.deck_snapshot()!=custom{return Err("Cancel changed design".into());}
                history_action(&controller,"undo").await?;
                if controller.deck_snapshot().template.id!="academic"{return Err("Design undo failed".into());}
                history_action(&controller,"redo").await?;
                let add_slide=controller.workspace.borrow().inspector.add_slide.clone();add_slide.emit_clicked();wait(&controller).await?;
                controller.workspace.borrow().inspector.add.emit_clicked();wait(&controller).await?;
                let with_new=controller.deck_snapshot();let e=with_new.slides.last().unwrap().elements.last().ok_or("New text missing")?;
                if e.rect.width!=640.0{return Err("Custom object defaults missing".into());}
                let selected=controller.workspace.borrow().stage.selection.borrow().clone();
                if selected.as_ref()!=Some(&e.id){return Err("Creation selection lost".into());}
                let view=controller.workspace.borrow().stage.view.clone();
                view.call_async_javascript_function_future("const s=document.querySelector('.slide');if(getComputedStyle(s).backgroundColor!=='rgb(23, 42, 49)')throw Error('paper');const t=[...document.querySelectorAll('.text-element')].at(-1);if(getComputedStyle(t).color!=='rgb(244, 246, 243)')throw Error('role');if(getComputedStyle(document.querySelector('.section')).color!==getComputedStyle(document.querySelector('.slide-header')).color)throw Error('header-role');if(!document.querySelector('.slide-header').style.width)throw Error('layout');return true;",None,None,Some("lectern://app/importer-check")).await.map_err(|e|e.to_string())?;
                let dir=crate::verification::directory().unwrap().join(format!(".cache/importer-result-{}",new_id()));std::fs::create_dir(&dir).map_err(|e|e.to_string())?;
                lectern::project::save(&dir,&with_new,None)?;
                if lectern::project::load(&dir)?.deck!=with_new{return Err("Custom save/reopen mismatch".into());}
                controller.export_path(dir.join("custom.html"),false).await?;controller.export_path(dir.join("custom.pdf"),true).await?;
                if controller.deck_snapshot()!=with_new || controller.workspace.borrow().stage.selection.borrow().clone()!=selected{return Err("Export changed state or selection".into());}
                view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|e|e.to_string())?.save_to_png(dir.join("stage.png")).map_err(|e|e.to_string())?;
                // Exercise shipped options through the real native selectors and shared renderer.
                for (palette,name) in [(true,"Adwaita Light"),(true,"Adwaita Dark"),(true,"University Red Light"),(true,"University Red Dark"),(false,"Adwaita Clean Layout")] {
                    eprintln!("BUNDLED CHECK selecting {name}");
                    let before=controller.deck_snapshot();
                    let button=if palette {controller.workspace.borrow().inspector.palette.clone()}else{controller.workspace.borrow().inspector.template.clone()};
                    let settings=dialog(&controller,button).await?;let choice=widgets::<gtk::DropDown>(&settings)[0].clone();
                    let model=choice.model().ok_or("Missing design choices")?;
                    let index=(0..model.n_items()).find(|i|model.item(*i).and_then(|o|o.downcast::<gtk::StringObject>().ok()).is_some_and(|o|o.string()==name)).ok_or("Missing bundled option")?;
                    choice.set_selected(index);settings.emit_by_name::<()>("response", &[&"apply"]);settings.close();wait(&controller).await?;
                    let after=controller.deck_snapshot();if after.slides!=before.slides{return Err("Bundled selection moved or restyled objects".into());}
                    history_action(&controller,"undo").await?;
                    if controller.deck_snapshot()!=before{
                        let debug=crate::verification::directory().map_err(|e|e.to_string())?.join(format!(".cache/bundled-undo-{}",new_id()));std::fs::create_dir(&debug).map_err(|e|e.to_string())?;
                        std::fs::write(debug.join("before.json"),serde_json::to_vec_pretty(&before).unwrap()).map_err(|e|e.to_string())?;
                        std::fs::write(debug.join("after.json"),serde_json::to_vec_pretty(&controller.deck_snapshot()).unwrap()).map_err(|e|e.to_string())?;
                        return Err(format!("Bundled selection undo failed: {}",debug.display()));
                    }
                    history_action(&controller,"redo").await?;
                    if controller.deck_snapshot()!=after{return Err("Bundled selection redo failed".into());}
                }
                let bundled=controller.deck_snapshot();let bundled_dir=dir.join("bundled-project");std::fs::create_dir(&bundled_dir).map_err(|e|e.to_string())?;lectern::project::save(&bundled_dir,&bundled,None)?;
                if lectern::project::load(&bundled_dir)?.deck!=bundled{return Err("Bundled save/reopen mismatch".into());}
                let view=controller.workspace.borrow().stage.view.clone();
                view.call_async_javascript_function_future("if(getComputedStyle(document.querySelector('.slide')).backgroundColor!=='rgb(18, 18, 18)')throw Error('bundled paper');return true;",None,None,Some("lectern://app/bundled-check")).await.map_err(|e|e.to_string())?;
                controller.export_path(dir.join("bundled.html"),false).await?;controller.export_path(dir.join("bundled.pdf"),true).await?;
                view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|e|e.to_string())?.save_to_png(dir.join("bundled-stage.png")).map_err(|e|e.to_string())?;
                eprintln!("BUNDLED DESIGNS CHECK PASSED: {}",dir.display());
                eprintln!("IMPORTER CHECK PASSED: {}",dir.display());
            }
            Ok(())
        }.await;
        match result { Ok(()) => { eprintln!("TEMPLATES CHECK PASSED"); failed.set(false); }, Err(error) => eprintln!("TEMPLATES CHECK FAILED: {error}") }
        controller.finish_diagnostic();
    });
}

/// Disposable fixture for the existing approved native template/export diagnostic.
pub fn customization_fixture() -> lectern::project::Loaded {
    let mut deck=lectern::samples::deck();
    for e in deck.slides.iter_mut().flat_map(|s|&mut s.elements){match &mut e.content {lectern::model::Content::Text{style,..}=>style.color="#dedabe".into(),lectern::model::Content::Math{style,..}=>style.color="#dedabe".into(),_=>()}}
    let mut palette=lectern::customization::decode(include_bytes!("../examples/customization/palette.starter.json")).unwrap();
    if let lectern::customization::Imported::Palette(p)=&mut palette {p.colors.insert("paper".into(),"#172a31".into());p.colors.insert("ink".into(),"#f4f6f3".into());p.colors.insert("muted".into(),"#c5d3ce".into());p.colors.insert("accent".into(),"#80d6bc".into());for (role,value) in [("surface","#28434a"),("surface_border","#587078"),("divider","#587078"),("code_surface","#294c51"),("code_border","#587078"),("task_border","#c5d3ce"),("task_fill","#80d6bc"),("task_mark","#172a31")]{p.colors.insert(role.into(),value.into());}}
    deck.designs.import(palette).unwrap();deck.designs.import(lectern::customization::decode(include_bytes!("../examples/customization/template.starter.json")).unwrap()).unwrap();
    let dir=crate::verification::directory().unwrap().join(format!(".cache/importer-check-{}",new_id()));std::fs::create_dir(&dir).unwrap();
    lectern::project::save(&dir,&deck,None).unwrap();eprintln!("IMPORTER FIXTURE: {}",dir.display());lectern::project::load(&dir).unwrap()
}
