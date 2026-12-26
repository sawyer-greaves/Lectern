use std::path::Path;
use lectern::{editor::History, model::*, object_clipboard::{ObjectCopy,MAX_BYTES}, project};
fn source(content:Content) -> Deck {
    let mut deck=Deck::blank();
    deck.slides[0].elements.push(Element {id:new_id(),rect:Rect{x:10.25,y:20.5,width:400.5,height:100.25},content}); deck
}
#[test]
fn content_types_copy_with_new_identity_and_one_history_step() {
    for content in [Content::Text{text:"**Hello**".into(),style:Default::default()},
        Content::Math{latex:"x^2".into(),caption:"Equation".into(),style:MathStyle{font_size:32.0,color:"#223a3c".into(),panel:true,align:Alignment::Center, background_role: "surface".into()}},
        Content::Diagram{diagram:Diagram::Gaussian,caption:"Gaussian".into()}] {
        let original=source(content); let mut deck=original.clone();
        let copy=ObjectCopy::decode(&ObjectCopy::capture(&deck,&deck.slides[0].elements[0],None).unwrap().encode().unwrap()).unwrap();
        let (op,id)=copy.prepare(&deck,&deck.slides[0].id,None,1).unwrap();
        let mut history=History::default(); history.apply(&mut deck,op).unwrap();
        let pasted=deck.clone(); let element=deck.slides[0].elements.last().unwrap();
        assert_eq!(element.content,original.slides[0].elements[0].content); assert_eq!(element.id,id);
        assert_ne!(element.id,original.slides[0].elements[0].id); assert_ne!(element.rect,original.slides[0].elements[0].rect);
        assert!(history.undo(&mut deck)); assert_eq!(deck,original);
        assert!(history.redo(&mut deck)); assert_eq!(deck,pasted);
        let parent=std::env::temp_dir().join(format!("lectern-copy-{}",new_id())); std::fs::create_dir(&parent).unwrap();
        let saved=project::create_named(&parent,&deck).unwrap(); assert_eq!(project::load(&saved.location.directory).unwrap().deck,deck);
        std::fs::remove_dir_all(parent).unwrap();
    }
}
#[test]
fn linked_figures_reuse_locally_and_remap_cross_project_without_reading_files() {
    let asset=LinkedAsset{id:new_id(),media_type:MediaType::Png,source:AssetSource::Project{path:"assets/missing.png".into()}};
    let mut original=source(Content::Figure{asset_id:asset.id.clone()}); original.assets.push(asset);
    let base=Path::new("/tmp/lectern-source");
    let copy=ObjectCopy::capture(&original,&original.slides[0].elements[0],Some(base)).unwrap();
    let mut local=original.clone(); let (op,_)=copy.prepare(&local,&local.slides[0].id,Some(base),1).unwrap();local.apply(op).unwrap();
    assert_eq!(local.assets.len(),1);
    let mut other=Deck::blank(); let (op,_)=copy.prepare(&other,&other.slides[0].id,None,1).unwrap();other.apply(op).unwrap();
    assert_eq!(other.assets.len(),1); assert_ne!(other.assets[0].id,original.assets[0].id);
    assert_eq!(other.assets[0].source,AssetSource::External{path:"/tmp/lectern-source/assets/missing.png".into()});
    let before=other.clone(); let mut history=History::default();
    let (op,_)=copy.prepare(&other,"missing-slide",None,1).unwrap(); assert!(history.apply(&mut other,op).is_err());assert_eq!(other,before);
}
#[test]
fn cross_slide_and_project_paste_preserves_font_and_stays_in_bounds() {
    let original=source(Content::Text{text:"Portable appearance".into(),style:Default::default()});
    let copy=ObjectCopy::capture(&original,&original.slides[0].elements[0],None).unwrap();
    let mut other=Deck::blank();other.default_font="DejaVu Serif".into();
    for serial in [1,2,79,u32::MAX] {
        let (op,_)=copy.prepare(&other,&other.slides[0].id,None,serial).unwrap();other.apply(op).unwrap();
        assert!(matches!(&other.slides[0].elements.last().unwrap().content,Content::Text{style,..} if style.font_family.as_deref()==Some(original.default_font.as_str())));
    }
    other.validate().unwrap();
    let mut full=original.clone(); full.slides[0].elements[0].rect=Rect{x:0.0,y:0.0,width:full.dimensions.width as f64,height:full.dimensions.height as f64};
    let (op,_)=ObjectCopy::capture(&full,&full.slides[0].elements[0],None).unwrap().prepare(&full,&full.slides[0].id,None,1).unwrap();full.apply(op).unwrap();
}
#[test]
fn untrusted_clipboard_is_bounded_versioned_and_validated() {
    let deck=source(Content::Text{text:"Safe".into(),style:Default::default()});
    let bytes=ObjectCopy::capture(&deck,&deck.slides[0].elements[0],None).unwrap().encode().unwrap();
    for (key,value) in [("version",serde_json::json!(99)),("source_directory",serde_json::json!("relative")),("unknown",serde_json::json!(true))] {
        let mut data:serde_json::Value=serde_json::from_slice(&bytes).unwrap();data[key]=value;
        assert!(ObjectCopy::decode(&serde_json::to_vec(&data).unwrap()).is_err());
    }
    let mut data:serde_json::Value=serde_json::from_slice(&bytes).unwrap();data["element"]["rect"]["width"]=serde_json::json!(-1);
    assert!(ObjectCopy::decode(&serde_json::to_vec(&data).unwrap()).is_err());
    assert!(ObjectCopy::decode(&vec![b' ';MAX_BYTES+1]).is_err());assert!(ObjectCopy::decode(b"bad").is_err());
}
#[test]
fn equation_macro_dependencies_are_atomic_and_conflicts_do_not_change_the_target() {
    let mut original=source(Content::Math{latex:"\\result".into(),caption:"Macro".into(),style:MathStyle{font_size:32.0,color:"#223a3c".into(),panel:true,align:Alignment::Center, background_role: "surface".into()}});
    original.math_macros.insert("\\result".into(),"x^2".into());
    let copy=ObjectCopy::capture(&original,&original.slides[0].elements[0],None).unwrap();
    let mut target=Deck::blank();let before=target.clone();let mut history=History::default();
    let (op,_)=copy.prepare(&target,&target.slides[0].id,None,1).unwrap();history.apply(&mut target,op).unwrap();
    assert_eq!(target.math_macros,original.math_macros);history.undo(&mut target);assert_eq!(target,before);
    target.math_macros.insert("\\result".into(),"y^3".into());let before=target.clone();
    let (op,_)=copy.prepare(&target,&target.slides[0].id,None,1).unwrap();assert!(history.apply(&mut target,op).is_err());assert_eq!(target,before);
}

