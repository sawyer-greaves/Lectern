//! Disposable native acceptance checks for the 1.2 rich-text editing checkpoint.
use std::{cell::Cell,rc::Rc,time::Duration};
use adw::{gtk,glib,prelude::*};
use webkit6::prelude::*;
use crate::project_ui::ProjectWindow;
async fn wait(c:&ProjectWindow)->Result<(),String>{
    for _ in 0..800{glib::timeout_future(Duration::from_millis(50)).await;let w=c.workspace.borrow();if !c.is_busy()&&!c.figures_busy()&&w.prepared.get()&&w.stage.is_ready(){drop(w);glib::timeout_future(Duration::from_millis(180)).await;return Ok(());}}
    Err("1.2 workspace did not settle".into())
}
async fn js(c:&ProjectWindow,source:&str)->Result<(),String>{
    let view=c.workspace.borrow().stage.view.clone();view.call_async_javascript_function_future(source,None,None,None).await.map_err(|e|e.to_string())?;glib::timeout_future(Duration::from_millis(150)).await;Ok(())
}
fn collect<T:IsA<gtk::Widget>+glib::object::ObjectType>(widget:&gtk::Widget,output:&mut Vec<T>){if let Ok(w)=widget.clone().downcast::<T>(){output.push(w);}let mut child=widget.first_child();while let Some(w)=child{collect(&w,output);child=w.next_sibling();}}
// Capture only this exact disposable app window, never the desktop.
async fn capture(c:&ProjectWindow,path:&std::path::Path)->Result<(),String>{
 if std::env::var_os("FLATPAK_ID").is_some(){return crate::verification::snapshot_to_path(&c.window,path).await;}
 let args=[std::process::id().to_string(),"screenshot".into(),"0".into(),"0".into(),c.window.width().to_string(),c.window.height().to_string(),c.window.title().unwrap_or_default().to_string(),path.to_string_lossy().into_owned()];
 let shot=adw::gio::spawn_blocking(move||std::process::Command::new("python3").arg("dev/test-editor-input.py").args(args).output()).await.map_err(|_|"Capture helper panicked")?.map_err(|e|e.to_string())?;
 if !shot.status.success(){return Err(String::from_utf8_lossy(&shot.stderr).into());}Ok(())
}
pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){let c=controller.clone();glib::spawn_future_local(async move{
 let result:Result<(),String>=async{
    wait(&c).await?;c.window.lookup_action("new").unwrap().activate(None);wait(&c).await?;
    let inspector=c.workspace.borrow().inspector.clone();inspector.add.emit_clicked();wait(&c).await?;
    inspector.reference_buttons[0].emit_clicked();inspector.rect[1].set_value(80.0/720.0);wait(&c).await?;
    inspector.rect[2].set_value(1120.0);wait(&c).await?;inspector.rect[3].set_value(560.0);wait(&c).await?;
    let source="**Rich text** $x^2$\n- Parent\n  - [x] Child\n```rust\nlet value = \"<safe>\";\n\tline_two();\n```\n$$\n\\myRichVector{x} &= 1\ny &= 2\n$$";
    c.apply_math_macros("\\myRichVector = \\mathbf{#1}")?;wait(&c).await?;
    inspector.text.grab_focus();inspector.text.buffer().set_text(source);inspector.font.grab_focus();wait(&c).await?;
    inspector.rich_panel.set_active(true);wait(&c).await?;
    inspector.code_font.set_font_desc(&gtk::pango::FontDescription::from_string("DejaVu Sans Mono"));wait(&c).await?;
    js(&c,"const t=document.querySelector('.rich-text');if(t.querySelectorAll('[data-equation]').length!==2||t.querySelectorAll('.katex-mathml').length!==2||t.querySelector('.math-error'))throw Error('Rich math was not typeset');if(!t.querySelector('pre').textContent.includes('<safe>')||t.querySelector('safe'))throw Error('Code was not literal');if(!t.querySelector('li ul li .task-check'))throw Error('Nested task list missing');if(!getComputedStyle(t.querySelector('pre')).fontFamily.includes('DejaVu Sans Mono')||getComputedStyle(t).fontFamily.includes('DejaVu Sans Mono'))throw Error('Code font is not independent');return true;").await?;
    let mut saves=vec![];collect::<adw::SplitButton>(c.window.upcast_ref(),&mut saves);if !saves.iter().any(|b|b.label().as_deref()==Some("Save")&&b.has_css_class("raised")){return Err("Save does not use the regular button surface".into());}
    let baseline=c.deck_snapshot();
    js(&c,"document.querySelector('.element').dispatchEvent(new MouseEvent('dblclick',{bubbles:true}));return true;").await?;
    if !c.workspace.borrow().stage.editing.get()||!inspector.inline_tools.is_visible(){return Err("Native rich-text editing toolbar missing".into());}
    js(&c,"if(document.querySelector('.direct-editor nav'))throw Error('Floating editor buttons remain');const e=window.activeTextEditor;const block=LecternInline.blocks(e.value).find(x=>x.type==='display-math');e.select(block.contentStart+2);if(!e.root.textContent.includes('$$'))throw Error('Display equation source is not editable');e.select(0);if(!e.root.querySelector('.rich-display-math .katex'))throw Error('Inactive equation did not typeset');e.value=e.value.replace('let value','let result');return true;").await?;
    inspector.inline_alignment.set_selected(1);glib::timeout_future(Duration::from_millis(250)).await;
    inspector.cancel_inline.emit_clicked();wait(&c).await?;if c.deck_snapshot()!=baseline{return Err("Rich source/alignment cancel did not restore exact deck".into());}
    js(&c,"document.querySelector('.element').dispatchEvent(new MouseEvent('dblclick',{bubbles:true}));window.activeTextEditor.select(0);return true;").await?;
    let inline=inspector.inline_format.iter().find(|(_,m)|m=="$").ok_or("Native Math action missing")?.0.clone();inline.emit_clicked();glib::timeout_future(Duration::from_millis(200)).await;
    js(&c,"if(!window.activeTextEditor.value.startsWith('$$'))throw Error('Native Math action did not edit current selection');window.activeTextEditor.root.dispatchEvent(new KeyboardEvent('keydown',{key:'z',ctrlKey:true,bubbles:true}));window.activeTextEditor.select(0);window.activeTextEditor.root.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true,cancelable:true}));if(!window.activeTextEditor.value.startsWith('  '))throw Error('Tab did not indent');window.activeTextEditor.root.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',shiftKey:true,bubbles:true,cancelable:true}));window.activeTextEditor.value=window.activeTextEditor.value.replace('let value','let result');return true;").await?;
    inspector.inline_alignment.set_selected(2);glib::timeout_future(Duration::from_millis(200)).await;inspector.finish_inline.emit_clicked();wait(&c).await?;
    js(&c,"if(getComputedStyle(document.querySelector('.rich-display-math .katex-display > .katex')).textAlign!=='right')throw Error('Display math did not follow object alignment');return true;").await?;
    let edited=c.deck_snapshot();if edited==baseline{return Err("Rich editing session did not commit".into());}
    c.window.lookup_action("undo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=baseline{return Err("Rich session was not one exact document undo".into());}
    c.window.lookup_action("redo").unwrap().activate(None);wait(&c).await?;if c.deck_snapshot()!=edited{return Err("Rich session redo differs".into());}
    let folder=crate::verification::directory().map_err(|e|e.to_string())?.join(format!(".cache/v12-rich-{}",lectern::model::new_id()));std::fs::create_dir(&folder).map_err(|e|e.to_string())?;
    let saved=lectern::project::create_named(&folder,&edited)?;if lectern::project::load(&saved.location.directory)?.deck!=edited{return Err("Rich source/style save-reopen differs".into());}
    let checked=std::process::Command::new(std::env::current_exe().map_err(|e|e.to_string())?).arg("--check-project").arg(&saved.location.directory).output().map_err(|e|e.to_string())?;if !checked.status.success(){return Err("Fresh-process rich validation failed".into());}
    capture(&c,&folder.join("save-and-rich-text.png")).await?;
    js(&c,"document.querySelector('.element').dispatchEvent(new MouseEvent('dblclick',{bubbles:true}));const block=LecternInline.blocks(window.activeTextEditor.value).find(x=>x.type==='code-block');window.activeTextEditor.select(block.contentStart);if(!getComputedStyle(window.activeTextEditor.root.querySelector('.rich-code')).fontFamily.includes('DejaVu Sans Mono'))throw Error('Active code lost its font');return true;").await?;
    capture(&c,&folder.join("native-editing-toolbar.png")).await?;
    inspector.cancel_inline.emit_clicked();wait(&c).await?;
    c.export_path(folder.join("rich.html"),false).await?;c.export_path(folder.join("rich.pdf"),true).await?;
    let portable=crate::export_ui::Renderer::file(&folder.join("rich.html")).await?;
    portable.view.call_async_javascript_function_future("const rich=document.querySelector('.rich-text');if(Math.abs(rich.getBoundingClientRect().height-rich.parentElement.getBoundingClientRect().height)>1||getComputedStyle(rich.querySelector('.katex-display > .katex')).textAlign!=='right')throw Error('Frozen rich geometry/alignment differs');if(document.querySelectorAll('.katex-mathml').length!==2||!document.querySelector('.rich-code')||document.querySelector('.math-error,.direct-editor,iframe'))throw Error('Frozen rich rendering differs');return true;",None,None,None).await.map_err(|e|e.to_string())?;
    if c.deck_snapshot()!=edited{return Err("Rich export changed document state".into());}
    eprintln!("1.2 RICH TEXT CHECK PASSED: {}",folder.display());Ok(())
 }.await;
 match result{Ok(())=>failed.set(false),Err(e)=>eprintln!("1.2 RICH TEXT CHECK FAILED: {e}")};c.finish_diagnostic();
});}
