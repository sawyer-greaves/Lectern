//! Generated-only ownership, portable ZIP and independent fresh-process checks.
use std::{cell::Cell,rc::Rc,time::Duration,collections::BTreeSet};
use adw::{gtk,glib,prelude::*};
use crate::{project_ui::ProjectWindow,presenter_verification::{wait as base_wait,start,js}};
use lectern::{model::*,project};
pub fn fixture()->project::Loaded{
    let base=crate::verification::directory().unwrap();let root=base.join(format!(".cache/v15-portable-{}",new_id()));std::fs::create_dir(&root).unwrap();let sources=root.join("external");std::fs::create_dir(&sources).unwrap();
    let mut deck=crate::v14_verification::fixture().deck;deck.title="Portable source".into();
    for (n,a)in deck.assets.iter_mut().enumerate(){let source=lectern::figures::resolve(a,None).unwrap();let path=sources.join(format!("source-{n}.{}",a.media_type.extension()));std::fs::copy(source,&path).unwrap();a.source=AssetSource::External{path:path.to_str().unwrap().into()};}
    let poster=deck.slides[0].elements.iter().find_map(|e|if let Content::InteractiveHtml{poster_asset_id,..}=&e.content{Some(poster_asset_id.clone())}else{None}).unwrap();deck.template.logo_asset_id=Some(poster.clone());
    deck.slides[0].elements.push(Element{id:new_id(),rect:Rect{x:60.,y:410.,width:180.,height:100.},content:Content::Figure{asset_id:poster}});
    let saved=project::create_named(&root,&deck).unwrap();project::load(&saved.location.directory).unwrap()
}
async fn wait(c:&ProjectWindow)->Result<(),String>{
    // Preview readiness precedes the delayed selection-restoration callback.
    // Wait through a stable frame before emitting native control signals.
    for _ in 0..100{base_wait(c).await?;glib::timeout_future(Duration::from_millis(200)).await;
        let w=c.workspace.borrow();if !c.is_busy()&&!c.figures_busy()&&w.prepared.get()&&w.stage.is_ready()&&!w.frozen.is_visible()&&!w.cover.is_visible(){return Ok(());}
    }Err("Portable workspace did not settle".into())
}
async fn alert(c:&ProjectWindow)->Result<adw::AlertDialog,String>{
    for _ in 0..100{glib::timeout_future(Duration::from_millis(50)).await;if let Some(d)=c.window.visible_dialog().and_then(|d|d.downcast::<adw::AlertDialog>().ok()){if d.heading().as_deref()!=Some("Make project copies?"){return Err(format!("Unexpected dialog: {}",d.body()));}return Ok(d);}}
    Err("Missing make-copy confirmation".into())
}
async fn source_capture(c:&ProjectWindow,name:&str)->Result<(),String>{
    let i=c.workspace.borrow().inspector.clone();let mut parent=i.root.parent();let mut scroll=None;
    while let Some(w)=parent{if let Ok(found)=w.clone().downcast::<gtk::ScrolledWindow>(){scroll=Some(found);break;}parent=w.parent();}
    let scroll=scroll.ok_or("Inspector scroll viewport missing")?;let a=scroll.vadjustment();a.set_value(a.upper()-a.page_size());glib::timeout_future(Duration::from_millis(200)).await;
    let b=i.make_copy.compute_bounds(&c.window).ok_or("Make-copy button has no bounds")?;
    if b.x()<0.||b.y()<0.||b.x()+b.width()>c.window.width()as f32+1.||b.y()+b.height()>c.window.height()as f32+1.{return Err("Make-copy button is clipped after scrolling".into());}
    crate::verification::snapshot_after_frame(&c.window,name).await
}
pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){let c=controller.clone();glib::spawn_future_local(async move{
 let result:Result<(),String>=async{
    wait(&c).await?;let directory=c.project_directory().ok_or("Missing native project directory")?;
    if std::env::var_os("LECTERN_VERIFY_1_5_CAPTURE").is_some(){
        let d=c.deck_snapshot();let index=d.slides[0].elements.iter().position(|e|matches!(e.content,Content::InteractiveHtml{..})).ok_or("HTML fixture missing")?;
        let i=c.workspace.borrow().inspector.clone();i.objects.set_selected(index as u32+1);wait(&c).await?;
        let appearance=std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default();source_capture(&c,&format!("v15-linked-{appearance}")).await?;
        let ids=d.slides[0].elements[index].content.asset_ids().into_iter().map(str::to_owned).collect();c.own_ids(ids).await?;wait(&c).await?;
        let position=c.workspace.borrow().inner.position();
        for (label,offset) in [("narrow",70),("wide",-70)]{c.workspace.borrow().inner.set_position(position+offset);glib::timeout_future(Duration::from_millis(250)).await;source_capture(&c,&format!("v15-owned-{appearance}-{label}")).await?;}
        i.source_details.popup();glib::timeout_future(Duration::from_millis(250)).await;crate::verification::snapshot_after_frame(&c.window,&format!("v15-source-details-{appearance}")).await?;i.source_details.popdown();
        eprintln!("1.5 SOURCE CONTROLS CHECK PASSED: {}",directory.display());return Ok(());
    }
    if std::env::var_os("LECTERN_VERIFY_1_5_REOPEN").is_some(){
        let deck=c.deck_snapshot();if !deck.assets.iter().all(|a|matches!(a.source,AssetSource::Owned{..})){return Err("Extracted archive retained a live link".into());}
        for a in &deck.assets{if !lectern::figures::resolve(a,Some(&directory))?.is_file(){return Err("Extracted asset is missing".into());}}
        c.export_path(directory.parent().unwrap().join("portable.html"),false).await?;wait(&c).await?;
        let html=std::fs::read_to_string(directory.parent().unwrap().join("portable.html")).map_err(|e|e.to_string())?;
        if html.contains("V14_PRIVATE_SENTINEL")||html.contains("lectern://app/media/")||!html.contains("window.lecternMedia="){return Err("Portable HTML lost embedding or leaked notes".into());}
        let session=start(&c,false).await?;glib::timeout_future(Duration::from_millis(500)).await;
        js(session.audience_view(),"if(document.documentElement.outerHTML.includes('V14_PRIVATE_SENTINEL'))throw Error('Private notes leaked');return true;").await?;session.end();wait(&c).await?;
        eprintln!("1.5 EXTRACTED REOPEN CHECK PASSED: {}",directory.display());return Ok(());
    }
    let root=directory.parent().unwrap().to_path_buf();let before=c.deck_snapshot();let i=c.workspace.borrow().inspector.clone();
    let object=before.slides[0].elements.iter().position(|e|matches!(e.content,Content::InteractiveHtml{..})).ok_or("No HTML fixture")?;
    i.objects.set_selected(object as u32+1);wait(&c).await?;
    if c.workspace.borrow().stage.selection.borrow().as_ref()!=Some(&before.slides[0].elements[object].id){return Err("Fixture selection was not restored before the copy check".into());}
    eprintln!("1.5 native selected HTML; checking Cancel");
    i.make_copy.emit_clicked();let d=alert(&c).await?;d.emit_by_name::<()>("response",&[&"cancel"]);d.close();wait(&c).await?;
    if c.deck_snapshot()!=before||directory.join("assets/owned").exists(){return Err("Cancel copied data or changed deck".into());}
    eprintln!("1.5 native Cancel preserved the deck; checking copy");
    i.make_copy.emit_clicked();let d=alert(&c).await?;d.emit_by_name::<()>("response",&[&"copy"]);d.close();wait(&c).await?;
    let selected=c.deck_snapshot();let ids:BTreeSet<_>=before.slides[0].elements[object].content.asset_ids().into_iter().map(str::to_owned).collect();
    for a in &selected.assets{if matches!(a.source,AssetSource::Owned{..})!=ids.contains(&a.id){return Err("Selected HTML did not copy exactly its source and companion".into());}}
    if selected.slides!=before.slides||selected.template!=before.template||i.make_copy.is_sensitive()||i.figure_status.text()!="Project copy"{return Err("Make-copy changed geometry/IDs or failed source status".into());}
    c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=before{return Err("Copy undo was not exact".into());}
    c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=selected{return Err("Copy redo was not exact".into());}
    eprintln!("1.5 native selected copy/undo/redo passed; collecting all sources");
    c.window.lookup_action("own-assets").unwrap().activate(None);let d=alert(&c).await?;d.emit_by_name::<()>("response",&[&"copy"]);d.close();wait(&c).await?;let owned=c.deck_snapshot();
    if !owned.assets.iter().all(|a|matches!(a.source,AssetSource::Owned{..}))||owned.slides!=before.slides||owned.template!=before.template{return Err("Collect-all missed a source or changed content".into());}
    if c.window.lookup_action("own-assets").unwrap().is_enabled(){return Err("Already-owned collect action is still enabled".into());}
    glib::timeout_future(Duration::from_millis(250)).await;crate::verification::snapshot_after_frame(&c.window,"v15-project-copy").await?;
    let zip=root.join("portable.zip");c.zip_path(zip.clone()).await?;if c.deck_snapshot()!=owned{return Err("ZIP export edited deck".into());}
    c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=selected{return Err("ZIP export added history".into());}c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;
    std::fs::rename(root.join("external"),root.join("external-unavailable")).map_err(|e|e.to_string())?;
    c.zip_path(root.join("detached.zip")).await?;
    std::fs::write(root.join("expected-deck.json"),serde_json::to_vec_pretty(&owned).unwrap()).map_err(|e|e.to_string())?;
    let script=crate::verification::directory().unwrap().join("dev/test-portable-zip.py");let file=zip.clone();
    let output=adw::gio::spawn_blocking(move||std::process::Command::new("python3").arg(script).arg(file).output()).await.map_err(|_|"ZIP verifier stopped")?.map_err(|e|e.to_string())?;
    std::fs::write(root.join("zip-verify.log"),[output.stdout,output.stderr].concat()).map_err(|e|e.to_string())?;if !output.status.success(){return Err("Independent ZIP verification failed".into());}
    let extracted=root.join("extracted-portable/Lectern project");let frozen=project::load(&extracted)?.deck;if frozen.slides!=owned.slides||frozen.template!=owned.template{return Err("ZIP lost authoring state".into());}
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;let path=extracted.clone();
    let child=adw::gio::spawn_blocking(move||std::process::Command::new(exe).env("LECTERN_VERIFY_PROJECT",path).env("LECTERN_VERIFY_1_5_REOPEN","1").output()).await.map_err(|_|"Fresh native process stopped")?.map_err(|e|e.to_string())?;
    std::fs::write(root.join("fresh-reopen.log"),[child.stdout,child.stderr].concat()).map_err(|e|e.to_string())?;if !child.status.success(){return Err("Fresh-process extracted project failed".into());}
    eprintln!("1.5 PORTABLE PROJECT CHECK PASSED: {}",root.display());Ok(())
 }.await;match result{Ok(())=>failed.set(false),Err(e)=>{
    eprintln!("1.5 PORTABLE PROJECT CHECK FAILED: {e}");
    if let Some(d)=c.window.visible_dialog(){d.close();glib::timeout_future(Duration::from_millis(100)).await;}
 }}c.finish_diagnostic();
});}
