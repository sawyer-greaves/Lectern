//! Generated native design-authoring checks; no user library or media is changed.
use crate::{
    presenter_verification::{collect, js},
    project_ui::ProjectWindow,
    v15_verification::wait,
};
use adw::{glib, gtk, prelude::*};
use lectern::model::*;
use std::{cell::Cell, rc::Rc, time::Duration};
fn widgets<T: IsA<gtk::Widget> + glib::object::ObjectType>(d: &adw::Dialog) -> Vec<T> {
    let mut out = vec![];
    collect(d.upcast_ref(), &mut out);
    out
}
async fn delay() {
    glib::timeout_future(Duration::from_millis(350)).await;
}
async fn dialog(c: &ProjectWindow, title: &str) -> Result<adw::Dialog, String> {
    for _ in 0..100 {
        delay().await;
        if let Some(d) = c.window.visible_dialog() {
            let matches = d
                .downcast_ref::<adw::AlertDialog>()
                .is_some_and(|d| d.heading().as_deref() == Some(title))
                || d.title().as_str() == title;
            if matches {
                return Ok(d);
            }
        }
    }
    Err(format!("Missing dialog {title}"))
}

fn button(d: &adw::Dialog, title: &str) -> Result<gtk::Button, String> {
    widgets::<gtk::Button>(d)
        .into_iter()
        .find(|b| b.label().as_deref() == Some(title))
        .ok_or(format!("Missing button {title}"))
}
fn response(d: &adw::Dialog, id: &str) {
    if let Some(alert) = d.downcast_ref::<adw::AlertDialog>() {
        alert.emit_by_name::<()>("response", &[&id]);
        d.close();
    } else {
        button(d, if id == "save" { "Save" } else { "Cancel" })
            .unwrap()
            .emit_clicked();
    }
}

