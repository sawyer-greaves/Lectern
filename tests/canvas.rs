use lectern::{canvas::*,model::*,editor::History,object_clipboard::ObjectCopy,project};
#[test]
fn off_slide_geometry_is_bounded_atomic_and_survives_history_and_persistence(){
 let mut d=Deck::blank();let slide=d.slides[0].id.clone();let mut e=lectern::customization::new_element(&d,false);
 e.rect=Rect{x:-300.25,y:800.,width:1800.,height:300.5};let id=e.id.clone();let before=d.clone();let mut history=History::default();
 history.apply(&mut d,Operation::Add{slide_id:slide.clone(),element:e}).unwrap();let added=d.clone();assert!(!on_slide(d.slides[0].elements[0].rect,d.dimensions));
 assert_eq!(project::decode(&serde_json::to_vec(&d).unwrap()).unwrap(),d);history.undo(&mut d);assert_eq!(d,before);history.redo(&mut d);assert_eq!(d,added);
 for rect in [Rect{x:-1280.01,..d.slides[0].elements[0].rect},Rect{x:2500.,..d.slides[0].elements[0].rect},Rect{width:2561.,..d.slides[0].elements[0].rect},Rect{y:f64::INFINITY,..d.slides[0].elements[0].rect}]{
  assert!(history.apply(&mut d,Operation::SetRect{slide_id:slide.clone(),element_id:id.clone(),rect}).is_err());assert_eq!(d,added);
 }
 let copy=ObjectCopy::capture(&d,&d.slides[0].elements[0],None).unwrap();let(op,_)=copy.prepare(&d,&slide,None,1).unwrap();d.apply(op).unwrap();let pasted=d.slides[0].elements.last().unwrap().rect;assert_eq!(pasted.width,1800.);assert_eq!(pasted.x,-276.25);assert_eq!(pasted.y,824.);
}
#[test]
fn recovery_and_nudging_preserve_geometry_unless_shrinking_is_needed(){
 let s=Dimensions{width:1280,height:720};let r=Rect{x:-120.25,y:900.,width:400.5,height:100.25};let recovered=bring_onto_slide(r,s);assert!(on_slide(recovered,s));assert_eq!((recovered.width,recovered.height),(r.width,r.height));
 let huge=Rect{x:-100.,y:-100.,width:2000.,height:1000.};let recovered=bring_onto_slide(huge,s);assert!(on_slide(recovered,s));assert_eq!(recovered.width/recovered.height,2.);
 let thin=bring_onto_slide(Rect{x:0.,y:0.,width:2560.,height:1.},s);assert!(valid_rect(thin,s)&&on_slide(thin,s));assert_eq!(thin.height,1.);
 let edge=Rect{x:-1280.,y:1240.,width:100.,height:200.};use lectern::editor::{nudged_rect,NudgeDirection::*};assert_eq!(nudged_rect(edge,s,Left),edge);assert_eq!(nudged_rect(edge,s,Down),edge);assert_eq!(nudged_rect(edge,s,Right).x,-1279.);
}
