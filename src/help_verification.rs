//! Uses the existing approved native editor/template/export diagnostic surfaces only.
use std::{cell::Cell,rc::Rc,time::Duration};
use adw::{gtk,prelude::*};
use webkit6::prelude::*;
use crate::project_ui::ProjectWindow;
async fn wait(c:&ProjectWindow)->Result<(),String>{for _ in 0..800{adw::glib::timeout_future(Duration::from_millis(100)).await;let w=c.workspace.borrow();if !c.is_busy() && !c.figures_busy() && w.prepared.get() && w.stage.is_ready() && w.inspector.root.is_sensitive(){return Ok(());}}Err("Help diagnostic did not settle".into())}
fn collect<T:IsA<gtk::Widget>+adw::glib::object::ObjectType>(w:&gtk::Widget,found:&mut Vec<T>){if let Ok(v)=w.clone().downcast::<T>(){found.push(v);}let mut child=w.first_child();while let Some(w)=child{collect(&w,found);child=w.next_sibling();}}
async fn settings(c:&ProjectWindow)->Result<adw::AlertDialog,String>{let button=c.workspace.borrow().inspector.palette.clone();button.emit_clicked();for _ in 0..100{adw::glib::timeout_future(Duration::from_millis(50)).await;if let Some(d)=c.window.visible_dialog().and_then(|d|d.downcast::<adw::AlertDialog>().ok()){if d.extra_child().is_some(){return Ok(d);}}}Err("Theme dialog missing".into())}
async fn theme(c:&ProjectWindow,id:&str,apply:bool)->Result<(),String>{
    let d=settings(c).await?;let mut choices=vec![];collect::<gtk::DropDown>(&d.extra_child().unwrap(),&mut choices);let choice=choices.first().ok_or("Theme chooser missing")?;let model=choice.model().ok_or("Theme list missing")?;
    let index=(0..model.n_items()).find(|i|model.item(*i).and_then(|v|v.downcast::<gtk::StringObject>().ok()).is_some_and(|v|v.string().contains(id))).ok_or_else(||format!("Theme not in personal catalog: {id}"))?;
    choice.set_selected(index);d.emit_by_name::<()>("response",&[&if apply{"apply"}else{"cancel"}]);d.close();wait(c).await
}
pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){let c=controller.clone();adw::glib::spawn_future_local(async move{
    let result:Result<(),String>=async{
        wait(&c).await?;let root=crate::verification::directory().unwrap().join(format!(".cache/help-check-{}",lectern::model::new_id()));std::fs::create_dir(&root).map_err(|e|e.to_string())?;
        let original=c.deck_snapshot();c.window.lookup_action("help").ok_or("Help action missing")?.activate(None);
        adw::glib::timeout_future(Duration::from_millis(300)).await;let dialog=c.window.visible_dialog().and_then(|d|d.downcast::<adw::AlertDialog>().ok()).ok_or("Help dialog missing")?;
        let mut texts=vec![];collect::<gtk::TextView>(&dialog.extra_child().ok_or("Help content missing")?,&mut texts);let b=texts.first().ok_or("Offline guide missing")?.buffer();if !b.text(&b.start_iter(),&b.end_iter(),true).contains("text_styles"){return Err("Authoring guide incomplete".into());}
        crate::verification::snapshot_after_frame(&c.window,"help-dialog").await?;
        dialog.emit_by_name::<()>("response",&[&"close"]);dialog.close();wait(&c).await?;if c.deck_snapshot()!=original{return Err("Help changed project".into());}
        let kit=lectern::help::save_kit(&root)?;for(name,bytes)in lectern::help::KIT{if std::fs::read(kit.join(name)).map_err(|e|e.to_string())?!=bytes{return Err("Kit resource mismatch".into());}}
        let path=lectern::design_library::path();
        if std::env::var_os("LECTERN_VERIFY_HELP_REOPEN").is_none(){let lectern::customization::Imported::Palette(mut p)=lectern::customization::decode(include_bytes!("../examples/customization/palette.starter.json"))?else{return Err("Theme starter kind".into());};p.id="native-help-theme".into();p.name="Native help theme".into();let title=p.text_styles.get_mut("title").unwrap();title.font_size=36.0;title.font_family=Some("DejaVu Serif".into());lectern::design_library::remember(&path,vec![lectern::customization::Imported::Palette(p)])?;}
        if !lectern::design_library::load(&path)?.palettes.iter().any(|p|p.id=="native-help-theme"){return Err("Library did not survive reload".into());}
        theme(&c,"native-help-theme",false).await?;if c.deck_snapshot()!=original{return Err("Theme Cancel changed deck".into());}theme(&c,"native-help-theme",true).await?;
        let add=c.workspace.borrow().inspector.add.clone();add.emit_clicked();wait(&c).await?;let preset=c.workspace.borrow().inspector.text_preset.clone();preset.set_selected(1);wait(&c).await?;
        let before=c.deck_snapshot();let e=before.slides[0].elements.last().ok_or("Text not created")?;let rect=e.rect;let lectern::model::Content::Text{style,..}=&e.content else{return Err("Text type missing".into());};if style.preset!=Some(lectern::model::TextKind::Title) || style.font_size!=36.0{return Err("Native preset did not apply".into());}
        let view=c.workspace.borrow().stage.view.clone();view.call_async_javascript_function_future("let t=[...document.querySelectorAll('.text-element')].at(-1);if(getComputedStyle(t).fontSize!=='36px'||!getComputedStyle(t).fontFamily.includes('DejaVu Serif'))throw Error('named typography');return true;",None,None,None).await.map_err(|e|e.to_string())?;
        let inspector=c.workspace.borrow().inspector.clone();inspector.text_preset.grab_focus();crate::verification::snapshot_after_frame(&c.window,"theme-text-style").await?;
        let font=inspector.font.clone();font.set_value(29.0);wait(&c).await?;
        inspector.color.grab_focus();inspector.color.set_text("#b86b32");inspector.font.grab_focus();wait(&c).await?;theme(&c,"Lectern Dark",true).await?;let dark=c.deck_snapshot();let e=dark.slides[0].elements.last().unwrap();let lectern::model::Content::Text{style,..}=&e.content else{unreachable!()};if !style.preset_overrides.font_size || !style.preset_overrides.color || style.color!="#b86b32" || lectern::customization::resolved_text_style(&dark,style).font_size!=29.0 || e.rect!=rect{return Err("Theme lost explicit override or geometry".into());}
        let reset=c.workspace.borrow().inspector.reset_text_preset.clone();reset.emit_clicked();wait(&c).await?;if c.workspace.borrow().inspector.font.value()!=48.0{return Err("Reset style overrides failed".into());}
        c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.workspace.borrow().inspector.font.value()!=29.0{return Err("Style undo failed".into());}c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;if c.workspace.borrow().inspector.font.value()!=48.0{return Err("Style redo failed".into());}
        let family=c.workspace.borrow().inspector.family.clone();family.set_font_desc(&gtk::pango::FontDescription::from_string("DejaVu Serif"));wait(&c).await?;theme(&c,"native-help-theme",true).await?;
        let styled=c.deck_snapshot();let lectern::model::Content::Text{style,..}=&styled.slides[0].elements.last().unwrap().content else{unreachable!()};if !style.preset_overrides.font_family || style.preset_overrides.font_size || lectern::customization::resolved_text_style(&styled,style).font_size!=36.0{return Err("Font override incorrectly pinned another property".into());}
        let choice=c.workspace.borrow().inspector.text_preset.clone();choice.set_selected(0);wait(&c).await?;theme(&c,"Lectern Dark",true).await?;
        let detached=c.deck_snapshot();let lectern::model::Content::Text{style,..}=&detached.slides[0].elements.last().unwrap().content else{unreachable!()};if style.preset.is_some() || style.font_size!=36.0 || style.font_family.as_deref()!=Some("DejaVu Serif"){return Err("Custom text style did not detach appearance".into());}
        c.window.lookup_action("new").unwrap().activate(None);adw::glib::timeout_future(Duration::from_millis(200)).await;let confirm=c.window.visible_dialog().and_then(|d|d.downcast::<adw::AlertDialog>().ok()).ok_or("Unsaved-work confirmation missing")?;confirm.emit_by_name::<()>("response",&[&"discard"]);confirm.close();wait(&c).await?;
        theme(&c,"native-help-theme",true).await?;if c.deck_snapshot().designs.palettes.len()!=1{return Err("Unselected catalog entries leaked into project".into());}
        // Applying a theme dirtied this new document; the demo must protect it too.
        c.window.lookup_action("demo").ok_or("Demo action missing")?.activate(None);adw::glib::timeout_future(Duration::from_millis(200)).await;let confirm=c.window.visible_dialog().and_then(|d|d.downcast::<adw::AlertDialog>().ok()).ok_or("Demo discarded unsaved work without confirmation")?;confirm.emit_by_name::<()>("response",&[&"discard"]);confirm.close();wait(&c).await?;
        let demo=c.deck_snapshot();if demo.slides.len()!=10 || demo.assets.len()!=6{return Err("Demo content missing".into());}
        for i in 0..demo.slides.len(){let list=c.workspace.borrow().slides.clone();list.select_row(list.row_at_index(i as i32).as_ref());wait(&c).await?;let view=c.workspace.borrow().stage.view.clone();
            let js="let bad=[...document.querySelectorAll('.text-element')].filter(e=>e.scrollHeight>e.parentElement.clientHeight+2).map(e=>e.textContent.slice(0,60));if(bad.length)throw Error('Clipped demo text: '+bad.join(';'));return true;";
            view.call_async_javascript_function_future(js,None,None,None).await.map_err(|e|format!("Slide {}: {e}",i+1))?;
            view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|e|e.to_string())?.save_to_png(root.join(format!("slide-{}.png",i+1))).map_err(|e|e.to_string())?;
        }
        theme(&c,"Lectern Dark",true).await?;let deck=c.deck_snapshot();lectern::project::save(&root,&deck,None)?;c.export_path(root.join("demo.html"),false).await?;c.export_path(root.join("demo.pdf"),true).await?;
        if c.deck_snapshot()!=deck{return Err("Demo export changed deck".into());}eprintln!("HELP CHECK PASSED: {}",root.display());Ok(())
    }.await;
    match result{Ok(())=>failed.set(false),Err(e)=>eprintln!("HELP CHECK FAILED: {e}")};c.finish_diagnostic();
});}
