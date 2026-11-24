use lectern::{model::*,editor::History,presenter::{Talk,Navigation},project,object_clipboard::ObjectCopy};
use std::time::Duration;
fn order(d:&Deck,ids:Vec<String>)->Operation{Operation::SetAppearances{slide_id:d.slides[0].id.clone(),order:ids}}
#[test]
fn validated_orders_are_atomic_undoable_and_survive_disk(){
 let mut d=lectern::samples::deck();let original=d.clone();let ids:Vec<_>=d.slides[0].elements.iter().rev().take(3).map(|e|e.id.clone()).collect();let mut h=History::default();
 h.apply(&mut d,order(&original,ids.clone())).unwrap();let ordered=d.clone();
 for invalid in [vec![ids[0].clone(),ids[0].clone()],vec!["missing".into()],vec![d.slides[1].elements[0].id.clone()]]{let op=order(&d,invalid);assert!(h.apply(&mut d,op).is_err());assert_eq!(d,ordered);}
 h.undo(&mut d);assert_eq!(d,original);h.redo(&mut d);assert_eq!(d,ordered);
 let root=std::env::temp_dir().join(format!("lectern-appearances-{}",new_id()));std::fs::create_dir(&root).unwrap();project::save(&root,&d,None).unwrap();assert_eq!(project::load(&root).unwrap().deck,ordered);
 let mut invalid=serde_json::to_value(&d).unwrap();invalid["slides"][0]["appearances"]=serde_json::json!(["missing"]);assert!(project::decode(&serde_json::to_vec(&invalid).unwrap()).is_err());
}
#[test]
fn delete_duplicate_paste_and_stacking_keep_identity_rules(){
 let mut d=lectern::samples::deck();let ids:Vec<_>=d.slides[0].elements.iter().take(3).map(|e|e.id.clone()).collect();d.apply(order(&d,ids.clone())).unwrap();let slide=d.slides[0].id.clone();
 d.apply(Operation::ReorderElement{slide_id:slide.clone(),element_id:ids[0].clone(),index:4}).unwrap();assert_eq!(d.slides[0].appearances,ids);
 d.apply(Operation::DuplicateSlide{slide_id:slide.clone()}).unwrap();let copy=&d.slides[1];assert_eq!(copy.appearances.len(),3);for (a,b)in d.slides[0].elements.iter().zip(&copy.elements){assert_ne!(a.id,b.id);assert_eq!(a.rect,b.rect);assert_eq!(d.slides[0].appearances.iter().position(|id|id==&a.id),copy.appearances.iter().position(|id|id==&b.id));}
 let object=d.slides[0].elements[0].clone();let copied=ObjectCopy::capture(&d,&object,None).unwrap();let _=copied.encode().unwrap();
 // A pasted object uses a new ID and adds no appearance reference.
 let mut pasted=object;pasted.id=new_id();let new=pasted.id.clone();d.apply(Operation::Paste{slide_id:slide.clone(),element:pasted,assets:vec![],macros:Default::default()}).unwrap();assert!(!d.slides[0].appearances.contains(&new));
 d.apply(Operation::Remove{slide_id:slide,element_id:ids[1].clone()}).unwrap();assert_eq!(d.slides[0].appearances,vec![ids[0].clone(),ids[2].clone()]);d.validate().unwrap();
}
#[test]
fn reveals_reverse_before_previous_and_reset_on_reentry_or_jump(){
 use Navigation::*;let mut t=Talk::with_appearances(vec![0,2,1],0).unwrap();let now=Duration::from_secs(1);
 for (action,index,step)in [(Previous,0,0),(Next,1,0),(Next,1,1),(Next,1,2),(Next,2,0),(Previous,1,2),(Previous,1,1),(Previous,1,0),(Previous,0,0),(Next,1,0),(Last,2,0),(Next,2,1),(Next,2,1),(Last,2,0),(First,0,0)]{t.navigate(action,now);assert_eq!((t.index,t.step),(index,step));}
 let mut current=Talk::with_appearances(vec![2,3],1).unwrap();assert_eq!((current.index,current.step),(1,0));assert!(!current.clock.started());current.navigate(Next,now);assert!(current.clock.running());current.clock.pause(now);current.navigate(Next,now);assert!(!current.clock.running());current.clock.reset();current.navigate(Previous,now);assert!(!current.clock.started());
}
#[test]
fn order_changes_only_metadata_and_static_renderer_keeps_every_object(){
 let mut d=lectern::samples::deck();let elements=d.slides[0].elements.clone();let ids:Vec<_>=elements.iter().map(|e|e.id.clone()).collect();d.apply(order(&d,ids)).unwrap();assert_eq!(elements,d.slides[0].elements);
 let body=lectern::render::slide_body(&d,0,&Default::default()).unwrap();assert_eq!(body.matches("data-appearance=").count(),elements.len());assert!(!body.contains("inert"));assert!(!body.contains("appearance-visible"));
 d.slides[0].elements[0].rect.x=-100.;d.validate().unwrap();
}
