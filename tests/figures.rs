use std::{collections::BTreeMap, path::Path};
use adw::{gtk::gdk_pixbuf::{Colorspace, Pixbuf}, prelude::*};
use lectern::{editor::History, figures::{self,View}, model::*, project, render};

fn png(color: u32, width: i32, height: i32) -> Vec<u8> {
    let pixbuf=Pixbuf::new(Colorspace::Rgb,true,8,width,height).unwrap(); pixbuf.fill(color);
    pixbuf.save_to_bufferv("png",&[]).unwrap()
}
fn temp() -> std::path::PathBuf {
    let path=std::env::temp_dir().join(format!("lectern-figures-{}",new_id()));std::fs::create_dir(&path).unwrap();path
}
fn element(asset:&LinkedAsset) -> Element {
    Element{id:new_id(),rect:Rect{x:70.25,y:140.125,width:550.5,height:300.25},content:Content::Figure{asset_id:asset.id.clone()}}
}

#[test]
fn png_jpeg_svg_decode_offline_and_only_bounded_png_previews_reach_html() {
    let png=figures::decode(&png(0x3584e4ff,32,16),MediaType::Png).unwrap(); assert_eq!((png.width,png.height),(32,16));
    let pixbuf=Pixbuf::new(Colorspace::Rgb,false,8,32,16).unwrap();pixbuf.fill(0xff0000ff);
    let jpeg=figures::decode(&pixbuf.save_to_bufferv("jpeg",&[]).unwrap(),MediaType::Jpeg).unwrap();assert_eq!((jpeg.width,jpeg.height),(32,16));
    let svg=figures::decode(br##"<svg xmlns="http://www.w3.org/2000/svg" width="8000" height="4000"><script>alert('bad')</script><rect width="8000" height="4000" fill="#3584e4"/></svg>"##,MediaType::Svg).unwrap();
    assert_eq!((svg.width,svg.height),(2048,1024));assert!(svg.png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let mut deck=Deck::blank();let asset=figures::asset_for_path(Path::new("/tmp/private-picture.svg"),None).unwrap();
    let object=element(&asset);deck.apply(Operation::AddFigure{slide_id:deck.slides[0].id.clone(),element:object,asset:asset.clone()}).unwrap();
    let views=BTreeMap::from([(asset.id.clone(),View{image:Some(svg),message:String::new()})]);
    let html=render::document_with_figures(&deck,0,&views).unwrap();
    assert!(html.contains("class=\"linked-figure\""));assert!(!html.contains("private-picture"));assert!(!html.contains("alert('bad')"));
    assert!(html.contains("lectern://app/figures/"));
}

#[test]
fn svg_cannot_resolve_a_generated_external_local_image_without_a_base_uri() {
    let parent=temp();let external=parent.join("external.png");std::fs::write(&external,png(0xff0000ff,20,10)).unwrap();
    let source=format!(r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="20" height="10"><rect width="20" height="10" fill="white"/><image width="20" height="10" xlink:href="file://{}"/></svg>"##,external.display());
    let image=figures::decode(source.as_bytes(),MediaType::Svg).unwrap();
    let loader=adw::gtk::gdk_pixbuf::PixbufLoader::with_type("png").unwrap();loader.write(&image.png).unwrap();loader.close().unwrap();
    assert_eq!(&loader.pixbuf().unwrap().read_pixel_bytes()[..3],&[255,255,255]);
    std::fs::remove_dir_all(parent).unwrap();
}

#[test]
fn replacement_missing_corrupt_files_and_unsafe_paths_preserve_document_geometry() {
    let parent=temp();let path=parent.join("figure.png");std::fs::write(&path,png(0xff0000ff,40,20)).unwrap();
    let asset=figures::asset_for_path(&path,None).unwrap();let object=element(&asset);let original=object.clone();
    let first=figures::load(&path,MediaType::Png).unwrap();let stamp=figures::stamp(&path).unwrap();
    let replacement=parent.join("replacement.png");std::fs::write(&replacement,png(0x00ff00ff,20,40)).unwrap();std::fs::rename(&replacement,&path).unwrap();
    let second=figures::load(&path,MediaType::Png).unwrap();assert_ne!(first.revision,second.revision);assert_ne!(stamp,figures::stamp(&path).unwrap());assert_eq!(object,original);
    std::fs::remove_file(&path).unwrap();assert!(figures::load(&path,MediaType::Png).unwrap_err().contains("missing"));
    std::fs::write(&path,b"not a png").unwrap();assert!(figures::load(&path,MediaType::Png).is_err());
    std::os::unix::fs::symlink(&path,parent.join("link.png")).unwrap();assert!(figures::load(&parent.join("link.png"),MediaType::Png).is_err());
    assert!(figures::load(&parent,MediaType::Png).is_err());assert!(figures::media_type(Path::new("/tmp/a.gif")).is_err());
    assert!(figures::asset_for_path(Path::new("relative.png"),None).is_err());
    let assets=parent.join("assets");std::fs::create_dir(&assets).unwrap();let outside=parent.join("outside");std::fs::create_dir(&outside).unwrap();
    std::os::unix::fs::symlink(&outside,assets.join("linked")).unwrap();
    let unsafe_asset=LinkedAsset{id:new_id(),media_type:MediaType::Png,source:AssetSource::Project{path:"assets/linked/image.png".into()}};
    assert!(figures::resolve(&unsafe_asset,Some(&parent)).is_err());
    assert!(figures::decode(&vec![b' ';figures::MAX_SOURCE_BYTES+1],MediaType::Svg).is_err());
    std::fs::remove_dir_all(parent).unwrap();
}

#[test]
fn add_relink_shared_links_clipboard_history_and_save_reopen_are_atomic() {
    let mut deck=Deck::blank();let blank=deck.clone();let mut history=History::default();let slide_id=deck.slides[0].id.clone();
    let first=figures::asset_for_path(Path::new("/tmp/first.png"),None).unwrap();let figure=element(&first);let id=figure.id.clone();
    history.apply(&mut deck,Operation::AddFigure{slide_id:slide_id.clone(),element:figure.clone(),asset:first.clone()}).unwrap();
    let mut shared=figure.clone();shared.id=new_id();deck.apply(Operation::Add{slide_id:slide_id.clone(),element:shared.clone()}).unwrap();
    let before=deck.clone();let second=figures::asset_for_path(Path::new("/tmp/second.svg"),None).unwrap();
    history.apply(&mut deck,Operation::RelinkFigure{slide_id:slide_id.clone(),element_id:id.clone(),asset:second.clone()}).unwrap();
    assert_eq!(deck.slides[0].elements[0].rect,figure.rect);assert_eq!(deck.slides[0].elements[1],shared);assert_eq!(deck.assets.len(),2);
    let relinked=deck.clone();history.undo(&mut deck);assert_eq!(deck,before);history.redo(&mut deck);assert_eq!(deck,relinked);
    let copy=lectern::object_clipboard::ObjectCopy::capture(&deck,&deck.slides[0].elements[0],None).unwrap();
    let (op,_)=copy.prepare(&deck,&slide_id,None,1).unwrap();history.apply(&mut deck,op).unwrap();
    let parent=temp();let saved=project::create_named(&parent,&deck).unwrap();assert_eq!(project::load(&saved.location.directory).unwrap().deck,deck);
    let before=deck.clone();
    assert!(history.apply(&mut deck,Operation::RelinkFigure{slide_id:slide_id.clone(),element_id:"missing".into(),asset:second.clone()}).is_err());assert_eq!(deck,before);
    assert!(history.apply(&mut deck,Operation::AddFigure{slide_id,element:figure,asset:second}).is_err());assert_eq!(deck,before);
    assert!(blank.assets.is_empty());std::fs::remove_dir_all(parent).unwrap();
}

#[test]
fn save_as_rebases_relative_live_links_including_history_without_reading_or_copying_files() {
    let source=Path::new("/tmp/source-project");let mut deck=Deck::blank();let mut history=History::default();
    let asset=figures::asset_for_path(&source.join("assets/a.png"),Some(source)).unwrap();assert!(matches!(asset.source,AssetSource::Project{..}));
    let figure=element(&asset);let slide_id=deck.slides[0].id.clone();history.apply(&mut deck,Operation::AddFigure{slide_id,element:figure,asset}).unwrap();
    history.apply(&mut deck,Operation::SetDefaultFont{family:"DejaVu Serif".into()}).unwrap();
    figures::externalize_project_links(&mut deck,source);history.externalize_project_links(source);
    let expected=AssetSource::External{path:"/tmp/source-project/assets/a.png".into()};assert_eq!(deck.assets[0].source,expected);
    history.undo(&mut deck);assert_eq!(deck.assets[0].source,expected);history.redo(&mut deck);assert_eq!(deck.assets[0].source,expected);
    let parent=temp();let saved=project::create_named(&parent,&deck).unwrap();assert_eq!(project::load(&saved.location.directory).unwrap().deck,deck);
    std::fs::remove_dir_all(parent).unwrap();
}
