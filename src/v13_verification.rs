//! Disposable native checks of the actual stage pointer path and canvas controls.
use std::{cell::Cell,rc::Rc,time::Duration,path::Path};
use adw::{glib,prelude::*};
use webkit6::prelude::*;
use crate::project_ui::ProjectWindow;
use lectern::model::{Rect,Content};
async fn wait(c:&ProjectWindow)->Result<(),String>{
 for _ in 0..800{glib::timeout_future(Duration::from_millis(50)).await;let w=c.workspace.borrow();if !c.is_busy()&&!c.figures_busy()&&w.prepared.get()&&w.stage.is_ready(){drop(w);glib::timeout_future(Duration::from_millis(200)).await;return Ok(());}}
 Err("1.3 workspace did not settle".into())
}
async fn js(c:&ProjectWindow,source:&str)->Result<(),String>{
 let view=c.workspace.borrow().stage.view.clone();view.call_async_javascript_function_future(source,None,None,None).await.map_err(|e|e.to_string())?;glib::timeout_future(Duration::from_millis(180)).await;Ok(())
}
async fn rect(c:&ProjectWindow,r:Rect)->Result<(),String>{
 let i=c.workspace.borrow().inspector.clone();i.reference_buttons[0].emit_clicked();wait(c).await?;
 let d=c.deck_snapshot().dimensions;
 for(n,value)in[r.x/d.width as f64,r.y/d.height as f64,r.width,r.height].into_iter().enumerate(){i.rect[n].set_value(value);wait(c).await?;}Ok(())
}
async fn capture(c:&ProjectWindow,path:&Path)->Result<(),String>{
 if std::env::var_os("FLATPAK_ID").is_some(){return crate::verification::snapshot_to_path(&c.window,path).await;}
 let args=[std::process::id().to_string(),"screenshot".into(),"0".into(),"0".into(),c.window.width().to_string(),c.window.height().to_string(),c.window.title().unwrap_or_default().to_string(),path.to_string_lossy().into_owned()];
 let result=adw::gio::spawn_blocking(move||std::process::Command::new("python3").arg("dev/test-editor-input.py").args(args).output()).await.map_err(|_|"Capture panicked")?.map_err(|e|e.to_string())?;
 if !result.status.success(){return Err(String::from_utf8_lossy(&result.stderr).into());}Ok(())
}
async fn rulers(c:&ProjectWindow)->Result<(),String>{
 js(c,r#"const paper=document.querySelector('.slide').getBoundingClientRect();
 for(const label of document.querySelectorAll('.rulers text')){
  const axis=label.dataset.axis,f=Number(label.dataset.fraction),b=label.getBoundingClientRect();
  if(axis==='x'&&Math.abs(b.left+b.width/2-(paper.left+paper.width*f))>1.5)throw Error('Horizontal ruler label does not center on its tick: '+f);
  if(axis==='y'&&(b.left<4||Math.abs(b.top+b.height/2-(paper.top+paper.height*f))>1.5||b.right>paper.left-13))throw Error('Left ruler label overlaps or misses its tick: '+JSON.stringify({f,label:[b.left,b.top,b.right,b.bottom],paper:[paper.left,paper.top,paper.height]}));
 }
 const box=document.querySelector('.selection-box');if(!box)throw Error('Missing selection box');
 const accent=getComputedStyle(document.documentElement).getPropertyValue('--editor-accent').trim();
 const probe=document.createElement('span');probe.style.color=accent;document.body.append(probe);const expected=getComputedStyle(probe).color;probe.remove();
 for(const guide of document.querySelectorAll('.selection-box,.selection-guides line')){const style=getComputedStyle(guide);if(style.strokeWidth!=='2px'||style.stroke!==expected)throw Error('Selection box/projection width or accent differs: '+style.strokeWidth+' '+style.stroke+' vs '+expected);}
 const object=document.querySelector('.element.selected').getBoundingClientRect(),bounds=box.getBoundingClientRect();
 for(const key of ['left','top','width','height'])if(Math.abs(object[key]-bounds[key])>0.1)throw Error('Selection box misses object: '+key);
 for(const group of document.querySelectorAll('.selection-guides,.snap-guides'))if(group.getAttribute('mask')!=='url(#ruler-label-clearance)')throw Error('Guide projections can cross ruler labels');
 return true;"#).await
}
// Real pointer handlers consume synthetic coordinates; physical pointer acceptance remains manual.
async fn drag(c:&ProjectWindow,x:f64,y:f64,alt:bool,finish:bool)->Result<(),String>{
 js(c,&format!(r#"const e=document.querySelector('.element'),p=document.querySelector('.slide').getBoundingClientRect(),s=p.width/1280;
 const r=['left','top','width','height'].map(k=>parseFloat(e.style[k]));const start={{clientX:p.left+(r[0]+20)*s,clientY:p.top+(r[1]+20)*s,bubbles:true,pointerId:71,button:0}};
 e.dispatchEvent(new PointerEvent('pointerdown',start));e.dispatchEvent(new PointerEvent('pointermove',{{...start,clientX:start.clientX+({x}-r[0])*s,clientY:start.clientY+({y}-r[1])*s,altKey:{alt}}}));
 if({finish})e.dispatchEvent(new PointerEvent('pointerup',{{...start}}));return true;"#)).await
}
pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){let c=controller.clone();glib::spawn_future_local(async move{
 let result:Result<(),String>=async{
  wait(&c).await?;c.window.lookup_action("new").unwrap().activate(None);wait(&c).await?;
  let status=c.workspace.borrow().stage.status_widget();let changes=Rc::new(std::cell::RefCell::new(Vec::new()));let events=changes.clone();
  let signal=status.connect_label_notify(move |label|events.borrow_mut().push(label.text().to_string()));
  let add_slide=c.workspace.borrow().inspector.add_slide.clone();add_slide.emit_clicked();wait(&c).await?;glib::timeout_future(Duration::from_millis(150)).await;status.disconnect(signal);
  if *changes.borrow()!=vec!["Creating slide…".to_string(),"Ready".to_string()]{return Err(format!("Add Slide status flickered: {:?}",changes.borrow()));}
  c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;
  let folder=crate::verification::directory().map_err(|e|e.to_string())?.join(format!(".cache/v13-canvas-{}",lectern::model::new_id()));std::fs::create_dir(&folder).map_err(|e|e.to_string())?;
  let i=c.workspace.borrow().inspector.clone();
  let mut controls=vec![];crate::presenter_verification::collect::<adw::gtk::Button>(c.window.upcast_ref(),&mut controls);
  if controls.iter().any(|b|matches!(b.label().as_deref(),Some("Show all objects"|"Bring onto slide"))){return Err("Removed canvas controls are still present".into());}
  if i.section.is_sensitive()||i.appearances.is_sensitive()||i.section.tooltip_text().is_none()||i.appearances.tooltip_text().is_none(){return Err("Empty assignment controls are not disabled with explanations".into());}
  i.add.emit_clicked();wait(&c).await?;
  if i.label.parent().is_some_and(|w|w.has_css_class("card")){return Err("Selected object indicator is still raised".into());}
  if !i.appearances.is_sensitive()||i.section.is_sensitive(){return Err("Assignment availability did not follow current objects/sections".into());}rect(&c,Rect{x:80.,y:90.,width:400.,height:160.}).await?;
  i.add.emit_clicked();wait(&c).await?;rect(&c,Rect{x:800.,y:450.,width:240.,height:160.}).await?;
  i.objects.set_selected(1);wait(&c).await?;i.reference_buttons[4].emit_clicked();wait(&c).await?;
  rulers(&c).await?;
  let position=c.workspace.borrow().inner.position();c.workspace.borrow().inner.set_position((position-130).max(320));glib::timeout_future(Duration::from_millis(350)).await;rulers(&c).await?;
  capture(&c,&folder.join("rulers-narrow.png")).await?;c.workspace.borrow().inner.set_position(position);glib::timeout_future(Duration::from_millis(350)).await;rulers(&c).await?;
  // Check real viewport clipping, not only alignment to ticks.
  let left_position=c.workspace.borrow().root.position();
  for width in [190,330] {c.workspace.borrow().root.set_position(width);glib::timeout_future(Duration::from_millis(450)).await;rulers(&c).await?;}
  capture(&c,&folder.join("rulers-wide-left-panel.png")).await?;
  c.workspace.borrow().root.set_position(left_position);glib::timeout_future(Duration::from_millis(350)).await;
  let original_size=(c.window.width(),c.window.height());
  for width in [1000,1440] {c.window.set_default_size(width,800);glib::timeout_future(Duration::from_millis(450)).await;rulers(&c).await?;}
  c.window.set_default_size(original_size.0,original_size.1);glib::timeout_future(Duration::from_millis(450)).await;
  let before=c.deck_snapshot();
  if !i.snapping.is_active(){return Err("Snapping is not enabled by default".into());}
  i.snapping.set_active(false);i.snapping.set_active(true);
  for b in &i.reference_buttons{b.emit_clicked();}i.reference_buttons[4].emit_clicked();wait(&c).await?;
  if c.deck_snapshot()!=before{return Err("Canvas preferences changed document state".into());}
  eprintln!("1.3 fixture rectangles: {:?}",before.slides[0].elements.iter().map(|e|e.rect).collect::<Vec<_>>());
  drag(&c,717.,447.,false,false).await?;
  js(&c,"const e=document.querySelector('.element.selected');if(Math.abs(parseFloat(e.style.left)-720)>0.001||Math.abs(parseFloat(e.style.top)-450)>0.001||document.querySelectorAll('.snap-guides .snap-line').length!==2)throw Error('Real pointer reference snapping failed: '+JSON.stringify({rect:e.style.cssText,guides:document.querySelectorAll('.snap-guides .snap-line').length,options:canvasOptions,others:[...document.querySelectorAll('.element')].map(n=>n.style.cssText)}));return true;").await?;
  if c.deck_snapshot()!=before{return Err("Drag preview wrote history before release".into());}
  js(&c,"for(const line of document.querySelectorAll('.snap-guides .snap-line')){const s=getComputedStyle(line);if(s.strokeWidth!=='3px'||s.strokeDasharray!=='none')throw Error('Snap guide lacks solid thickness contrast');}return true;").await?;
  // Exercise another accent in this app's page only; desktop settings stay untouched.
  js(&c,"window.setEditorAccent('#e66100',[230,97,0]);return true;").await?;rulers(&c).await?;
  js(&c,"if(getComputedStyle(document.querySelector('.snap-line')).stroke!=='rgb(28, 113, 216)'||getComputedStyle(document.querySelector('.snap-halo')).strokeWidth!=='5px')throw Error('Orange accent has no contrasting blue snap/halo');return true;").await?;
  capture(&c,&folder.join("snapping-accent-orange.png")).await?;
  crate::stage::sync_appearance(&c.workspace.borrow().stage.view);glib::timeout_future(Duration::from_millis(180)).await;rulers(&c).await?;
  capture(&c,&folder.join("snapping.png")).await?;
  js(&c,"document.querySelector('.element.selected').dispatchEvent(new PointerEvent('pointerup',{bubbles:true,pointerId:71}));return true;").await?;wait(&c).await?;
  let snapped=c.deck_snapshot();if snapped.slides[0].elements[0].rect!= (Rect{x:720.,y:450.,width:400.,height:160.}){return Err("Snapped rectangle did not commit exactly".into());}
  c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=before{return Err("Drag was not one exact undo".into());}
  c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=snapped{return Err("Drag redo differs".into());}
  i.reference_buttons[0].emit_clicked();wait(&c).await?;drag(&c,797.,447.,false,false).await?;
  js(&c,"if(Math.abs(parseFloat(document.querySelector('.element.selected').style.left)-800)>0.001)throw Error('Top-left reference not used');document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));return true;").await?;wait(&c).await?;
  if c.deck_snapshot()!=snapped{return Err("Escape wrote a cancelled drag".into());}
  eprintln!("1.3 pointer release/history/cancel passed");
  i.objects.set_selected(1);wait(&c).await?;drag(&c,797.,447.,true,true).await?;wait(&c).await?;
  let raw=c.deck_snapshot().slides[0].elements[0].rect;if (raw.x-797.).abs()>0.001||(raw.y-447.).abs()>0.001{return Err("Alt did not bypass snapping".into());}
  js(&c,"window.paperBeforeOffslide=document.querySelector('.slide').getBoundingClientRect().width;return true;").await?;
  rect(&c,Rect{x:-320.,y:1000.,width:400.,height:160.}).await?;
  let outside=c.deck_snapshot();
  js(&c,"const p=document.querySelector('.slide').getBoundingClientRect();if(!Number.isFinite(window.paperBeforeOffslide)||Math.abs(p.width-window.paperBeforeOffslide)>1)throw Error('Off-slide edit changed zoom');return true;").await?;
  js(&c,"document.body.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,button:0}));return true;").await?;i.objects.set_selected(1);wait(&c).await?;
  if c.workspace.borrow().stage.selection.borrow().as_deref()!=Some(outside.slides[0].elements[0].id.as_str()){return Err(format!("Native object list could not select off-slide object: dropdown={}, guard={}, selection={:?}",i.objects.selected(),i.syncing.get(),c.workspace.borrow().stage.selection.borrow()));}
  rulers(&c).await?;capture(&c,&folder.join("pasteboard.png")).await?;
  let saved=lectern::project::create_named(&folder,&outside)?;if lectern::project::load(&saved.location.directory)?.deck!=outside{return Err("Off-slide save/reopen differs".into());}
  let check=std::process::Command::new(std::env::current_exe().map_err(|e|e.to_string())?).arg("--check-project").arg(&saved.location.directory).output().map_err(|e|e.to_string())?;if !check.status.success(){return Err("Fresh-process off-slide validation failed".into());}
  js(&c,"if(!Number.isFinite(window.paperBeforeOffslide)||Math.abs(document.querySelector('.slide').getBoundingClientRect().width-window.paperBeforeOffslide)>1)throw Error('Selecting an off-slide object changed zoom');return true;").await?;
  // Output retains the geometry but clips it at paper, never the editor pasteboard.
  rect(&c,Rect{x:-200.,y:80.,width:400.,height:160.}).await?;
  i.text.grab_focus();i.text.buffer().set_text("LEFT HALF · VISIBLE HALF");i.font.grab_focus();wait(&c).await?;
  i.rich_panel.set_active(true);wait(&c).await?;
  i.objects.set_selected(2);wait(&c).await?;rect(&c,Rect{x:1500.,y:100.,width:240.,height:160.}).await?;
  i.text.grab_focus();i.text.buffer().set_text("OUTSIDE PAPER");i.font.grab_focus();wait(&c).await?;
  let stage=c.workspace.borrow().stage.clone();
  let (sender,receiver)=std::sync::mpsc::channel();stage.verify(move|result|{let _=sender.send(result);});
  let mut verified=false;for _ in 0..100{if let Ok(result)=receiver.try_recv(){result?;verified=true;break;}glib::timeout_future(Duration::from_millis(100)).await;}if !verified{return Err("Native paper crop check timed out".into());}
  js(&c,"document.body.classList.add('capturing');await window.afterPaint();return true;").await?;
  let shot=stage.thumbnail_async().await;js(&c,"document.body.classList.remove('capturing');return true;").await?;
  shot?.save_to_png(folder.join("paper-thumbnail.png")).map_err(|e|e.to_string())?;
  c.export_path(folder.join("canvas.html"),false).await?;c.export_path(folder.join("canvas.pdf"),true).await?;
  let portable=crate::export_ui::Renderer::file(&folder.join("canvas.html")).await?;
  portable.view.call_async_javascript_function_future("const p=document.querySelector('.slide');if(getComputedStyle(p).overflow!=='clip'||document.querySelector('.layout-aids,.resize-handle,.direct-editor')||document.body.classList.contains('canvas-workspace')||parseFloat(p.querySelector('.element').style.left)!==-200)throw Error('Export clipping/geometry/chrome differs');const button=document.createElement('button');button.textContent='Off-slide focus check';p.querySelectorAll('.element')[1].append(button);button.focus();if(p.scrollLeft!==0||p.scrollTop!==0)throw Error('Focus scrolled off-slide content into the output');button.remove();return true;",None,None,None).await.map_err(|e|e.to_string())?;
  if !matches!(&c.deck_snapshot().slides[0].elements[0].content,Content::Text{text,..} if text=="LEFT HALF · VISIBLE HALF"){return Err("Export changed source".into());}
  eprintln!("1.3 CANVAS CHECK PASSED: {}",folder.display());Ok(())
 }.await;match result{Ok(())=>failed.set(false),Err(e)=>eprintln!("1.3 CANVAS CHECK FAILED: {e}")};c.finish_diagnostic();
});}
