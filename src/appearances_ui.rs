//! A cancellable native draft; Apply emits one validated history operation.
use std::{cell::RefCell,rc::Rc};
use adw::{gtk,prelude::*};
use lectern::model::{Deck,Operation,Slide,Content};
fn name(slide:&Slide,id:&str)->String{
    let Some((i,e))=slide.elements.iter().enumerate().find(|(_,e)|e.id==id)else{return String::new();};
    let kind=match &e.content{Content::Text{text,..}=>text.lines().find(|s|!s.is_empty()).unwrap_or("Rich text"),Content::Math{..}=>"Equation",Content::Diagram{..}=>"Diagram",Content::Figure{..}=>"Figure",Content::Video{..}=>"Video / GIF",Content::InteractiveHtml{..}=>"Interactive HTML"};
    format!("Object {} · {}",i+1,kind.chars().take(48).collect::<String>())
}
pub async fn edit(window:&adw::ApplicationWindow,deck:&Deck,index:usize)->Option<Operation>{
    let slide=deck.slides.get(index)?.clone();
    let dialog=adw::AlertDialog::new(Some("Object appearances"),Some("Unassigned objects are always visible. Each advance reveals one whole object. Order is independent of stacking. Apply is one undo step; Cancel discards this draft."));
    let fields=gtk::Box::new(gtk::Orientation::Vertical,8);
    let list=gtk::ListBox::new();list.set_selection_mode(gtk::SelectionMode::Single);
    let scroll=gtk::ScrolledWindow::builder().min_content_height(150).max_content_height(260).min_content_width(320).has_frame(true).child(&list).build();fields.append(&scroll);
    let available=gtk::DropDown::from_strings(&[]);available.update_property(&[gtk::accessible::Property::Label("Always visible objects")]);fields.append(&available);
    let buttons=gtk::Box::new(gtk::Orientation::Horizontal,6);
    let add=gtk::Button::with_label("Add");let remove=gtk::Button::with_label("Remove");let earlier=gtk::Button::with_label("Earlier");let later=gtk::Button::with_label("Later");
    for b in [&remove,&earlier,&later]{b.set_sensitive(false);}
    for b in [&add,&remove,&earlier,&later]{buttons.append(b);}fields.append(&buttons);
    let order=Rc::new(RefCell::new(slide.appearances.clone()));let ids=Rc::new(RefCell::new(Vec::<String>::new()));
    let refresh=Rc::new({let list=list.clone();let available=available.clone();let add=add.clone();let ids=ids.clone();let order=order.clone();let slide=slide.clone();move |selected:usize|{
        while let Some(child)=list.first_child(){list.remove(&child);}
        for (n,id) in order.borrow().iter().enumerate(){let label=gtk::Label::new(Some(&format!("{}. {}",n+1,name(&slide,id))));label.set_xalign(0.0);label.set_ellipsize(gtk::pango::EllipsizeMode::End);label.set_margin_top(6);label.set_margin_bottom(6);list.append(&label);}
        list.select_row(list.row_at_index(selected as i32).as_ref());
        let remaining:Vec<String>=slide.elements.iter().filter(|e|!order.borrow().contains(&e.id)).map(|e|e.id.clone()).collect();
        let labels:Vec<String>=remaining.iter().map(|id|name(&slide,id)).collect();
        available.set_model(Some(&gtk::StringList::new(&labels.iter().map(String::as_str).collect::<Vec<_>>())));available.set_selected(0);add.set_sensitive(!remaining.is_empty());available.set_sensitive(!remaining.is_empty());*ids.borrow_mut()=remaining;
    }});
    let update={let order=order.clone();let remove=remove.clone();let earlier=earlier.clone();let later=later.clone();move |list:&gtk::ListBox|{let n=list.selected_row().map(|r|r.index() as usize);remove.set_sensitive(n.is_some());earlier.set_sensitive(n.is_some_and(|n|n>0));later.set_sensitive(n.is_some_and(|n|n+1<order.borrow().len()));}};
    list.connect_row_selected(move |list,_|update(list));
    let mut handlers=Vec::new();
    for (button,action) in [(&add,0),(&remove,1),(&earlier,2),(&later,3)]{
        let order=order.clone();let ids=ids.clone();let list=list.clone();let available=available.clone();let refresh=refresh.clone();
        let handler=button.connect_clicked(move |_|{
            let mut n=list.selected_row().map_or(0,|r|r.index() as usize);
            {let mut draft=order.borrow_mut();match action{
                0=>{if let Some(id)=ids.borrow().get(available.selected() as usize){draft.push(id.clone());n=draft.len()-1;}},
                1 if n<draft.len()=>{draft.remove(n);n=n.saturating_sub(1);},
                2 if n>0=>{draft.swap(n,n-1);n-=1;},
                3 if n+1<draft.len()=>{draft.swap(n,n+1);n+=1;},_=>(),
            }}refresh(n);
        });handlers.push((button.clone(),handler));
    }
    refresh(0);dialog.set_extra_child(Some(&fields));dialog.add_responses(&[("cancel","Cancel"),("apply","Apply")]);dialog.set_default_response(Some("cancel"));dialog.set_close_response("cancel");
    let response=dialog.choose_future(Some(window)).await;
    for (button,handler) in handlers {button.disconnect(handler);}
    if response!="apply"{return None;}
    let result=order.borrow().clone();Some(Operation::SetAppearances{slide_id:slide.id,order:result})
}
