use lectern::{model::*,editor::History,presenter::{Talk,Navigation},project,object_clipboard::ObjectCopy};
use std::time::Duration;
fn steps(ids:Vec<String>)->Vec<RevealStep>{ids.into_iter().map(|id|RevealStep::objects([id])).collect()}
fn order(d:&Deck,ids:Vec<String>)->Operation{Operation::SetAppearances{slide_id:d.slides[0].id.clone(),order:steps(ids)}}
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
 d.apply(Operation::ReorderElement{slide_id:slide.clone(),element_id:ids[0].clone(),index:4}).unwrap();assert_eq!(d.slides[0].appearances,steps(ids.clone()));
 d.apply(Operation::DuplicateSlide{slide_id:slide.clone()}).unwrap();let copy=&d.slides[1];assert_eq!(copy.appearances.len(),3);for (a,b)in d.slides[0].elements.iter().zip(&copy.elements){assert_ne!(a.id,b.id);assert_eq!(a.rect,b.rect);assert_eq!(d.slides[0].appearances.iter().position(|s|s.objects.iter().any(|r|r.object_id==a.id)),copy.appearances.iter().position(|s|s.objects.iter().any(|r|r.object_id==b.id)));}
 let object=d.slides[0].elements[0].clone();let copied=ObjectCopy::capture(&d,&object,None).unwrap();let _=copied.encode().unwrap();
 // A pasted object uses a new ID and adds no appearance reference.
 let mut pasted=object;pasted.id=new_id();let new=pasted.id.clone();d.apply(Operation::Paste{slide_id:slide.clone(),element:pasted,assets:vec![],macros:Default::default()}).unwrap();assert!(!d.slides[0].appearances.iter().any(|s|s.objects.iter().any(|r|r.object_id==new)));
 d.apply(Operation::Remove{slide_id:slide,element_id:ids[1].clone()}).unwrap();assert_eq!(d.slides[0].appearances,steps(vec![ids[0].clone(),ids[2].clone()]));d.validate().unwrap();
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

#[test]
fn grouped_steps_validate_atomically_and_delete_only_empty_groups(){
 let mut d=lectern::samples::deck();let id=d.slides[0].id.clone();let ids:Vec<_>=d.slides[0].elements.iter().take(3).map(|e|e.id.clone()).collect();
 let group=RevealStep::objects(ids[..2].to_vec());let next=RevealStep::objects([ids[2].clone()]);
 d.apply(Operation::SetAppearances{slide_id:id.clone(),order:vec![group.clone(),next.clone()]}).unwrap();let before=d.clone();
 for invalid in [vec![RevealStep::objects(Vec::new())],vec![group.clone(),group.clone()],vec![RevealStep{objects:vec![RevealObject{object_id:ids[0].clone(),play:true,interact:false}]}]]{
  assert!(d.apply(Operation::SetAppearances{slide_id:id.clone(),order:invalid}).is_err());assert_eq!(d,before);
 }
 d.apply(Operation::Remove{slide_id:id.clone(),element_id:ids[0].clone()}).unwrap();assert_eq!(d.slides[0].appearances[0],RevealStep::objects([ids[1].clone()]));
 d.apply(Operation::Remove{slide_id:id,element_id:ids[1].clone()}).unwrap();assert_eq!(d.slides[0].appearances,vec![next]);
}
#[test]
fn reveal_and_play_is_saved_only_for_video_and_remapped_on_duplicate(){
 let mut d=Deck::blank();let asset=lectern::video::asset_for_path(&std::env::current_dir().unwrap().join("tests/fixtures/video.mp4"),None).unwrap();let object=Element{id:new_id(),rect:Rect{x:40.,y:40.,width:400.,height:200.},content:Content::Video{asset_id:asset.id.clone(),playback:Default::default()}};
 let id=d.slides[0].id.clone();let video=object.id.clone();d.apply(Operation::AddVideo{slide_id:id.clone(),element:object,asset}).unwrap();
 d.apply(Operation::SetAppearances{slide_id:id.clone(),order:vec![RevealStep{objects:vec![RevealObject{object_id:video,play:true,interact:false}]}]}).unwrap();
 assert_eq!(project::decode(&serde_json::to_vec(&d).unwrap()).unwrap(),d);d.apply(Operation::DuplicateSlide{slide_id:id}).unwrap();let r=&d.slides[1].appearances[0].objects[0];assert!(r.play);assert_eq!(r.object_id,d.slides[1].elements[0].id);
}
#[test]
fn reveal_and_interact_is_html_only_undoable_and_retained_on_save_and_duplicate(){
 let mut d=Deck::blank();let base=std::env::current_dir().unwrap();let html=lectern::interactive::asset_for_path(&base.join("tests/fixtures/interactive-security.html"),None).unwrap();let poster=lectern::figures::asset_for_path(&base.join("examples/interactive/curve.svg"),None).unwrap();
 let element=Element{id:new_id(),rect:Rect{x:50.,y:90.,width:400.,height:200.},content:Content::InteractiveHtml{asset_id:html.id.clone(),poster_asset_id:poster.id.clone()}};let id=element.id.clone();d.slides[0].elements.push(element);d.assets.extend([html,poster]);let before=d.clone();let mut h=History::default();
 let reveal=RevealObject{object_id:id.clone(),play:false,interact:true};h.apply(&mut d,Operation::SetAppearances{slide_id:before.slides[0].id.clone(),order:vec![RevealStep{objects:vec![reveal]}]}).unwrap();let saved=d.clone();assert_eq!(project::decode(&serde_json::to_vec(&d).unwrap()).unwrap(),d);assert!(h.undo(&mut d));assert_eq!(d,before);assert!(h.redo(&mut d));assert_eq!(d,saved);
 let mut bad=d.clone();bad.slides[0].appearances[0].objects[0].play=true;assert!(bad.validate().is_err());bad=d.clone();bad.slides[0].elements[0].content=Content::Diagram{diagram:Diagram::Gaussian,caption:String::new()};assert!(bad.validate().is_err());
 let slide=d.slides[0].id.clone();d.apply(Operation::DuplicateSlide{slide_id:slide}).unwrap();let r=&d.slides[1].appearances[0].objects[0];assert!(r.interact&&!r.play);assert_eq!(r.object_id,d.slides[1].elements[0].id);
}
