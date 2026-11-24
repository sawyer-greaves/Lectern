//! Native reveal-step drafts, using the same row controls as Sections.
use std::{cell::RefCell,rc::Rc};
use adw::{gtk,prelude::*};
use lectern::model::{Deck,Operation,Slide,Content,RevealStep,RevealObject};
type Draft=Rc<RefCell<Vec<RevealStep>>>;
fn name(slide:&Slide,id:&str)->String{
    let Some((i,e))=slide.elements.iter().enumerate().find(|(_,e)|e.id==id)else{return String::new();};
    let kind=match &e.content{Content::Text{text,..}=>text.lines().find(|s|!s.is_empty()).unwrap_or("Rich text"),Content::Math{..}=>"Equation",Content::Diagram{..}=>"Diagram",Content::Figure{..}=>"Figure",Content::Video{..}=>"Video / GIF",Content::InteractiveHtml{..}=>"Interactive HTML"};
    format!("Object {} · {}",i+1,kind.chars().take(48).collect::<String>())
}
fn chooser(list:&gtk::Box,draft:&Draft,slide:&Rc<Slide>,step:Option<usize>)->Option<gtk::Box>{
    let row=gtk::Box::new(gtk::Orientation::Horizontal,6);
    let ids:Vec<_>=slide.elements.iter().filter(|e|!draft.borrow().iter().any(|s|s.objects.iter().any(|r|r.object_id==e.id))).map(|e|e.id.clone()).collect();
    if ids.is_empty(){return None;}
    let labels:Vec<_>=ids.iter().map(|id|name(slide,id)).collect();
    let choice=gtk::DropDown::from_strings(&labels.iter().map(String::as_str).collect::<Vec<_>>());choice.set_hexpand(true);
    let factory=gtk::SignalListItemFactory::new();
    factory.connect_setup(|_,object|{if let Some(item)=object.downcast_ref::<gtk::ListItem>(){let label=gtk::Label::new(None);label.set_xalign(0.0);label.set_ellipsize(gtk::pango::EllipsizeMode::End);label.set_max_width_chars(24);item.set_child(Some(&label));}});
    factory.connect_bind(|_,object|{if let Some(item)=object.downcast_ref::<gtk::ListItem>(){if let(Some(label),Some(value))=(item.child().and_then(|o|o.downcast::<gtk::Label>().ok()),item.item().and_then(|o|o.downcast::<gtk::StringObject>().ok())){label.set_label(&value.string());label.set_tooltip_text(Some(&value.string()));}}});
    choice.set_factory(Some(&factory));choice.set_sensitive(!ids.is_empty());
    choice.update_property(&[gtk::accessible::Property::Label("Choose an always-visible object")]);
    let add=gtk::Button::with_label(if step.is_some(){"Add to step"}else{"Add reveal step"});add.set_sensitive(!ids.is_empty());row.append(&choice);row.append(&add);
    let weak=list.downgrade();let draft=draft.clone();let slide=slide.clone();
    add.connect_clicked(move |_|{
        let Some(id)=ids.get(choice.selected() as usize)else{return;};
        {let mut data=draft.borrow_mut();let object=RevealObject{object_id:id.clone(),play:false,interact:false};
        if let Some(index)=step{data[index].objects.push(object);}else{data.push(RevealStep{objects:vec![object]});}}
        if let Some(list)=weak.upgrade(){rows(&list,draft.clone(),slide.clone());}
    });Some(row)
}
fn rows(list:&gtk::Box,draft:Draft,slide:Rc<Slide>){
    while let Some(child)=list.first_child(){list.remove(&child);}
    let steps=draft.borrow().clone();
    for(index,step)in steps.iter().enumerate(){
        let group=gtk::Box::new(gtk::Orientation::Vertical,6);
        let row=gtk::Box::new(gtk::Orientation::Horizontal,4);
        let title=gtk::Label::new(Some(&format!("Step {}",index+1)));title.set_xalign(0.0);title.set_hexpand(true);title.add_css_class("heading");row.append(&title);
        for(label,action)in [("↑",0),("↓",1),("−",2)]{
            let button=gtk::Button::with_label(label);button.set_tooltip_text(Some(["Move reveal step up","Move reveal step down","Remove step; its objects become always visible"][action]));
            button.set_sensitive(match action{0=>index>0,1=>index+1<steps.len(),_=>true});
            let draft=draft.clone();let weak=list.downgrade();let slide=slide.clone();
            button.connect_clicked(move |_|{
                {let mut data=draft.borrow_mut();match action{0=>data.swap(index,index-1),1=>data.swap(index,index+1),_=>{data.remove(index);}}}
                if let Some(list)=weak.upgrade(){rows(&list,draft.clone(),slide.clone());}
            });row.append(&button);
        }group.append(&row);
        for(object_index,reveal)in step.objects.iter().enumerate(){
            let row=gtk::Box::new(gtk::Orientation::Horizontal,6);row.set_margin_start(12);
            let label=gtk::Label::new(Some(&name(&slide,&reveal.object_id)));label.set_xalign(0.0);label.set_hexpand(true);label.set_ellipsize(gtk::pango::EllipsizeMode::End);row.append(&label);
            if slide.elements.iter().any(|e|e.id==reveal.object_id&&matches!(e.content,Content::Video{..})){
                let play=gtk::DropDown::from_strings(&["Reveal","Reveal and play"]);play.set_selected(u32::from(reveal.play));
                play.update_property(&[gtk::accessible::Property::Label("Video reveal action")]);let draft=draft.clone();
                play.connect_selected_notify(move |c|{draft.borrow_mut()[index].objects[object_index].play=c.selected()==1;});row.append(&play);
            }
            if slide.elements.iter().any(|e|e.id==reveal.object_id&&matches!(e.content,Content::InteractiveHtml{..})){
                let action=gtk::DropDown::from_strings(&["Reveal","Reveal and interact"]);action.set_selected(u32::from(reveal.interact));
                action.update_property(&[gtk::accessible::Property::Label("HTML reveal action")]);let draft=draft.clone();
                action.connect_selected_notify(move |c|{draft.borrow_mut()[index].objects[object_index].interact=c.selected()==1;});row.append(&action);
            }
            let remove=gtk::Button::with_label("−");remove.set_tooltip_text(Some("Remove object from this step; it becomes always visible"));
            let draft=draft.clone();let weak=list.downgrade();let slide=slide.clone();
            remove.connect_clicked(move |_|{
                {let mut data=draft.borrow_mut();data[index].objects.remove(object_index);if data[index].objects.is_empty(){data.remove(index);}}
                if let Some(list)=weak.upgrade(){rows(&list,draft.clone(),slide.clone());}
            });row.append(&remove);group.append(&row);
        }
        if let Some(chooser)=chooser(list,&draft,&slide,Some(index)){group.append(&chooser);}list.append(&group);list.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    }
    if let Some(chooser)=chooser(list,&draft,&slide,None){list.append(&chooser);}else{
        let complete=gtk::Label::new(Some("All objects are assigned to reveal steps"));complete.set_wrap(true);complete.add_css_class("dim-label");list.append(&complete);
    }
}
pub async fn edit(window:&adw::ApplicationWindow,deck:&Deck,index:usize)->Option<Operation>{
    let slide=Rc::new(deck.slides.get(index)?.clone());
    let dialog=adw::AlertDialog::new(Some("Assign reveal order"),Some("Objects in the same step appear together. Unassigned objects stay visible. Video can reveal and play; HTML can reveal and interact in its frame. Apply is one undo step; Cancel discards the draft."));
    let list=gtk::Box::new(gtk::Orientation::Vertical,10);let draft=Rc::new(RefCell::new(slide.appearances.clone()));rows(&list,draft.clone(),slide.clone());
    let scroll=gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).propagate_natural_height(true).min_content_height(200).max_content_height(400).min_content_width(440).child(&list).build();
    dialog.set_extra_child(Some(&scroll));dialog.add_responses(&[("cancel","Cancel"),("apply","Apply")]);dialog.set_default_response(Some("cancel"));dialog.set_close_response("cancel");
    if dialog.choose_future(Some(window)).await!="apply"{return None;}
    let order=draft.borrow().clone();Some(Operation::SetAppearances{slide_id:slide.id.clone(),order})
}
