use std::time::Duration;
use lectern::{presenter::*,model::*,editor::History,project};
fn ms(v:u64)->Duration{Duration::from_millis(v)}
#[test]
fn notes_are_structured_atomic_bounded_and_undoable(){
 let mut deck=Deck::blank();let before=deck.clone();let id=deck.slides[0].id.clone();let notes="Private <script>notes</script>\nUnicode: café ∑ 🦆".to_string();let mut history=History::default();
 history.apply(&mut deck,Operation::SetSlideNotes{slide_id:id.clone(),notes:notes.clone()}).unwrap();assert_eq!(deck.slides[0].notes,notes);let saved=deck.clone();
 assert!(deck.apply(Operation::SetSlideNotes{slide_id:id.clone(),notes:"x".repeat(32769)}).is_err());assert_eq!(deck,saved);assert!(deck.apply(Operation::SetSlideNotes{slide_id:"missing".into(),notes:"x".into()}).is_err());assert_eq!(deck,saved);
 assert!(history.undo(&mut deck));assert_eq!(deck,before);assert!(history.redo(&mut deck));assert_eq!(deck,saved);assert_eq!(project::decode(&serde_json::to_vec(&deck).unwrap()).unwrap(),deck);
 let root=std::env::temp_dir().join(format!("lectern-notes-{}",new_id()));std::fs::create_dir(&root).unwrap();project::save(&root,&deck,None).unwrap();assert_eq!(project::load(&root).unwrap().deck,deck);
 deck.apply(Operation::DuplicateSlide{slide_id:id.clone()}).unwrap();assert_eq!(deck.slides[1].notes,notes);deck.apply(Operation::DeleteSlide{slide_id:id}).unwrap();assert_eq!(deck.slides[0].notes,notes);
}
#[test]
fn legacy_projects_gain_empty_notes_without_rewriting_their_typography(){
 for version in 1..=4{let expected=lectern::samples::deck();let mut json=serde_json::to_value(&expected).unwrap();json["schema_version"]=version.into();assert!(!json["slides"][0].as_object().unwrap().contains_key("notes"));let decoded=project::decode(&serde_json::to_vec(&json).unwrap()).unwrap();assert_eq!(decoded,expected);}
}
#[test]
fn notes_never_change_html_or_pdf_render_input_or_required_fonts(){
 let mut deck=lectern::samples::deck();deck.default_font="DejaVu Sans".into();let without=lectern::export::Snapshot::freeze(&deck,None).unwrap();let editor=lectern::render::document(&deck,0).unwrap();
 let private="UNIQUE_PRIVATE_PRESENTER_TEXT <script>bad()</script> 𓆏";deck.slides[0].notes=private.into();let with=lectern::export::Snapshot::freeze(&deck,None).unwrap();
 assert_eq!(editor,lectern::render::document(&deck,0).unwrap());for pdf in [false,true]{let a=without.html(pdf).unwrap();let b=with.html(pdf).unwrap();assert_eq!(a,b);assert!(!b.contains("UNIQUE_PRIVATE_PRESENTER_TEXT"));}
 let root=std::env::temp_dir().join(format!("lectern-note-clipboard-{}",new_id()));let copy=lectern::object_clipboard::ObjectCopy::capture(&deck,&deck.slides[0].elements[0],Some(&root)).unwrap();assert!(!String::from_utf8(copy.encode().unwrap()).unwrap().contains("UNIQUE_PRIVATE_PRESENTER_TEXT"));
}
#[test]
fn next_starts_timer_once_and_bounds_and_backwards_do_not(){
 let mut t=Talk::new(3,0).unwrap();assert!(!t.clock.running());assert!(!t.navigate(Navigation::Previous,ms(100)));assert!(!t.clock.started());assert!(t.navigate(Navigation::Next,ms(1000)));assert!(t.clock.running());assert_eq!(t.clock.elapsed(ms(2500)),ms(1500));
 t.clock.pause(ms(3000));assert_eq!(t.clock.elapsed(ms(6000)),ms(2000));assert!(t.navigate(Navigation::Next,ms(7000)));assert!(!t.clock.running());assert_eq!(t.upcoming(),None);assert!(!t.navigate(Navigation::Next,ms(8000)));t.clock.start(ms(9000));assert_eq!(t.clock.elapsed(ms(10000)),ms(3000));t.clock.reset();assert_eq!(t.clock.elapsed(ms(12000)),Duration::ZERO);assert!(!t.navigate(Navigation::Last,ms(12000)));assert!(!t.clock.running());assert!(t.navigate(Navigation::First,ms(12000)));assert!(!t.clock.running());assert_eq!(t.upcoming(),Some(1));assert!(t.navigate(Navigation::Last,ms(13000)));assert!(t.clock.running());
 let mut single=Talk::new(1,0).unwrap();assert!(!single.navigate(Navigation::Next,ms(50)));assert!(!single.clock.started());assert!(Talk::new(0,0).is_err());assert!(Talk::new(1,1).is_err());
}
#[test]
fn stopwatch_formats_hours_and_uses_monotonic_saturating_differences(){
 assert_eq!(format_time(ms(0)),"00:00");assert_eq!(format_time(ms(65999)),"01:05");assert_eq!(format_time(ms(3661000)),"1:01:01");let mut clock=Stopwatch::default();clock.start(ms(500));clock.start(ms(800));assert_eq!(clock.elapsed(ms(1000)),ms(500));assert_eq!(clock.elapsed(ms(100)),ms(0));
}
#[test]
fn display_policy_prefers_largest_separate_area_and_avoids_mirrors(){
 let laptop=DisplayArea{x:0,y:0,width:1920,height:1080};let external=DisplayArea{x:1920,y:0,width:2560,height:1440};let small=DisplayArea{x:-1280,y:0,width:1280,height:720};assert_eq!(audience_display(&[laptop],0),None);assert_eq!(audience_display(&[laptop,laptop],0),None);assert_eq!(audience_display(&[laptop,small,external],0),Some(2));assert_eq!(audience_display(&[laptop,external],1),Some(0));assert_eq!(audience_display(&[],0),None);
}
#[test]
fn total_notes_budget_is_checked_atomically(){
 let mut d=Deck::blank();let prototype=d.slides[0].clone();d.slides=(0..33).map(|i|{let mut s=prototype.clone();s.id=new_id();s.notes=if i<32{"n".repeat(32768)}else{String::new()};s}).collect();d.validate().unwrap();let before=d.clone();assert!(d.apply(Operation::SetSlideNotes{slide_id:d.slides[32].id.clone(),notes:"x".into()}).is_err());assert_eq!(d,before);
}
#[test]
fn display_pair_handles_editor_on_projector_and_high_resolution_laptops(){
 let laptop=DisplayArea{x:0,y:0,width:3840,height:2160};let projector=DisplayArea{x:3840,y:0,width:1920,height:1080};assert_eq!(display_pair(&[laptop,projector],0,&[false,true]),Some((1,0)));assert_eq!(display_pair(&[laptop,projector],1,&[false,true]),Some((1,0)));assert_eq!(display_pair(&[laptop,laptop],0,&[false,true]),None);assert_eq!(display_pair(&[projector,laptop],0,&[false,false]),Some((1,0)));
}

