use std::{fs,path::{Path,PathBuf}};
use lectern::{export::{Snapshot,Destination},model::*};
use adw::{glib,gtk::gdk_pixbuf};
fn dir()->PathBuf{let p=std::env::temp_dir().join(format!("lectern-export-test-{}",new_id()));fs::create_dir(&p).unwrap();p}
fn deck()->Deck{let mut deck=lectern::samples::deck();deck.default_font="DejaVu Sans".into();deck}
#[test]
fn standalone_exports_freeze_sources_fonts_math_and_vectors_without_editor_code(){
    let folder=dir();let svg=folder.join("plot.svg");fs::write(&svg,r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><path d="M0 0L80 40" stroke="red"/></svg>"#).unwrap();
    let mut deck=deck();let asset=lectern::figures::asset_for_path(&svg,None).unwrap();let id=asset.id.clone();deck.assets.push(asset);
    deck.slides[0].elements.push(Element{id:new_id(),rect:Rect{x:20.0,y:20.0,width:80.0,height:40.0},content:Content::Figure{asset_id:id}});
    let video=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/video.gif");let asset=lectern::video::asset_for_path(&video,None).unwrap();let id=asset.id.clone();deck.assets.push(asset);
    deck.slides[1].elements.push(Element{id:new_id(),rect:Rect{x:20.0,y:20.0,width:80.0,height:40.0},content:Content::Video{asset_id:id,playback:Default::default()}});
    let revision=lectern::figures::load(&svg,MediaType::Svg).unwrap().revision;
    let literal=format!("lectern://app/figures/asset-{}/{}.png",deck.assets[0].id,revision);
    deck.slides[0].elements.push(Element{id:new_id(),rect:Rect{x:20.0,y:60.0,width:800.0,height:40.0},content:Content::Text{text:literal.clone(),style:Default::default()}});
    let snapshot=Snapshot::freeze(&deck,None).unwrap();let before=snapshot.html(false).unwrap();fs::write(svg,b"now corrupt").unwrap();let after=snapshot.html(false).unwrap();assert_eq!(before,after);
    assert!(before.contains("@font-face"));assert!(before.contains("data:font/woff2;base64,"));assert!(before.contains("data:image/svg+xml;base64,"));assert!(before.contains("image/gif"));
    assert!(before.contains(&literal));assert!(!before.contains("src=\"lectern://"));assert!(!before.contains("file:///"));assert!(!before.contains(folder.to_str().unwrap()));assert!(!before.contains("window.webkit"));assert!(!before.contains("editorEnabled"));assert!(!before.contains("inline-editor.js"));
    assert_eq!(before.matches("<article class=\"slide\"").count(),3);
    let pdf=snapshot.html(true).unwrap();assert!(pdf.contains("window.lecternMedia={}"));assert!(pdf.contains("size:1280px 720px"));
    assert_eq!(snapshot.deck(),&deck);
    assert!(Snapshot::freeze(&deck,None).is_err());
}
#[test]
fn raster_freezing_retains_original_resolution_and_destination_conflicts_preserve_data(){
    let folder=dir();let source=folder.join("large.png");
    let image=gdk_pixbuf::Pixbuf::new(gdk_pixbuf::Colorspace::Rgb,true,8,2400,16).unwrap();image.fill(0xff0000ff);let png=image.save_to_bufferv("png",&[]).unwrap();fs::write(&source,&png).unwrap();
    let mut deck=deck();let asset=lectern::figures::asset_for_path(&source,None).unwrap();let id=asset.id.clone();deck.assets.push(asset);deck.template.logo_asset_id=Some(id);
    let html=Snapshot::freeze(&deck,None).unwrap().html(false).unwrap();assert!(html.contains(glib::base64_encode(&png).as_str()));
    let path=folder.join("output.html");let destination=Destination::inspect(&path).unwrap();fs::write(&path,b"someone else's new output").unwrap();assert!(destination.write(b"wrong").is_err());assert_eq!(fs::read(&path).unwrap(),b"someone else's new output");
    let destination=Destination::inspect(&path).unwrap();destination.write(b"correct").unwrap();assert_eq!(fs::read(&path).unwrap(),b"correct");
    let link=folder.join("linked.html");std::os::unix::fs::symlink(&path,&link).unwrap();assert!(Destination::inspect(&link).is_err());assert!(lectern::export::read_regular(&link,1024).is_err());
}
#[test]
fn vector_pdf_is_frozen_as_native_paths_and_invalid_sources_fail(){
    let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/figure.pdf");let bytes=fs::read(path).unwrap();let svg=lectern::export_vector::convert(&bytes,true,200.0,100.0).unwrap();let svg=String::from_utf8(svg).unwrap();assert!(svg.contains("<svg"));assert!(svg.contains("<path"));assert!(!svg.contains("file:"));
    assert!(lectern::export_vector::convert(b"not SVG",false,10.0,10.0).is_err());assert!(lectern::export_vector::verify_pdf(&bytes,2,200.0,100.0).is_err());
}

#[test]
fn unavailable_fonts_are_reported_and_untrusted_titles_stay_literal(){
    let mut deck=deck();deck.default_font=format!("LecternMissingFont{}",new_id());
    assert!(Snapshot::freeze(&deck,None).err().unwrap().contains("unavailable"));
    deck.default_font="DejaVu Sans".into();deck.title="</title><script>bad()</script>".into();
    let html=Snapshot::freeze(&deck,None).unwrap().html(false).unwrap();assert!(html.contains("&lt;/title&gt;&lt;script&gt;bad()&lt;/script&gt;"));assert!(!html.contains("<script>bad()"));
    assert!(html.contains("U+2610"));assert!(html.contains("U+2611"));assert!(!html.contains("url(fonts/"));
}

#[test]
fn labeled_pdf_preserves_vector_text_and_original_jpeg() {
    let pdf = include_bytes!("fixtures/labeled-image.pdf");
    let svg = lectern::export_vector::convert(pdf, true, 0., 0.).unwrap();
    let svg = String::from_utf8(svg).unwrap();
    assert!(svg.contains("<path"), "text was flattened into the photo");
    assert!(svg.contains("data:image/jpeg;base64,"));
    assert!(svg.contains("width=\"320\" height=\"180\""));
    assert!(!svg.contains("data:image/png"));
}

#[test]
fn presenter_rechecks_cached_video_revision() {
    let mut deck = deck();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/video.gif");
    let asset = lectern::video::asset_for_path(&path, None).unwrap();
    let id = asset.id.clone();
    deck.assets.push(asset);
    deck.slides[0].elements.push(Element {
        id: new_id(), rect: Rect { x: 0., y: 0., width: 200., height: 100. },
        content: Content::Video { asset_id: id.clone(), playback: Default::default() },
    });
    let mut image = lectern::video::load(&path, MediaType::Gif).unwrap();
    let original = image.png.clone();
    image.png = b"cached poster".to_vec();
    let poster = |image| {
        let mut views = lectern::figures::Views::new();
        views.insert(id.clone(), lectern::figures::View { image: Some(image), ..Default::default() });
        Snapshot::freeze_with_posters(&deck, None, &views).unwrap()
            .pptx_media(std::slice::from_ref(&id)).unwrap().remove(&id).unwrap().poster
    };
    assert_eq!(poster(image.clone()), b"cached poster");
    image.revision.clear();
    assert_eq!(poster(image), original);
}

#[test]
fn pdf_soft_mask_scales_with_the_image_and_keeps_vector_artwork() {
    // Synthetic green circle with an 8-bit soft mask beside a vector rectangle.
    let pdf = include_bytes!("fixtures/soft-mask.pdf");
    let svg = lectern::export_vector::convert(pdf, true, 0., 0.).unwrap();
    let svg = String::from_utf8(svg).unwrap();
    assert!(!svg.contains("<g mask="));
    assert!(svg.contains("<rect") || svg.contains("<path"));
    let png = svg.split("data:image/png;base64,").skip(1)
        .map(|data| glib::base64_decode(data.split('"').next().unwrap()))
        .find(|png| png[25] == 6).expect("expected a combined RGBA image");
    let p = gdk_pixbuf::Pixbuf::from_read(std::io::Cursor::new(png)).unwrap();
    assert_eq!((p.width(), p.height(), p.n_channels()), (256, 256, 4));
    let pixels = p.read_pixel_bytes();
    assert_eq!(pixels[3], 0);
    let center = 128*p.rowstride() as usize + 128*4;
    assert_eq!(&pixels[center..center+4], &[0,150,0,255]);
    assert!(pixels.chunks_exact(4).any(|px| (1..255).contains(&px[3])));
}
