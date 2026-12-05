//! Generated-only PowerPoint export checks; no recipient app installation.
use crate::project_ui::ProjectWindow;
use adw::{glib, prelude::*};
use lectern::model::*;
use std::{cell::Cell, rc::Rc};
pub fn fixture() -> lectern::project::Loaded {
    let mut loaded = crate::v14_verification::fixture();
    let d = &mut loaded.deck;
    d.slides.truncate(2);
    d.slides[0].notes = "PPTX_PRIVATE_NOTES_SENTINEL".into();
    let ids: Vec<_> = d.slides[0].elements.iter().map(|e| e.id.clone()).collect();
    let video = d.slides[0]
        .elements
        .iter()
        .find(|e| matches!(e.content, Content::Video { .. }))
        .unwrap()
        .id
        .clone();
    d.slides[0].appearances = vec![
        RevealStep::objects(ids[..2].to_vec()),
        RevealStep {
            objects: vec![RevealObject {
                object_id: video,
                play: true,
                interact: false,
            }],
        },
        RevealStep::objects([ids[2].clone()]),
    ];
    let base = crate::verification::directory().unwrap();
    for (i, name) in ["video.webm", "video.gif"].iter().enumerate() {
        let asset =
            lectern::video::asset_for_path(&base.join("tests/fixtures").join(name), None).unwrap();
        d.slides[1].elements.push(Element {
            id: new_id(),
            rect: Rect {
                x: 90. + i as f64 * 500.,
                y: 360.,
                width: 400.,
                height: 250.,
            },
            content: Content::Video {
                asset_id: asset.id.clone(),
                playback: VideoPlayback::default(),
            },
        });
        d.assets.push(asset);
    }
    d.validate().unwrap();
    loaded
}
pub fn run(c: &Rc<ProjectWindow>, failed: Rc<Cell<bool>>) {
    let c = c.clone();
    glib::spawn_future_local(async move {
        let result: Result<(), String> = async {
            crate::presenter_verification::wait(&c).await?;
            let root = crate::verification::directory()
                .map_err(|e| e.to_string())?
                .join(".cache/v18-check");
            std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
            media_placements(&c, &root).await?;
            let before = c.deck_snapshot();
            let history: Vec<_> = ["undo", "redo"]
                .iter()
                .map(|name| c.window.lookup_action(name).unwrap().is_enabled())
                .collect();
            let index = c.workspace.borrow().stage.index();
            let selected = c.workspace.borrow().stage.selection.borrow().clone();
            c.window
                .lookup_action("export-pptx")
                .ok_or("PowerPoint menu action missing")?;
            eprintln!("1.8: exporting generated fixture");
            c.pptx_path(root.join("fixture.pptx")).await?;
            if before != c.deck_snapshot()
                || index != c.workspace.borrow().stage.index()
                || selected != *c.workspace.borrow().stage.selection.borrow()
            {
                return Err("Export changed editor state".into());
            }
            if history
                != ["undo", "redo"]
                    .iter()
                    .map(|name| c.window.lookup_action(name).unwrap().is_enabled())
                    .collect::<Vec<_>>()
            {
                return Err("Export changed history availability".into());
            }
            // Keep a fully revealed reference for independent raster comparison.
            c.export_path(root.join("reference.pdf"), true).await?;
            for invalid in [
                root.join("bad.html"),
                std::path::PathBuf::from("/not-a-folder/output.pptx"),
            ] {
                if c.pptx_path(invalid).await.is_ok() {
                    return Err("Invalid destination accepted".into());
                }
            }
            eprintln!("1.8: exporting full feature demo");
            let demo = lectern::demo::prepare(&root.join("demo-sources"))?;
            let snapshot =
                adw::gio::spawn_blocking(move || lectern::export::Snapshot::freeze(&demo, None))
                    .await
                    .map_err(|_| "Snapshot worker failed")??;
            let bytes = crate::pptx_ui::render(snapshot).await?;
            std::fs::write(root.join("demo.pptx"), bytes).map_err(|e| e.to_string())?;
            Ok(())
        }
        .await;
        match result {
            Ok(()) => {
                failed.set(false);
                eprintln!("1.8 CHECK PASSED");
            }
            Err(e) => eprintln!("1.8 CHECK FAILED: {e}"),
        };
        c.finish_diagnostic();
    });
}