#[test]
fn stopwatch_crosses_one_hour_without_waiting_and_preserves_subseconds(){
 let mut clock=Stopwatch::default();let start=ms(123);clock.start(start);
 assert_eq!(format_time(clock.elapsed(start+ms(3_599_999))),"59:59");
 assert_eq!(format_time(clock.elapsed(start+ms(3_600_000))),"1:00:00");
 assert_eq!(format_time(clock.elapsed(start+ms(3_601_000))),"1:00:01");
 clock.pause(start+ms(3_599_750));assert_eq!(clock.elapsed(ms(99_000_000)),ms(3_599_750));
 clock.start(ms(100_000_000));assert_eq!(clock.elapsed(ms(100_000_250)),ms(3_600_000));
 assert_eq!(format_time(clock.elapsed(ms(100_000_250))),"1:00:00");
}
#[test]
fn eight_hour_simulation_keeps_timer_monotonic_across_navigation_pause_and_reset(){
 let mut talk=Talk::with_appearances(vec![2,1],0).unwrap();talk.clock.start(Duration::ZERO);
 for second in 0..=8*3600u64{
  let now=Duration::from_secs(second);assert_eq!(talk.clock.elapsed(now),now);
  let expected=if second>=3600{format!("{}:{:02}:{:02}",second/3600,second/60%60,second%60)}else{format!("{:02}:{:02}",second/60,second%60)};
  assert_eq!(format_time(talk.clock.elapsed(now)),expected);
  if second%1800==0{talk.navigate(Navigation::Next,now);talk.navigate(Navigation::Previous,now);assert!(talk.clock.running());}
 }
 talk.clock.pause(Duration::from_secs(8*3600));talk.navigate(Navigation::Next,Duration::from_secs(9*3600));assert!(!talk.clock.running());assert_eq!(format_time(talk.clock.elapsed(Duration::from_secs(10*3600))),"8:00:00");
 talk.clock.start(Duration::from_secs(10*3600));assert_eq!(format_time(talk.clock.elapsed(Duration::from_secs(10*3600+1))),"8:00:01");
 assert_eq!(format_time(Duration::from_secs(100*3600)),"100:00:00");talk.clock.reset();assert_eq!(talk.clock.elapsed(Duration::from_secs(12*3600)),Duration::ZERO);
}

#[test]
fn notes_group_typing_but_separate_slides_saves_and_other_edits() {
    let mut d = lectern::samples::deck();
    let mut h = History::default();
    let first = d.slides[0].id.clone();
    let second = d.slides[1].id.clone();
    let original = d.clone();
    h.edit_notes(&mut d, first.clone(), "One".into()).unwrap();
    h.edit_notes(&mut d, first.clone(), "One line".into()).unwrap();
    let saved = d.clone();
    h.finish_notes();
    h.edit_notes(&mut d, first.clone(), "One line\nTwo".into()).unwrap();
    let extra = d.clone();
    h.edit_notes(&mut d, second, "Another slide".into()).unwrap();
    assert!(h.undo(&mut d));
    assert_eq!(d, extra);
    assert!(h.undo(&mut d));
    assert_eq!(d, saved);
    assert!(h.undo(&mut d));
    assert_eq!(d, original);
    assert!(h.redo(&mut d));
    assert_eq!(d, saved);
    assert!(h.edit_notes(&mut d, first, "🦆".repeat(8193)).is_err());
    assert_eq!(d, saved);
}
