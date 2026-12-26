//! Generated app-only citation, source-refresh, ownership and local-history checks.
use crate::{
    presenter_verification::{collect, js},
    project_ui::ProjectWindow,
    v15_verification::wait,
};
use adw::{glib, gtk, prelude::*};
use lectern::{
    citations::{self, Bibliography, Style},
    model::*,
    project,
};
use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};
const INPUT: &[u8] = include_bytes!("../tests/fixtures/citations.bib");
pub fn fixture() -> project::Loaded {
    let root = crate::verification::directory()
        .unwrap()
        .join(format!(".cache/v17-native-{}", new_id()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("bibliography.bib");
    std::fs::write(&path, INPUT).unwrap();
    let mut deck = lectern::samples::deck();
    deck.title = "Citation verification".into();
    deck.slides[0].notes = "V17_PRIVATE_NOTES_SENTINEL \\cite{unused}".into();
    let a = citations::asset_for_path(&path, None).unwrap();
    deck.apply(Operation::SetBibliography {
        bibliography: Some(Bibliography {
            asset_id: a.id.clone(),
            style: Style::Ieee,
            entries: citations::parse(INPUT).unwrap(),
            references_slide: None,
        }),
        asset: Some(a),
        references: true,
    })
    .unwrap();
    deck.slides[0].elements.clear();
    for (text, rect, size, weight) in [
        (
            "Research \\cite{smith2024,council2020}",
            Rect {
                x: 80.0,
                y: 210.0,
                width: 1120.0,
                height: 180.0,
            },
            30.0,
            400,
        ),
        (
            "BibTeX citations",
            Rect {
                x: 80.0,
                y: 120.0,
                width: 1120.0,
                height: 70.0,
            },
            42.0,
            700,
        ),
    ] {
        let mut element = lectern::customization::new_element(&deck, false);
        element.rect = rect;
        if let Content::Text {
            text: source,
            style,
        } = &mut element.content
        {
            *source = text.into();
            style.font_size = size;
            style.weight = weight;
            style.preset = None;
            style.letter_spacing = 0.0;
        }
        deck.slides[0].elements.push(element);
    }
    project::save(&root, &deck, None).unwrap();
    eprintln!("1.7 FIXTURE: {}", root.display());
    project::load(&root).unwrap()
}
fn widgets<T: IsA<gtk::Widget> + glib::object::ObjectType>(d: &adw::Dialog) -> Vec<T> {
    let mut out = vec![];
    collect(d.upcast_ref(), &mut out);
    out
}
fn named<T: IsA<gtk::Widget> + glib::object::ObjectType>(
    d: &adw::Dialog,
    name: &str,
) -> Result<T, String> {
    widgets::<T>(d)
        .into_iter()
        .find(|w| w.widget_name() == name)
        .ok_or(format!("Missing {name}"))
}
fn button(d: &adw::Dialog, label: &str) -> Result<gtk::Button, String> {
    widgets::<gtk::Button>(d)
        .into_iter()
        .find(|b| b.label().as_deref() == Some(label))
        .ok_or(format!("Missing {label}"))
}
fn response(d: &adw::Dialog, id: &str) {
    if let Some(d) = d.downcast_ref::<adw::AlertDialog>() {
        d.emit_by_name::<()>("response", &[&id]);
        d.close();
    } else {
        button(
            d,
            match id {
                "save" => "Save",
                "apply" => "Apply",
                "insert" => "Insert citation",
                _ => "Cancel",
            },
        )
        .unwrap()
        .emit_clicked();
    }
}
async fn delay() {
    glib::timeout_future(Duration::from_millis(400)).await;
}
async fn dialog(c: &ProjectWindow, title: &str) -> Result<adw::Dialog, String> {
    for _ in 0..100 {
        delay().await;
        if let Some(d) = c.window.visible_dialog() {
            if d.title().as_str() == title
                || d.downcast_ref::<adw::AlertDialog>()
                    .is_some_and(|a| a.heading().as_deref() == Some(title))
            {
                return Ok(d);
            }
        }
    }
    Err(format!("Missing dialog {title}"))
}
async fn preview(d: &adw::Dialog) -> Result<webkit6::WebView, String> {
    let v = named::<webkit6::WebView>(d, "design-preview")?;
    for _ in 0..100 {
        delay().await;
        if js(&v,"if(document.documentElement.dataset.renderState!=='ready')throw Error('pending');return true;").await.is_ok(){return Ok(v);}
    }
    Err("Design preview not ready".into())
}
async fn slide(c: &ProjectWindow, index: usize) -> Result<(), String> {
    let list = c.workspace.borrow().slides.clone();
    list.select_row(list.row_at_index(index as i32).as_ref());
    wait(c).await
}
fn source(c: &ProjectWindow) -> PathBuf {
    let d = c.deck_snapshot();
    let a = d
        .assets
        .iter()
        .find(|a| Some(&a.id) == d.bibliography.as_ref().map(|b| &b.asset_id))
        .unwrap();
    lectern::figures::resolve(a, None).unwrap()
}
async fn updated(c: &ProjectWindow, year: &str) -> Result<(), String> {
    for _ in 0..150 {
        delay().await;
        let w = c.workspace.borrow();
        let d = c.deck_snapshot();
        let ready = d
            .bibliography
            .as_ref()
            .and_then(|b| {
                w.stage
                    .figures
                    .borrow()
                    .get(&b.asset_id)
                    .and_then(|v| v.bibliography.as_ref())
                    .and_then(|es| es.iter().find(|e| e.key == "smith2024"))
                    .and_then(|e| e.fields.get("year"))
                    .cloned()
            })
            .is_some_and(|v| v == year);
        drop(w);
        if ready {
            wait(c).await?;
            return Ok(());
        }
    }
    Err(format!("Linked bibliography did not refresh to {year}"))
}
async fn citations(c: &Rc<ProjectWindow>) -> Result<(), String> {
    wait(c).await?;
    let original = c.deck_snapshot();
    let path = source(c);
    let root = path.parent().unwrap().to_path_buf();
    let view = c.workspace.borrow().stage.view.clone();
    js(&view,"const c=document.querySelector('.citation');if(!c||c.textContent!=='[1], [2]')throw Error('numbered citation');return true;").await?;
    let updated_text = String::from_utf8(INPUT.to_vec())
        .unwrap()
        .replace("Journal of ", "Refreshed Journal of ")
        .replace("year = 2024", "year = 2029");
    std::fs::write(&path, &updated_text).map_err(|e| e.to_string())?;
    updated(c, "2029").await?;
    if c.deck_snapshot() != original {
        return Err("Automatic refresh added document data/history".into());
    }
    c.workspace.borrow().inspector.citations.emit_clicked();
    let d = dialog(c, "Citations").await?;
    named::<gtk::DropDown>(&d, "citations-style")?.set_selected(1);
    let list = named::<gtk::ListBox>(&d, "citations-entries")?;
    let mut row = list.first_child();
    while let Some(r) = row {
        if r.widget_name() == "smith2024" {
            list.select_row(r.downcast_ref::<gtk::ListBoxRow>());
            break;
        }
        row = r.next_sibling();
    }
    delay().await;
    let p = named::<gtk::Label>(&d, "citations-preview")?;
    if !p.text().contains("Smith, J. A., & Doe, J.") || !p.text().contains("2029") {
        return Err(format!("APA preview differs: {}", p.text()));
    }
    crate::verification::snapshot_after_frame(
        &c.window,
        &format!(
            "v17-citations-{}",
            std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default()
        ),
    )
    .await?;
    response(&d, "apply");
    wait(c).await?;
    let view = c.workspace.borrow().stage.view.clone();
    js(&view,"if(document.querySelector('.citation').textContent!=='(Research Council, 2020; Smith & Doe, 2029)')throw Error('APA citation label');if(JSON.parse(document.querySelector('.slide').dataset.citationLabels)['smith2024,council2020']!==document.querySelector('.citation').textContent)throw Error('stale inline citation metadata');return true;").await?;
    c.window.lookup_action("undo").unwrap().activate(None);
    wait(c).await?;
    if c.deck_snapshot().bibliography.as_ref().unwrap().style != Style::Ieee {
        return Err("Citation format undo failed".into());
    }
    c.window.lookup_action("redo").unwrap().activate(None);
    wait(c).await?;
    let before = c.deck_snapshot();
    std::fs::write(&path, b"broken bibliography").map_err(|e| e.to_string())?;
    for _ in 0..100 {
        delay().await;
        let b = c.deck_snapshot().bibliography.unwrap();
        if c.workspace
            .borrow()
            .stage
            .figures
            .borrow()
            .get(&b.asset_id)
            .is_some_and(|v| !v.message.is_empty() && !v.message.starts_with("Loading"))
        {
            break;
        }
    }
    wait(c).await?;
    if c.deck_snapshot() != before {
        return Err("Bad source changed the document".into());
    }
    let view = c.workspace.borrow().stage.view.clone();
    js(&view,"if(!document.querySelector('.citation').textContent.includes('2029'))throw Error('last valid citation lost');return true;").await?;
    if c.export_path(root.join("invalid-source.html"), false)
        .await
        .is_ok()
    {
        return Err("Corrupt bibliography exported".into());
    }
    let updated_text = updated_text.replace("year = 2029", "year = 2030");
    std::fs::write(&path, &updated_text).map_err(|e| e.to_string())?;
    updated(c, "2030").await?;
    c.workspace.borrow().inspector.citations.emit_clicked();
    let d = dialog(c, "Citations").await?;
    named::<gtk::CheckButton>(&d, "citations-copy")?.set_active(true);
    response(&d, "apply");
    wait(c).await?;
    let owned = c.deck_snapshot();
    let asset = owned
        .assets
        .iter()
        .find(|a| a.id == owned.bibliography.as_ref().unwrap().asset_id)
        .unwrap();
    if !matches!(asset.source, AssetSource::Owned { .. }) {
        return Err("Bibliography not project-owned".into());
    }
    if std::fs::read(lectern::figures::resolve(asset, Some(&root))?).map_err(|e| e.to_string())?
        != updated_text.as_bytes()
    {
        return Err("Copy changed bibliography bytes".into());
    }
    std::fs::write(&path, updated_text.replace("year = 2030", "year = 1999"))
        .map_err(|e| e.to_string())?;
    glib::timeout_future(Duration::from_millis(1800)).await;
    updated(c, "2030").await?;
    c.workspace.borrow().inspector.citations.emit_clicked();
    let d = dialog(c, "Citations").await?;
    named::<gtk::DropDown>(&d, "citations-style")?.set_selected(0);
    response(&d, "cancel");
    wait(c).await?;
    if c.deck_snapshot() != owned {
        return Err("Citations Cancel modified document".into());
    }
    c.workspace.borrow().inspector.objects.set_selected(1);
    wait(c).await?;
    c.workspace.borrow().inspector.citations.emit_clicked();
    let d = dialog(c, "Citations").await?;
    let list = named::<gtk::ListBox>(&d, "citations-entries")?;
    let mut row = list.first_child();
    while let Some(r) = row {
        if r.widget_name() == "council2020" {
            list.select_row(r.downcast_ref::<gtk::ListBoxRow>());
            break;
        }
        row = r.next_sibling();
    }
    response(&d, "insert");
    wait(c).await?;
    let state = c.deck_snapshot();
    let text = if let Content::Text { text, .. } = &state.slides[0].elements[0].content {
        text
    } else {
        return Err("Expected selected text".into());
    };
    if !text.ends_with("\\cite{council2020}") {
        return Err("Citation insertion missing".into());
    }
    let index = state
        .slides
        .iter()
        .position(|s| {
            Some(&s.id)
                == state
                    .bibliography
                    .as_ref()
                    .unwrap()
                    .references_slide
                    .as_ref()
        })
        .unwrap();
    slide(c, index).await?;
    let view = c.workspace.borrow().stage.view.clone();
    js(&view,"const f=document.querySelector('.references-slide');if(!f||document.querySelectorAll('.reference-entry').length!==2||f.scrollHeight>f.clientHeight+1||!f.textContent.includes('Refreshed Journal of Testing')||f.textContent.includes('UNCITED'))throw Error('derived references');return true;").await?;
    js(&view,"const f=document.querySelector('.references-slide'),s=document.querySelector('.slide'),height=f.style.height;f.style.height='5px';if(LecternFitReferences(s))throw Error('overflow undetected');let rejected=false;try{LecternFitReferences(s,true);}catch(_){rejected=true;}f.style.height=height;if(!rejected||!LecternFitReferences(s))throw Error('overflow recovery/strict export');return true;").await?;
    for (name, pdf) in [("citations.html", false), ("citations.pdf", true)] {
        c.export_path(root.join(name), pdf).await?;
    }
    c.zip_path(root.join("citations.zip")).await?;
    let html = std::fs::read_to_string(root.join("citations.html")).map_err(|e| e.to_string())?;
    for secret in [
        "V17_PRIVATE_NOTES_SENTINEL",
        "UNCITED_BIBLIOGRAPHY_SENTINEL",
        "UNUSED_PRIVATE_BIB_METADATA",
        path.to_str().unwrap(),
    ] {
        if html.contains(secret) {
            return Err(format!("Export leaked {secret}"));
        }
    }
    c.workspace.borrow().inspector.citations.emit_clicked();
    let d = dialog(c, "Citations").await?;
    named::<gtk::CheckButton>(&d, "citations-generate")?.set_active(false);
    response(&d, "apply");
    wait(c).await?;
    if c.deck_snapshot().slides.len() != 3 {
        return Err("References toggle did not remove generated slide".into());
    }
    c.window.lookup_action("undo").unwrap().activate(None);
    wait(c).await?;
    if c.deck_snapshot()
        .bibliography
        .as_ref()
        .unwrap()
        .references_slide
        != state.bibliography.as_ref().unwrap().references_slide
    {
        return Err("References undo changed stable ID".into());
    }
    eprintln!(
        "1.7 CITATIONS / AUTO REFRESH / COPY / EXPORT / HISTORY PASSED: {}",
        root.display()
    );
    Ok(())
}
async fn local_history(c: &Rc<ProjectWindow>) -> Result<(), String> {
    slide(c, 0).await?;
    let before = c.deck_snapshot();
    c.workspace.borrow().inspector.palette.emit_clicked();
    let parent = dialog(c, "Theme").await?;
    button(&parent, "Edit")?.emit_clicked();
    let d = dialog(c, "Edit theme").await?;
    let v = preview(&d).await?;
    let spin = widgets::<gtk::SpinButton>(&d)[0].clone();
    let value = spin.value();
    spin.set_value(value + 7.0);
    delay().await;
    named::<gtk::Button>(&d, "design-undo")?.grab_focus();
    named::<gtk::Button>(&d, "design-undo")?.emit_clicked();
    delay().await;
    if spin.value() != value {
        return Err("Theme undo did not restore font size".into());
    }
    named::<gtk::Button>(&d, "design-redo")?.emit_clicked();
    delay().await;
    if spin.value() != value + 7.0 {
        return Err("Theme redo did not restore font size".into());
    }
    let root = named::<gtk::Paned>(&d, "design-editor-root")?;
    let controls = root.observe_controllers();
    let key = (0..controls.n_items())
        .find_map(|i| {
            controls
                .item(i)
                .and_then(|o| o.downcast::<gtk::EventControllerKey>().ok())
        })
        .ok_or("History keys missing")?;
    let handled = key.emit_by_name::<bool>(
        "key-pressed",
        &[
            &gtk::gdk::Key::z,
            &0u32,
            &gtk::gdk::ModifierType::CONTROL_MASK,
        ],
    );
    delay().await;
    if !handled || spin.value() != value {
        return Err("Ctrl+Z callback did not use local history".into());
    }
    let name = widgets::<gtk::Entry>(&d)[0].clone();
    name.set_text("New local branch");
    delay().await;
    if named::<gtk::Button>(&d, "design-redo")?.is_sensitive() {
        return Err("New edit retained stale redo".into());
    }
    name.grab_focus();
    name.set_text("Rapid local name");
    spin.grab_focus();
    spin.set_value(value + 2.0);
    key.emit_by_name::<bool>(
        "key-pressed",
        &[
            &gtk::gdk::Key::z,
            &0u32,
            &gtk::gdk::ModifierType::CONTROL_MASK,
        ],
    );
    if spin.value() != value || name.text() != "Rapid local name" {
        return Err("Fast field changes merged into one step".into());
    }
    key.emit_by_name::<bool>(
        "key-pressed",
        &[
            &gtk::gdk::Key::z,
            &0u32,
            &gtk::gdk::ModifierType::CONTROL_MASK,
        ],
    );
    if name.text() != "New local branch" {
        return Err("Fast field undo lost the prior name".into());
    }
    js(&v,"if(document.documentElement.dataset.renderState!=='ready')throw Error('undo preview failed');return true;").await?;
    response(&d, "cancel");
    let parent = dialog(c, "Theme").await?;
    response(&parent, "cancel");
    wait(c).await?;
    if c.deck_snapshot() != before {
        return Err("Theme local history reached document".into());
    }
    c.workspace.borrow().inspector.template.emit_clicked();
    let parent = dialog(c, "Template & branding").await?;
    // Exercise adding Title from an explicitly empty template, independent of the app default.
    widgets::<gtk::DropDown>(&parent)[0].set_selected(0);
    button(&parent, "New")?.emit_clicked();
    let d = dialog(c, "Edit template").await?;
    let v = preview(&d).await?;
    let choice = widgets::<gtk::DropDown>(&d)[0].clone();
    let action = named::<gtk::Button>(&d, "template-component-action")?;
    let snapping = widgets::<gtk::CheckButton>(&d)
        .into_iter()
        .find(|b| b.label().as_deref() == Some("Snap to objects and slide"))
        .unwrap();
    snapping.set_active(false);
    named::<gtk::ToggleButton>(&d, "template-reference-0")?.emit_clicked();
    choice.set_selected(7);
    action.emit_clicked();
    let canvas = named::<gtk::DrawingArea>(&d, "template-canvas")?;
    let controls = canvas.observe_controllers();
    let drag = (0..controls.n_items())
        .find_map(|i| {
            controls
                .item(i)
                .and_then(|o| o.downcast::<gtk::GestureDrag>().ok())
        })
        .unwrap();
    let (width, height) = (canvas.width() as f64, canvas.height() as f64);
    let scale = ((width - 48.0) / 1280.0)
        .min((height - 64.0) / 720.0)
        .max(0.01);
    let (w, h) = (1280.0 * scale, 720.0 * scale);
    let (left, top) = ((width + 36.0 - w) / 2.0, (height - h) / 2.0);
    drag.emit_by_name::<()>("drag-begin", &[&(left + 0.3 * w), &(top + 0.22 * h)]);
    for _ in 0..5 {
        drag.emit_by_name::<()>("drag-update", &[&(0.1 * w), &(0.1 * h)]);
        delay().await;
    }
    drag.emit_by_name::<()>("drag-end", &[&(0.1 * w), &(0.1 * h)]);
    delay().await;
    named::<gtk::Button>(&d, "design-undo")?.grab_focus();
    named::<gtk::Button>(&d, "design-undo")?.emit_clicked();
    delay().await;
    js(&v,"const e=document.querySelector('[data-component=\"Presentation title\"]');if(!e||Math.abs(parseFloat(e.style.left)-8)>.001)throw Error('drag not one undo');return true;").await?;
    named::<gtk::Button>(&d, "design-undo")?.grab_focus();
    named::<gtk::Button>(&d, "design-undo")?.emit_clicked();
    delay().await;
    if action.label().as_deref() != Some("Add component") {
        return Err("Second undo did not remove included component".into());
    }
    for _ in 0..2 {
        named::<gtk::Button>(&d, "design-redo")?.emit_clicked();
        delay().await;
    }
    if !action.has_css_class("destructive-action")
        || snapping.is_active()
        || !named::<gtk::ToggleButton>(&d, "template-reference-0")?.is_active()
    {
        return Err("Redo lost component or changed preferences".into());
    }
    js(&v,"const e=document.querySelector('[data-component=\"Presentation title\"]');if(!e||Math.abs(parseFloat(e.style.left)-16)>.001)throw Error('drag redo: '+e?.style.left);return true;").await?;
    canvas.grab_focus();
    let keys = (0..controls.n_items())
        .find_map(|i| controls.item(i)?.downcast::<gtk::EventControllerKey>().ok())
        .ok_or("Missing template key controller")?;
    use gtk::gdk::ModifierType as M;
    let delete = |m: M| keys.emit_by_name::<bool>("key-pressed", &[&gtk::gdk::Key::Delete, &0u32, &m]);
    if delete(M::CONTROL_MASK) || !delete(M::empty()) || delete(M::empty()) {
        return Err("Incorrect modified or repeated template Delete handling".into());
    }
    delay().await;
    if action.label().as_deref() != Some("Add component") || action.has_css_class("destructive-action") {
        return Err("Deleted component still present".into());
    }
    js(&v, r#"if(document.querySelector('[data-component="Presentation title"]'))throw Error('title remained');return true;"#).await?;
    let restored = r#"const e=document.querySelector('[data-component="Presentation title"]');if(!e||Math.abs(parseFloat(e.style.left)-16)>.001)throw Error('lost title geometry');return true;"#;
    named::<gtk::Button>(&d, "design-undo")?.emit_clicked();
    delay().await;
    js(&v, restored).await?;
    named::<gtk::Button>(&d, "design-redo")?.emit_clicked();
    delay().await;
    if action.label().as_deref() != Some("Add component") {
        return Err("Redo did not delete title".into());
    }
    action.emit_clicked();
    delay().await;
    js(&v, restored).await?;
    action.emit_clicked();
    if action.has_css_class("destructive-action") { return Err("Button did not delete title".into()); }
    action.emit_clicked();
    delay().await;
    js(&v, restored).await?;
    eprintln!("TEMPLATE CHECK: Delete, repeat guard, undo/redo and re-add passed");
    crate::verification::snapshot_after_frame(
        &c.window,
        &format!(
            "v17-local-history-{}",
            std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default()
        ),
    )
    .await?;
    response(&d, "cancel");
    let parent = dialog(c, "Template & branding").await?;
    response(&parent, "cancel");
    wait(c).await?;
    if c.deck_snapshot() != before {
        return Err("Template local history reached document".into());
    }
    eprintln!("1.7 THEME / TEMPLATE LOCAL UNDO REDO PASSED");
    Ok(())
}
pub fn run(c: &Rc<ProjectWindow>, failed: Rc<Cell<bool>>) {
    let c = c.clone();
    glib::spawn_future_local(async move {
        let result: Result<(), String> = async {
            if std::env::var_os("LECTERN_VERIFY_1_7_HISTORY_ONLY").is_none() {
                citations(&c).await?;
            }
            local_history(&c).await?;
            Ok(())
        }
        .await;
        match result {
            Ok(()) => {
                failed.set(false);
                eprintln!("1.7 CHECK PASSED");
            }
            Err(e) => eprintln!("1.7 CHECK FAILED: {e}"),
        };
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
