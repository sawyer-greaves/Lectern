use std::{fs,path::{Path,PathBuf}};
use lectern::{editor::History,model::*,object_clipboard::ObjectCopy,project,render,video};
fn fixture(name:&str)->PathBuf{Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)}
#[test]
fn animated_gif_and_webm_have_bounded_static_posters_and_useful_failures(){
    for (name,kind) in [("video.gif",MediaType::Gif),("video.webm",MediaType::Webm)]{
        let image=video::load(&fixture(name),kind).unwrap();assert!(image.width>0&&image.height>0);assert!(image.width<=1024&&image.height<=1024);assert_eq!(&image.png[..8],b"\x89PNG\r\n\x1a\n");assert_eq!(image.revision.len(),64);
    }
    assert!(video::load(&fixture("video.gif"),MediaType::Mp4).unwrap_err().contains("extension"));
    let path=std::env::temp_dir().join(format!("lectern-bad-video-{}.mp4",new_id()));fs::write(&path,b"not a video").unwrap();
    assert!(video::load(&path,MediaType::Mp4).unwrap_err().contains("damaged"));
}
#[test]
fn mp4_decodes_or_reports_the_missing_runtime_decoder_explicitly(){
    match video::load(&fixture("video.mp4"),MediaType::Mp4){
        Ok(image)=>{assert_eq!((image.width,image.height),(160,90));assert!(!image.png.is_empty());}
        Err(error)=>{assert!(std::env::var_os("LECTERN_REQUIRE_MP4").is_none(),"MP4 is required in this verification: {error}");assert!(error.contains("decoder")||error.contains("codec"),"{error}");}
    }
}
#[test]
fn media_ranges_are_bounded_and_reject_invalid_requests(){
    assert_eq!(video::byte_range(None,100).unwrap(),(0,99,false));
    for (value,expected) in [("bytes=0-9",(0,9,true)),("bytes=50-",(50,99,true)),("bytes=-12",(88,99,true)),("bytes=0-500",(0,99,true))]{assert_eq!(video::byte_range(Some(value),100).unwrap(),expected);}
    for value in ["bytes=100-","bytes=20-10","bytes=-0","bytes=0-3,5-8","something","bytes=x-"]{assert!(video::byte_range(Some(value),100).is_err());}
    assert!(video::byte_range(None,0).is_err());
    let (data,start,end,total,partial)=video::read_range(&fixture("video.webm"),Some("bytes=0-3")).unwrap();assert_eq!(data,vec![0x1a,0x45,0xdf,0xa3]);assert_eq!((start,end,partial),(0,3,true));assert!(total>4);
}
#[test]
fn video_settings_links_clipboard_history_and_roundtrip_are_atomic(){
    let mut deck=Deck::blank();let slide_id=deck.slides[0].id.clone();let asset=video::asset_for_path(&fixture("video.webm"),None).unwrap();let image=video::load(&fixture("video.webm"),MediaType::Webm).unwrap();
    let element=Element{id:new_id(),rect:lectern::figures::initial_rect(&image,&deck),content:Content::Video {asset_id:asset.id.clone(),playback:VideoPlayback{looping:true,muted:true,..Default::default()}}};let id=element.id.clone();let rect=element.rect;
    let mut history=History::default();history.apply(&mut deck,Operation::AddVideo{slide_id:slide_id.clone(),element,asset:asset.clone()}).unwrap();let original=deck.clone();
    let mut views=lectern::figures::Views::new();views.insert(asset.id.clone(),lectern::figures::View{bibliography:None,image:Some(image),message:String::new()});
    let html=render::document_with_figures(&deck,0,&views).unwrap();assert!(html.contains("Preview video"));assert!(html.contains("lectern://app/media/asset-"));assert!(!html.contains("/tests/fixtures/"));
    let copy=ObjectCopy::capture(&deck,&deck.slides[0].elements[0],None).unwrap();
    let mut destination=Deck::blank();let target=destination.slides[0].id.clone();
    destination.apply(copy.prepare(&destination,&target,None,1).unwrap().0).unwrap();assert!(matches!(&destination.slides[0].elements[0].content,Content::Video{playback,..} if playback.looping&&playback.muted));
    history.apply(&mut deck,Operation::RelinkVideo{slide_id:slide_id.clone(),element_id:id.clone(),asset:video::asset_for_path(&fixture("video.gif"),None).unwrap()}).unwrap();assert_eq!(deck.slides[0].elements[0].rect,rect);
    assert!(history.undo(&mut deck));assert_eq!(deck,original);assert!(history.redo(&mut deck));
    assert_eq!(project::decode(&serde_json::to_vec(&deck).unwrap()).unwrap(),deck);
    let mut invalid=deck.clone();invalid.template.logo_asset_id=Some(asset.id);assert!(invalid.validate().is_err());
}

