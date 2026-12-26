use std::{fs,path::PathBuf};
use lectern::{model::new_id,startup};
fn root()->PathBuf{let p=std::env::temp_dir().join(format!("lectern-first-{}",new_id()));fs::create_dir(&p).unwrap();p.join("profile")}
#[test]
fn a_new_profile_opens_the_editable_demo_once_and_preserves_its_media(){
 let root=root();let demo=startup::prepare(&root,false).unwrap().unwrap();assert_eq!(demo.title,"Welcome to Lectern");assert_eq!(demo.slides.len(),15);demo.validate().unwrap();
 for asset in &demo.assets{assert!(lectern::figures::resolve(asset,None).unwrap().is_file());}
 assert_eq!(fs::read(root.join(startup::MARKER)).unwrap(),b"seen\n");assert!(startup::prepare(&root,false).unwrap().is_none());
 let bytes=fs::read(lectern::figures::resolve(&demo.assets[0],None).unwrap()).unwrap();assert_eq!(bytes,lectern::demo::MEDIA[0].1);
}
#[test]
fn explicit_file_open_never_prepares_a_demo_or_repeats_welcome_later(){
 let root=root();assert!(startup::prepare(&root,true).unwrap().is_none());assert_eq!(fs::read_dir(&root).unwrap().count(),1);assert!(startup::prepare(&root,false).unwrap().is_none());
}
#[test]
fn existing_lectern_profiles_keep_their_files_and_skip_the_demo(){
 let root=root();fs::create_dir(&root).unwrap();fs::write(root.join("designs.json"),b"existing user library").unwrap();assert!(startup::prepare(&root,false).unwrap().is_none());assert_eq!(fs::read(root.join("designs.json")).unwrap(),b"existing user library");
}
#[test]
fn an_invalid_profile_path_fails_without_replacing_existing_data(){
 let root=root();fs::write(&root,b"keep this file").unwrap();assert!(startup::prepare(&root,false).is_err());assert_eq!(fs::read(root).unwrap(),b"keep this file");
}

fn entry(name: &str) -> startup::Recent {
    startup::Recent { title: name.into(), directory: PathBuf::from("/projects").join(name) }
}

#[test]
fn recents_are_local_bounded_and_ordered_by_successful_use() {
    let root = root();
    startup::prepare(&root, true).unwrap();
    assert!(startup::recents(&root).unwrap().is_empty());
    for n in 0..12 {
        startup::update_recents(&root, Some(entry(&format!("Talk {n}"))), None).unwrap();
    }
    let mut again = entry("Talk 4");
    again.title = "New title".into();
    startup::update_recents(&root, Some(again.clone()), None).unwrap();
    let list = startup::recents(&root).unwrap();
    assert_eq!(list.len(), 10);
    assert_eq!(list[0], again);
    assert_eq!(list[1], entry("Talk 11"));
    assert_eq!(list[9], entry("Talk 2"));
    startup::update_recents(&root, Some(entry("Renamed")), Some(&again.directory)).unwrap();
    assert!(!startup::recents(&root).unwrap().contains(&again));
    startup::update_recents(&root, Some(entry("Copy")), None).unwrap();
    assert_eq!(startup::recents(&root).unwrap()[..2], [entry("Copy"), entry("Renamed")]);
}

#[test]
fn forgetting_a_project_preserves_the_folder_and_a_damaged_list_recovers() {
    let root = root();
    startup::prepare(&root, true).unwrap();
    let project = root.join("sample");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("deck.json"), b"keep").unwrap();
    let path = root.join("recent-projects.json");
    fs::write(&path, b"[").unwrap();
    assert!(startup::recents(&root).unwrap().is_empty());
    let item = startup::Recent { title: "Untitled".into(), directory: project.clone() };
    startup::update_recents(&root, Some(item.clone()), None).unwrap();
    assert_eq!(startup::recents(&root).unwrap(), vec![item]);
    startup::update_recents(&root, None, Some(&project)).unwrap();
    assert!(startup::recents(&root).unwrap().is_empty());
    assert_eq!(fs::read(project.join("deck.json")).unwrap(), b"keep");
}

#[test]
fn recents_do_not_follow_a_symlink_or_accept_relative_paths() {
    let root = root();
    startup::prepare(&root, true).unwrap();
    let invalid = startup::Recent { directory: "relative".into(), title: "Talk".into() };
    assert!(startup::update_recents(&root, Some(invalid), None).is_err());
    let marker = root.join(startup::MARKER);
    std::os::unix::fs::symlink(&marker, root.join("recent-projects.json")).unwrap();
    assert!(startup::update_recents(&root, Some(entry("Example")), None).is_err());
    assert_eq!(fs::read(marker).unwrap(), b"seen\n");
}
