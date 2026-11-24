use std::{fs,path::PathBuf};
use lectern::{model::new_id,startup};
fn root()->PathBuf{let p=std::env::temp_dir().join(format!("lectern-first-{}",new_id()));fs::create_dir(&p).unwrap();p.join("profile")}
#[test]
fn a_new_profile_opens_the_editable_demo_once_and_preserves_its_media(){
 let root=root();let demo=startup::prepare(&root,false).unwrap().unwrap();assert_eq!(demo.title,"Welcome to Lectern");assert_eq!(demo.slides.len(),10);demo.validate().unwrap();
 for asset in &demo.assets{assert!(lectern::figures::resolve(asset,None).unwrap().is_file());}
 assert_eq!(fs::read(root.join(startup::MARKER)).unwrap(),b"seen\n");assert!(startup::prepare(&root,false).unwrap().is_none());
 let bytes=fs::read(lectern::figures::resolve(&demo.assets[0],None).unwrap()).unwrap();assert_eq!(bytes,lectern::demo::MEDIA[0].1);
}
#[test]
fn explicit_file_open_never_prepares_a_demo_or_repeats_welcome_later(){
 let root=root();assert!(startup::prepare(&root,true).unwrap().is_none());assert_eq!(fs::read_dir(&root).unwrap().count(),1);assert!(startup::prepare(&root,false).unwrap().is_none());
}
#[test]
fn existing_lectern_profiles_keep_their_files_and_blank_startup(){
 let root=root();fs::create_dir(&root).unwrap();fs::write(root.join("designs.json"),b"existing user library").unwrap();assert!(startup::prepare(&root,false).unwrap().is_none());assert_eq!(fs::read(root.join("designs.json")).unwrap(),b"existing user library");
}
#[test]
fn an_invalid_profile_path_fails_without_replacing_existing_data(){
 let root=root();fs::write(&root,b"keep this file").unwrap();assert!(startup::prepare(&root,false).is_err());assert_eq!(fs::read(root).unwrap(),b"keep this file");
}