async fn preview(d: &adw::Dialog) -> Result<webkit6::WebView, String> {
    let v = widgets::<webkit6::WebView>(d)
        .into_iter()
        .find(|v| v.widget_name() == "design-preview")
        .ok_or("Preview missing")?;
    for _ in 0..60 {
        if js(&v,"if(document.documentElement.dataset.renderState!=='ready')throw Error('not ready');return true;").await.is_ok(){delay().await;return Ok(v);}
        delay().await;
    }
    Err("Design preview never ready".into())
}
pub fn run(controller: &Rc<ProjectWindow>, failed: Rc<Cell<bool>>) {
    let c = controller.clone();
    glib::spawn_future_local(async move {
        let result:Result<(),String>=async{
 wait(&c).await?;let original=c.deck_snapshot();
 let b=c.workspace.borrow().inspector.palette.clone();b.emit_clicked();let parent=dialog(&c,"Theme").await?;button(&parent,"Edit")?.emit_clicked();let editor=dialog(&c,"Edit theme copy").await?;let v=preview(&editor).await?;
 if !widgets::<gtk::DrawingArea>(&editor).is_empty(){return Err("Redundant theme palette legend remains".into());}
 let e=widgets::<gtk::Entry>(&editor);e[0].set_text("");delay().await;if button(&editor,"Save")?.is_sensitive(){return Err("Empty theme name accepted".into());}e[0].set_text("Native 1.6 theme");e[2].set_text("#nope");delay().await;if button(&editor,"Save")?.is_sensitive(){return Err("Invalid theme color accepted".into());}e[2].set_text("#fff4df");widgets::<gtk::SpinButton>(&editor)[0].set_value(52.0);delay().await;
 js(&v,"if(getComputedStyle(document.querySelector('.slide')).backgroundColor!=='rgb(255, 244, 223)')throw Error('theme preview paper');if(!document.querySelector('.text-element').textContent.includes('Theme preview'))throw Error('representative');return true;").await?;
 wheel(&c,&editor).await?;
 crate::verification::snapshot_after_frame(&c.window,&format!("v16-theme-editor-{}",std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default())).await?;response(&editor,"save");let parent=dialog(&c,"Theme").await?;response(&parent,"apply");wait(&c).await?;let themed=c.deck_snapshot();if themed.slides!=original.slides||themed.theme_id==original.theme_id{return Err("Theme Apply did not preserve objects or apply revision".into());}
 c.window.set_default_size(1050,700);delay().await;let b=c.workspace.borrow().inspector.template.clone();b.emit_clicked();let parent=dialog(&c,"Template & branding").await?;button(&parent,"New")?.emit_clicked();let editor=dialog(&c,"Edit template copy").await?;let v=preview(&editor).await?;widgets::<gtk::Entry>(&editor)[0].set_text("Native 1.6 layout");let choices=widgets::<gtk::DropDown>(&editor);let include=widgets::<gtk::CheckButton>(&editor)[0].clone();for i in 0..7{choices[0].set_selected(i);include.set_active(true);}choices[0].set_selected(1);delay().await;
 // Drive the real canvas drag callback and verify fractional movement at its actual viewport size.
 let canvas=widgets::<gtk::DrawingArea>(&editor).into_iter().find(|w|w.widget_name()=="template-canvas").ok_or("Template canvas missing")?;
 let(width,height)=(canvas.width()as f64,canvas.height()as f64);let scale=((width-48.0)/1280.0).min((height-64.0)/720.0).max(0.01);let(w,h)=(1280.0*scale,720.0*scale);let(left,top)=((width+36.0-w)/2.0,(height-h)/2.0);let controllers=canvas.observe_controllers();let drag=(0..controllers.n_items()).find_map(|i|controllers.item(i).and_then(|o|o.downcast::<gtk::GestureDrag>().ok())).ok_or("Canvas drag missing")?;
 drag.emit_by_name::<()>("drag-begin",&[&(left+0.2*w),&(top+0.08*h)]);drag.emit_by_name::<()>("drag-update",&[&(0.03*w),&(0.04*h)]);drag.emit_by_name::<()>("drag-end",&[&(0.03*w),&(0.04*h)]);delay().await;
 let fields=widgets::<gtk::SpinButton>(&editor);if (fields[0].value()-0.15).abs()>1e-8||(fields[1].value()-0.10).abs()>1e-8{return Err(format!("Canvas drag misaligned: {},{} at {width}x{height}",fields[0].value(),fields[1].value()));}
 js(&v,"const c=document.querySelector('[data-component=Institution]');if(!c||Math.abs(parseFloat(c.style.left)-15)>0.001)throw Error('component preview');if(getComputedStyle(document.querySelector('.slide')).backgroundColor!=='rgb(255, 244, 223)')throw Error('template lost theme');return true;").await?;

 // Resize across the divider: the selected handle must win overlapping hit tests.
 drag.emit_by_name::<()>("drag-begin",&[&(left+0.65*w),&(top+0.15*h)]);drag.emit_by_name::<()>("drag-update",&[&(0.10*w),&(0.04*h)]);drag.emit_by_name::<()>("drag-end",&[&(0.10*w),&(0.04*h)]);delay().await;
 if(fields[2].value()-0.60).abs()>1e-8||(fields[3].value()-0.09).abs()>1e-8{return Err("Selected resize handle lost to an overlapping component".into());}
 js(&v,"const c=document.querySelector('[data-component=Institution]');if(Math.abs(parseFloat(c.style.width)-60)>0.001)throw Error('resize preview');return true;").await?;
 choices[2].set_selected(2);choices[3].set_selected(2);widgets::<gtk::CheckButton>(&editor)[1].set_active(true);let surface=widgets::<gtk::Entry>(&editor).into_iter().find(|e|e.widget_name()=="template-surface-color").ok_or("Surface color control missing")?;surface.set_text("#eeddcc");delay().await;
 js(&v,"const c=document.querySelector('[data-component=Institution]'),s=getComputedStyle(c);if(s.textAlign!=='right'||s.justifyContent!=='flex-end'||s.backgroundColor!=='rgb(238, 221, 204)')throw Error('contextual alignment/surface');return true;").await?;
 crate::verification::snapshot_after_frame(&c.window,&format!("v16-template-editor-{}",std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default())).await?;response(&editor,"save");let parent=dialog(&c,"Template & branding").await?;response(&parent,"apply");wait(&c).await?;let designed=c.deck_snapshot();if designed.slides!=original.slides{return Err("Template Apply moved objects".into());}let layout=lectern::customization::layout(&designed).ok_or("Custom layout not applied")?;if layout.placements.as_ref().unwrap().len()!=7{return Err("Component library lost selections".into());}
 c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=themed{return Err("Template undo was not exact".into());}c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=designed{return Err("Template redo was not exact".into());}
 let saved=lectern::design_library::load(&lectern::design_library::path())?;if !saved.palettes.iter().any(|p|p.id==designed.theme_id)||!saved.templates.iter().any(|p|p.id==designed.template.id){return Err("Authored designs not remembered".into());}
 // Cancel a new draft and the parent settings; neither may change document or library.
 let b=c.workspace.borrow().inspector.template.clone();b.emit_clicked();let parent=dialog(&c,"Template & branding").await?;button(&parent,"New")?.emit_clicked();let editor=dialog(&c,"Edit template copy").await?;preview(&editor).await?;response(&editor,"cancel");let parent=dialog(&c,"Template & branding").await?;response(&parent,"cancel");wait(&c).await?;if c.deck_snapshot()!=designed||lectern::design_library::load(&lectern::design_library::path())?!=saved{return Err("Cancel wrote document/library".into());}
 let root=crate::verification::directory().map_err(|e|e.to_string())?.join(format!(".cache/v16-native-{}",new_id()));std::fs::create_dir(&root).map_err(|e|e.to_string())?;lectern::project::save(&root,&designed,None)?;if lectern::project::load(&root)?.deck!=designed{return Err("Authored project reopen differs".into());}c.export_path(root.join("design.html"),false).await?;c.export_path(root.join("design.pdf"),true).await?;eprintln!("1.6 DESIGN FIXTURE: {}",root.display());
 let b=c.workspace.borrow().inspector.palette.clone();b.emit_clicked();let parent=dialog(&c,"Theme").await?;button(&parent,"Delete from library")?.emit_clicked();let confirm=dialog(&c,"Delete from personal library?").await?;response(&confirm,"cancel");delay().await;if lectern::design_library::load(&lectern::design_library::path())?!=saved{return Err("Canceled deletion wrote library".into());}
 let parent=dialog(&c,"Theme").await?;button(&parent,"Delete from library")?.emit_clicked();let confirm=dialog(&c,"Delete from personal library?").await?;response(&confirm,"delete");delay().await;let parent=dialog(&c,"Theme").await?;response(&parent,"cancel");wait(&c).await?;
 if c.deck_snapshot()!=designed||lectern::design_library::load(&lectern::design_library::path())?.palettes.iter().any(|p|p.id==designed.theme_id){return Err("Library deletion modified deck or retained personal entry".into());}
 let b=c.workspace.borrow().inspector.palette.clone();b.emit_clicked();let parent=dialog(&c,"Theme").await?;response(&parent,"apply");wait(&c).await?;if lectern::design_library::load(&lectern::design_library::path())?!=saved{return Err("Embedded design could not be remembered again".into());}
 let b=c.workspace.borrow().inspector.palette.clone();b.emit_clicked();let parent=dialog(&c,"Theme").await?;widgets::<gtk::DropDown>(&parent)[0].set_selected(0);if button(&parent,"Delete from library")?.is_sensitive(){return Err("Bundled design allowed deletion".into());}response(&parent,"cancel");wait(&c).await?;fidelity(&c).await?;Ok(())
 }.await;
        match result {
            Ok(()) => {
                failed.set(false);
                eprintln!("1.6 DESIGN CHECK PASSED");
            }
            Err(e) => eprintln!("1.6 DESIGN CHECK FAILED: {e}"),
        }
        for _ in 0..4 {
            if let Some(d) = c.window.visible_dialog() {
                d.force_close();
                delay().await;
            } else {
                break;
            }
        }
        c.finish_diagnostic();
    });
}

