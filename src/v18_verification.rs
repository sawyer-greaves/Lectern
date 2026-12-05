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