async fn verify_placement(view: &webkit6::WebView, fullscreen: bool) -> Result<(), String> {
    use crate::presenter_verification::js;
    js(
        view,
        "window.lecternShow(0,3);document.querySelector('.play-media').click();return true;",
    )
    .await?;
    for tick in 0..100 {
        let script = format!(
            r#"const player=document.querySelector('video.reveal-player');if(!player||!player.muted||player.readyState<2||player.error)throw Error('Video not ready');
          if(!player.currentTime&&!player.ended)throw Error('Video has not advanced');
          const full=document.querySelector('.reveal-media-fullscreen');if(!!full!=={fullscreen})throw Error('Wrong playback placement');
          const frame={fullscreen}?{{left:0,top:0,width:innerWidth,height:innerHeight}}:document.querySelector('.video-element').getBoundingClientRect(),r=player.getBoundingClientRect();
          if(['left','top','width','height'].some(k=>Math.abs(frame[k]-r[k])>1))throw Error('Playback bounds differ');return true;"#
        );
        match js(view, &script).await {
            Ok(()) => break,
            Err(e) if tick == 99 => return Err(e),
            _ => glib::timeout_future(std::time::Duration::from_millis(100)).await,
        }
    }
    js(view,"document.querySelector('.reveal-media-close').click();if(document.querySelector('.reveal-player'))throw Error('Close retained player');window.lecternShow(0,0);window.lecternShow(0,2,true);return true;").await?;
    let script = format!(
        "if(!document.querySelector('.reveal-player')||!!document.querySelector('.reveal-media-fullscreen')!=={fullscreen})throw Error('Reveal ignored placement');window.lecternShow(0,3);if(document.querySelector('.reveal-player,.reveal-media-fullscreen,.reveal-media-inline'))throw Error('Advance retained media');window.lecternShow(0,2,false);if(document.querySelector('.reveal-player'))throw Error('Backward entry started playback');return true;"
    );
    js(view, &script).await
}
async fn media_placements(c: &Rc<ProjectWindow>, root: &std::path::Path) -> Result<(), String> {
    use crate::presenter_verification::{js, start};
    use adw::gtk;
    let video = c.deck_snapshot().slides[0]
        .elements
        .iter()
        .find(|e| matches!(e.content, Content::Video { .. }))
        .unwrap()
        .id
        .clone();
    let inspector = c.workspace.borrow().inspector.clone();
    let position = inspector
        .object_ids
        .borrow()
        .iter()
        .position(|id| id == &video)
        .ok_or("Video missing from object list")?;
    inspector.objects.set_selected(position as u32);
    crate::v15_verification::wait(c).await?;
    for (selected, fullscreen) in [(0, true), (1, false)] {
        let before = c.deck_snapshot();
        inspector.video_placement.set_selected(selected);
        crate::v15_verification::wait(c).await?;
        let d = c.deck_snapshot();
        let object = d.slides[0].elements.iter().find(|e| e.id == video).unwrap();
        if !matches!(&object.content,Content::Video{playback,..}if(playback.placement==VideoPlacement::Fullscreen)==fullscreen)
        {
            return Err("Inspector placement did not reach document".into());
        }
        if before.slides[0]
            .elements
            .iter()
            .find(|e| e.id == video)
            .unwrap()
            .rect
            != object.rect
        {
            return Err("Placement moved video".into());
        }
        c.window.lookup_action("undo").unwrap().activate(None);
        crate::v15_verification::wait(c).await?;
        if c.deck_snapshot() != before {
            return Err("Placement Undo changed wrong state".into());
        }
        c.window.lookup_action("redo").unwrap().activate(None);
        crate::v15_verification::wait(c).await?;
        if c.deck_snapshot() != d {
            return Err("Placement Redo failed".into());
        }
        let export = d.clone();
        let html = adw::gio::spawn_blocking(move || {
            lectern::export::Snapshot::freeze(&export, None)?.html(false)
        })
        .await
        .map_err(|_| "HTML worker failed")??;
        let path = root.join(format!("playback-{selected}.html"));
        std::fs::write(&path, html).map_err(|e| e.to_string())?;
        let renderer = crate::export_ui::Renderer::file(&path).await?;
        let window = gtk::Window::builder()
            .title("Lectern · Video placement diagnostic")
            .default_width(960)
            .default_height(540)
            .child(&renderer.view)
            .build();
        window.present();
        glib::timeout_future(std::time::Duration::from_millis(300)).await;
        let result = verify_placement(&renderer.view, fullscreen).await;
        window.destroy();
        result?;
        if !renderer.embedded_only() {
            return Err("HTML playback requested external media".into());
        }
        let session = start(c, false).await?;
        let result = verify_placement(session.audience_view(), fullscreen).await;
        if result.is_ok() {
            js(session.audience_view(),"window.lecternShow(0,3);document.querySelector('.play-media').click();return true;").await?;
            let keys = c.window.observe_controllers();
            let key = (0..keys.n_items())
                .filter_map(|n| keys.item(n)?.downcast::<gtk::EventControllerKey>().ok())
                .find(|k| k.name().as_deref() == Some("lectern-presenter-keys"))
                .ok_or("Presenter Escape handler missing")?;
            key.emit_by_name::<bool>(
                "key-pressed",
                &[
                    &gtk::gdk::Key::Escape,
                    &0u32,
                    &gtk::gdk::ModifierType::empty(),
                ],
            );
            if !session.is_closed() {
                session.end();
                return Err("Escape did not end video presentation".into());
            }
        } else {
            session.end();
        }
        result?;
        crate::v15_verification::wait(c).await?;
        if c.deck_snapshot() != d {
            return Err("Playback changed the document".into());
        }
        js(&c.workspace.borrow().stage.view, "return true;").await?;
        eprintln!(
            "1.8: {} manual/reveal video playback and inspector Undo/Redo passed",
            if fullscreen { "fullscreen" } else { "on-slide" }
        );
    }
    Ok(())
}
