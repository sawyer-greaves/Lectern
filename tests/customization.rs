use lectern::{customization::*,model::*,editor::History,project,render,object_clipboard::ObjectCopy};
fn palette()->Imported{decode(include_bytes!("../examples/customization/palette.starter.json")).unwrap()}
fn template()->Imported{decode(include_bytes!("../examples/customization/template.starter.json")).unwrap()}
fn apply(deck:&mut Deck){let(p,_)=deck.designs.import(palette()).unwrap();let(t,_)=deck.designs.import(template()).unwrap();deck.theme_id=p;deck.template.id=t;deck.validate().unwrap();}
#[test]
fn imports_roundtrip_offline_with_history_and_no_geometry_or_font_change(){
 let mut deck=lectern::samples::deck();let old=deck.clone();let mut designs=Designs::default();let(p,_)=designs.import(palette()).unwrap();let(t,_)=designs.import(template()).unwrap();let mut history=History::default();
 history.apply(&mut deck,Operation::SetDesigns{designs,theme_id:p,template_id:t}).unwrap();assert_eq!(deck.slides,old.slides);assert_eq!(deck.default_font,old.default_font);
 let dir=std::env::temp_dir().join(format!("lectern-import-{}",new_id()));std::fs::create_dir(&dir).unwrap();project::save(&dir,&deck,None).unwrap();assert_eq!(project::load(&dir).unwrap().deck,deck);
 let html=render::document(&deck,0).unwrap();assert!(html.contains("aria-current=\"step\""));assert!(html.contains("--header-font:14px"));
 assert!(history.undo(&mut deck));assert_eq!(deck,old);assert!(history.redo(&mut deck));assert_eq!(project::load(&dir).unwrap().deck,deck);
}
#[test]
fn legacy_schema_two_preserves_literal_colors_without_guessing_roles(){
 let mut deck=lectern::samples::deck();if let Content::Text{style,..}=&mut deck.slides[0].elements[0].content{style.color="#223a3c".into();style.font_family=Some("DejaVu Serif".into());style.font_size=21.0;}let mut json=serde_json::to_value(&deck).unwrap();json["schema_version"]=2.into();json.as_object_mut().unwrap().remove("designs");
 for s in json["slides"].as_array_mut().unwrap(){for e in s["elements"].as_array_mut().unwrap(){if let Some(style)=e["content"].get_mut("style"){style.as_object_mut().unwrap().remove("background_role");}}}
 assert_eq!(project::decode(&serde_json::to_vec(&json).unwrap()).unwrap(),deck);
}
#[test]
fn new_defaults_roles_overrides_media_and_clipboard_are_explicit(){
 let mut deck=Deck::blank();apply(&mut deck);let mut e=new_element(&deck,false);let id=e.id.clone();assert_eq!(e.rect.x,64.0);assert_eq!(e.rect.width,640.0);
 if let Content::Text{style,..}=&mut e.content{assert_eq!(style.color,"role:ink");assert_eq!(style.font_size,28.0);style.font_family=Some("Serif".into());}
 deck.slides[0].elements.push(e.clone());deck.designs.palettes[0].colors.insert("ink".into(),"#eeffdd".into());
 assert!(render::document(&deck,0).unwrap().contains("color:#eeffdd"));assert!(render::document(&deck,0).unwrap().contains("Serif"));
 let copy=ObjectCopy::capture(&deck,&e,None).unwrap();let copy=ObjectCopy::decode(&copy.encode().unwrap()).unwrap();
 let (op,_)=copy.prepare(&deck,&deck.slides[0].id,None,1).unwrap();let mut same=deck.clone();same.apply(op).unwrap();if let Content::Text{style,..}=&same.slides[0].elements[1].content{assert_eq!(style.color,"role:ink");}else{panic!()}
 let mut other=Deck::blank();let(op,_)=copy.prepare(&other,&other.slides[0].id,None,1).unwrap();other.apply(op).unwrap();if let Content::Text{style,..}=&other.slides[0].elements[0].content{assert_eq!(style.color,"#eeffdd");assert_eq!(style.font_family.as_deref(),Some("Serif"));}else{panic!()}
 if let Content::Text{style,..}=&mut deck.slides[0].elements[0].content{style.color="#223a3c".into();}
 assert!(render::document(&deck,0).unwrap().contains("color:#223a3c"));assert_eq!(deck.slides[0].elements[0].id,id);
 let r=media_box(&deck,true).unwrap();let f=lectern::figures::fitted_rect(100,400,r);assert!(f.x>=r.x && f.y>=r.y && f.width<=r.width && f.height<=r.height);assert!((f.width/f.height-0.25).abs()<0.001);
 let mut math=new_element(&deck,true);if let Content::Math{style,..}=&mut math.content{style.panel=true;style.background_role="accent".into();}
 deck.slides[0].elements.push(math.clone());let c=ObjectCopy::capture(&deck,&math,None).unwrap();let(op,_)=c.prepare(&other,&other.slides[0].id,None,1).unwrap();other.apply(op).unwrap();if let Content::Math{style,..}=&other.slides[0].elements[1].content{assert_eq!(style.background_role,"#3f796b");}else{panic!()}
}
#[test]
fn strict_bounded_input_rejects_unsupported_data_and_conflicts_atomically(){
 let src=include_str!("../examples/customization/template.starter.json");
 for (from,to) in [("\"version\": 1","\"version\": 999"),("\"coordinate_system\"","\"css\""),("deck.template.institution","alert(1)"),("\"ink\"","\"nonsense\""),("\"width\": 0.9","\"width\": 2.0"),("\"preserve_aspect\": true","\"preserve_aspect\": false"),("fractional-top-left","https://example.com")]{assert!(decode(src.replace(from,to).as_bytes()).is_err(),"{from}");}
 assert!(decode(&vec![b' ';MAX_IMPORT_BYTES+1]).is_err());
 let p=include_str!("../examples/customization/palette.starter.json");assert!(decode(p.replace("#fffefb","red; background:url(x)").as_bytes()).is_err());assert!(decode(p.replace("\"version\": 2","\"version\": 2, \"evil\": true").as_bytes()).is_err());
 assert!(decode(p.replace(r##""paper":"##, r##""ink": "#112233", "paper":"##).as_bytes()).is_err());
 let mut d=Designs::default();d.import(palette()).unwrap();let old=d.clone();d.import(palette()).unwrap();assert_eq!(d,old);
 let Imported::Palette(mut conflict)=palette() else{panic!()};conflict.name="Conflicting name".into();assert!(d.import(Imported::Palette(conflict)).is_err());assert_eq!(d,old);
 let mut deck=Deck::blank();let old=deck.clone();assert!(deck.apply(Operation::SetDesigns{designs:d,theme_id:"missing".into(),template_id:"blank".into()}).is_err());assert_eq!(deck,old);
}
#[test]
fn export_uses_resolved_designs_in_both_modes_and_frozen_custom_logo(){
 let mut deck=lectern::samples::deck();deck.default_font="DejaVu Sans".into();apply(&mut deck);deck.designs.palettes[0].colors.insert("paper".into(),"#eeeedd".into());deck.designs.templates[0].shared_components.header.rect.x=0.02;
 let logo=LinkedAsset{id:new_id(),media_type:MediaType::Svg,source:AssetSource::External{path:format!("{}/assets/stage/gaussian.svg",env!("CARGO_MANIFEST_DIR"))}};deck.template.logo_asset_id=Some(logo.id.clone());deck.assets.push(logo);
 let snapshot=lectern::export::Snapshot::freeze(&deck,None).unwrap();for pdf in [false,true]{let html=snapshot.html(pdf).unwrap();assert!(html.contains("--paper:#eeeedd"));assert!(html.contains("left:2%"));assert!(html.contains("alt=\"Institution logo\""));assert!(!html.contains("src=\"lectern://app/figures"));}
}
#[test]
fn file_reads_design_counts_and_cross_kind_conflicts_are_bounded(){
 let dir=std::env::temp_dir().join(format!("lectern-import-files-{}",new_id()));std::fs::create_dir(&dir).unwrap();let file=dir.join("palette.json");std::fs::write(&file,include_bytes!("../examples/customization/palette.starter.json")).unwrap();assert!(read(&file).is_ok());
 let link=dir.join("link.json");std::os::unix::fs::symlink(&file,&link).unwrap();assert!(read(&link).is_err());assert!(read(&dir).is_err());assert!(read(&dir.join("missing")).is_err());
 std::fs::write(&file,vec![b' ';MAX_IMPORT_BYTES+1]).unwrap();assert!(read(&file).is_err());
 let mut d=Designs::default();let(p,_)=d.import(palette()).unwrap();let before=d.clone();let Imported::Template(mut t)=template() else{panic!()};t.id=p;assert!(d.import(Imported::Template(t)).is_err());assert_eq!(d,before);
 let Imported::Palette(p)=palette() else{panic!()};for i in 1..32{let mut p=p.clone();p.id=format!("palette-{i}");d.import(Imported::Palette(p)).unwrap();}let before=d.clone();let mut p=p;p.id="one-too-many".into();assert!(d.import(Imported::Palette(p)).is_err());assert_eq!(d,before);
 let mut deck=Deck::blank();apply(&mut deck);let mut value=serde_json::to_value(&deck).unwrap();value["designs"]["templates"][0]["new_object_defaults"]["text"]["color_role"]="unknown".into();assert!(project::decode(&serde_json::to_vec(&value).unwrap()).is_err());
}
