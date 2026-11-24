//! Disposable native checks for 1.1; never touches the installed stable app.
use std::{cell::Cell, rc::Rc, time::Duration};
use adw::{glib, prelude::*};
use webkit6::prelude::*;
use crate::project_ui::ProjectWindow;
async fn wait(c: &ProjectWindow) -> Result<(), String> {
    for _ in 0..800 {
        glib::timeout_future(Duration::from_millis(50)).await;
        let w = c.workspace.borrow();
        if !c.is_busy() && !c.figures_busy() && w.prepared.get() && w.stage.is_ready() { drop(w); glib::timeout_future(Duration::from_millis(180)).await; return Ok(()); }
    }
    Err("1.1 diagnostic did not settle".into())
}
async fn js(c: &ProjectWindow, code: &str) -> Result<(), String> {
    let view = c.workspace.borrow().stage.view.clone();
    view.call_async_javascript_function_future(code, None, None, None).await.map_err(|e|e.to_string())?;
    Ok(())
}
pub fn run(controller: &Rc<ProjectWindow>, failed: Rc<Cell<bool>>) {
    let c = controller.clone();
    glib::spawn_future_local(async move {
        let result: Result<(), String> = async {
            wait(&c).await?;
            if std::env::var_os("LECTERN_VERIFY_1_1_SCREENSHOTS").is_some(){return screenshots(&c).await;}
            if std::env::var_os("LECTERN_VERIFY_1_1_MEDIA").is_some(){return media(&c).await;}
            if std::env::var_os("LECTERN_VERIFY_1_1_CONTROLS").is_some(){return controls(&c).await;}
            let baseline = c.deck_snapshot();
            for (name, scheme) in [("light", adw::ColorScheme::ForceLight), ("dark", adw::ColorScheme::ForceDark)] {
                adw::StyleManager::default().set_color_scheme(scheme);
                for (width, pane) in [(1280, 744), (1100, 540), (1440, 820)] {
                    c.window.set_default_size(width, 800);
                    c.workspace.borrow().inner.set_position(pane);
                    glib::timeout_future(Duration::from_millis(500)).await;
                    js(&c, "window.probeObject=document.querySelector('.element');window.probeObject.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,button:0,pointerId:71,clientX:200,clientY:200}));return true;").await?;
                    // Visit diagonal and reverse paths over multiple real WebKit frames.
                    for (step, (x,y)) in [(40,20),(80,40),(120,60),(80,40),(40,20),(0,0)].into_iter().enumerate() {
                        js(&c, &format!("window.probeObject.dispatchEvent(new PointerEvent('pointermove',{{bubbles:true,pointerId:71,clientX:{},clientY:{}}}));await window.afterPaint();return true;",200+x,200+y)).await?;
                        crate::verification::snapshot_after_frame(&c.window, &format!("v11-drag-{name}-{width}-{step}")).await?;
                    }
                    js(&c, "window.probeObject.dispatchEvent(new PointerEvent('pointercancel',{bubbles:true,pointerId:71}));return true;").await?;
                    wait(&c).await?;
                    if c.deck_snapshot()!=baseline { return Err("Canceled drag changed deck".into()); }
                    eprintln!("1.1 DRAG PROBE: {name}, window {width}, pane {pane}, six frames, cancellation exact");
                }
            }
            eprintln!("1.1 PROBE PASSED (synthetic pointer paths in native WebKit; inspect captures for ghosting)");
            Ok(())
        }.await;
        match result { Ok(()) => failed.set(false), Err(e) => eprintln!("1.1 CHECK FAILED: {e}") }
        c.finish_diagnostic();
    });
}