async fn input(
    c: &ProjectWindow,
    widget: &impl IsA<gtk::Widget>,
    action: &str,
) -> Result<(), String> {
    let r = widget
        .compute_bounds(&c.window)
        .ok_or("Input target bounds missing")?;
    eprintln!(
        "Native input {action}: target {r:?}, main {}x{}",
        c.window.width(),
        c.window.height()
    );
    if r.y() < 0.0 || r.y() + r.height() > c.window.height() as f32 {
        return Err("Input target not visible inside the Lectern window".into());
    }
    let args = [
        std::process::id().to_string(),
        action.into(),
        format!("{:.0}", r.x() + r.width() / 2.0),
        format!("{:.0}", r.y() + r.height() / 2.0),
        c.window.width().to_string(),
        c.window.height().to_string(),
        c.window.title().unwrap_or_default().into(),
    ];
    let output = adw::gio::spawn_blocking(move || {
        std::process::Command::new("python3")
            .arg("dev/test-editor-input.py")
            .args(args)
            .output()
    })
    .await
    .map_err(|_| "Input check stopped")?
    .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    delay().await;
    Ok(())
}
async fn wheel(c: &ProjectWindow, d: &adw::Dialog) -> Result<(), String> {
    let spin = widgets::<gtk::SpinButton>(d)[0].clone();
    let scroll = spin
        .ancestor(gtk::ScrolledWindow::static_type())
        .and_then(|w| w.downcast::<gtk::ScrolledWindow>().ok())
        .ok_or("Field scroller missing")?;
    spin.grab_focus();
    delay().await;
    let a = scroll.vadjustment();
    eprintln!(
        "Wheel fixture: scroll {} upper {} page {}, spin {:?}",
        a.value(),
        a.upper(),
        a.page_size(),
        spin.compute_bounds(&c.window)
    );
    if let Some(root) = spin.root() {
        root.set_focus(None::<&gtk::Widget>);
    }
    delay().await;
    for _ in 0..2 {
        let r = spin
            .compute_bounds(&c.window)
            .ok_or("Spin bounds missing")?;
        let a = scroll.vadjustment();
        a.set_value(a.value() + r.y() as f64 - 300.0);
        delay().await;
    }
    let value = spin.value();
    let pos = scroll.vadjustment().value();
    input(c, &spin, "wheel").await?;
    if spin.value() != value || scroll.vadjustment().value() <= pos {
        return Err("Unfocused wheel changed numeric value or failed to scroll the editor".into());
    }
    spin.grab_focus();
    delay().await;
    input(c, &spin, "wheel").await?;
    if spin.value() >= value {
        return Err("Focused numeric wheel did not edit value".into());
    }
    let status = widgets::<gtk::Label>(d)
        .into_iter()
        .find(|w| w.widget_name() == "design-status")
        .ok_or("Blank status area missing")?;
    input(c, &status, "click").await?;
    let controllers = spin.observe_controllers();
    for i in 0..controllers.n_items() {
        if let Some(scroll) = controllers
            .item(i)
            .and_then(|o| o.downcast::<gtk::EventControllerScroll>().ok())
        {
            if scroll.propagation_phase() != gtk::PropagationPhase::None {
                return Err("Blank click did not disable numeric wheel editing".into());
            }
        }
    }
    spin.set_value(value);
    delay().await;
    Ok(())
}

