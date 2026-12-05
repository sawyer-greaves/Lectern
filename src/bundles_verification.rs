//! App-only checks of generated demo sources and bundled presentation designs.
use crate::{
    presenter_verification::{collect, js},
    project_ui::ProjectWindow,
    v15_verification::wait,
};
use adw::{glib, gtk, prelude::*};
use lectern::{customization, model::*, project};
use std::{cell::Cell, rc::Rc, time::Duration};

pub fn fixture() -> project::Loaded {
    let root = crate::verification::directory()
        .unwrap()
        .join(format!(".cache/bundles-{}", new_id()));
    let mut deck = lectern::demo::prepare(&root).unwrap();
    if std::env::var_os("LECTERN_VERIFY_1_7_POLISH").is_some(){
        let mut theme=lectern::design_authoring::theme(&deck);theme.id="polish-theme".into();theme.name="Custom theme".into();
        let mut template=lectern::design_authoring::template(&deck);template.id="polish-template".into();template.name="Custom template".into();
        deck.designs.palettes.push(theme);deck.designs.templates.push(template);
    }
    project::save(&root, &deck, None).unwrap();
    eprintln!("BUNDLES FIXTURE: {}", root.display());
    project::load(&root).unwrap()
}
pub fn run(controller: &Rc<ProjectWindow>, failed: Rc<Cell<bool>>) {
    let c = controller.clone();
    glib::spawn_future_local(async move {
        let result:Result<(),String>=async {
            wait(&c).await?;
            if std::env::var_os("LECTERN_VERIFY_1_7_POLISH").is_some(){return crate::v17_polish_verification::run(&c).await;}
            let directory=c.project_directory().ok_or("Missing fixture directory")?;
            let original=c.deck_snapshot();
            if c.workspace.borrow().previews.iter().any(|p|p.paintable().is_none()){return Err("Missing demo thumbnail".into());}
            for index in 0..original.slides.len() {
                let list=c.workspace.borrow().slides.clone();
                list.select_row(list.row_at_index(index as i32).as_ref());
                wait(&c).await?;
                let view=c.workspace.borrow().stage.view.clone();
                js(&view,"const bad=[...document.querySelectorAll('.text-element')].filter(e=>e.scrollHeight>e.parentElement.clientHeight+2||e.scrollWidth>e.parentElement.clientWidth+2);if(bad.length)throw Error('Clipped text: '+bad.map(e=>e.textContent.slice(0,60)));const missing=[...document.querySelectorAll('img')].filter(e=>!e.complete||!e.naturalWidth);if(missing.length)throw Error('Missing image');if(document.querySelector('.citation-missing'))throw Error('Unresolved citation');if(document.documentElement.dataset.renderState!=='ready')throw Error('Render not ready');return true;").await.map_err(|e|format!("Demo slide {}: {e}",index+1))?;
                if [0,9,10,11,12,14].contains(&index) {
                    crate::verification::snapshot_after_frame(&c.window,&format!("bundles-demo-{}-{}",index+1,std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default())).await?;
                }
            }
            c.export_path(directory.join("demo.html"),false).await?;
            c.export_path(directory.join("demo.pdf"),true).await?;
            c.zip_path(directory.join("demo.zip")).await?;
            if c.deck_snapshot()!=original {return Err("Export changed demo".into());}
            eprintln!("DEMO ALL SLIDES / HTML / PDF / ZIP PASSED");
            for (name,template,theme) in [("lectern","academic","lectern-default"),("top","lectern-top-roadmap","lectern-default"),("plum","lectern-top-roadmap","midnight-plum"),("sand","lectern-top-roadmap","warm-sand")] {
                let mut deck=Deck::blank();
                deck.title="A presentation, your way".into();deck.template.institution="LECTERN".into();deck.template.department="Research & teaching".into();deck.template.date="November 2026".into();
                deck.sections=vec![Section{id:"intro".into(),title:"Introduction".into()},Section{id:"results".into(),title:"Results".into()},Section{id:"conclusion".into(),title:"Conclusion".into()}];
                deck.slides[0].section_id=Some("results".into());
                deck.designs=customization::bundled_designs();deck.template.id=template.into();deck.theme_id=theme.into();
                let mut e=customization::new_element(&deck,false);e.rect=Rect{x:80.,y:260.,width:1100.,height:240.};
                if let Content::Text{text,style}=&mut e.content{*text="Your ideas take the stage\n\nClear type, shared branding and a roadmap that follows your talk.".into();style.font_size=32.;}
                deck.slides[0].elements.push(e);
                let path=directory.join(name);std::fs::create_dir(&path).map_err(|e|e.to_string())?;project::save(&path,&deck,None)?;
                c.open_path(path);wait(&c).await?;
                if c.workspace.borrow().previews.iter().any(|p|p.paintable().is_none()){return Err(format!("Missing {name} thumbnail"));}
                let view=c.workspace.borrow().stage.view.clone();
                js(&view,"const parts=[...document.querySelectorAll('[data-component]')];if(parts.some(e=>e.dataset.component==='Section indicator'))throw Error('Unexpected section indicator');for(const kind of ['Presentation title','Date','Logo','Roadmap'])if(!parts.some(e=>e.dataset.component===kind))throw Error('Missing '+kind);const logo=document.querySelector('.default-app-logo');if(!logo||!logo.complete||!logo.naturalWidth)throw Error('Default icon missing');const text=parts.filter(e=>!['Roadmap','Logo','Divider'].includes(e.dataset.component));if(text.some(e=>e.firstElementChild.scrollWidth>e.firstElementChild.clientWidth+2))throw Error('Clipped branding');return true;").await?;
                if name!="lectern" {js(&view,"const road=document.querySelector('[data-component=Roadmap]').getBoundingClientRect(),head=document.querySelector('[data-component=Institution]').getBoundingClientRect();if(road.bottom>head.top)throw Error('Roadmap is not above header');return true;").await?;}
                crate::verification::snapshot_after_frame(&c.window,&format!("bundles-{name}-{}",std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default())).await?;
                c.export_path(directory.join(format!("{name}.html")),false).await?;
            }
            let w=c.window.clone();let deck=c.deck_snapshot();
            let editing=glib::spawn_future_local(async move{crate::citations_ui::edit(&w,&deck,None,"Invalid BibTeX: expected a closing brace.".into()).await});
            glib::timeout_future(Duration::from_millis(400)).await;
            let dialog=c.window.visible_dialog().ok_or("Citations missing")?;
            let mut labels=vec![];collect::<gtk::Label>(dialog.upcast_ref(),&mut labels);
            let label=labels.into_iter().find(|l|l.widget_name()=="citations-source-status").ok_or("Source status missing")?;
            if !label.has_css_class("error") {return Err("Bibliography failure is not styled as error".into());}
            crate::verification::snapshot_after_frame(&c.window,&format!("bundles-bib-error-{}",std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default())).await?;
            dialog.close();if editing.await.map_err(|e|e.to_string())?.is_some(){return Err("Cancel returned settings".into());}
            eprintln!("BUNDLED TEMPLATES / THEMES / BIB ERROR PASSED");
            Ok(())
        }.await;
        match result {
            Ok(()) => {
                failed.set(false);
                eprintln!("BUNDLES CHECK PASSED");
            }
            Err(e) => eprintln!("BUNDLES CHECK FAILED: {e}"),
        }
        if let Some(d) = c.window.visible_dialog() {
            d.force_close();
        }
        c.finish_diagnostic();
    });
}