fn collect<T: IsA<adw::gtk::Widget> + glib::object::ObjectType>(widget: &adw::gtk::Widget, output: &mut Vec<T>) {
    if let Ok(found)=widget.clone().downcast::<T>() {output.push(found);}
    let mut child=widget.first_child();
    while let Some(w)=child {collect(&w,output);child=w.next_sibling();}
}
async fn history(c:&ProjectWindow, action:&str)->Result<(),String>{
    c.window.lookup_action(action).ok_or("Missing history action")?.activate(None);wait(c).await
}
async fn theme(c:&ProjectWindow,index:u32)->Result<(),String>{
    c.workspace.borrow().inspector.palette.emit_clicked();
    for _ in 0..100 {
        glib::timeout_future(Duration::from_millis(50)).await;
        if let Some(dialog)=c.window.visible_dialog().and_then(|d|d.downcast::<adw::AlertDialog>().ok()) {
            let mut choices=vec![];collect::<adw::gtk::DropDown>(&dialog.extra_child().ok_or("Missing theme fields")?,&mut choices);
            choices.first().ok_or("Missing theme choice")?.set_selected(index);
            dialog.emit_by_name::<()>("response", &[&"apply"]);dialog.close();return wait(c).await;
        }
    }Err("Theme dialog did not open".into())
}
async fn hover(window:&adw::gtk::Window,x:i32,y:i32)->Result<(),String>{
    let args=[std::process::id().to_string(),"hover".into(),x.to_string(),y.to_string(),window.width().to_string(),window.height().to_string(),window.title().unwrap_or_default().to_string()];
    let result=adw::gio::spawn_blocking(move||std::process::Command::new("python3").arg("dev/test-editor-input.py").args(args).output()).await.map_err(|_|"Pointer helper panicked".to_string())?.map_err(|e|e.to_string())?;
    if !result.status.success(){return Err(String::from_utf8_lossy(&result.stderr).into());}
    glib::timeout_future(Duration::from_millis(150)).await;Ok(())
}
async fn controls(c:&Rc<ProjectWindow>)->Result<(),String>{
    use lectern::model::Content;
    c.window.set_default_size(1440,900);c.workspace.borrow().inner.set_position(820);
    let inspector=c.workspace.borrow().inspector.clone();
    inspector.add.emit_clicked();wait(c).await?;
    inspector.text_preset.set_selected(3);wait(c).await?;
    let inherited=c.deck_snapshot();
    if inspector.paint.source.selected()!=13 {return Err("Text-style inheritance is not explicit in picker".into());}
    // Select the very same role: it must become an override even if pixels match.
    inspector.paint.source.set_selected(2);wait(c).await?;
    let explicit=c.deck_snapshot();
    if !matches!(&explicit.slides[0].elements.last().unwrap().content,Content::Text{style,..} if style.color=="role:ink"&&style.preset_overrides.color&&!style.preset_overrides.font_size&&!style.preset_overrides.font_family){return Err("Explicit role did not override only preset color".into());}
    history(c,"undo").await?;if c.deck_snapshot()!=inherited{return Err("Color override undo not exact".into());}
    history(c,"redo").await?;if c.deck_snapshot()!=explicit{return Err("Color override redo not exact".into());}
    inspector.font.set_value(30.0);wait(c).await?;
    inspector.paint.source.set_selected(4);wait(c).await?; // Accent
    let role_bound=c.deck_snapshot();
    let resolved=lectern::customization::color(&role_bound,"accent").to_string();
    // Set a custom color equal to that role. The binding must remain fixed.
    inspector.paint.source.set_selected(0);wait(c).await?;
    let fixed=c.deck_snapshot();
    if !matches!(&fixed.slides[0].elements.last().unwrap().content,Content::Text{style,..} if style.color==resolved&&style.preset_overrides.color){return Err("Custom color guessed a matching role".into());}
    theme(c,1).await?;
    let dark=c.deck_snapshot();
    if dark.slides!=fixed.slides || inspector.color.text()!=resolved {return Err("Theme switch altered fixed color or objects".into());}
    history(c,"undo").await?;if c.deck_snapshot()!=fixed{return Err("Theme undo not exact".into());}
    history(c,"undo").await?;if c.deck_snapshot()!=role_bound{return Err("Custom detachment undo not exact".into());}
    theme(c,1).await?;
    js(c,"const e=document.querySelector('.element.selected .text-element');if(getComputedStyle(e).color!=='rgb(139, 213, 189)')throw Error('Role did not resolve in actual stage');return true;").await?;
    inspector.paint.inherit.emit_clicked();wait(c).await?;
    if !matches!(&c.deck_snapshot().slides[0].elements.last().unwrap().content,Content::Text{style,..} if !style.preset_overrides.color&&style.preset_overrides.font_size&&style.font_size==30.0){return Err("Reset color did not restore inheritance while preserving font override".into());}
    // Restoring inheritance must also recover an invalid uncommitted color draft.
    inspector.paint.source.set_selected(4);wait(c).await?;
    inspector.color.set_text("not-a-color");inspector.paint.inherit.emit_clicked();wait(c).await?;
    if inspector.pending.get() || !inspector.error.text().is_empty() || !inspector.paint.inherited.get(){return Err("Color inheritance did not recover an invalid draft".into());}
    let before_reference=c.deck_snapshot();
    let mut previous_width=0.0;
    for pane in [740,600] {
        c.workspace.borrow().inner.set_position(pane);glib::timeout_future(Duration::from_millis(300)).await;
        let first=inspector.reference_buttons[0].compute_bounds(&inspector.root).ok_or("Reference button missing")?;
        let last=inspector.reference_buttons[2].compute_bounds(&inspector.root).ok_or("Reference button missing")?;
        let mut boxes=vec![];collect::<adw::gtk::Box>(inspector.root.upcast_ref(),&mut boxes);
        let outline=boxes.iter().find(|b|b.has_css_class("reference-outline")).and_then(|b|b.compute_bounds(&inspector.root)).ok_or("Reference outline missing")?;
        let bottom=inspector.reference_buttons[8].compute_bounds(&inspector.root).ok_or("Reference bottom point missing")?;
        if (outline.x()-first.x()-first.width()/2.0).abs()>2.0 || (outline.y()-first.y()-first.height()/2.0).abs()>2.0 || (outline.x()+outline.width()-last.x()-last.width()/2.0).abs()>2.0 || (outline.y()+outline.height()-bottom.y()-bottom.height()/2.0).abs()>2.0 {return Err("Responsive reference outline is not aligned to its corner points".into());}
        let width=last.x()-first.x();
        if width<=previous_width{return Err("Reference selector did not expand with inspector".into());}previous_width=width;
        for (i,button) in inspector.reference_buttons.iter().enumerate(){button.grab_focus();button.emit_clicked();if inspector.reference.get().index()!=i||c.deck_snapshot()!=before_reference{return Err("Reference point changed geometry/history".into());}}
        js(c,"const p=document.querySelector('.slide').getBoundingClientRect();if(Math.abs((p.left-28)-(innerWidth-p.right))>1||Math.abs(p.width/p.height-16/9)>1e-5)throw Error('Unbalanced stage or changed aspect');return true;").await?;
    }
    history(c,"undo").await?; // Only the color inheritance reset is undone, no reference history.
    c.workspace.borrow().inner.set_position(820);glib::timeout_future(Duration::from_millis(300)).await;
    let mut parent=inspector.root.parent();
    while let Some(w)=parent {if let Ok(scroll)=w.clone().downcast::<adw::gtk::ScrolledWindow>() {
        let bounds=inspector.paint.root.compute_bounds(&inspector.root).ok_or("Color control allocation missing")?;
        scroll.vadjustment().set_value((bounds.y() as f64-260.0).max(0.0));break;
    }parent=w.parent();}
    for(name,scheme)in[("light",adw::ColorScheme::ForceLight),("dark",adw::ColorScheme::ForceDark)] {
        adw::StyleManager::default().set_color_scheme(scheme);glib::timeout_future(Duration::from_millis(400)).await;
        crate::verification::snapshot_after_frame(&c.window,&format!("v11-colors-{name}")).await?;
    }
    let before_equation=c.deck_snapshot();
    if !matches!(&before_equation.slides[0].elements.last().unwrap().content,Content::Text{style,..} if style.preset_overrides.color){return Err("Reference polluted undo history".into());}
    inspector.add_equation.emit_clicked();wait(c).await?;
    inspector.paint.source.set_selected(4);wait(c).await?;
    let equation=c.deck_snapshot();
    if !matches!(&equation.slides[0].elements.last().unwrap().content,Content::Math{style,..} if style.color=="role:accent"){return Err("Equation foreground role not saved".into());}
    let folder=crate::verification::directory().map_err(|e|e.to_string())?.join(format!(".cache/v11-controls-{}",lectern::model::new_id()));
    std::fs::create_dir(&folder).map_err(|e|e.to_string())?;
    let project=lectern::project::create_named(&folder,&equation)?;
    if lectern::project::load(&project.location.directory)?.deck!=equation{return Err("Color save/reopen mismatch".into());}
    c.export_path(folder.join("colors.html"),false).await?;c.export_path(folder.join("colors.pdf"),true).await?;
    eprintln!("1.1 COLOR/REFERENCE CHECK PASSED: {}",folder.display());
    Ok(())
}
async fn view_js(view:&webkit6::WebView,code:&str)->Result<(),String>{
    view.call_async_javascript_function_future(code,None,None,None).await.map_err(|e|e.to_string())?;Ok(())
}
async fn hover_checks(view:&webkit6::WebView,window:&adw::gtk::Window,selector:&str)->Result<(),String>{
    eprintln!("1.1 MEDIA checking {} {selector}",window.title().unwrap_or_default());
    window.present();view.grab_focus();glib::timeout_future(Duration::from_millis(200)).await;
    let query=serde_json::to_string(selector).unwrap();
    let physical=std::env::var_os("LECTERN_VERIFY_1_1_POINTER").is_some();
    if physical {
        hover(window,20,20).await?;
        view_js(view,&format!("document.activeElement?.blur();const b=document.querySelector({query});if(getComputedStyle(b).opacity!=='0')throw Error('Action visible without hover');return true;")).await?;
        let point=view.call_async_javascript_function_future(&format!("const b=document.querySelector({query}).getBoundingClientRect();return JSON.stringify([b.left+b.width/2,b.top+b.height/2]);"),None,None,None).await.map_err(|e|e.to_string())?;
        let point:Vec<f64>=serde_json::from_str(&point.to_str()).map_err(|e|e.to_string())?;
        let bounds=view.compute_bounds(window).ok_or("Media view not allocated")?;
        hover(window,(bounds.x() as f64+point[0]) as i32,(bounds.y() as f64+point[1]) as i32).await?;
        view_js(view,&format!("const b=document.querySelector({query});if(getComputedStyle(b).opacity!=='1'||getComputedStyle(b).pointerEvents==='none')throw Error('Hover did not reveal action');return true;")).await?;
        hover(window,20,20).await?;
    }
    view_js(view,&format!("const b=document.querySelector({query});b.blur();if(!b.closest('.element').matches(':hover')&&getComputedStyle(b).opacity!=='0')throw Error('Action visible without hover/focus');b.focus();if(document.activeElement!==b||getComputedStyle(b).opacity!=='1')throw Error('Keyboard focus did not reveal action: '+JSON.stringify({{focus:document.hasFocus(),active:document.activeElement?.outerHTML,opacity:getComputedStyle(b).opacity,display:getComputedStyle(b).display,within:b.closest('.element').matches(':focus-within')}}));b.blur();if(!b.closest('.element').matches(':hover')&&getComputedStyle(b).opacity!=='0')throw Error('Action stayed visible after focus');return true;")).await?;
    Ok(())
}
async fn media(c:&Rc<ProjectWindow>)->Result<(),String>{
    use lectern::model::*;
    let root=crate::verification::directory().map_err(|e|e.to_string())?;
    let folder=root.join(format!(".cache/v11-media-{}",new_id()));std::fs::create_dir(&folder).map_err(|e|e.to_string())?;
    let mut deck=Deck::blank();deck.title="Research in motion".into();
    let video=lectern::video::asset_for_path(&root.join("tests/fixtures/video.webm"),None)?;
    let html=lectern::interactive::asset_for_path(&root.join("examples/interactive/curve.html"),None)?;
    let poster=lectern::figures::asset_for_path(&root.join("examples/interactive/curve.svg"),None)?;
    deck.slides[0].elements=vec![
        Element{id:new_id(),rect:Rect{x:80.0,y:60.0,width:1120.0,height:80.0},content:Content::Text{text:"Research in motion".into(),style:TextStyle{font_size:48.0,color:"role:ink".into(),..Default::default()}}},
        Element{id:new_id(),rect:Rect{x:80.0,y:180.0,width:500.0,height:300.0},content:Content::Video{asset_id:video.id.clone(),playback:Default::default()}},
        Element{id:new_id(),rect:Rect{x:700.0,y:180.0,width:500.0,height:300.0},content:Content::InteractiveHtml{asset_id:html.id.clone(),poster_asset_id:poster.id.clone()}},
        Element{id:new_id(),rect:Rect{x:80.0,y:540.0,width:1120.0,height:100.0},content:Content::Text{text:"Linked video and interactive figures\nHover to reveal actions · focus with Tab · click to start".into(),style:TextStyle{font_size:24.0,color:"role:muted".into(),..Default::default()}}},
    ];deck.assets=vec![video,html,poster];
    let project=lectern::project::create_named(&folder,&deck)?;c.open_path(project.location.directory);wait(c).await?;
    c.window.set_default_size(1440,900);c.workspace.borrow().inner.set_position(960);glib::timeout_future(Duration::from_millis(500)).await;
    let view=c.workspace.borrow().stage.view.clone();
    hover_checks(&view,c.window.upcast_ref(),".preview-video").await?;
    hover_checks(&view,c.window.upcast_ref(),".interact-html").await?;
    // No imported code or video starts just because an object is hovered/focused.
    view_js(&view,"if(document.querySelector('iframe,video'))throw Error('Hover activated media');return true;").await?;
    view_js(&view,"const e=document.querySelector('.video-element').closest('.element');e.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,button:0,pointerId:81}));e.dispatchEvent(new PointerEvent('pointerup',{bubbles:true,pointerId:81}));return true;").await?;wait(c).await?;
    let inspector=c.workspace.borrow().inspector.clone();
    inspector.rect[2].set_text("480");inspector.preview_video.emit_clicked();
    for _ in 0..100 {if c.workspace.borrow().stage.previewing.get(){break;}glib::timeout_future(Duration::from_millis(50)).await;}
    if !c.workspace.borrow().stage.previewing.get(){return Err("Inspector Preview did not start after valid draft commit".into());}
    view_js(&view,"window.closeMediaPreview();return true;").await?;wait(c).await?;
    let edited=c.deck_snapshot();
    if edited.slides[0].elements[1].rect.width!=480.0{return Err("Inspector Preview discarded valid geometry draft".into());}
    c.export_path(folder.join("media.html"),false).await?;c.export_path(folder.join("media.pdf"),true).await?;
    let snapshot=lectern::export::Snapshot::freeze(&deck,None)?;
    let pdf=crate::export_ui::Renderer::load(&snapshot.html(true)?).await?;
    view_js(&pdf.view,"for(const b of document.querySelectorAll('.play-media,.interact-html'))if(getComputedStyle(b).display!=='none')throw Error('PDF has media actions');if(document.querySelector('iframe,video'))throw Error('PDF activated media');return true;").await?;
    let renderer=crate::export_ui::Renderer::file(&folder.join("media.html")).await?;
    let window=adw::gtk::Window::builder().title("Lectern HTML hover check").default_width(1280).default_height(720).child(&renderer.view).build();window.present();glib::timeout_future(Duration::from_millis(400)).await;
    let checked=async {hover_checks(&renderer.view,&window,".play-media").await?;hover_checks(&renderer.view,&window,".interact-html").await}.await;window.destroy();checked?;
    let start=crate::presenter_ui::Start{monitor:None,console_monitor:None,index:0};
    let session=crate::presenter_ui::Session::prepare(&c.window,deck.clone(),snapshot,start).await?;
    c.presentation.replace(Some(session.clone()));let talk=session.clone();glib::spawn_future_local(async move {let _=talk.run().await;});glib::timeout_future(Duration::from_millis(500)).await;
    let checked=async {hover_checks(session.audience_view(),&session.audience,".play-media").await?;hover_checks(session.audience_view(),&session.audience,".interact-html").await}.await;session.end();c.presentation.borrow_mut().take();checked?;wait(c).await?;
    for(name,scheme)in[("light",adw::ColorScheme::ForceLight),("dark",adw::ColorScheme::ForceDark)]{
        adw::StyleManager::default().set_color_scheme(scheme);c.window.present();glib::timeout_future(Duration::from_millis(400)).await;
        if std::env::var_os("LECTERN_VERIFY_1_1_POINTER").is_some(){hover(c.window.upcast_ref(),20,20).await?;}
        crate::verification::snapshot_after_frame(&c.window,&format!("v11-media-{name}")).await?;
    }
    eprintln!("1.1 MEDIA CHECK PASSED: native focus/hiding in editor, audience, reopened HTML, PDF; physical hover requires manual acceptance; {}",folder.display());Ok(())
}

