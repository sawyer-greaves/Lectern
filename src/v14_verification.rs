//! Generated-data native checks of authoring, shared playback and static output.
use std::{cell::Cell,rc::Rc,time::Duration};
use adw::{gtk,glib,prelude::*};
use crate::{project_ui::ProjectWindow,presenter_verification::{wait,dialog,start,js,collect,button}};
use lectern::{model::*,presenter::Navigation};
pub fn fixture()->lectern::project::Loaded{
 let loaded=crate::presenter_verification::fixture();let mut d=loaded.deck;
 let base=crate::verification::directory().unwrap();
 let html=lectern::interactive::asset_for_path(&base.join("tests/fixtures/interactive-security.html"),None).unwrap();
 let poster=lectern::figures::asset_for_path(&base.join("examples/interactive/curve.svg"),None).unwrap();
 d.slides[0].elements.push(Element{id:new_id(),rect:Rect{x:700.,y:130.,width:420.,height:260.},content:Content::InteractiveHtml{asset_id:html.id.clone(),poster_asset_id:poster.id.clone()}});d.assets.extend([html,poster]);
 let mut outside=d.slides[0].elements[1].clone();outside.id=new_id();outside.rect.x=1500.;d.slides[0].elements.push(outside);
 d.slides[0].notes="V14_PRIVATE_SENTINEL".into();d.slides[2].appearances=vec![d.slides[2].elements[0].id.clone()];
 let root=base.join(format!(".cache/v14-source-{}",new_id()));std::fs::create_dir(&root).unwrap();lectern::project::save(&root,&d,None).unwrap();lectern::project::load(&root).unwrap()
}
async fn settled(){glib::timeout_future(Duration::from_millis(250)).await;}
async fn check(view:&webkit6::WebView,index:usize,step:usize)->Result<(),String>{
 js(view,&format!(r#"const s=[...document.querySelectorAll('.slide')];if(s.findIndex(s=>!s.hidden)!=={index})throw Error('Slide mismatch');
 for(const e of s[{index}].querySelectorAll('[data-appearance]')){{const hidden=+e.dataset.appearance>{step};if((getComputedStyle(e).visibility==='hidden')!==hidden||e.inert!==hidden)throw Error('Reveal visibility/focus mismatch');if(hidden){{const b=e.querySelector('button');b?.focus();b?.click();if(document.activeElement===b||document.querySelector('.media-preview'))throw Error('Hidden control activated');}}}}
 if(document.querySelector('iframe,video')||document.documentElement.outerHTML.includes('V14_PRIVATE_SENTINEL'))throw Error('Implicit activation or notes leak');return true;"#)).await
}
pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){let c=controller.clone();glib::spawn_future_local(async move{
 let result:Result<(),String>=async{
  wait(&c).await?;let root=crate::verification::directory().unwrap().join(format!(".cache/v14-appearances-{}",new_id()));std::fs::create_dir(&root).map_err(|e|e.to_string())?;
  let before=c.deck_snapshot();let i=c.workspace.borrow().inspector.clone();if !i.snapping.is_active(){return Err("Default snap off".into());}
  i.appearances.emit_clicked();let d=dialog(&c).await?;let fields=d.extra_child().unwrap();let mut choices=vec![];collect::<gtk::DropDown>(&fields,&mut choices);let choice=choices[0].clone();let mut buttons=vec![];collect::<gtk::Button>(&fields,&mut buttons);
  let get=|name:&str|buttons.iter().find(|b|b.label().as_deref()==Some(name)).unwrap().clone();let add=get("Add");
  // Text, video, isolated HTML and a fully off-slide object; leave others unassigned.
  for object in [2,6,7,8]{let model=choice.model().unwrap();let n=(0..model.n_items()).find(|n|model.item(*n).and_then(|o|o.downcast::<gtk::StringObject>().ok()).is_some_and(|s|s.string().starts_with(&format!("Object {object} ·")))).ok_or("Available object missing")?;choice.set_selected(n);add.emit_clicked();}
  get("Earlier").emit_clicked();get("Later").emit_clicked();get("Remove").emit_clicked();choice.set_selected(choice.model().unwrap().n_items()-1);add.emit_clicked();
  let mut lists=vec![];collect::<gtk::ListBox>(&fields,&mut lists);if lists[0].row_at_index(3).is_none(){return Err("Ordered native list missing numbers".into());}
  settled().await;crate::verification::snapshot_to_path(&c.window,&root.join("appearance-order.png")).await?;
  d.emit_by_name::<()>("response",&[&"apply"]);d.close();wait(&c).await?;
  let edited=c.deck_snapshot();let expected:Vec<_>=[1,5,6,7].iter().map(|n|before.slides[0].elements[*n].id.clone()).collect();if edited.slides[0].appearances!=expected||edited.slides[0].elements!=before.slides[0].elements{return Err("Order editor changed wrong data".into());}
  i.appearances.emit_clicked();let d=dialog(&c).await?;let mut bs=vec![];collect::<gtk::Button>(&d.extra_child().unwrap(),&mut bs);bs.iter().find(|b|b.label().as_deref()==Some("Remove")).unwrap().emit_clicked();d.emit_by_name::<()>("response",&[&"cancel"]);d.close();wait(&c).await?;if c.deck_snapshot()!=edited{return Err("Order cancel changed deck".into());}
  i.appearances.emit_clicked();let d=dialog(&c).await?;d.emit_by_name::<()>("response",&[&"apply"]);d.close();wait(&c).await?;
  c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=before{return Err("Order undo was not exact".into());}c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=edited{return Err("Order redo differs".into());}
  let saved=lectern::project::create_named(&root,&edited)?;if lectern::project::load(&saved.location.directory)?.deck!=edited{return Err("Order save/reopen differs".into());}
  let child=std::process::Command::new(std::env::current_exe().map_err(|e|e.to_string())?).arg("--check-project").arg(&saved.location.directory).output().map_err(|e|e.to_string())?;if !child.status.success(){return Err("Fresh process rejected order".into());}
  let stage=c.workspace.borrow().stage.clone();js(&stage.view,"for(const e of document.querySelectorAll('.element'))if(getComputedStyle(e).visibility!=='visible'||e.inert)throw Error('Editor hid authored object');if(document.querySelector('iframe'))throw Error('Editor ran HTML');return true;").await?;
  stage.thumbnail_async().await?.save_to_png(root.join("final-thumbnail.png")).map_err(|e|e.to_string())?;
  c.export_path(root.join("appearances.html"),false).await?;c.export_path(root.join("appearances.pdf"),true).await?;
  let portable=crate::export_ui::Renderer::file(&root.join("appearances.html")).await?;let view=&portable.view;check(view,0,0).await?;
  let session=start(&c,false).await?;settled().await;check(session.audience_view(),0,0).await?;
  js(&session.next,"for(const e of document.querySelectorAll('[data-appearance]'))if(getComputedStyle(e).visibility!=='visible'||e.inert)throw Error('Preview is not final state');if(document.querySelector('iframe,video'))throw Error('Preview activated media');return true;").await?;
  for(action,word,index,step)in [(Navigation::Next,"next",0,1),(Navigation::Next,"next",0,2),(Navigation::Previous,"previous",0,1),(Navigation::Next,"next",0,2),(Navigation::Next,"next",0,3),(Navigation::Next,"next",0,4),(Navigation::Next,"next",1,0),(Navigation::Previous,"previous",0,4),(Navigation::First,"first",0,0),(Navigation::Last,"last",2,0),(Navigation::Next,"next",2,1),(Navigation::Next,"next",2,1),(Navigation::Previous,"previous",2,0),(Navigation::Previous,"previous",1,0),(Navigation::Previous,"previous",0,4)]{
   session.navigate(action);if word=="next"||word=="previous"{js(view,&format!("document.querySelector('#{}').click();return true;",if word=="previous"{"previous"}else{"next"})).await?;}
   if word=="first"||word=="last"{js(view,&format!("window.dispatchEvent(new KeyboardEvent('keydown',{{key:'{}',bubbles:true}}));return true;",if word=="first"{"Home"}else{"End"})).await?;}
   settled().await;let state=session.state.borrow();if(state.index,state.step)!=(index,step){return Err("Native step differs".into());}drop(state);check(session.audience_view(),index,step).await?;check(view,index,step).await?;
  }
  // Revealing never starts media; explicit action still does, muted.
  session.navigate(Navigation::First);for _ in 0..2{session.navigate(Navigation::Next);}settled().await;
  js(session.audience_view(),"document.querySelector('.play-media').click();return true;").await?;
  for n in 0..100{settled().await;if js(session.audience_view(),"const v=document.querySelector('.media-preview video');if(!v||!v.muted||v.paused||v.readyState<2)throw Error('Muted playback not ready');v.dispatchEvent(new KeyboardEvent('keydown',{key:' ',bubbles:true}));return true;").await.is_ok(){break;}if n==99{return Err("Explicit muted playback failed".into());}}
  if session.state.borrow().step!=2{return Err("Media key advanced sequence".into());}
  session.navigate(Navigation::Next);settled().await;js(session.audience_view(),"if(document.querySelector('video'))throw Error('Advance retained video');document.querySelector('.interact-html').click();return true;").await?;settled().await;
  js(session.audience_view(),"const f=document.querySelector('iframe');if(!f||f.getAttribute('sandbox')!=='allow-scripts')throw Error('Explicit isolated HTML failed');return true;").await?;
  let keys=c.window.observe_controllers();let key=(0..keys.n_items()).filter_map(|n|keys.item(n)?.downcast::<gtk::EventControllerKey>().ok()).find(|k|k.name().as_deref()==Some("lectern-presenter-keys")).ok_or("Escape handler missing")?;
  key.emit_by_name::<bool>("key-pressed",&[&gtk::gdk::Key::Escape,&0u32,&gtk::gdk::ModifierType::empty()]);wait(&c).await?;if !session.is_closed()||c.deck_snapshot()!=edited{return Err("Escape or transient history failed".into());}
  let session=start(&c,true).await?;settled().await;check(session.audience_view(),0,0).await?;
  let timer_button=button(&c,"Start timer")?;timer_button.grab_focus();
  let controllers=c.window.observe_controllers();let keys=(0..controllers.n_items()).filter_map(|n|controllers.item(n)?.downcast::<gtk::EventControllerKey>().ok()).find(|k|k.name().as_deref()==Some("lectern-presenter-keys")).ok_or("Console key handler missing")?;
  if keys.emit_by_name::<bool>("key-pressed",&[&gtk::gdk::Key::space,&0u32,&gtk::gdk::ModifierType::empty()])||session.state.borrow().step!=0{return Err("Focused console button Space advanced sequence".into());}
  timer_button.emit_clicked();button(&c,"Pause timer")?.emit_clicked();session.navigate(Navigation::Next);if session.state.borrow().clock.running(){return Err("Reveal resumed paused timer".into());}button(&c,"Reset timer")?.emit_clicked();session.end();wait(&c).await?;
  eprintln!("1.4 APPEARANCES CHECK PASSED: {}",root.display());Ok(())
 }.await;match result{Ok(())=>failed.set(false),Err(e)=>{eprintln!("1.4 APPEARANCES CHECK FAILED: {e}");if let Some(s)=c.presentation.borrow().as_ref(){s.end();}}}c.finish_diagnostic();
});}
