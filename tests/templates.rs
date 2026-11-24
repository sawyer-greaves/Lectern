use lectern::{editor::History, model::*, project, render};

fn setup() -> Deck {
    let mut deck = Deck::blank();
    deck.apply(Operation::SetSections {sections:vec![Section{id:"intro".into(),title:"Introduction".into()},Section{id:"results".into(),title:"Results".into()}]}).unwrap();
    deck.apply(Operation::AddSlide {slide:Slide{appearances:Vec::new(),notes:String::new(),id:new_id(),title:"Second".into(),section_id:Some("results".into()),elements:vec![]}}).unwrap();
    deck.apply(Operation::AssignSection {slide_id:deck.slides[0].id.clone(),section_id:Some("intro".into())}).unwrap();
    deck
}
#[test]
fn shared_branding_is_derived_for_all_slides_and_blank_hides_it() {
    let mut deck = setup(); let original_slides = deck.slides.clone();
    let asset = LinkedAsset{id:new_id(),media_type:MediaType::Svg,source:AssetSource::External {path:"/tmp/logo.svg".into()}};
    let template = Template{id:"academic".into(),institution:"University <script>".into(),department:"Physics & Math".into(),logo_asset_id:Some(asset.id.clone())};
    let mut history = History::default();
    history.apply(&mut deck,Operation::SetTemplate {template,logo:Some(asset.clone())}).unwrap();
    let image = lectern::figures::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"),"/assets/stage/gaussian.svg")),MediaType::Svg).unwrap();
    let mut views = lectern::figures::Views::new(); views.insert(asset.id.clone(),lectern::figures::View {image:Some(image),message:String::new()});
    for i in 0..2 {
        let html = render::document_with_figures(&deck,i,&views).unwrap();
        assert!(html.contains("University &lt;script&gt;")); assert!(html.contains("Physics &amp; Math"));
        assert!(html.contains(&format!("asset-{}",asset.id))); assert!(html.contains("template-logo"));
        assert_eq!(html.matches("aria-current=\"step\"").count(),1);
    }
    let mut template = deck.template.clone(); template.id = "blank".into();
    history.apply(&mut deck,Operation::SetTemplate {template,logo:None}).unwrap();
    assert!(!render::document(&deck,0).unwrap().contains("class=\"roadmap\""));
    assert_eq!(deck.slides,original_slides); assert!(history.undo(&mut deck)); assert_eq!(deck.template.id,"academic");
    assert!(history.redo(&mut deck)); assert_eq!(deck.template.id,"blank");
}
#[test]
fn section_order_and_removal_update_derived_states_and_restore_assignments() {
    let mut deck = setup(); deck.template.id = "academic".into(); let before = deck.clone();
    let mut sections = deck.sections.clone(); sections.reverse();
    let mut history = History::default(); history.apply(&mut deck,Operation::SetSections {sections}).unwrap();
    let html = render::document(&deck,0).unwrap();
    assert!(html.contains("roadmap-section past\">Results")); assert!(html.contains("aria-current=\"step\">Introduction"));
    assert_eq!(deck.slides,before.slides);
    history.apply(&mut deck,Operation::SetSections {sections:vec![]}).unwrap();
    assert!(deck.slides.iter().all(|slide|slide.section_id.is_none()));
    assert!(!render::document(&deck,0).unwrap().contains("aria-current"));
    assert!(history.undo(&mut deck)); assert_eq!(deck.slides,before.slides);
    assert!(history.undo(&mut deck)); assert_eq!(deck,before);
}
#[test]
fn invalid_settings_are_atomic_and_roundtrip_retains_structured_metadata() {
    let mut deck = setup(); let before = deck.clone();
    assert!(deck.apply(Operation::AssignSection {slide_id:deck.slides[0].id.clone(),section_id:Some("missing".into())}).is_err()); assert_eq!(deck,before);
    assert!(deck.apply(Operation::SetSections {sections:vec![deck.sections[0].clone(),deck.sections[0].clone()]}).is_err()); assert_eq!(deck,before);
    let mut template = deck.template.clone(); template.logo_asset_id = Some("missing".into());
    assert!(deck.apply(Operation::SetTemplate {template,logo:None}).is_err()); assert_eq!(deck,before);
    let bytes = serde_json::to_vec(&deck).unwrap(); assert_eq!(project::decode(&bytes).unwrap(),deck);
    let dir = std::env::temp_dir().join(format!("lectern-templates-{}",new_id())); std::fs::create_dir(&dir).unwrap();
    project::save(&dir,&deck,None).unwrap(); assert_eq!(project::load(&dir).unwrap().deck,deck);
}

#[test]
fn replacing_shared_logo_preserves_figure_references_and_history() {
    let mut deck = setup(); deck.template.id = "academic".into();
    let mut history = History::default();
    let first = LinkedAsset {id:new_id(),media_type:MediaType::Png,source:AssetSource::External {path:"/tmp/first.png".into()}};
    let mut template = deck.template.clone(); template.logo_asset_id = Some(first.id.clone());
    history.apply(&mut deck,Operation::SetTemplate {template,logo:Some(first.clone())}).unwrap();
    let old = deck.clone();
    let second = LinkedAsset {id:new_id(),media_type:MediaType::Svg,source:AssetSource::External {path:"/tmp/second.svg".into()}};
    let mut template = deck.template.clone(); template.logo_asset_id = Some(second.id.clone());
    history.apply(&mut deck,Operation::SetTemplate {template,logo:Some(second.clone())}).unwrap();
    assert_eq!(deck.assets,vec![second.clone()]);
    assert!(history.undo(&mut deck)); assert_eq!(deck,old); assert!(history.redo(&mut deck));
    deck.apply(Operation::Add {slide_id:deck.slides[0].id.clone(),element:Element {id:new_id(),rect:Rect {x:0.0,y:0.0,width:100.0,height:100.0},content:Content::Figure {asset_id:second.id.clone()}}}).unwrap();
    let mut template = deck.template.clone(); template.logo_asset_id = None;
    deck.apply(Operation::SetTemplate {template,logo:None}).unwrap();
    assert_eq!(deck.assets,vec![second]);
    assert_eq!(project::decode(&serde_json::to_vec(&deck).unwrap()).unwrap(),deck);
}