#[test]
fn gif_frame_budget_rejects_decompression_bombs_before_decode(){
    let source=fs::read(fixture("video.gif")).unwrap();let mut bytes=source[..38].to_vec();
    bytes[6..8].copy_from_slice(&8000u16.to_le_bytes());bytes[8..10].copy_from_slice(&2000u16.to_le_bytes());
    for _ in 0..9{bytes.extend_from_slice(&source[38..63]);}bytes.push(0x3b);
    let path=std::env::temp_dir().join(format!("lectern-large-gif-{}.gif",new_id()));fs::write(&path,&bytes).unwrap();
    assert!(video::load(&path,MediaType::Gif).unwrap_err().contains("total-frame budget"));
}

#[test]
fn project_relative_video_links_rebase_in_save_as_and_history(){
    let base=std::env::temp_dir().join(format!("lectern-relative-video-{}",new_id()));fs::create_dir(&base).unwrap();fs::create_dir(base.join("assets")).unwrap();
    let path=base.join("assets/clip.webm");fs::copy(fixture("video.webm"),&path).unwrap();let asset=video::asset_for_path(&path,Some(&base)).unwrap();
    assert!(matches!(&asset.source,AssetSource::Project {path} if path=="assets/clip.webm"));
    let mut deck=Deck::blank();let slide=deck.slides[0].id.clone();let element=Element{id:new_id(),rect:Rect{x:20.0,y:20.0,width:320.0,height:180.0},content:Content::Video{asset_id:asset.id.clone(),playback:Default::default()}};
    deck.apply(Operation::AddVideo{slide_id:slide.clone(),element,asset}).unwrap();let original=deck.clone();let mut history=History::default();
    history.apply(&mut deck,Operation::DuplicateSlide{slide_id:slide}).unwrap();history.externalize_project_links(&base);lectern::figures::externalize_project_links(&mut deck,&base);
    assert!(history.undo(&mut deck));assert!(matches!(&deck.assets[0].source,AssetSource::External{path:source} if Path::new(source)==path));
    assert_eq!(deck.slides,original.slides);assert!(history.redo(&mut deck));assert!(matches!(&deck.assets[0].source,AssetSource::External{path:source} if Path::new(source)==path));
    assert_eq!(video::media_type(Path::new("movie.M4V")).unwrap(),MediaType::Mp4);
}

#[test]
fn playback_placement_defaults_and_edits_survive_history_clipboard_and_disk(){
    assert_eq!(VideoPlayback::default().placement,VideoPlacement::Fullscreen);
    let old:VideoPlayback=serde_json::from_str(r#"{"looping":false,"muted":true}"#).unwrap();assert_eq!(old.placement,VideoPlacement::Fullscreen);
    let mut d=Deck::blank();let asset=video::asset_for_path(&fixture("video.mp4"),None).unwrap();d.assets.push(asset.clone());
    let e=Element{id:new_id(),rect:Rect{x:80.,y:90.,width:400.,height:220.},content:Content::Video{asset_id:asset.id,playback:Default::default()}};d.slides[0].elements.push(e.clone());
    let mut changed=e.clone();if let Content::Video{playback,..}=&mut changed.content{playback.placement=VideoPlacement::Slide;}
    let slide=d.slides[0].id.clone();let mut h=History::default();h.apply(&mut d,Operation::Replace{slide_id:slide,element:changed.clone()}).unwrap();
    assert_eq!(d.slides[0].elements[0].rect,e.rect);assert!(h.undo(&mut d));assert_eq!(d.slides[0].elements[0],e);assert!(h.redo(&mut d));assert_eq!(d.slides[0].elements[0],changed);
    assert_eq!(project::decode(&serde_json::to_vec(&d).unwrap()).unwrap(),d);
    let copied=ObjectCopy::capture(&d,&changed,None).unwrap();let mut target=Deck::blank();let slide=target.slides[0].id.clone();target.apply(copied.prepare(&target,&slide,None,1).unwrap().0).unwrap();assert!(matches!(&target.slides[0].elements[0].content,Content::Video{playback,..} if playback.placement==VideoPlacement::Slide));
}