#[test]
fn plain_text_does_not_transfer_unrelated_macros_and_math_keeps_transitive_dependencies() {
    let mut original=source(Content::Text{text:r"Ordinary text and `\lecternLocal`".into(),style:Default::default()});
    original.math_macros=std::collections::BTreeMap::from([(r"\lecternLocal".into(),r"\inner".into()),(r"\inner".into(),"x^2".into()),(r"\unrelated".into(),"y".into())]);
    for text in [r"Ordinary \lecternLocal",r"`$\lecternLocal$`",r"Escaped \$\lecternLocal\$",r"$$\lecternLocal$$"] {
        original.slides[0].elements[0].content=Content::Text{text:text.into(),style:Default::default()};
        let copy=ObjectCopy::capture(&original,&original.slides[0].elements[0],None).unwrap();
        let mut target=Deck::blank();let (op,_)=copy.prepare(&target,&target.slides[0].id,None,1).unwrap();target.apply(op).unwrap();
        assert!(target.math_macros.is_empty(),"{text}");
    }
    original.slides[0].elements[0].content=Content::Text{text:r"Use $\lecternLocal$ here".into(),style:Default::default()};
    let copy=ObjectCopy::capture(&original,&original.slides[0].elements[0],None).unwrap();
    let mut target=Deck::blank();let (op,_)=copy.prepare(&target,&target.slides[0].id,None,1).unwrap();target.apply(op).unwrap();
    assert_eq!(target.math_macros.len(),2);assert!(!target.math_macros.contains_key(r"\unrelated"));
    assert_eq!(original.math_macros.len(),3);assert!(Deck::blank().math_macros.is_empty());
}

#[test]
fn cut_then_paste_across_slides_restores_reveal_on_undo() {
    let mut deck = source(Content::Text { text: "Move me".into(), style: Default::default() });
    let element = deck.slides[0].elements[0].clone();
    deck.slides[0].appearances.push(RevealStep::objects([element.id.clone()]));
    deck.slides.push(Deck::blank().slides.remove(0));
    let original = deck.clone();
    let bytes = ObjectCopy::capture(&deck, &element, None).unwrap().encode().unwrap();
    let mut history = History::default();
    history.apply(&mut deck, Operation::Remove {
        slide_id: original.slides[0].id.clone(), element_id: element.id.clone(),
    }).unwrap();
    assert!(deck.slides[0].elements.is_empty() && deck.slides[0].appearances.is_empty());
    let cut = deck.clone();
    let (op, id) = ObjectCopy::decode(&bytes).unwrap().prepare(&deck, &deck.slides[1].id, None, 1).unwrap();
    history.apply(&mut deck, op).unwrap();
    assert_ne!(id, element.id);
    assert_eq!(deck.slides[1].elements[0].content, element.content);
    let pasted = deck.clone();
    assert!(history.undo(&mut deck));
    assert_eq!(deck, cut);
    assert!(history.undo(&mut deck));
    assert_eq!(deck, original);
    assert!(history.redo(&mut deck) && history.redo(&mut deck));
    assert_eq!(deck, pasted);
}
