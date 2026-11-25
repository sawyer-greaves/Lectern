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
    let save = button(d, "Save")?;
    if !save.has_css_class("raised") || save.has_css_class("suggested-action") {
        return Err("Save is not neutral raised".into());
    }
    let owner = save
        .ancestor(adw::ToolbarView::static_type())
        .ok_or("Inspector header missing")?;
    if !owner.has_css_class("inspector-pane") {
        return Err("Save not in inspector header".into());
    }
    let v = widgets::<webkit6::WebView>(d)
        .into_iter()
        .find(|v| v.widget_name() == "design-preview")
        .ok_or("Preview missing")?;
    for _ in 0..60 {
        if js(&v,"if(document.documentElement.dataset.renderState!=='ready')throw Error('not ready');const p=document.querySelector('.slide').getBoundingClientRect();if((innerWidth-48)*9/16<=innerHeight-64&&(Math.abs(p.left-42)>1||Math.abs(innerWidth-p.right-6)>1))throw Error('preview horizontal padding');return true;").await.is_ok(){delay().await;return Ok(v);}
        delay().await;
    }
    Err("Design preview never ready".into())
}
pub fn run(controller: &Rc<ProjectWindow>, failed: Rc<Cell<bool>>) {
    let c = controller.clone();
    glib::spawn_future_local(async move {
        let result:Result<(),String>=async{
 wait(&c).await?;
 // This older component-construction fixture deliberately starts from Blank.
 c.workspace.borrow().inspector.template.emit_clicked();let blank=dialog(&c,"Template & branding").await?;widgets::<gtk::DropDown>(&blank)[0].set_selected(0);response(&blank,"apply");wait(&c).await?;let original=c.deck_snapshot();
 let b=c.workspace.borrow().inspector.palette.clone();b.emit_clicked();let parent=dialog(&c,"Theme").await?;button(&parent,"Edit")?.emit_clicked();let editor=dialog(&c,"Edit theme").await?;let v=preview(&editor).await?;
 if !widgets::<gtk::DrawingArea>(&editor).is_empty(){return Err("Redundant theme palette legend remains".into());}
 color_chooser(&c,&widgets::<gtk::ColorDialogButton>(&editor)[0],"design").await?;
 let e=widgets::<gtk::Entry>(&editor);e[0].set_text("");delay().await;if button(&editor,"Save")?.is_sensitive(){return Err("Empty theme name accepted".into());}e[0].set_text("Native 1.6 theme");e[2].set_text("#nope");delay().await;if button(&editor,"Save")?.is_sensitive(){return Err("Invalid theme color accepted".into());}e[2].set_text("#fff4df");widgets::<gtk::SpinButton>(&editor)[0].set_value(52.0);delay().await;
 js(&v,"if(getComputedStyle(document.querySelector('.slide')).backgroundColor!=='rgb(255, 244, 223)')throw Error('theme preview paper');if(!document.querySelector('.text-element').textContent.includes('Theme preview'))throw Error('representative');return true;").await?;
 wheel(&c,&editor).await?;
 crate::verification::snapshot_after_frame(&c.window,&format!("v16-theme-editor-{}",std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default())).await?;response(&editor,"save");let parent=dialog(&c,"Theme").await?;response(&parent,"apply");wait(&c).await?;let themed=c.deck_snapshot();if themed.slides!=original.slides||themed.theme_id==original.theme_id{return Err("Theme Apply did not preserve objects or apply revision".into());}
 c.window.set_default_size(1050,700);delay().await;let b=c.workspace.borrow().inspector.template.clone();b.emit_clicked();let parent=dialog(&c,"Template & branding").await?;button(&parent,"New")?.emit_clicked();let editor=dialog(&c,"Edit template").await?;let v=preview(&editor).await?;widgets::<gtk::CheckButton>(&editor).into_iter().find(|b|b.label().as_deref()==Some("Snap to objects and slide")).unwrap().set_active(false);widgets::<gtk::ToggleButton>(&editor).into_iter().find(|w|w.widget_name()=="template-reference-0").unwrap().emit_clicked();widgets::<gtk::Entry>(&editor)[0].set_text("Native 1.6 layout");let choices=widgets::<gtk::DropDown>(&editor);let include=widgets::<gtk::CheckButton>(&editor)[0].clone();for i in 0..7{choices[0].set_selected(i);include.set_active(true);}choices[0].set_selected(1);delay().await;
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
 widgets::<gtk::DropDown>(&editor).into_iter().find(|w|w.widget_name()=="template-horizontal-align").unwrap().set_selected(2);widgets::<gtk::DropDown>(&editor).into_iter().find(|w|w.widget_name()=="template-vertical-align").unwrap().set_selected(2);widgets::<gtk::CheckButton>(&editor).into_iter().find(|b|b.label().as_deref()==Some("Background surface")).unwrap().set_active(true);let surface=widgets::<gtk::Entry>(&editor).into_iter().find(|e|e.widget_name()=="template-surface-color").ok_or("Surface color control missing")?;surface.set_text("#eeddcc");delay().await;
 js(&v,"const c=document.querySelector('[data-component=Institution]'),s=getComputedStyle(c);if(s.textAlign!=='right'||s.justifyContent!=='flex-end'||s.backgroundColor!=='rgb(238, 221, 204)')throw Error('contextual alignment/surface');return true;").await?;
 crate::verification::snapshot_after_frame(&c.window,&format!("v16-template-editor-{}",std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default())).await?;response(&editor,"save");let parent=dialog(&c,"Template & branding").await?;response(&parent,"apply");wait(&c).await?;let designed=c.deck_snapshot();if designed.slides!=original.slides{return Err("Template Apply moved objects".into());}let layout=lectern::customization::layout(&designed).ok_or("Custom layout not applied")?;if layout.placements.as_ref().unwrap().len()!=7{return Err("Component library lost selections".into());}
 c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=themed{return Err("Template undo was not exact".into());}c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=designed{return Err("Template redo was not exact".into());}
 let saved=lectern::design_library::load(&lectern::design_library::path())?;if !saved.palettes.iter().any(|p|p.id==designed.theme_id)||!saved.templates.iter().any(|p|p.id==designed.template.id){return Err("Authored designs not remembered".into());}
 // Cancel a new draft and the parent settings; neither may change document or library.
 let b=c.workspace.borrow().inspector.template.clone();b.emit_clicked();let parent=dialog(&c,"Template & branding").await?;button(&parent,"New")?.emit_clicked();let editor=dialog(&c,"Edit template").await?;preview(&editor).await?;response(&editor,"cancel");let parent=dialog(&c,"Template & branding").await?;response(&parent,"cancel");wait(&c).await?;if c.deck_snapshot()!=designed||lectern::design_library::load(&lectern::design_library::path())?!=saved{return Err("Cancel wrote document/library".into());}
 let root=crate::verification::directory().map_err(|e|e.to_string())?.join(format!(".cache/v16-native-{}",new_id()));std::fs::create_dir(&root).map_err(|e|e.to_string())?;lectern::project::save(&root,&designed,None)?;if lectern::project::load(&root)?.deck!=designed{return Err("Authored project reopen differs".into());}c.export_path(root.join("design.html"),false).await?;c.export_path(root.join("design.pdf"),true).await?;eprintln!("1.6 DESIGN FIXTURE: {}",root.display());
 let b=c.workspace.borrow().inspector.palette.clone();b.emit_clicked();let parent=dialog(&c,"Theme").await?;button(&parent,"Delete")?.emit_clicked();let confirm=dialog(&c,"Delete from personal library?").await?;response(&confirm,"cancel");delay().await;if lectern::design_library::load(&lectern::design_library::path())?!=saved{return Err("Canceled deletion wrote library".into());}
 let parent=dialog(&c,"Theme").await?;button(&parent,"Delete")?.emit_clicked();let confirm=dialog(&c,"Delete from personal library?").await?;response(&confirm,"delete");delay().await;let parent=dialog(&c,"Theme").await?;response(&parent,"cancel");wait(&c).await?;
 if c.deck_snapshot()!=designed||lectern::design_library::load(&lectern::design_library::path())?.palettes.iter().any(|p|p.id==designed.theme_id){return Err("Library deletion modified deck or retained personal entry".into());}
 let b=c.workspace.borrow().inspector.palette.clone();b.emit_clicked();let parent=dialog(&c,"Theme").await?;response(&parent,"apply");wait(&c).await?;if lectern::design_library::load(&lectern::design_library::path())?!=saved{return Err("Embedded design could not be remembered again".into());}
 let b=c.workspace.borrow().inspector.palette.clone();b.emit_clicked();let parent=dialog(&c,"Theme").await?;widgets::<gtk::DropDown>(&parent)[0].set_selected(0);if button(&parent,"Delete")?.is_sensitive(){return Err("Bundled design allowed deletion".into());}response(&parent,"cancel");wait(&c).await?;fidelity(&c).await?;updates(&c).await?;components(&c).await?;Ok(())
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
        let application=c.window.application();
        eprintln!("1.6 OWNED APP WINDOWS BEFORE TEARDOWN: {}",application.as_ref().map_or(0,|app|app.windows().len()));
        #[allow(deprecated)]
        for widget in gtk::Window::list_toplevels() {
            if let Ok(chooser) = widget.downcast::<gtk::ColorChooserDialog>() {
                chooser.response(gtk::ResponseType::Cancel);
                chooser.destroy();
            }
        }
        delay().await;
        eprintln!("1.6 OWNED APP WINDOWS AFTER TEARDOWN: {}",application.as_ref().map_or(0,|app|app.windows().len()));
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
    if std::env::var_os("LECTERN_VERIFY_INPUT").is_none() {
        let spin = widgets::<gtk::SpinButton>(d)[0].clone();
        d.set_focus(None::<&gtk::Widget>);
        if let Some(root) = spin.root() {
            root.set_focus(None::<&gtk::Widget>);
        }
        delay().await;
        let controllers = spin.observe_controllers();
        for i in 0..controllers.n_items() {
            if let Some(scroll) = controllers
                .item(i)
                .and_then(|o| o.downcast::<gtk::EventControllerScroll>().ok())
            {
                if scroll.propagation_phase() != gtk::PropagationPhase::None {
                    return Err("Unfocused number still receives wheel events".into());
                }
            }
        }
        d.set_focus(Some(&spin));
        delay().await;
        let root = widgets::<gtk::Paned>(d)
            .into_iter()
            .find(|p| p.widget_name() == "design-editor-root")
            .ok_or("Editor root missing")?;
        let status = widgets::<gtk::Label>(d)
            .into_iter()
            .find(|w| w.widget_name() == "design-status")
            .ok_or("Blank target missing")?;
        let bounds = status.compute_bounds(&root).ok_or("Blank bounds missing")?;
        let controls = root.observe_controllers();
        let click = (0..controls.n_items())
            .find_map(|i| {
                controls
                    .item(i)
                    .and_then(|o| o.downcast::<gtk::GestureClick>().ok())
            })
            .ok_or("Blank click handler missing")?;
        click.emit_by_name::<()>(
            "pressed",
            &[
                &1i32,
                &((bounds.x() + bounds.width() / 2.0) as f64),
                &((bounds.y() + bounds.height() / 2.0) as f64),
            ],
        );
        delay().await;
        if d.focus().is_some() {
            return Err("Blank handler did not clear dialog focus".into());
        }
        eprintln!("1.6 FOCUS CONTROLLER CHECK PASSED (physical input opt-in)");
        return Ok(());
    }
    c.window.set_default_size(960, 700);
    delay().await;
    delay().await;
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
    d.set_focus(None::<&gtk::Widget>);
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
        return Err(format!(
            "Unfocused wheel changed numeric value or failed to scroll: value {value} -> {}, scroll {pos} -> {}",
            spin.value(),
            scroll.vadjustment().value()
        ));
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
    for name in ["Lectern", "Adwaita Clean Layout"] {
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
        let editor = dialog(c, "Edit template").await?;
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

#[allow(deprecated)]
async fn color_chooser(
    c: &ProjectWindow,
    picker: &gtk::ColorDialogButton,
    scope: &str,
) -> Result<(), String> {
    let old = picker.rgba();
    if !picker.activate() {
        let mut buttons = vec![];
        collect::<gtk::Button>(picker.upcast_ref(), &mut buttons);
        buttons
            .first()
            .ok_or("Native color button missing")?
            .emit_clicked();
    }
    let mut found = None;
    for _ in 0..100 {
        glib::timeout_future(Duration::from_millis(50)).await;
        found = gtk::Window::list_toplevels().into_iter().find_map(|w| {
            w.downcast::<gtk::ColorChooserDialog>()
                .ok()
                .filter(|w| w.is_visible())
        });
        if found.is_some() {
            break;
        }
    }
    let chooser = found.ok_or("Native color chooser missing")?;
    delay().await;
    let initial_width = chooser.width();
    chooser.set_show_editor(true);
    delay().await;
    if chooser.width() > initial_width + 4 || chooser.height() > 520 || chooser.height() < 400 {
        return Err(format!(
            "Custom color chooser sizing differs: {}x{}",
            chooser.width(),
            chooser.height()
        ));
    }
    let mut samples = vec![];
    collect::<gtk::DrawingArea>(chooser.upcast_ref(), &mut samples);
    if samples
        .iter()
        .any(|s| s.widget_name() == "lectern-color-sample")
    {
        return Err("Removed header color sample remains".into());
    }
    chooser.set_rgba(&gtk::gdk::RGBA::parse("#336699").unwrap());
    delay().await;
    let mut scrolls = vec![];
    collect::<gtk::ScrolledWindow>(chooser.upcast_ref(), &mut scrolls);
    for scroll in scrolls {
        let a = scroll.vadjustment();
        if scroll.is_mapped() && a.upper() - a.page_size() > 1.0 {
            return Err(format!(
                "Custom color editor still needs scrolling: {} > {}",
                a.upper(),
                a.page_size()
            ));
        }
    }
    let paint = gtk::WidgetPaintable::new(Some(&chooser));
    let snapshot = gtk::Snapshot::new();
    paint.snapshot(&snapshot, chooser.width() as f64, chooser.height() as f64);
    if let (Some(node), Some(renderer)) = (snapshot.to_node(), chooser.renderer()) {
        renderer
            .render_texture(&node, None)
            .save_to_png(format!(
                ".cache/screenshots/v16-color-{scope}-{}.png",
                std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default()
            ))
            .map_err(|e| e.to_string())?;
    }
    let dimensions = (chooser.width(), chooser.height());
    chooser.response(gtk::ResponseType::Cancel);
    delay().await;
    if picker.rgba() != old {
        return Err("Canceled color changed the source value".into());
    }
    eprintln!(
        "1.6 COLOR CHOOSER PASSED: {scope}, {}x{}",
        dimensions.0, dimensions.1
    );
    let _ = c;
    Ok(())
}
async fn pick(c: &ProjectWindow, palette: bool, name: &str) -> Result<(), String> {
    let b = if palette {
        c.workspace.borrow().inspector.palette.clone()
    } else {
        c.workspace.borrow().inspector.template.clone()
    };
    b.emit_clicked();
    let d = dialog(
        c,
        if palette {
            "Theme"
        } else {
            "Template & branding"
        },
    )
    .await?;
    let choice = widgets::<gtk::DropDown>(&d)[0].clone();
    let model = choice.model().unwrap();
    let i = (0..model.n_items())
        .find(|i| {
            model
                .item(*i)
                .and_then(|o| o.downcast::<gtk::StringObject>().ok())
                .is_some_and(|s| s.string() == name)
        })
        .ok_or("Requested custom design missing")?;
    choice.set_selected(i);
    let delete = button(&d, "Delete")?;
    if !delete.has_css_class("destructive-action")
        || delete.parent() != button(&d, "Edit")?.parent()
    {
        return Err("Delete style/action row differs".into());
    }
    response(&d, "apply");
    wait(c).await
}
async fn updates(c: &ProjectWindow) -> Result<(), String> {
    pick(c, true, "Native 1.6 theme").await?;
    let before = c.deck_snapshot();
    let library = lectern::design_library::load(&lectern::design_library::path())?;
    for apply in [false, true] {
        let b = c.workspace.borrow().inspector.palette.clone();
        b.emit_clicked();
        let d = dialog(c, "Theme").await?;
        button(&d, "Edit")?.emit_clicked();
        let editor = dialog(c, "Edit theme").await?;
        preview(&editor).await?;
        let entries = widgets::<gtk::Entry>(&editor);
        if entries[0].text() != "Native 1.6 theme" {
            return Err("Custom edit changed its initial name".into());
        }
        entries[3].set_text("#1a2b3c");
        delay().await;
        response(&editor, "save");
        let d = dialog(c, "Theme").await?;
        response(&d, if apply { "apply" } else { "cancel" });
        wait(c).await?;
        if !apply
            && (c.deck_snapshot() != before
                || lectern::design_library::load(&lectern::design_library::path())? != library)
        {
            return Err("Canceled custom update wrote data".into());
        }
    }
    let updated = c.deck_snapshot();
    let saved = lectern::design_library::load(&lectern::design_library::path())?;
    if updated.theme_id != before.theme_id
        || updated.designs.palettes.len() != before.designs.palettes.len()
        || saved.palettes.len() != library.palettes.len()
        || lectern::customization::color(&updated, "ink") != "#1a2b3c"
    {
        return Err("Same-name edit created a copy or failed to update".into());
    }
    c.window.lookup_action("undo").unwrap().activate(None);
    wait(c).await?;
    if c.deck_snapshot() != before {
        return Err("In-place theme update did not undo exactly".into());
    }
    c.window.lookup_action("redo").unwrap().activate(None);
    wait(c).await?;
    if c.deck_snapshot() != updated {
        return Err("In-place theme update did not redo exactly".into());
    }
    let b = c.workspace.borrow().inspector.palette.clone();
    b.emit_clicked();
    let d = dialog(c, "Theme").await?;
    button(&d, "Edit")?.emit_clicked();
    let editor = dialog(c, "Edit theme").await?;
    preview(&editor).await?;
    widgets::<gtk::Entry>(&editor)[0].set_text("Renamed custom theme");
    delay().await;
    response(&editor, "save");
    let d = dialog(c, "Theme").await?;
    response(&d, "apply");
    wait(c).await?;
    if c.deck_snapshot().theme_id == updated.theme_id {
        return Err("Renamed custom design replaced its source".into());
    }
    let before = c.deck_snapshot();
    let b = c.workspace.borrow().inspector.template.clone();
    b.emit_clicked();
    let d = dialog(c, "Template & branding").await?;
    button(&d, "Edit")?.emit_clicked();
    let editor = dialog(c, "Edit template").await?;
    preview(&editor).await?;
    if !widgets::<gtk::Expander>(&editor).is_empty() {
        return Err("Removed layout/default settings remain".into());
    }
    let paned = widgets::<gtk::Paned>(&editor)
        .into_iter()
        .find(|p| p.widget_name() == "design-editor-root")
        .ok_or("Resizable inspector sidebar missing")?;
    let initial = paned.position();
    paned.set_position(initial - 40);
    delay().await;
    if paned.position() == initial {
        return Err("Design sidebar cannot resize".into());
    }
    let view = widgets::<webkit6::WebView>(&editor)[0].clone();
    let choices = widgets::<gtk::DropDown>(&editor);
    choices[0].set_selected(1);
    let fields = widgets::<gtk::SpinButton>(&editor);
    fields[0].set_value(fields[0].value() + 0.005);
    delay().await;
    js(&view,"if(document.querySelectorAll('.template-guides').length!==1)throw Error('guide surface duplicated');return true;").await?;
    response(&editor, "save");
    let d = dialog(c, "Template & branding").await?;
    response(&d, "apply");
    wait(c).await?;
    let after = c.deck_snapshot();
    if before.template.id != after.template.id
        || before.designs.templates.len() != after.designs.templates.len()
        || before.slides != after.slides
    {
        return Err("Same-name template edit copied/moved content".into());
    }
    // The same shared chooser is used from the main inspector.
    let view = c.workspace.borrow().stage.view.clone();
    js(
        &view,
        "select(document.querySelector('.element').dataset.id);return true;",
    )
    .await?;
    wait(c).await?;
    eprintln!("1.6 SAME-NAME UPDATE MODEL PASSED");
    let picker = c.workspace.borrow().inspector.color_picker.clone();
    color_chooser(c, &picker, "inspector").await?;
    eprintln!("1.6 SAME-NAME UPDATE CHECK PASSED");
    Ok(())
}

async fn components(c: &Rc<ProjectWindow>) -> Result<(), String> {
    let b = c.workspace.borrow().inspector.template.clone();
    b.emit_clicked();
    let d = dialog(c, "Template & branding").await?;
    button(&d, "Edit")?.emit_clicked();
    let editor = dialog(c, "Edit template").await?;
    let view = preview(&editor).await?;
    let choices = widgets::<gtk::DropDown>(&editor);
    let include = widgets::<gtk::CheckButton>(&editor)
        .into_iter()
        .find(|b| b.label().as_deref() == Some("Include this component"))
        .unwrap();
    for i in [7, 8] {
        choices[0].set_selected(i);
        include.set_active(true);
    }
    choices[0].set_selected(7);
    delay().await;
    let canvas = widgets::<gtk::DrawingArea>(&editor)
        .into_iter()
        .find(|w| w.widget_name() == "template-canvas")
        .unwrap();
    let (width, height) = (canvas.width() as f64, canvas.height() as f64);
    let scale = ((width - 48.0) / 1280.0)
        .min((height - 64.0) / 720.0)
        .max(0.01);
    let (w, h) = (1280.0 * scale, 720.0 * scale);
    let (left, top) = ((width + 36.0 - w) / 2.0, (height - h) / 2.0);
    let controllers = canvas.observe_controllers();
    let drag = (0..controllers.n_items())
        .find_map(|i| {
            controllers
                .item(i)
                .and_then(|o| o.downcast::<gtk::GestureDrag>().ok())
        })
        .unwrap();
    drag.emit_by_name::<()>("drag-begin", &[&(left + 0.25 * w), &(top + 0.22 * h)]);
    for i in 1..=20 {
        drag.emit_by_name::<()>(
            "drag-update",
            &[
                &(0.003 * w * i as f64 / 20.0),
                &((0.27 + 0.003) * h * i as f64 / 20.0),
            ],
        );
        glib::timeout_future(Duration::from_millis(25)).await;
    }
    delay().await;
    js(&view,"const e=document.querySelector('[data-component=\"Presentation title\"]');if(Math.abs(parseFloat(e.style.left)-8)>0.01||Math.abs(parseFloat(e.style.top)-45)>0.01)throw Error('component snapping');if(document.querySelectorAll('.template-guides').length!==1||document.querySelectorAll('.template-guides rect').length!==11)throw Error('accumulating preview guides');if(document.querySelectorAll('.template-guides line[stroke-width=\"3\"]').length!==2)throw Error('snap guides missing');return true;").await?;
    crate::verification::snapshot_after_frame(
        &c.window,
        &format!(
            "v16-drag-snapping-{}",
            std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default()
        ),
    )
    .await?;
    drag.emit_by_name::<()>("drag-end", &[&(0.003 * w), &(0.273 * h)]);
    delay().await;
    js(&view,"if(document.querySelectorAll('.template-guides line').length)throw Error('stale snap trails');return true;").await?;
    let keys = (0..controllers.n_items())
        .find_map(|i| {
            controllers
                .item(i)
                .and_then(|o| o.downcast::<gtk::EventControllerKey>().ok())
        })
        .ok_or("Template arrow controller missing")?;
    if !canvas.is_focusable() {
        return Err("Template canvas cannot receive keyboard focus".into());
    }
    let press = |key: gtk::gdk::Key, modifiers: gtk::gdk::ModifierType| {
        keys.emit_by_name::<bool>("key-pressed", &[&key, &0u32, &modifiers])
    };
    use gtk::gdk::{Key, ModifierType as M};
    for modifiers in [M::SHIFT_MASK, M::CONTROL_MASK, M::ALT_MASK, M::META_MASK] {
        if press(Key::Right, modifiers) {
            return Err("Modified arrow was consumed".into());
        }
    }
    if !press(Key::Right, M::empty()) {
        return Err("Focused component arrow not handled".into());
    }
    delay().await;
    js(&view,"const e=document.querySelector('[data-component=\"Presentation title\"]');if(Math.abs(parseFloat(e.style.left)-(8+100/1280))>0.00001)throw Error('one-unit right nudge');return true;").await?;
    if !press(Key::Left, M::empty()) {
        return Err("Left nudge not handled".into());
    }
    delay().await;
    js(&view,"const e=document.querySelector('[data-component=\"Presentation title\"]');if(Math.abs(parseFloat(e.style.left)-8)>0.00001)throw Error('reverse nudge');return true;").await?;
    eprintln!("1.6 TEMPLATE ARROW CALLBACK CHECK PASSED");
    response(&editor, "save");
    let d = dialog(c, "Template & branding").await?;
    widgets::<gtk::Entry>(&d)
        .into_iter()
        .find(|e| e.widget_name() == "template-date")
        .ok_or("Fixed date field missing")?
        .set_text("March 2027");
    response(&d, "apply");
    wait(c).await?;
    let state = c.deck_snapshot();
    if state.template.date != "March 2027" {
        return Err("Fixed date not retained".into());
    }
    let view = c.workspace.borrow().stage.view.clone();
    js(&view,"if(document.querySelector('[data-component=Date]').textContent!=='March 2027'||!document.querySelector('[data-component=\"Presentation title\"]'))throw Error('approved derived components');return true;").await?;
    let root = crate::verification::directory()
        .map_err(|e| e.to_string())?
        .join(format!(".cache/v16-nine-{}", new_id()));
    std::fs::create_dir(&root).map_err(|e| e.to_string())?;
    lectern::project::save(&root, &state, None)?;
    if lectern::project::load(&root)?.deck != state {
        return Err("Nine-component project reopen differs".into());
    }
    c.export_path(root.join("nine.html"), false).await?;
    c.export_path(root.join("nine.pdf"), true).await?;
    let html = std::fs::read_to_string(root.join("nine.html")).map_err(|e| e.to_string())?;
    if !html.contains("data-component=\"Date\"")
        || !html.contains("March 2027")
        || html.contains("class=\"layout-aids")
    {
        return Err("Approved component export differs".into());
    }
    eprintln!("1.6 NINE-COMPONENT EXPORT FIXTURE: {}", root.display());
    let root=root.join("background-project");
    std::fs::create_dir(&root).map_err(|e|e.to_string())?;
    let mut background = state.clone();
    let source = crate::verification::directory()
        .map_err(|e| e.to_string())?
        .join("assets/stage/gaussian.svg");
    let asset = lectern::figures::asset_for_path(&source, None)?;
    background.template.background_asset_id = Some(asset.id.clone());
    background.assets.push(asset);
    lectern::project::save(&root, &background, None)?;
    lectern::portable::write_archive(&background,None,&root.join("background.zip"))?;
    c.open_path(root.clone());
    let prompt = dialog(c, "Save changes?").await?;
    response(&prompt, "discard");
    wait(c).await?;
    let view = c.workspace.borrow().stage.view.clone();
    js(&view,"const b=document.querySelector('.slide-background');if(!b||!b.complete||!b.naturalWidth||getComputedStyle(b).objectFit!=='cover')throw Error('background not loaded');if(b!==document.querySelector('.slide').firstElementChild)throw Error('background stacking');return true;").await?;
    c.export_path(root.join("background.html"), false).await?;
    c.export_path(root.join("background.pdf"), true).await?;
    let html = std::fs::read_to_string(root.join("background.html")).map_err(|e| e.to_string())?;
    if !html.contains("slide-background") || html.contains("src=\"lectern://") {
        return Err("Background was not frozen".into());
    }
    c.workspace.borrow().inspector.template.emit_clicked();
    let parent = dialog(c, "Template & branding").await?;
    button(&parent, "Edit")?.emit_clicked();
    let editor = dialog(c, "Edit template").await?;
    let v = preview(&editor).await?;
    js(&v,"const b=document.querySelector('.slide-background');if(!b||!b.complete||!b.naturalWidth)throw Error('background missing in template preview');return true;").await?;
    response(&editor, "cancel");
    let parent = dialog(c, "Template & branding").await?;
    button(&parent, "Remove background")?.emit_clicked();
    response(&parent, "apply");
    wait(c).await?;
    if c.deck_snapshot().template.background_asset_id.is_some() {
        return Err("Remove background failed".into());
    }
    c.window.lookup_action("undo").unwrap().activate(None);
    wait(c).await?;
    if c.deck_snapshot() != background {
        return Err("Background undo was not exact".into());
    }
    crate::verification::snapshot_after_frame(
        &c.window,
        &format!(
            "v16-background-{}",
            std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default()
        ),
    )
    .await?;
    eprintln!("1.6 BACKGROUND RENDER / PREVIEW / EXPORT / REMOVE / UNDO CHECK PASSED");
    eprintln!("1.6 BACKGROUND FIXTURE: {}", root.display());
    eprintln!("1.6 APPROVED COMPONENTS / SNAPPING CHECK PASSED");
    Ok(())
}
