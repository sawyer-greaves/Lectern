use lectern::{editor::{History, Request, parse_message}, model::*, project, render};

fn object() -> Element {
    Element { id: new_id(), rect: Rect { x: 80.25, y: 120.125, width: 500.5, height: 200.75 },
        content: Content::Text { text: "Original".into(), style: Default::default() } }
}

#[test]
fn create_edit_move_resize_undo_redo_save_reopen() {
    let mut deck = Deck::blank();
    let initial = deck.clone();
    let slide_id = deck.slides[0].id.clone();
    let element = object();
    let element_id = element.id.clone();
    let mut history = History::default();
    history.apply(&mut deck, Operation::Add { slide_id: slide_id.clone(), element }).unwrap();
    history.apply(&mut deck, Operation::SetText { slide_id: slide_id.clone(), element_id: element_id.clone(), text: "**Research**\n*results* and `code` <script>".into() }).unwrap();
    let edited = deck.clone();
    history.apply(&mut deck, Operation::SetRect { slide_id: slide_id.clone(), element_id: element_id.clone(), rect: Rect { x: 123.456, y: 210.125, width: 600.375, height: 250.25 } }).unwrap();
    let moved = deck.clone();
    assert!(history.undo(&mut deck)); assert_eq!(deck, edited);
    assert!(history.redo(&mut deck)); assert_eq!(deck, moved);
    history.apply(&mut deck, Operation::Remove { slide_id, element_id }).unwrap();
    assert!(deck.slides[0].elements.is_empty());
    history.undo(&mut deck); assert_eq!(deck, moved);
    let html = render::document(&deck, 0).unwrap();
    assert!(html.contains("<strong>Research</strong>\n<em>results</em> and <code>code</code> &lt;script&gt;"));
    assert!(!html.contains("<script>"));
    let parent = std::env::temp_dir().join(format!("lectern-editor-{}", new_id()));
    std::fs::create_dir(&parent).unwrap();
    let saved = project::create_named(&parent, &deck).unwrap();
    let reopened = project::load(&saved.location.directory).unwrap();
    assert_eq!(reopened.deck, deck);
    let checked = std::process::Command::new(env!("CARGO_BIN_EXE_lectern")).arg("--check-project").arg(&saved.location.directory).output().unwrap();
    assert!(checked.status.success());
    while history.undo(&mut deck) {}
    assert_eq!(deck, initial);
    std::fs::remove_dir_all(parent).unwrap();
}

#[test]
fn rejected_and_noop_edits_preserve_history_and_redo() {
    let mut deck = Deck::blank(); let slide_id = deck.slides[0].id.clone(); let element = object();
    let mut history = History::default();
    history.apply(&mut deck, Operation::Add { slide_id: slide_id.clone(), element: element.clone() }).unwrap();
    let before = deck.clone();
    for operation in [
        Operation::Add { slide_id: slide_id.clone(), element: element.clone() },
        Operation::SetRect { slide_id: slide_id.clone(), element_id: element.id.clone(), rect: Rect { x: f64::NAN, ..element.rect } },
        Operation::SetText { slide_id: slide_id.clone(), element_id: "missing".into(), text: "x".into() },
    ] { assert!(history.apply(&mut deck, operation).is_err()); assert_eq!(deck, before); }
    assert!(!history.apply(&mut deck, Operation::Replace { slide_id: slide_id.clone(), element: element.clone() }).unwrap());
    history.undo(&mut deck); assert!(history.can_redo());
    assert!(history.apply(&mut deck, Operation::Remove { slide_id: slide_id.clone(), element_id: element.id.clone() }).is_err());
    assert!(history.can_redo());
    history.apply(&mut deck, Operation::Add { slide_id, element: object() }).unwrap();
    assert!(!history.can_redo());
}

