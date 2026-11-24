use std::{fs,path::{Path,PathBuf}};
use adw::gtk::gdk_pixbuf::{Colorspace,Pixbuf};
use lectern::{model::*,editor::History,portable,project,figures,object_clipboard::ObjectCopy};
fn temp()->PathBuf{let p=std::env::temp_dir().join(format!("lectern-owned-{}",new_id()));fs::create_dir(&p).unwrap();p}
fn png()->Vec<u8>{let p=Pixbuf::new(Colorspace::Rgb,true,8,24,12).unwrap();p.fill(0x3584e4ff);p.save_to_bufferv("png",&[]).unwrap()}
fn fixture(root:&Path)->Deck{
 fs::create_dir(root.join("originals")).unwrap();let originals=root.join("originals");
 fs::write(originals.join("same.png"),png()).unwrap();fs::write(originals.join("plot.html"),b"<!doctype html><p>Self-contained plot</p>").unwrap();fs::write(originals.join("clip.gif"),include_bytes!("fixtures/video.gif")).unwrap();
 let a=figures::asset_for_path(&originals.join("same.png"),None).unwrap();let h=lectern::interactive::asset_for_path(&originals.join("plot.html"),None).unwrap();let v=lectern::video::asset_for_path(&originals.join("clip.gif"),None).unwrap();
 let mut d=Deck::blank();d.title="Portable test".into();d.assets=vec![a.clone(),h.clone(),v.clone()];d.template.logo_asset_id=Some(a.id.clone());
 let rect=Rect{x:-20.25,y:120.125,width:300.5,height:170.25};
 d.slides[0].elements=vec![Element{id:new_id(),rect,content:Content::Figure{asset_id:a.id.clone()}},Element{id:new_id(),rect,content:Content::Figure{asset_id:a.id.clone()}},Element{id:new_id(),rect,content:Content::InteractiveHtml{asset_id:h.id.clone(),poster_asset_id:a.id.clone()}},Element{id:new_id(),rect,content:Content::Video{asset_id:v.id.clone(),playback:Default::default()}}];
 d.slides[0].notes="PRIVATE_EDITABLE_NOTES".into();d.slides[0].appearances=vec![RevealStep::objects(d.slides[0].elements.iter().map(|e|e.id.clone()))];d.validate().unwrap();d
}
#[test]
fn copies_detach_shared_sources_atomically_and_undo_redo_without_touching_originals(){
 let root=temp();let mut d=fixture(&root);let before=d.clone();let ids=portable::used_ids(&d);let original=fs::read(root.join("originals/same.png")).unwrap();
 let plan=portable::copies(&d,&root,&ids).unwrap();assert_eq!(d,before);assert!(!root.join("assets").exists());plan.write_to(&root).unwrap();let mut history=History::default();assert!(history.apply(&mut d,plan.operation).unwrap());
 assert_eq!(d.slides,before.slides);assert_eq!(d.template,before.template);assert!(d.assets.iter().all(|a|matches!(a.source,AssetSource::Owned{..})));assert_eq!(d.assets.iter().map(|a|&a.id).collect::<Vec<_>>(),before.assets.iter().map(|a|&a.id).collect::<Vec<_>>());
 fs::write(root.join("originals/same.png"),b"changed external data").unwrap();assert_eq!(fs::read(figures::resolve(&d.assets[0],Some(&root)).unwrap()).unwrap(),original);
 let owned=d.clone();assert!(history.undo(&mut d));assert_eq!(d,before);assert!(history.redo(&mut d));assert_eq!(d,owned);
 let again=portable::copies(&d,&root,&ids).unwrap();assert!(!history.apply(&mut d,again.operation).unwrap());
 project::save(&root,&d,None).unwrap();assert_eq!(project::load(&root).unwrap().deck,d);
 fs::rename(root.join("originals"),root.join("originals-unavailable")).unwrap();for a in &d.assets{assert!(figures::resolve(a,Some(&root)).unwrap().is_file());}
}
#[test]
fn invalid_missing_or_oversize_inputs_create_no_partial_copies_or_document_edits(){
 let root=temp();let d=fixture(&root);let before=d.clone();fs::write(root.join("originals/plot.html"),[0xff,0xfe]).unwrap();assert!(portable::copies(&d,&root,&portable::used_ids(&d)).is_err());assert!(!root.join("assets").exists());assert_eq!(d,before);
 fs::write(root.join("originals/plot.html"),b"<p>ok</p>").unwrap();fs::rename(root.join("originals/same.png"),root.join("originals/missing.png")).unwrap();assert!(portable::archive(&d,Some(&root)).is_err());
 let mut candidate=d.clone();for path in ["assets/owned/../escape.png","/tmp/a","assets/a.png","assets/owned/sub/a.png","assets/owned/.","assets/owned/"]{assert!(candidate.apply(Operation::SetAssetSources{sources:vec![(d.assets[0].id.clone(),AssetSource::Owned{path:path.into()})]}).is_err());assert_eq!(candidate,d);}
 let source=d.assets[0].source.clone();assert!(candidate.apply(Operation::SetAssetSources{sources:vec![(d.assets[0].id.clone(),source.clone()),(d.assets[0].id.clone(),source)]}).is_err());assert_eq!(candidate,d);
 assert!(candidate.apply(Operation::SetAssetSources{sources:vec![("missing".into(),AssetSource::Owned{path:"assets/owned/a.png".into()})]}).is_err());assert_eq!(candidate,d);
 let large=fs::File::create(root.join("originals/same.png")).unwrap();large.set_len((figures::MAX_SOURCE_BYTES+1)as u64).unwrap();assert!(portable::copies(&d,&root,&portable::used_ids(&d)).is_err());assert!(!root.join("assets").exists());
}
#[test]
fn owned_save_as_preserves_current_and_history_files_while_relative_links_stay_live(){
 let root=temp();let mut d=fixture(&root);let before=d.clone();let mut h=History::default();let plan=portable::copies(&d,&root,&portable::used_ids(&d)).unwrap();plan.write_to(&root).unwrap();h.apply(&mut d,plan.operation).unwrap();let owned=d.clone();h.undo(&mut d);
 let files=portable::Files::owned(&d,&h.owned_assets(),Some(&root)).unwrap();let parent=temp();let copied=project::create_named_with_assets(&parent,&d,&files).unwrap();h.externalize_project_links(&root);h.redo(&mut d);assert_eq!(d,owned);
 fs::rename(root.join("assets"),root.join("assets-unavailable")).unwrap();for a in &d.assets{assert!(figures::resolve(a,Some(&copied.location.directory)).unwrap().is_file());}
 let mut relative=before;relative.assets[0].source=AssetSource::Project{path:"assets/live.png".into()};figures::externalize_project_links(&mut relative,&root);assert!(matches!(&relative.assets[0].source,AssetSource::External{path}if Path::new(path)==root.join("assets/live.png")));
}
#[test]
fn collisions_and_symlinked_stores_never_overwrite_existing_data(){
 let root=temp();let d=fixture(&root);let plan=portable::copies(&d,&root,&portable::used_ids(&d)).unwrap();let outside=temp();std::os::unix::fs::symlink(&outside,root.join("assets")).unwrap();assert!(plan.write_to(&root).is_err());assert_eq!(fs::read_dir(outside).unwrap().count(),0);
 let root2=temp();plan.write_to(&root2).unwrap();plan.write_to(&root2).unwrap();let path=fs::read_dir(root2.join("assets/owned")).unwrap().next().unwrap().unwrap().path();fs::write(&path,b"existing user data").unwrap();assert!(plan.write_to(&root2).is_err());assert_eq!(fs::read(path).unwrap(),b"existing user data");
}
#[test]
fn clipboard_reuses_owned_assets_in_same_project_and_cross_project_paste_is_an_explicit_link(){
 let root=temp();let mut d=fixture(&root);let plan=portable::copies(&d,&root,&portable::used_ids(&d)).unwrap();plan.write_to(&root).unwrap();d.apply(plan.operation).unwrap();
 let copy=ObjectCopy::capture(&d,&d.slides[0].elements[0],Some(&root)).unwrap();let copy=ObjectCopy::decode(&copy.encode().unwrap()).unwrap();
 let (op,_)=copy.prepare(&d,&d.slides[0].id,Some(&root),0).unwrap();let mut same=d.clone();same.apply(op).unwrap();assert_eq!(same.assets,d.assets);
 let mut other=Deck::blank();let(op,_)=copy.prepare(&other,&other.slides[0].id,None,0).unwrap();other.apply(op).unwrap();assert!(matches!(other.assets[0].source,AssetSource::External{..}));
}
#[test]
fn zip_is_a_frozen_editable_copy_and_does_not_mutate_or_require_a_saved_deck(){
 let root=Path::new(env!("CARGO_MANIFEST_DIR")).join(".cache").join(format!("v15-package-test-{}",new_id()));fs::create_dir_all(&root).unwrap();let d=fixture(&root);let before=d.clone();
 let output=root.join("portable.zip");portable::write_archive(&d,None,&output).unwrap();assert_eq!(d,before);assert!(!root.join("assets").exists());let bytes=fs::read(&output).unwrap();assert_eq!(std::os::unix::fs::PermissionsExt::mode(&fs::metadata(&output).unwrap().permissions())&0o077,0);assert!(bytes.starts_with(b"PK\x03\x04"));
 fs::rename(root.join("originals"),root.join("originals-unavailable")).unwrap();assert_eq!(fs::read(&output).unwrap(),bytes);assert!(portable::write_archive(&d,None,&output).is_err());assert_eq!(fs::read(&output).unwrap(),bytes);
 fs::write(root.join("expected-deck.json"),serde_json::to_vec_pretty(&d).unwrap()).unwrap();
 // Host-side Python zipfile independently checks CRCs and extraction, then the
 // actual app's --check-project opens this artifact without its originals.
 println!("PORTABLE_ZIP_FIXTURE={}",output.display());
}
#[test]
fn every_supported_source_type_is_copied_byte_for_byte_without_changing_objects(){
 let root=temp();let mut d=Deck::blank();let formats=[("image.png",MediaType::Png,png()),("image.jpg",MediaType::Jpeg,{let p=Pixbuf::new(Colorspace::Rgb,false,8,16,8).unwrap();p.fill(0xff0000ff);p.save_to_bufferv("jpeg",&[]).unwrap()}),("image.svg",MediaType::Svg,br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="8"><rect width="16" height="8"/></svg>"#.to_vec()),("figure.pdf",MediaType::Pdf,include_bytes!("fixtures/figure.pdf").to_vec()),("clip.mp4",MediaType::Mp4,include_bytes!("fixtures/video.mp4").to_vec()),("clip.webm",MediaType::Webm,include_bytes!("fixtures/video.webm").to_vec()),("clip.gif",MediaType::Gif,include_bytes!("fixtures/video.gif").to_vec())];
 let mut expected=Vec::new();
 for(name,media_type,bytes)in formats{let path=root.join(name);fs::write(&path,&bytes).unwrap();let a=LinkedAsset{id:new_id(),media_type,source:AssetSource::External{path:path.to_str().unwrap().into()}};let content=if media_type.is_video(){Content::Video{asset_id:a.id.clone(),playback:Default::default()}}else{Content::Figure{asset_id:a.id.clone()}};d.slides[0].elements.push(Element{id:new_id(),rect:Rect{x:10.,y:80.,width:200.,height:100.},content});d.assets.push(a);expected.push(bytes);}
 let before=d.slides.clone();let plan=portable::copies(&d,&root,&portable::used_ids(&d)).unwrap();plan.write_to(&root).unwrap();d.apply(plan.operation).unwrap();assert_eq!(d.slides,before);
 for(a,bytes)in d.assets.iter().zip(expected){assert_eq!(fs::read(figures::resolve(a,Some(&root)).unwrap()).unwrap(),bytes);}
}
#[test]
fn zip_cannot_replace_a_source_or_owned_history_file_and_failure_preserves_previous_output(){
 let root=temp();let mut d=fixture(&root);let original=root.join("originals/same.png");let disguised=root.join("originals/source.zip");fs::rename(&original,&disguised).unwrap();d.assets[0].source=AssetSource::External{path:disguised.to_str().unwrap().into()};let bytes=fs::read(&disguised).unwrap();assert!(portable::write_archive(&d,Some(&root),&disguised).is_err());assert_eq!(fs::read(&disguised).unwrap(),bytes);
 fs::create_dir(root.join("assets")).unwrap();let retained=root.join("assets/undo-only.zip");fs::write(&retained,b"history data").unwrap();assert!(portable::write_archive(&d,Some(&root),&retained).is_err());assert_eq!(fs::read(retained).unwrap(),b"history data");
 let output=root.join("previous.zip");fs::write(&output,b"previous archive").unwrap();fs::write(root.join("originals/plot.html"),[0xff]).unwrap();assert!(portable::write_archive(&d,Some(&root),&output).is_err());assert_eq!(fs::read(output).unwrap(),b"previous archive");
}
#[test]
fn existing_destination_revision_and_invalid_deck_fail_before_asset_or_deck_replacement(){
 let root=temp();let mut d=fixture(&root);let plan=portable::copies(&d,&root,&portable::used_ids(&d)).unwrap();plan.write_to(&root).unwrap();d.apply(plan.operation).unwrap();let files=portable::Files::owned(&d,&[],Some(&root)).unwrap();
 let destination=temp();let old=Deck::blank();let saved=project::save(&destination,&old,None).unwrap();let mut invalid=d.clone();invalid.slides.clear();assert!(project::replace_confirmed_with_assets(&saved.location,&invalid,&files).is_err());assert!(!destination.join("assets").exists());assert_eq!(project::load(&destination).unwrap().deck,old);
 let changed=Deck::blank();project::save(&destination,&changed,Some(&saved.location.revision)).unwrap();assert!(project::replace_confirmed_with_assets(&saved.location,&d,&files).is_err());assert!(!destination.join("assets").exists());assert_eq!(project::load(&destination).unwrap().deck,changed);
 let current=project::load(&destination).unwrap().location;files.write_to(&destination).unwrap();let owned_file=figures::resolve(&d.assets[0],Some(&destination)).unwrap();fs::write(&owned_file,b"keep my existing data").unwrap();assert!(project::replace_confirmed_with_assets(&current,&d,&files).is_err());assert_eq!(project::load(&destination).unwrap().deck,changed);assert_eq!(fs::read(owned_file).unwrap(),b"keep my existing data");
}
