//! Generated-data native checks of authoring, shared playback and static output.
use std::{cell::Cell,rc::Rc,time::Duration};
use adw::{gtk,glib,prelude::*};
use crate::{project_ui::ProjectWindow,presenter_verification::{wait,dialog,start,js,collect,button}};
use lectern::{model::*,presenter::Navigation};
pub fn fixture()->lectern::project::Loaded{
 let loaded=crate::presenter_verification::fixture();let mut d=loaded.deck;for e in d.slides.iter_mut().flat_map(|s|&mut s.elements){if let Content::Video{playback,..}=&mut e.content{playback.placement=VideoPlacement::Slide;}}
 let base=crate::verification::directory().unwrap();
 let html=lectern::interactive::asset_for_path(&base.join("tests/fixtures/interactive-security.html"),None).unwrap();
 let poster=lectern::figures::asset_for_path(&base.join("examples/interactive/curve.svg"),None).unwrap();
 d.slides[0].elements.push(Element{id:new_id(),rect:Rect{x:700.,y:130.,width:420.,height:260.},content:Content::InteractiveHtml{asset_id:html.id.clone(),poster_asset_id:poster.id.clone()}});d.assets.extend([html,poster]);
 let mut outside=d.slides[0].elements[1].clone();outside.id=new_id();outside.rect.x=1500.;d.slides[0].elements.push(outside);
 d.slides[0].notes="V14_PRIVATE_SENTINEL".into();d.slides[2].appearances=vec![RevealStep::objects([d.slides[2].elements[0].id.clone()])];
 let root=base.join(format!(".cache/v14-source-{}",new_id()));std::fs::create_dir(&root).unwrap();lectern::project::save(&root,&d,None).unwrap();lectern::project::load(&root).unwrap()
}
async fn settled(){glib::timeout_future(Duration::from_millis(250)).await;}
async fn check(view:&webkit6::WebView,index:usize,step:usize,playing:bool)->Result<(),String>{
 let source=format!(r#"const s=[...document.querySelectorAll('.slide')],count=document.querySelector('#slide-count').textContent;
 if(s.findIndex(s=>!s.hidden)!=={index}||!count.includes('Step {step} /'))throw Error('Rendered state not settled: '+count);
 for(const e of s[{index}].querySelectorAll('[data-appearance]')){{const hidden=+e.dataset.appearance>{step};if((getComputedStyle(e).visibility==='hidden')!==hidden||e.inert!==hidden)throw Error('Reveal visibility/focus mismatch: '+JSON.stringify({{id:e.dataset.id,expectedStep:{step},appearance:e.dataset.appearance,inert:e.inert,visibility:getComputedStyle(e).visibility,count}}));if(hidden){{const b=e.querySelector('button');b?.focus();b?.click();if(document.activeElement===b||document.querySelector('.media-preview'))throw Error('Hidden control activated');}}}}
 if(document.querySelector('iframe,.media-preview')||document.documentElement.outerHTML.includes('V14_PRIVATE_SENTINEL'))throw Error('Implicit HTML/overlay activation or notes leak');if(document.querySelectorAll('.reveal-player').length!==({playing}?1:0))throw Error('Wrong reveal playback state: '+count);return true;"#);
 let mut last=String::new();
 for _ in 0..100{match js(view,&source).await{Ok(())=>return Ok(()),Err(e)=>last=e}glib::timeout_future(Duration::from_millis(50)).await;}
 Err(last)
}
fn row_button(d:&adw::AlertDialog,hint:&str,last:bool)->Result<gtk::Button,String>{
 let mut buttons=vec![];collect::<gtk::Button>(&d.extra_child().ok_or("Missing draft")?,&mut buttons);
 let matches:Vec<_>=buttons.into_iter().filter(|b|b.tooltip_text().as_deref()==Some(hint)&&b.is_sensitive()).collect();
 (if last{matches.last()}else{matches.first()}).cloned().ok_or_else(||format!("Row action missing: {hint}"))
}
pub(crate) fn choose_object(d:&adw::AlertDialog,object:usize,step:Option<usize>)->Result<(),String>{
 let mut choices=vec![];collect::<gtk::DropDown>(&d.extra_child().ok_or("Missing draft")?,&mut choices);
 let mut candidates=vec![];
 for choice in choices{let Some(parent)=choice.parent()else{continue;};let Some(button)=parent.last_child().and_then(|w|w.downcast::<gtk::Button>().ok())else{continue;};
  let wanted=if step.is_some(){"Add to step"}else{"Add reveal step"};if button.label().as_deref()!=Some(wanted){continue;}
  let model=choice.model().ok_or("Missing choices")?;
  if let Some(n)=(0..model.n_items()).find(|n|model.item(*n).and_then(|o|o.downcast::<gtk::StringObject>().ok()).is_some_and(|s|s.string().starts_with(&format!("Object {object} ·")))){candidates.push((choice,button,n));}
 }
 let (choice,button,n)=candidates.get(step.unwrap_or(0)).ok_or("Object chooser missing")?;choice.set_selected(*n);button.emit_clicked();Ok(())
}
async fn playback(view:&webkit6::WebView)->Result<(),String>{
 let mut last=String::new();for _ in 0..100{let result=js(view,"const v=document.querySelector('.reveal-player');if(!v||!v.muted||(v.paused&&!(v.ended&&v.played.length&&v.currentTime>0))||v.readyState<2)throw Error('Reveal video is not playing: '+JSON.stringify(v?{muted:v.muted,paused:v.paused,ready:v.readyState,time:v.currentTime,ended:v.ended,error:v.error?.message,status:document.querySelector('.reveal-play-status')?.textContent,view:[innerWidth,innerHeight]}:{missing:true}));const e=v.closest('.element').getBoundingClientRect(),r=v.getBoundingClientRect();if(Math.abs(e.left-r.left)>1||Math.abs(e.top-r.top)>1||Math.abs(e.width-r.width)>1||Math.abs(e.height-r.height)>1)throw Error('Video escaped its object frame');return true;").await;match result{Ok(())=>return Ok(()),Err(e)=>last=e}settled().await;}
 Err(format!("In-frame reveal playback did not start: {last}"))
}
struct ViewerWindow(gtk::Window);
impl Drop for ViewerWindow{fn drop(&mut self){self.0.destroy();}}
pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){let c=controller.clone();glib::spawn_future_local(async move{
 let result:Result<(),String>=async{
  wait(&c).await?;let root=crate::verification::directory().unwrap().join(format!(".cache/v14-appearances-{}",new_id()));std::fs::create_dir(&root).map_err(|e|e.to_string())?;
  let before=c.deck_snapshot();let i=c.workspace.borrow().inspector.clone();if !i.snapping.is_active(){return Err("Default snap off".into());}
  i.appearances.emit_clicked();let d=dialog(&c).await?;
  choose_object(&d,2,None)?;choose_object(&d,1,Some(0))?;
  for object in [6,7,8]{choose_object(&d,object,None)?;}
  row_button(&d,"Move reveal step up",true)?.emit_clicked();row_button(&d,"Move reveal step down",true)?.emit_clicked();
  row_button(&d,"Remove step; its objects become always visible",true)?.emit_clicked();choose_object(&d,8,None)?;
  let mut choices=vec![];collect::<gtk::DropDown>(&d.extra_child().unwrap(),&mut choices);
  choices.iter().find(|c|c.model().and_then(|m|m.item(1)).and_then(|o|o.downcast::<gtk::StringObject>().ok()).is_some_and(|s|s.string()=="Reveal and play")).ok_or("Video action missing")?.set_selected(1);
  let mut labels=vec![];collect::<gtk::Label>(&d.extra_child().unwrap(),&mut labels);if !labels.iter().any(|l|l.text()=="Step 4"){return Err("Native reveal step numbers missing".into());}
  settled().await;
  let scroll=d.extra_child().ok_or("Missing reveal viewport")?;let mut actions=vec![];collect::<gtk::Button>(&scroll,&mut actions);
  for action in actions.iter().filter(|b|b.tooltip_text().is_some_and(|t|t.starts_with("Move reveal step")||t.starts_with("Remove step")||t.starts_with("Remove object"))||matches!(b.label().as_deref(),Some("Add to step"|"Add reveal step"))){
   if let Some(r)=action.compute_bounds(&scroll){if r.x()< -1.0||r.x()+r.width()>scroll.width() as f32+1.0{return Err(format!("Reveal row action clipped horizontally: {:?}",action.label()));}}
  }
  crate::verification::snapshot_to_path(&c.window,&root.join("appearance-order.png")).await?;
  d.emit_by_name::<()>("response",&[&"apply"]);d.close();wait(&c).await?;
  let edited=c.deck_snapshot();let ids:Vec<_>=before.slides[0].elements.iter().map(|e|e.id.clone()).collect();
  let expected=vec![RevealStep::objects([ids[1].clone(),ids[0].clone()]),RevealStep{objects:vec![RevealObject{object_id:ids[5].clone(),play:true,interact:false}]},RevealStep::objects([ids[6].clone()]),RevealStep::objects([ids[7].clone()])];
  if edited.slides[0].appearances!=expected||edited.slides[0].elements!=before.slides[0].elements{return Err("Grouped order editor changed wrong data".into());}
  i.appearances.emit_clicked();let d=dialog(&c).await?;
  for object in [3,4,5]{choose_object(&d,object,None)?;}
  let mut choices=vec![];collect::<gtk::DropDown>(&d.extra_child().unwrap(),&mut choices);
  if choices.iter().any(|c|c.selected_item().is_none()){return Err("All-assigned reveal dialog contains a (None) chooser".into());}
  let mut assigned_labels=vec![];collect::<gtk::Label>(&d.extra_child().unwrap(),&mut assigned_labels);
  if !assigned_labels.iter().any(|l|l.text()=="All objects are assigned to reveal steps"){return Err("All-assigned reveal status is missing".into());}
  row_button(&d,"Remove step; its objects become always visible",false)?.emit_clicked();
  choose_object(&d,2,None)?;
  d.emit_by_name::<()>("response",&[&"cancel"]);d.close();wait(&c).await?;if c.deck_snapshot()!=edited{return Err("Order cancel changed deck".into());}
  i.appearances.emit_clicked();let d=dialog(&c).await?;d.emit_by_name::<()>("response",&[&"apply"]);d.close();wait(&c).await?;
  c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=before{return Err("Order undo was not exact".into());}c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=edited{return Err("Order redo differs".into());}
  let saved=lectern::project::create_named(&root,&edited)?;if lectern::project::load(&saved.location.directory)?.deck!=edited{return Err("Order save/reopen differs".into());}
  let child=std::process::Command::new(std::env::current_exe().map_err(|e|e.to_string())?).arg("--check-project").arg(&saved.location.directory).output().map_err(|e|e.to_string())?;if !child.status.success(){return Err("Fresh process rejected order".into());}
  let stage=c.workspace.borrow().stage.clone();js(&stage.view,"for(const e of document.querySelectorAll('.element'))if(getComputedStyle(e).visibility!=='visible'||e.inert)throw Error('Editor hid authored object');if(document.querySelector('iframe'))throw Error('Editor ran HTML');return true;").await?;
  stage.thumbnail_async().await?.save_to_png(root.join("final-thumbnail.png")).map_err(|e|e.to_string())?;
  c.export_path(root.join("appearances.html"),false).await?;c.export_path(root.join("appearances.pdf"),true).await?;
  let portable=crate::export_ui::Renderer::file(&root.join("appearances.html")).await?;
  let viewer=ViewerWindow(gtk::Window::builder().title("Lectern · Standalone reveal diagnostic").default_width(960).default_height(540).child(&portable.view).build());viewer.0.present();settled().await;
  let view=&portable.view;check(view,0,0,false).await?;
  let session=start(&c,false).await?;settled().await;check(session.audience_view(),0,0,false).await?;
  js(&session.next,"for(const e of document.querySelectorAll('[data-appearance]'))if(getComputedStyle(e).visibility!=='visible'||e.inert)throw Error('Preview is not final state');if(document.querySelector('iframe,video'))throw Error('Preview activated media');return true;").await?;
  for(action,word,index,step)in [(Navigation::Next,"next",0,1),(Navigation::Next,"next",0,2),(Navigation::Previous,"previous",0,1),(Navigation::Next,"next",0,2),(Navigation::Next,"next",0,3),(Navigation::Next,"next",0,4),(Navigation::Next,"next",1,0),(Navigation::Previous,"previous",0,4),(Navigation::First,"first",0,0),(Navigation::Last,"last",2,0),(Navigation::Next,"next",2,1),(Navigation::Next,"next",2,1),(Navigation::Previous,"previous",2,0),(Navigation::Previous,"previous",1,0),(Navigation::Previous,"previous",0,4)]{
   session.navigate(action);if word=="next"||word=="previous"{js(view,&format!("document.querySelector('#{}').click();return true;",if word=="previous"{"previous"}else{"next"})).await?;}
   if word=="first"||word=="last"{js(view,&format!("window.dispatchEvent(new KeyboardEvent('keydown',{{key:'{}',bubbles:true}}));return true;",if word=="first"{"Home"}else{"End"})).await?;}
   settled().await;let state=session.state.borrow();if(state.index,state.step)!=(index,step){return Err("Native step differs".into());}drop(state);let playing=word=="next"&&index==0&&step==2;
   check(session.audience_view(),index,step,playing).await.map_err(|e|format!("Audience state: {e}"))?;check(view,index,step,playing).await.map_err(|e|format!("Standalone state: {e}"))?;
   if playing{playback(session.audience_view()).await.map_err(|e|format!("Audience: {e}"))?;playback(view).await.map_err(|e|format!("Standalone: {e}"))?;}
  }
  // Only the configured forward reveal starts in-frame playback, muted.
  session.navigate(Navigation::First);for _ in 0..2{session.navigate(Navigation::Next);}settled().await;

  for n in 0..100{settled().await;if js(session.audience_view(),"const v=document.querySelector('.reveal-player');if(!v||!v.muted||(v.paused&&!(v.ended&&v.played.length&&v.currentTime>0))||v.readyState<2)throw Error('Muted playback not ready');v.dispatchEvent(new KeyboardEvent('keydown',{key:' ',bubbles:true}));return true;").await.is_ok(){break;}if n==99{return Err("Explicit muted playback failed".into());}}
  let key_controller=session.audience_view().clone();
  js(&key_controller,"const v=document.querySelector('.reveal-player');v.dispatchEvent(new KeyboardEvent('keydown',{key:' ',bubbles:true}));return true;").await?;
  if session.state.borrow().step!=2{return Err("Media key advanced sequence".into());}
  session.navigate(Navigation::Next);settled().await;js(session.audience_view(),"if(document.querySelector('video'))throw Error('Advance retained video');document.querySelector('.interact-html').click();return true;").await?;settled().await;
  js(session.audience_view(),"const f=document.querySelector('iframe');if(!f||f.getAttribute('sandbox')!=='allow-scripts')throw Error('Explicit isolated HTML failed');return true;").await?;
  let keys=c.window.observe_controllers();let key=(0..keys.n_items()).filter_map(|n|keys.item(n)?.downcast::<gtk::EventControllerKey>().ok()).find(|k|k.name().as_deref()==Some("lectern-presenter-keys")).ok_or("Escape handler missing")?;
  key.emit_by_name::<bool>("key-pressed",&[&gtk::gdk::Key::Escape,&0u32,&gtk::gdk::ModifierType::empty()]);wait(&c).await?;if !session.is_closed()||c.deck_snapshot()!=edited{return Err("Escape or transient history failed".into());}
  let session=start(&c,true).await?;settled().await;check(session.audience_view(),0,0,false).await?;
  let timer_button=button(&c,"Start timer")?;timer_button.grab_focus();
  let controllers=c.window.observe_controllers();let keys=(0..controllers.n_items()).filter_map(|n|controllers.item(n)?.downcast::<gtk::EventControllerKey>().ok()).find(|k|k.name().as_deref()==Some("lectern-presenter-keys")).ok_or("Console key handler missing")?;
  if keys.emit_by_name::<bool>("key-pressed",&[&gtk::gdk::Key::space,&0u32,&gtk::gdk::ModifierType::empty()])||session.state.borrow().step!=0{return Err("Focused console button Space advanced sequence".into());}
  timer_button.emit_clicked();button(&c,"Pause timer")?.emit_clicked();session.navigate(Navigation::Next);if session.state.borrow().clock.running(){return Err("Reveal resumed paused timer".into());}button(&c,"Reset timer")?.emit_clicked();session.end();wait(&c).await?;
  eprintln!("1.4 APPEARANCES CHECK PASSED: {}",root.display());Ok(())
 }.await;match result{Ok(())=>failed.set(false),Err(e)=>{eprintln!("1.4 APPEARANCES CHECK FAILED: {e}");if let Some(s)=c.presentation.borrow().as_ref(){s.end();}}}c.finish_diagnostic();
});}