async fn capture_ready(c:&Rc<ProjectWindow>,name:&str)->Result<(),String>{
    let w=c.workspace.borrow().clone();
    c.window.present();c.window.queue_allocate();w.inspector.root.queue_allocate();
    glib::timeout_future(Duration::from_millis(400)).await;
    w.stage.view.queue_draw();w.inspector.root.queue_draw();c.window.queue_draw();
    glib::timeout_future(Duration::from_millis(400)).await;
    let args=[std::process::id().to_string(),"screenshot".into(),"0".into(),"0".into(),c.window.width().to_string(),c.window.height().to_string(),c.window.title().unwrap_or_default().to_string(),format!(".cache/screenshots/{name}-window.png")];
    let result=adw::gio::spawn_blocking(move||std::process::Command::new("python3").arg("dev/test-editor-input.py").args(args).output()).await.map_err(|_|"App capture helper panicked".to_string())?.map_err(|e|e.to_string())?;
    if !result.status.success(){return Err(String::from_utf8_lossy(&result.stderr).into());}
    Ok(())
}
async fn screenshots(c:&Rc<ProjectWindow>)->Result<(),String>{
    c.window.set_default_size(1440,900);c.workspace.borrow().inner.set_position(820);
    glib::timeout_future(Duration::from_millis(500)).await;
    let deck=c.deck_snapshot();
    let id=deck.slides[0].elements.iter().find(|e|matches!(&e.content,lectern::model::Content::Text{style,..} if style.font_size>40.0)).ok_or("Sample heading missing")?.id.clone();
    js(c,&format!("const e=document.querySelector('[data-id=\"{id}\"]');e.dispatchEvent(new PointerEvent('pointerdown',{{bubbles:true,button:0,pointerId:91}}));e.dispatchEvent(new PointerEvent('pointerup',{{bubbles:true,pointerId:91}}));return true;")).await?;wait(c).await?;
    let inspector=c.workspace.borrow().inspector.clone();
    for(name,scheme)in[("light",adw::ColorScheme::ForceLight),("dark",adw::ColorScheme::ForceDark)] {
        if std::env::var("LECTERN_VERIFY_1_1_SCREENSHOT_APPEARANCE").is_ok_and(|v|v!=name){continue;}
        adw::StyleManager::default().set_color_scheme(scheme);
        // Load the same authored slide under each appearance before capture.
        // Some WebKit snapshots retain incomplete layers across a scheme change.
        c.workspace.borrow().stage.reload();wait(c).await?;
        glib::timeout_future(Duration::from_millis(400)).await;
        js(c,&format!("if(document.documentElement.dataset.editorAppearance!=='{name}')throw Error('Editor appearance did not settle');return true;")).await?;
        let mut parent=inspector.root.parent();
        while let Some(w)=parent {if let Ok(scroll)=w.clone().downcast::<adw::gtk::ScrolledWindow>() {
            scroll.vadjustment().set_value(0.0);break;
        }parent=w.parent();}
        glib::timeout_future(Duration::from_millis(200)).await;
        capture_ready(c,&format!("v11-editor-{name}")).await?;
        let mut parent=inspector.root.parent();
        while let Some(w)=parent {if let Ok(scroll)=w.clone().downcast::<adw::gtk::ScrolledWindow>() {
            let bounds=inspector.paint.root.compute_bounds(&inspector.root).ok_or("Color control bounds missing")?;
            scroll.vadjustment().set_value((bounds.y() as f64-300.0).max(0.0));break;
        }parent=w.parent();}
        glib::timeout_future(Duration::from_millis(200)).await;
        capture_ready(c,&format!("v11-picker-{name}")).await?;
    }
    if c.deck_snapshot()!=deck{return Err("Screenshot selection changed deck".into());}
    eprintln!("1.1 SCREENSHOTS CHECK PASSED: disposable unsaved sample, app-only, no project paths");Ok(())
}