async fn chrome(c: &ProjectWindow) -> Result<serde_json::Value, String> {
    use webkit6::prelude::*;
    let view = c.workspace.borrow().stage.view.clone();
    let value=view.call_async_javascript_function_future(r#"
 const paper=document.querySelector('.slide').getBoundingClientRect(),scale=paper.width/1280;
 const pairs=[['Institution','.wordmark>:last-child'],['Section indicator','.slide-header>.section'],['Department','.slide-footer>.department'],['Slide number','.slide-footer>:last-child']];
 const out={};for(const[k,old]of pairs){const e=document.querySelector('[data-component="'+k+'"]>span')||document.querySelector(old);if(!e||!e.textContent)continue;const range=document.createRange();range.selectNodeContents(e);const r=range.getBoundingClientRect(),s=getComputedStyle(e);out[k]={x:(r.left-paper.left)/scale,y:(r.top-paper.top)/scale,color:s.color,font:s.fontSize,weight:s.fontWeight,spacing:s.letterSpacing};}
 out.roadmap=[...document.querySelectorAll('.roadmap-section')].map(e=>{const s=getComputedStyle(e),r=e.getBoundingClientRect();return {color:s.color,border:s.borderTopColor,background:s.backgroundColor,font:s.fontSize,weight:s.fontWeight,height:r.height/scale,y:(r.top-paper.top)/scale};});
 return JSON.stringify(out);
 "#,None,None,None).await.map_err(|e|e.to_string())?;
    serde_json::from_str(&value.to_str()).map_err(|e| e.to_string())
}
fn compare_chrome(a: &serde_json::Value, b: &serde_json::Value, path: &str) -> Result<(), String> {
    match (a, b) {
        (serde_json::Value::Number(a), serde_json::Value::Number(b)) => {
            if (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() > 0.8 {
                return Err(format!("Copy geometry changed {path}: {a} -> {b}"));
            }
        }
        (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
            if a.len() != b.len() {
                return Err(format!("Copy fields changed {path}"));
            }
            for (k, v) in a {
                compare_chrome(
                    v,
                    b.get(k).ok_or("Copied chrome missing field")?,
                    &format!("{path}/{k}"),
                )?;
            }
        }
        (serde_json::Value::Array(a), serde_json::Value::Array(b)) => {
            if a.len() != b.len() {
                return Err("Roadmap count changed".into());
            }
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                compare_chrome(a, b, &format!("{path}/{i}"))?;
            }
        }
        _ => {
            if a != b {
                return Err(format!("Copy styling changed {path}: {a} -> {b}"));
            }
        }
    }
    Ok(())
}
async fn fidelity(c: &ProjectWindow) -> Result<(), String> {
    let button_theme = c.workspace.borrow().inspector.palette.clone();
    button_theme.emit_clicked();
    let d = dialog(c, "Theme").await?;
    widgets::<gtk::DropDown>(&d)[0].set_selected(0);
    response(&d, "apply");
    wait(c).await?;
    for name in ["Academic", "Adwaita Clean Layout"] {
        let button_template = c.workspace.borrow().inspector.template.clone();
        button_template.emit_clicked();
        let d = dialog(c, "Template & branding").await?;
        let choice = widgets::<gtk::DropDown>(&d)[0].clone();
        let model = choice.model().ok_or("Template choices missing")?;
        let i = (0..model.n_items())
            .find(|i| {
                model
                    .item(*i)
                    .and_then(|o| o.downcast::<gtk::StringObject>().ok())
                    .is_some_and(|s| s.string() == name)
            })
            .ok_or("Copy source missing")?;
        choice.set_selected(i);
        response(&d, "apply");
        wait(c).await?;
        let before = c.deck_snapshot();
        let source = chrome(c).await?;
        let button_template = c.workspace.borrow().inspector.template.clone();
        button_template.emit_clicked();
        let d = dialog(c, "Template & branding").await?;
        button(&d, "Edit")?.emit_clicked();
        let editor = dialog(c, "Edit template copy").await?;
        preview(&editor).await?;
        delay().await;
        let properties = widgets::<gtk::Box>(&editor)
            .into_iter()
            .find(|w| w.widget_name() == "component-properties")
            .ok_or("Context properties missing")?;
        if properties.is_visible() {
            return Err("Component properties shown without a selection".into());
        }
        response(&editor, "save");
        let d = dialog(c, "Template & branding").await?;
        let list = widgets::<gtk::DropDown>(&d)[0].model().unwrap();
        for i in 0..list.n_items() {
            let name = list
                .item(i)
                .unwrap()
                .downcast::<gtk::StringObject>()
                .unwrap()
                .string();
            if name.contains("template-") || name.contains("theme-") {
                return Err("Selector exposed internal design ID".into());
            }
        }
        response(&d, "apply");
        wait(c).await?;
        let copied = chrome(c).await?;
        compare_chrome(&source, &copied, name)?;
        if c.deck_snapshot().slides != before.slides {
            return Err("Copy moved authored content".into());
        }
        crate::verification::snapshot_after_frame(
            &c.window,
            &format!(
                "v16-copy-{}-{}",
                name.replace(' ', "-"),
                std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default()
            ),
        )
        .await?;
        eprintln!("1.6 COPY FIDELITY PASSED: {name}");
    }
    Ok(())
}
