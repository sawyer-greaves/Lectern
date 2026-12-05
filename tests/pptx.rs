use lectern::{
    model::*,
    pptx::{Media, Plan},
};
use std::collections::BTreeMap;
fn deck() -> Deck {
    let mut d = lectern::samples::deck();
    d.slides.truncate(1);
    d
}
fn images(p: &Plan) -> Vec<Vec<u8>> {
    let (w, h) = p.raster_size();
    p.layers()
        .iter()
        .map(|_| {
            let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
            b.extend(w.to_be_bytes());
            b.extend(h.to_be_bytes());
            b
        })
        .collect()
}
fn entries(zip: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut i = 0;
    while &zip[i..i + 4] == b"PK\x03\x04" {
        let size = u32::from_le_bytes(zip[i + 18..i + 22].try_into().unwrap()) as usize;
        let n = u16::from_le_bytes(zip[i + 26..i + 28].try_into().unwrap()) as usize;
        let extra = u16::from_le_bytes(zip[i + 28..i + 30].try_into().unwrap()) as usize;
        let name = String::from_utf8(zip[i + 30..i + 30 + n].to_vec()).unwrap();
        let start = i + 30 + n + extra;
        out.insert(name, zip[start..start + size].to_vec());
        i = start + size;
    }
    out
}
fn string(e: &BTreeMap<String, Vec<u8>>, s: &str) -> String {
    String::from_utf8(e[s].clone()).unwrap()
}
#[test]
fn static_deck_flattens_without_changing_model() {
    let d = deck();
    let before = d.clone();
    let p = Plan::new(&d).unwrap();
    assert_eq!(d, before);
    assert_eq!(p.layers().len(), 1);
    assert!(p.layers()[0].background);
    assert_eq!(p.layers()[0].objects.len(), d.slides[0].elements.len());
    let zip = p.package(images(&p), BTreeMap::new()).unwrap();
    assert_eq!(zip, p.package(images(&p), BTreeMap::new()).unwrap());
    let e = entries(&zip);
    assert!(!string(&e, "ppt/slides/slide1.xml").contains("timing"));
    assert!(string(&e, "[Content_Types].xml").contains("presentationml.presentation.main+xml"));
}
#[test]
fn reveal_groups_keep_source_stacking_and_instant_clicks() {
    let mut d = deck();
    let ids: Vec<_> = d.slides[0].elements.iter().map(|o| o.id.clone()).collect();
    d.slides[0].appearances = vec![
        RevealStep::objects([ids[2].clone(), ids[0].clone()]),
        RevealStep::objects([ids[1].clone()]),
    ];
    let p = Plan::new(&d).unwrap();
    let planned: Vec<_> = p.layers().iter().flat_map(|l| l.objects.clone()).collect();
    assert_eq!(planned, ids);
    assert!(!p.layers()[1].background);
    let e = entries(&p.package(images(&p), BTreeMap::new()).unwrap());
    let xml = string(&e, "ppt/slides/slide1.xml");
    assert_eq!(xml.matches("nodeType=\"clickEffect\"").count(), 2);
    assert_eq!(xml.matches("style.visibility").count(), 3);
    assert!(!xml.contains("transition"));
    assert!(!xml.contains("animMotion"));
    assert!(xml.contains("dur=\"1\""));
}
#[test]
fn native_video_is_internal_and_source_bytes_are_preserved() {
    let mut d = deck();
    let id = new_id();
    d.assets.push(LinkedAsset {
        id: id.clone(),
        media_type: MediaType::Mp4,
        source: AssetSource::External {
            path: "/tmp/source.mp4".into(),
        },
    });
    let object = new_id();
    d.slides[0].elements.insert(
        1,
        Element {
            id: object.clone(),
            rect: Rect {
                x: -20.,
                y: 100.,
                width: 400.,
                height: 400.,
            },
            content: Content::Video {
                asset_id: id.clone(),
                playback: VideoPlayback {
                    muted: true,
                    looping: true,
                    ..Default::default()
                },
            },
        },
    );
    d.slides[0].appearances = vec![
        RevealStep {
            objects: vec![RevealObject {
                object_id: object,
                play: true,
                interact: false,
            }],
        },
        RevealStep::objects([d.slides[0].elements[2].id.clone()]),
    ];
    let p = Plan::new(&d).unwrap();
    assert_eq!(p.media_ids(), [id.clone()]);
    let media = BTreeMap::from([(
        id,
        Media {
            kind: MediaType::Mp4,
            bytes: b"original movie bytes".to_vec(),
            poster: b"\x89PNG\r\n\x1a\nposter".to_vec(),
            width: 1920,
            height: 1080,
        },
    )]);
    let e = entries(&p.package(images(&p), media).unwrap());
    assert_eq!(e["ppt/media/video0.mp4"], b"original movie bytes");
    let xml = string(&e, "ppt/slides/slide1.xml");
    assert!(xml.contains("p14:media"));
    assert!(xml.contains("ppaction://media"));
    assert!(xml.contains("vol=\"0\""));
    assert!(xml.contains("repeatCount=\"indefinite\""));
    assert!(xml.contains("endCondLst"));
    assert!(xml.contains("cy=\"2143125\""));
    let rel = string(&e, "ppt/slides/_rels/slide1.xml.rels");
    assert!(!rel.contains("External"));
    assert!(!rel.contains("/tmp"));
    assert!(rel.contains("/relationships/video"));
}
#[test]
fn mismatch_and_missing_media_rejected_before_packaging() {
    let p = Plan::new(&deck()).unwrap();
    assert!(p.package(vec![], BTreeMap::new()).is_err());
    let mut bad = images(&p);
    bad[0][16] = 100;
    assert!(p.package(bad, BTreeMap::new()).is_err());
}
#[test]
fn notes_source_html_and_control_chars_never_enter_xml() {
    let mut d = deck();
    d.title = "A & <B> \"test\"\u{1} 東京".into();
    d.slides[0].notes = "PRIVATE_SENTINEL".into();
    let p = Plan::new(&d).unwrap();
    let e = entries(&p.package(images(&p), BTreeMap::new()).unwrap());
    let xml = string(&e, "docProps/core.xml");
    assert!(xml.contains("A &amp; &lt;B&gt;"));
    assert!(xml.contains("東京"));
    assert!(!xml.contains('\u{1}'));
    for b in e.values() {
        assert!(!String::from_utf8_lossy(b).contains("PRIVATE_SENTINEL"));
    }
}
#[test]
fn project_asset_store_and_linked_sources_are_protected() {
    let root = std::env::temp_dir().join(format!("lectern-pptx-test-{}", new_id()));
    std::fs::create_dir_all(root.join("assets/owned")).unwrap();
    let d = deck();
    for path in [
        root.join("assets/owned/retained.pptx"),
        root.join("deck.json"),
        root.join(".lectern.lock"),
    ] {
        assert!(lectern::pptx::validate_destination(&d, Some(&root), &path).is_err());
    }
    assert!(
        lectern::pptx::validate_destination(&d, Some(&root), &root.join("export.pptx")).is_ok()
    );
    std::fs::remove_dir(root.join("assets/owned")).unwrap();
    std::fs::remove_dir(root.join("assets")).unwrap();
    std::fs::remove_dir(root).unwrap();
}

#[test]
fn excessive_layer_plans_fail_before_rendering() {
    let mut d = deck();
    let object = d.slides[0].elements[0].clone();
    d.slides[0].elements.clear();
    for _ in 0..2048 {
        let mut copy = object.clone();
        copy.id = new_id();
        d.slides[0]
            .appearances
            .push(RevealStep::objects([copy.id.clone()]));
        d.slides[0].elements.push(copy);
    }
    d.validate().unwrap();
    assert!(Plan::new(&d).err().unwrap().contains("2048"));
}