#[test]
fn bridge_rejects_unknown_fields_commands_and_oversized_text() {
    let message = parse_message(r#"{"session":"token","kind":"rect","id":"object","rect":{"x":1.5,"y":2,"width":30,"height":40}}"#).unwrap();
    assert_eq!(message.session, "token"); assert!(matches!(message.request, Request::Rect { .. }));
    assert!(parse_message(r#"{"session":"token","kind":"select","id":null}"#).is_ok());
    for message in [r#"{"session":"t","kind":"eval","code":"bad()"}"#,
        r#"{"session":"t","kind":"undo","url":"file:///etc/passwd"}"#,
        r#"{"kind":"undo"}"#, r#"{"session":"t","kind":"rect","id":"x","rect":{"x":null,"y":0,"width":1,"height":1}}"#] {
        assert!(parse_message(message).is_err(), "{message}");
    }
    assert!(parse_message(&" ".repeat(650_001)).is_err());
}

#[test]
fn markdown_is_small_literal_and_unicode_safe() {
    assert_eq!(render::markdown("**bold** *italics* `a < b`"), "<strong>bold</strong> <em>italics</em> <code>a &lt; b</code>");
    assert_eq!(render::markdown("café 数学 <img onerror='x'> **unclosed"), "café 数学 &lt;img onerror=&#39;x&#39;&gt; **unclosed");
}

#[test]
fn history_is_bounded_and_new_slide_is_reversible() {
    let mut deck = Deck::blank(); let mut history = History::default();
    for index in 0..60 {
        history.apply(&mut deck, Operation::AddSlide { slide: Slide { appearances:Vec::new(), notes:String::new(),id: new_id(), title: index.to_string(), section_id: None, elements: Vec::new() } }).unwrap();
    }
    let mut undos = 0;
    while history.undo(&mut deck) { undos += 1; }
    assert_eq!(undos, 50); assert_eq!(deck.slides.len(), 11);
}

#[test]
fn slide_reordering_preserves_identity_numbering_and_history() {
    let mut deck = lectern::samples::deck(); let original = deck.clone(); let mut history = History::default();
    let slide_id = deck.slides[0].id.clone();
    history.apply(&mut deck, Operation::ReorderSlide { slide_id: slide_id.clone(), index: 2 }).unwrap();
    assert_eq!(deck.slides[2], original.slides[0]);
    assert!(render::document(&deck, 2).unwrap().contains("03 / 03"));
    assert!(render::document(&deck, 0).unwrap().contains("01 / 03"));
    let reordered = deck.clone();
    assert!(history.apply(&mut deck, Operation::ReorderSlide { slide_id, index: 3 }).is_err());
    assert_eq!(deck, reordered);
    history.undo(&mut deck); assert_eq!(deck, original);
    history.redo(&mut deck); assert_eq!(deck, reordered);
    assert_eq!(serde_json::from_str::<Deck>(&serde_json::to_string(&deck).unwrap()).unwrap(), deck);
}

#[test]
fn bullet_and_task_lists_are_escaped_and_noninteractive() {
    let html = render::markdown("Title\n- **Bold** item\n- [ ] Pending <img>\n- [x] Done\nFooter");
    assert!(html.contains("<strong>Bold</strong> item"));
    assert!(html.contains("aria-checked=\"false\"")); assert!(html.contains("aria-checked=\"true\""));
    assert!(html.contains("Pending &lt;img&gt;")); assert!(!html.contains("<input"));
    assert!(html.ends_with("<div class=\"text-line\">Footer</div>"));
}

#[test]
fn unicode_format_shortcuts_toggle_and_live_sessions_group_undo() {
    use lectern::editor::toggle_format;
    let (bold, a, b) = toggle_format("café 数学", 5, 7, "**");
    assert_eq!(bold, "café **数学**");
    assert_eq!(toggle_format(&bold, a, b, "**").0, "café 数学");
    assert_eq!(toggle_format("", 0, 0, "*").0, "**");
    let (bold, a, b) = toggle_format("Heading", 0, 7, "**");
    let (both, a, b) = toggle_format(&bold, a, b, "*");
    assert_eq!(both, "***Heading***");
    assert_eq!(render::markdown(&both), "<strong><em>Heading</em></strong>");
    assert_eq!(toggle_format(&both, a, b, "*").0, "**Heading**");
    let mut deck = Deck::blank(); let baseline = deck.clone(); let mut history = History::default();
    deck.slides[0].elements.push(object());
    if let Content::Text { text, .. } = &mut deck.slides[0].elements[0].content { *text = "many typed characters".into(); }
    history.record_session(baseline.clone(), &deck);
    let finished = deck.clone();
    assert!(history.undo(&mut deck)); assert_eq!(deck, baseline); assert!(!history.can_undo());
    history.redo(&mut deck); assert_eq!(deck, finished);
}

#[test]
fn presentation_fonts_inherit_override_validate_and_roundtrip() {
    let mut deck = lectern::samples::deck(); let id = deck.slides[0].id.clone();
    let mut element = deck.slides[0].elements[0].clone();
    if let Content::Text { style, .. } = &mut element.content { style.font_family = Some("DejaVu Serif".into()); }
    deck.apply(Operation::Replace { slide_id:id, element }).unwrap();
    let before = deck.clone(); let mut history = History::default();
    history.apply(&mut deck, Operation::SetDefaultFont { family:"DejaVu Sans Mono".into() }).unwrap();
    let html = render::document(&deck,0).unwrap();
    assert!(html.contains("font-family:&quot;DejaVu Serif&quot;"));
    assert!(html.contains("font-family:&quot;DejaVu Sans Mono&quot;"));
    assert_eq!(serde_json::from_str::<Deck>(&serde_json::to_string(&deck).unwrap()).unwrap(),deck);
    history.undo(&mut deck); assert_eq!(deck,before);
    assert!(deck.apply(Operation::SetDefaultFont { family:"x\";background:url(https://bad)".into() }).is_err());
    assert_eq!(deck,before);
}

#[test]
fn object_stacking_preserves_identity_content_history_and_saved_order() {
    let mut deck=Deck::blank(); let slide_id=deck.slides[0].id.clone();
    deck.slides[0].elements=(0..4).map(|_| object()).collect();
    let initial=deck.clone(); let ids:Vec<_>=deck.slides[0].elements.iter().map(|element| element.id.clone()).collect();
    let mut history=History::default();
    for target in [2,0,1,3] {
        let before=deck.clone();
        history.apply(&mut deck,Operation::ReorderElement{slide_id:slide_id.clone(),element_id:ids[3].clone(),index:target}).unwrap();
        assert_eq!(deck.slides[0].elements[target],initial.slides[0].elements[3]);
        for element in &deck.slides[0].elements { assert!(initial.slides[0].elements.contains(element)); }
        let html=render::document(&deck,0).unwrap();
        let positions:Vec<_>=deck.slides[0].elements.iter().map(|element|html.find(&format!("data-id=\"{}\"",element.id)).unwrap()).collect();
        assert!(positions.windows(2).all(|pair|pair[0]<pair[1]));
        let arranged=deck.clone(); assert!(history.undo(&mut deck)); assert_eq!(deck,before);
        assert!(history.redo(&mut deck)); assert_eq!(deck,arranged);
    }
    let before=deck.clone();
    assert!(!history.apply(&mut deck,Operation::ReorderElement{slide_id:slide_id.clone(),element_id:ids[3].clone(),index:3}).unwrap());
    for (slide,element,index) in [(slide_id.clone(),ids[0].clone(),4),("missing".into(),ids[0].clone(),0),(slide_id,"missing".into(),0)] {
        assert!(history.apply(&mut deck,Operation::ReorderElement{slide_id:slide,element_id:element,index}).is_err()); assert_eq!(deck,before);
    }
    // Save an order different from the starting order, including the same geometry.
    let (slide_id,element_id)=(deck.slides[0].id.clone(),ids[0].clone());
    history.apply(&mut deck,Operation::ReorderElement{slide_id,element_id,index:3}).unwrap();
    let parent=std::env::temp_dir().join(format!("lectern-layers-{}",new_id()));std::fs::create_dir(&parent).unwrap();
    let saved=project::create_named(&parent,&deck).unwrap();assert_eq!(project::load(&saved.location.directory).unwrap().deck,deck);
    std::fs::remove_dir_all(parent).unwrap();
}

#[test]
fn fractional_center_fields_preserve_unchanged_precision_bounds_and_resize_anchor() {
    use lectern::editor::{fractional_center, apply_fractional_fields};
    let size = Dimensions {width:1280,height:720};
    let original = Rect {x:73.12345678912345,y:171.875,width:480.0,height:160.0};
    assert_eq!(apply_fractional_fields(original,size,[None;4]),original);
    let centered = apply_fractional_fields(original,size,[Some(0.5),Some(0.5),None,None]);
    assert_eq!(centered,Rect {x:400.0,y:280.0,..original});
    assert_eq!(fractional_center(centered,size),[0.5,0.5]);
    let resized = apply_fractional_fields(original,size,[None,None,Some(512.0),Some(192.0)]);
    assert_eq!((resized.x,resized.y),(original.x,original.y));
    let mut deck = Deck::blank(); let slide_id=deck.slides[0].id.clone(); let id=new_id();
    deck.apply(Operation::Add {slide_id:slide_id.clone(),element:Element {id:id.clone(),rect:original,content:Content::Text {text:"unchanged".into(),style:Default::default()}}}).unwrap();
    let before=deck.clone();
    let outside=apply_fractional_fields(original,size,[Some(-2.0),Some(1.0),None,None]);
    assert_eq!(deck.apply(Operation::SetRect {slide_id,element_id:id,rect:outside}).unwrap_err(),"Object exceeds the pasteboard limits");
    assert_eq!(deck,before);
}

#[test]
fn slide_duplicate_delete_preserve_content_with_new_ids_derived_numbers_and_history() {
    let mut deck=lectern::samples::deck();
    let asset=LinkedAsset {id:new_id(),media_type:MediaType::Svg,source:AssetSource::External {path:"/tmp/shared-chart.svg".into()}};
    deck.slides[0].elements.push(Element {id:new_id(),rect:Rect {x:0.0,y:0.0,width:100.0,height:100.0},content:Content::Figure {asset_id:asset.id.clone()}});
    deck.assets.push(asset);
    let before=deck.clone(); let source=deck.slides[0].id.clone();
    let mut history=History::default();
    history.apply(&mut deck,Operation::DuplicateSlide {slide_id:source.clone()}).unwrap();
    let duplicate=deck.slides[1].clone();
    assert_ne!(duplicate.id,source); assert_eq!(duplicate.section_id,before.slides[0].section_id);
    for (copied,original) in duplicate.elements.iter().zip(&before.slides[0].elements) {
        assert_ne!(copied.id,original.id); assert_eq!(copied.rect,original.rect); assert_eq!(copied.content,original.content);
    }
    assert_eq!(deck.assets,before.assets); assert_eq!(deck.template,before.template); assert_eq!(deck.sections,before.sections);
    assert!(render::document(&deck,1).unwrap().contains("02 / 04"));
    let duplicated=deck.clone();
    history.apply(&mut deck,Operation::DeleteSlide {slide_id:source}).unwrap();
    assert_eq!(deck.slides[0],duplicate); assert!(render::document(&deck,0).unwrap().contains("01 / 03"));
    assert!(history.undo(&mut deck));assert_eq!(deck,duplicated);
    assert!(history.undo(&mut deck));assert_eq!(deck,before);assert!(history.redo(&mut deck));assert_eq!(deck,duplicated);
    assert_eq!(project::decode(&serde_json::to_vec(&deck).unwrap()).unwrap(),deck);
    let mut one=Deck::blank();let saved=one.clone();
    assert!(one.apply(Operation::DeleteSlide {slide_id:one.slides[0].id.clone()}).is_err());assert_eq!(one,saved);
    assert!(one.apply(Operation::DuplicateSlide {slide_id:"stale".into()}).is_err());assert_eq!(one,saved);
}

#[test]
fn thumbnail_drop_boundaries_handle_forward_backward_edges_and_noops() {
    use lectern::editor::reorder_destination;
    for (source,boundary,expected) in [(0,3,2),(2,0,0),(1,1,1),(1,2,1),(2,3,2),(0,0,0)] {
        assert_eq!(reorder_destination(source,boundary,3),Some(expected));
    }
    assert_eq!(reorder_destination(3,1,3),None);assert_eq!(reorder_destination(0,4,3),None);assert_eq!(reorder_destination(0,0,0),None);
}

#[test]
fn text_and_equation_alignment_validate_render_roundtrip_and_default_legacy_math_to_center() {
    let mut deck=lectern::samples::deck(); let original=deck.clone();let mut history=History::default();
    for index in [0,4] {
        for align in [Alignment::Left,Alignment::Center,Alignment::Right] {
            let slide_id=deck.slides[0].id.clone();let element_id=deck.slides[0].elements[index].id.clone();
            history.apply(&mut deck,Operation::SetAlignment {slide_id,element_id,align}).unwrap();
            let html=render::document(&deck,0).unwrap();
            assert!(html.contains(&format!("text-align:{}",match align {Alignment::Left=>"left",Alignment::Center=>"center",Alignment::Right=>"right"})));
        }
    }
    assert_eq!(project::decode(&serde_json::to_vec(&deck).unwrap()).unwrap(),deck);
    let old=serde_json::to_vec(&original).unwrap(); let reopened=project::decode(&old).unwrap();
    assert!(matches!(&reopened.slides[0].elements[4].content,Content::Text {style,..} if style.align==Alignment::Center&&style.panel));
    let before=deck.clone();assert!(deck.apply(Operation::SetAlignment {slide_id:deck.slides[0].id.clone(),element_id:deck.slides[0].elements[3].id.clone(),align:Alignment::Left}).is_err());assert_eq!(deck,before);
    assert!(parse_message(r#"{"session":"x","kind":"align","id":"x","align":"justify"}"#).is_err());
    assert!(parse_message(r#"{"session":"x","kind":"align","id":"x","align":"left"}"#).is_ok());
}


#[test]
fn arrow_nudges_preserve_fractional_geometry_stop_at_bounds_and_support_history() {
    use lectern::editor::{nudged_rect,NudgeDirection::*};
    let mut deck=Deck::blank();let slide_id=deck.slides[0].id.clone();let element=object();let id=element.id.clone();
    deck.apply(Operation::Add {slide_id:slide_id.clone(),element}).unwrap();let original=deck.clone();
    let mut history=History::default();let rect=nudged_rect(deck.slides[0].elements[0].rect,deck.dimensions,Right);
    assert_eq!(rect.x,81.25);assert_eq!(rect.y,120.125);
    history.apply(&mut deck,Operation::SetRect {slide_id:slide_id.clone(),element_id:id.clone(),rect}).unwrap();
    assert!(history.undo(&mut deck));assert_eq!(deck,original);assert!(history.redo(&mut deck));
    let edge=Rect{x:0.25,y:0.25,width:1279.5,height:719.5};
    assert_eq!(nudged_rect(edge,deck.dimensions,Left).x,-0.75);
    assert_eq!(nudged_rect(edge,deck.dimensions,Up).y,-0.75);
    assert_eq!(nudged_rect(edge,deck.dimensions,Right).x,1.25);
    assert_eq!(nudged_rect(edge,deck.dimensions,Down).y,1.25);
    assert_eq!(project::decode(&serde_json::to_vec(&deck).unwrap()).unwrap(),deck);
    assert!(matches!(parse_message(r#"{"session":"check","kind":"nudge","direction":"left"}"#).unwrap().request,Request::Nudge{direction:Left}));
    assert!(parse_message(r#"{"session":"check","kind":"nudge","direction":"diagonal"}"#).is_err());
}

#[test]
fn reference_point_coordinates_do_not_change_geometry_and_all_nine_points_position_correctly(){
    use lectern::editor::{ReferencePoint as P,fractional_position,apply_reference_fields};
    let size=Dimensions{width:1280,height:720};let r=Rect{x:103.123456789,y:70.234567891,width:400.25,height:200.5};
    for p in P::ALL{
        assert_eq!(apply_reference_fields(r,size,p,[None;4]),r);
        let [fx,fy]=p.factors();let pos=fractional_position(r,size,p);assert_eq!(pos,[(r.x+r.width*fx)/1280.,(r.y+r.height*fy)/720.]);
        let placed=apply_reference_fields(r,size,p,[Some(0.5),Some(0.5),None,None]);assert_eq!(fractional_position(placed,size,p),[0.5,0.5]);
        let resized=apply_reference_fields(r,size,p,[None,None,Some(300.),Some(100.)]);assert_eq!((resized.x,resized.y),(r.x,r.y));
        let both=apply_reference_fields(r,size,p,[Some(0.5),Some(0.5),Some(300.),Some(100.)]);assert_eq!(fractional_position(both,size,p),[0.5,0.5]);
    }
    let mut d=Deck::blank();let mut e=lectern::customization::new_element(&d,false);e.rect=apply_reference_fields(r,size,P::TopLeft,[Some(0.),Some(0.),None,None]);let id=e.id.clone();let slide_id=d.slides[0].id.clone();d.apply(Operation::Add{slide_id:slide_id.clone(),element:e}).unwrap();
    let br=apply_reference_fields(r,size,P::BottomRight,[Some(1.),Some(1.),None,None]);d.apply(Operation::SetRect{slide_id:slide_id.clone(),element_id:id.clone(),rect:br}).unwrap();let before=d.clone();assert!(d.apply(Operation::SetRect{slide_id,element_id:id,rect:apply_reference_fields(r,size,P::Center,[Some(-2.),None,None,None])}).is_err());assert_eq!(d,before);
}
