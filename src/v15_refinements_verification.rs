//! Disposable app-only checks of the refinements requested during 1.5 testing.
use std::{cell::Cell,rc::Rc,time::Duration};
use adw::{gtk,glib,prelude::*};
use webkit6::prelude::*;
use crate::{project_ui::ProjectWindow,presenter_verification::{dialog,start,js,collect},v15_verification::wait};
use lectern::{model::*,presenter::Navigation};
pub fn fixture()->lectern::project::Loaded{
 let loaded=crate::v15_verification::fixture();
 // Only the generated clone is extended; repository/user HTML is never modified.
 for a in &loaded.deck.assets{if a.media_type==MediaType::Html{let path=lectern::figures::resolve(a,Some(&loaded.location.directory)).unwrap();let mut text=std::fs::read_to_string(&path).unwrap();text.push_str("<script>addEventListener('message',e=>{if(e.source===parent&&e.data==='fixture-escape')dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'}));});</script>");std::fs::write(path,text).unwrap();}}
 loaded
}
fn footer(c:&ProjectWindow)->Result<(),String>{
 let w=c.workspace.borrow();let b=w.move_up.compute_bounds(&c.window).ok_or("Move-up bounds missing")?;
 let scroll=w.slides.ancestor(gtk::ScrolledWindow::static_type()).ok_or("Thumbnail viewport missing")?;let s=scroll.compute_bounds(&c.window).ok_or("Thumbnail viewport bounds missing")?;
 if b.y()<s.y()+s.height()-1.||b.y()+b.height()>c.window.height()as f32+1.{return Err("Slide reorder controls are not below the scrolling thumbnails".into());}Ok(())
}
async fn check(view:&webkit6::WebView,source:&str)->Result<(),String>{
 let mut last=String::new();for _ in 0..100{match js(view,source).await{Ok(())=>return Ok(()),Err(e)=>last=e}glib::timeout_future(Duration::from_millis(50)).await;}Err(last)
}
async fn active(view:&webkit6::WebView)->Result<(),String>{
 check(view,r#"const f=document.querySelector('.reveal-interactive iframe');if(!f)throw Error('HTML did not activate on its reveal');
 const r=f.getBoundingClientRect(),o=f.closest('.element').getBoundingClientRect();if(Math.abs(r.x-o.x)>1||Math.abs(r.y-o.y)>1||Math.abs(r.width-o.width)>1||Math.abs(r.height-o.height)>1)throw Error('Revealed HTML escaped its object frame');
 if(f.getAttribute('sandbox')!=='allow-scripts'||f.contentDocument!==null)throw Error('HTML lost its opaque sandbox');return true;"#).await
}
async fn inactive(view:&webkit6::WebView)->Result<(),String>{check(view,"if(document.querySelector('iframe'))throw Error('Unexpected HTML activation at '+document.querySelector('#slide-count')?.textContent);return true;").await}
async fn security(view:&webkit6::WebView)->Result<(),String>{
 js(view,"window.revealSecurity=null;if(!window.revealSecurityHook){window.revealSecurityHook=true;addEventListener('message',e=>{if(e.source===document.querySelector('.reveal-interactive iframe')?.contentWindow&&e.data?.compat==='security')window.revealSecurity=e.data;});}return true;").await?;
 check(view,"if(!window.revealSecurity){document.querySelector('.reveal-interactive iframe')?.contentWindow.postMessage('compat-test','*');throw Error('Waiting for HTML security probe');}if(!window.revealSecurity.ok)throw Error(JSON.stringify(window.revealSecurity));return true;").await
}
struct Viewer(gtk::Window);impl Drop for Viewer{fn drop(&mut self){self.0.destroy();}}
async fn finish(c:&ProjectWindow,failed:&Cell<bool>,result:Result<(),String>,label:&str){
 match result{Ok(())=>{failed.set(false);eprintln!("{label} CHECK PASSED");},Err(e)=>{eprintln!("{label} CHECK FAILED: {e}");if let Some(s)=c.presentation.borrow().as_ref(){s.end();}if let Some(d)=c.window.visible_dialog(){d.close();glib::timeout_future(Duration::from_millis(100)).await;}}}c.finish_diagnostic();
}
pub fn first_launch(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){let c=controller.clone();glib::spawn_future_local(async move{
 let result:Result<(),String>=async{
  let expected=std::env::var("LECTERN_VERIFY_FIRST_EXPECT").unwrap_or_else(|_|"demo".into());
  if matches!(expected.as_str(), "blank" | "recent" | "missing" | "direct") {
    let chooser = dialog(&c).await?;
    if chooser.heading().as_deref() != Some("Lectern") || !chooser.has_response("open") || !chooser.has_response("new") {
        return Err("Startup choices missing".into());
    }
    glib::timeout_future(Duration::from_millis(450)).await;
    crate::verification::snapshot_after_frame(&c.window,&format!("startup-{expected}")).await?;
    let mut rows = vec![];
    collect::<adw::ActionRow>(&chooser.extra_child().unwrap(), &mut rows);
    match expected.as_str() {
        "blank" => {
            if !rows.is_empty() { return Err("Unexpected recent project".into()); }
            chooser.emit_by_name::<()>("response",&[&"new"]);
            chooser.close();
        }
        "direct" => c.open_path(std::env::var_os("LECTERN_VERIFY_DIRECT").ok_or("Missing test path")?.into()),
        _ => {
            let first = rows.first().ok_or("Recent list is empty")?;
            adw::prelude::ActionRowExt::activate(first);
            if expected == "missing" {
                for _ in 0..100 {
                    glib::timeout_future(Duration::from_millis(50)).await;
                    if let Some(alert) = c.window.visible_dialog().and_then(|d| d.downcast::<adw::AlertDialog>().ok()) {
                        if alert.heading().as_deref()==Some("Could not open project") {
                            alert.emit_by_name::<()>("response",&[&"ok"]);
                            alert.close();
                            break;
                        }
                    }
                }
                let retry = dialog(&c).await?;
                let mut buttons = vec![];
                collect::<gtk::Button>(&retry.extra_child().unwrap(), &mut buttons);
                buttons.iter().find(|b| b.tooltip_text().as_deref()==Some("Remove from recent projects"))
                    .ok_or("Missing remove action")?.emit_clicked();
                glib::timeout_future(Duration::from_millis(500)).await;
                let remaining = dialog(&c).await?;
                let mut rows = vec![];
                collect::<adw::ActionRow>(&remaining.extra_child().unwrap(), &mut rows);
                if rows.len()!=1 {return Err("Removal did not update the list".into());}
                adw::prelude::ActionRowExt::activate(&rows[0]);
            }
        }
    }
  }
  wait(&c).await?;let root=std::path::PathBuf::from(std::env::var_os("LECTERN_VERIFY_STARTUP_ROOT").ok_or("Missing isolated startup root")?);
  for _ in 0..100{if root.join(lectern::startup::MARKER).is_file(){break;}glib::timeout_future(Duration::from_millis(20)).await;}
  if !root.join(lectern::startup::MARKER).is_file(){return Err("First-launch marker was not written".into());}
  let d=c.deck_snapshot();
  match expected.as_str(){
   "demo"=>{if d.title!="Welcome to Lectern"||d.slides.len()!=15||c.project_directory().is_some(){return Err("First launch did not open the editable unsaved demo".into());}footer(&c).map_err(|e|format!("Demo: {e}"))?;
    crate::verification::snapshot_after_frame(&c.window,"v15-first-launch-demo").await?;c.window.lookup_action("new").unwrap().activate(None);wait(&c).await?;if !c.deck_snapshot().slides[0].elements.is_empty(){return Err("New reopened the demo".into());}},
   "blank"=>{if d.slides.len()!=1||!d.slides[0].elements.is_empty(){return Err("Returning launch did not stay blank".into());}},
   "file"|"recent"|"missing"|"direct"=>{if d.title!="Requested presentation"||c.project_directory().is_none(){return Err(format!("First-file Open was replaced by {}",d.title));}},
   _=>return Err("Unknown first-launch expectation".into()),
  }Ok(())
 }.await;finish(&c,&failed,result,"1.5 FIRST LAUNCH").await;
});}
pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){let c=controller.clone();glib::spawn_future_local(async move{
 let result:Result<(),String>=async{
  wait(&c).await?;footer(&c)?;let before=c.deck_snapshot();let i=c.workspace.borrow().inspector.clone();
  let down=c.workspace.borrow().move_down.clone();down.emit_clicked();wait(&c).await?;if c.deck_snapshot().slides[1].id!=before.slides[0].id{return Err("Footer reorder button failed".into());}
  c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=before{return Err("Footer reorder undo was not exact".into());}
  let list=c.workspace.borrow().slides.clone();list.select_row(list.row_at_index(0).as_ref());wait(&c).await?;
  let html=before.slides[0].elements.iter().position(|e|matches!(e.content,Content::InteractiveHtml{..})).ok_or("HTML fixture missing")?;
  i.appearances.emit_clicked();let d=dialog(&c).await?;crate::v14_verification::choose_object(&d,html+1,None)?;crate::v14_verification::choose_object(&d,1,None)?;
  let mut choices=vec![];collect::<gtk::DropDown>(&d.extra_child().unwrap(),&mut choices);
  choices.into_iter().find(|c|c.model().and_then(|m|m.item(1)).and_then(|v|v.downcast::<gtk::StringObject>().ok()).is_some_and(|v|v.string()=="Reveal and interact")).ok_or("HTML reveal option missing")?.set_selected(1);
  let appearance=std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default();glib::timeout_future(Duration::from_millis(200)).await;crate::verification::snapshot_after_frame(&c.window,&format!("v15-html-order-{appearance}")).await?;
  d.emit_by_name::<()>("response",&[&"apply"]);d.close();wait(&c).await?;let edited=c.deck_snapshot();
  if !edited.slides[0].appearances[0].objects[0].interact||edited.slides[0].elements!=before.slides[0].elements{return Err("HTML reveal edit changed wrong data".into());}
  c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=before{return Err("HTML reveal undo was not exact".into());}c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=edited{return Err("HTML reveal redo differs".into());}
  let root=crate::verification::directory().unwrap().join(format!(".cache/v15-refinements-{}",new_id()));std::fs::create_dir(&root).map_err(|e|e.to_string())?;
  let saved=lectern::project::create_named(&root,&edited)?;if lectern::project::load(&saved.location.directory)?.deck!=edited{return Err("HTML reveal did not persist".into());}
  let editor=c.workspace.borrow().stage.view.clone();inactive(&editor).await?;
  eprintln!("HTML refinement: editor static; checking native activation");
  let session=start(&c,false).await?;inactive(session.audience_view()).await?;session.navigate(Navigation::Next);active(session.audience_view()).await?;security(session.audience_view()).await?;inactive(&session.next).await?;
  session.audience_view().snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|e|e.to_string())?.save_to_png(root.join("native-html-reveal.png")).map_err(|e|e.to_string())?;
  eprintln!("HTML refinement: native security/frame bounds passed; checking close control");
  js(session.audience_view(),"document.querySelector('.reveal-interact-close').click();return true;").await?;inactive(session.audience_view()).await?;
  session.navigate(Navigation::Previous);session.navigate(Navigation::Next);active(session.audience_view()).await?;
  security(session.audience_view()).await?;eprintln!("HTML refinement: child loaded; checking child Escape");
  js(session.audience_view(),"document.querySelector('.reveal-interactive iframe').contentWindow.postMessage('fixture-escape','*');return true;").await?;inactive(session.audience_view()).await?;
  eprintln!("HTML refinement: child Escape passed; checking navigation");
  session.navigate(Navigation::Previous);session.navigate(Navigation::Next);active(session.audience_view()).await?;session.navigate(Navigation::Next);inactive(session.audience_view()).await?;session.navigate(Navigation::Previous);inactive(session.audience_view()).await?;
  session.navigate(Navigation::First);session.navigate(Navigation::Next);active(session.audience_view()).await?;js(session.audience_view(),"document.querySelector('iframe').focus();return true;").await?;
  let controllers=session.audience.observe_controllers();let keys=(0..controllers.n_items()).filter_map(|n|controllers.item(n)?.downcast::<gtk::EventControllerKey>().ok()).find(|k|k.name().as_deref()==Some("lectern-presenter-keys")).ok_or("Native audience Escape handler missing")?;
  keys.emit_by_name::<bool>("key-pressed",&[&gtk::gdk::Key::Escape,&0u32,&gtk::gdk::ModifierType::empty()]);wait(&c).await?;if !session.is_closed()||c.deck_snapshot()!=edited{return Err("HTML interaction Escape changed editor or failed to close mode".into());}
  eprintln!("HTML refinement: native navigation/whole-session Escape passed; checking exports");
  c.export_path(root.join("reveals.html"),false).await?;c.export_path(root.join("reveals.pdf"),true).await?;
  let portable=crate::export_ui::Renderer::file(&root.join("reveals.html")).await?;let viewer=Viewer(gtk::Window::builder().title("Lectern · HTML reveal diagnostic").default_width(960).default_height(540).child(&portable.view).build());viewer.0.present();glib::timeout_future(Duration::from_millis(250)).await;
  eprintln!("HTML refinement: static exports passed; checking standalone activation");
  let v=&portable.view;inactive(v).await?;js(v,"document.querySelector('#next').click();return true;").await?;active(v).await?;security(v).await?;
  v.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|e|e.to_string())?.save_to_png(root.join("export-html-reveal.png")).map_err(|e|e.to_string())?;
  js(v,"document.querySelector('.reveal-interactive iframe').contentWindow.postMessage('fixture-escape','*');return true;").await?;inactive(v).await?;
  js(v,"document.querySelector('#previous').click();document.querySelector('#next').click();return true;").await?;active(v).await?;
  js(v,"document.querySelector('#next').click();return true;").await?;inactive(v).await?;js(v,"document.querySelector('#previous').click();return true;").await?;inactive(v).await?;
  js(v,"window.lecternShow(0,1);return true;").await?;inactive(v).await?;if c.deck_snapshot()!=edited{return Err("HTML/PDF exports changed the document".into());}
  eprintln!("1.5 REFINEMENT FIXTURE: {}",root.display());Ok(())
 }.await;finish(&c,&failed,result,"1.5 REFINEMENTS").await;
});}
