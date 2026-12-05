//! Opt-in generated offline export diagnostic; output stays in .cache.
use std::{cell::Cell,rc::Rc,time::Duration};
use adw::{glib,gtk::{self,gdk_pixbuf,prelude::*}};
use webkit6::prelude::*;
use crate::project_ui::ProjectWindow;
async fn script(renderer:&crate::export_ui::Renderer,source:&str)->Result<(),String>{
    renderer.view.call_async_javascript_function_future(source,None,None,None).await.map_err(|e|e.to_string())?;glib::timeout_future(Duration::from_millis(180)).await;Ok(())
}
async fn inspect_html(path:&std::path::Path)->Result<(),String>{
    let renderer=crate::export_ui::Renderer::file(path).await?;
    let window=gtk::Window::builder().title("Lectern export diagnostic").default_width(1280).default_height(720).child(&renderer.view).build();window.present();
    glib::timeout_future(Duration::from_millis(400)).await;
    let result:Result<(),String>=async {
        script(&renderer,"if(document.querySelectorAll('.slide').length!==5||document.querySelectorAll('.katex').length<4)throw Error('Reopened slides/math');if(document.querySelector('.layout-aids,.resize-handle,.direct-editor'))throw Error('Editor chrome leaked');document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true}));if(document.querySelector('#slide-count').textContent!=='2 / 5')throw Error('HTML navigation');return true;").await?;
        for index in [0,3,4] {
            script(&renderer,&format!("window.lecternShow({index});return true;")).await?;
            renderer.view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|e|e.to_string())?.save_to_png(path.parent().unwrap().join(format!("html-slide-{}.png",index+1))).map_err(|e|e.to_string())?;
        }
        for kind in ["webm","mp4"] {
            script(&renderer,&format!("document.querySelector('.video-element[data-kind=\"{kind}\"] .play-media').click();return true;")).await?;
            script(&renderer,r#"
                const video=document.querySelector('video.reveal-player');
                for(let i=0;i<60&&video.readyState<2&&!video.error;i++)await new Promise(resolve=>setTimeout(resolve,100));
                if(video.error||video.readyState<2||!video.muted)throw Error('Frozen media readiness');await video.play();await new Promise(resolve=>setTimeout(resolve,300));
                if(!video.currentTime)throw Error('Frozen media did not advance');
                const canvas=document.createElement('canvas');canvas.width=video.videoWidth;canvas.height=video.videoHeight;const context=canvas.getContext('2d');context.drawImage(video,0,0);
                if(!context.getImageData(0,0,canvas.width,canvas.height).data.some((value,i)=>i%4===0&&value>200))throw Error('Frozen media frame absent');
                document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));if(document.querySelector('.reveal-player,.reveal-media-fullscreen'))throw Error('Media cleanup');return true;
            "#).await?;
        }
        script(&renderer,"window.lecternShow(4);document.querySelector('.video-element[data-kind=gif] .play-media').click();await document.querySelector('img.reveal-player').decode();return true;").await?;
        async fn pixel(renderer:&crate::export_ui::Renderer)->Result<[u8;4],String>{let texture=renderer.view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|e|e.to_string())?;let(w,h)=(texture.width() as usize,texture.height() as usize);let mut data=vec![0;w*h*4];texture.download(&mut data,w*4);let n=((h/2)*w+w/2)*4;Ok(data[n..n+4].try_into().unwrap())}
        let first=pixel(&renderer).await?;let mut changed=false;for _ in 0..12{glib::timeout_future(Duration::from_millis(150)).await;if pixel(&renderer).await?!=first{changed=true;break;}}
        if !changed{return Err("Frozen GIF rendered frames did not animate".into());}
        script(&renderer,"document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));return true;").await?;
        if !renderer.embedded_only(){return Err("Standalone HTML requested external resources".into());}
        Ok(())
    }.await;
    window.destroy();result
}
pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){
    let controller=controller.clone();glib::spawn_future_local(async move {
        let result:Result<(),String>=async{
            for _ in 0..600{glib::timeout_future(Duration::from_millis(100)).await;let workspace=controller.workspace.borrow();if workspace.prepared.get()&&workspace.stage.is_ready()&&!controller.figures_busy(){break;}}
            if let Some(path)=std::env::var_os("LECTERN_VERIFY_EXPORT_REOPEN") {inspect_html(std::path::Path::new(&path)).await?;return Ok(());}
            let folder=crate::verification::directory().map_err(|e|format!("Export diagnostic working directory: {e}"))?.join(".cache").join(format!("export-check-{}",lectern::model::new_id()));std::fs::create_dir(&folder).map_err(|e|e.to_string())?;
            let sources=folder.join("sources");std::fs::create_dir(&sources).map_err(|e|e.to_string())?;
            let root=crate::verification::directory().map_err(|e|format!("Export diagnostic working directory: {e}"))?;
            let image=gdk_pixbuf::Pixbuf::new(gdk_pixbuf::Colorspace::Rgb,false,8,400,180).ok_or("Image allocation")?;image.fill(0x3584e4ff);
            image.savev(sources.join("figure.png"),"png",&[]).map_err(|e|e.to_string())?;
            image.savev(sources.join("figure.jpg"),"jpeg",&[]).map_err(|e|e.to_string())?;
            std::fs::write(sources.join("figure.svg"),r##"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="180"><rect width="400" height="180" fill="#3f796b"/><path d="M20 160L120 20L200 100L380 20" stroke="white" fill="none" stroke-width="5"/></svg>"##).map_err(|e|e.to_string())?;
            for name in ["figure.pdf","video.gif","video.webm","video.mp4"]{std::fs::copy(root.join("tests/fixtures").join(name),sources.join(name)).map_err(|e|e.to_string())?;}
            let mut deck=lectern::samples::deck();deck.title="Export fixture".into();deck.template.institution="Frozen University".into();deck.template.department="Offline methods".into();deck.math_macros.insert("\\myExportVector".into(),"\\mathbf{#1}".into());
            for (n,names) in [["figure.png","figure.jpg","figure.svg","figure.pdf"].as_slice(),["video.gif","video.webm","video.mp4"].as_slice()].iter().enumerate(){
                let mut slide=lectern::model::Slide{appearances:Vec::new(),notes:String::new(),id:lectern::model::new_id(),title:format!("Frozen assets {}",n+1),section_id:Some(deck.sections[n].id.clone()),elements:Vec::new()};
                for (i,name) in names.iter().enumerate(){
                    let video=name.starts_with("video");let asset=if video{lectern::video::asset_for_path(&sources.join(name),None)}else{lectern::figures::asset_for_path(&sources.join(name),None)}?;
                    if *name=="figure.svg" {deck.template.logo_asset_id=Some(asset.id.clone());}
                    slide.elements.push(lectern::model::Element{id:lectern::model::new_id(),rect:lectern::model::Rect{x:80.0+(i%2) as f64*570.0,y:140.0+(i/2) as f64*225.0,width:490.0,height:210.0},content:if video{lectern::model::Content::Video{asset_id:asset.id.clone(),playback:Default::default()}}else{lectern::model::Content::Figure{asset_id:asset.id.clone()}}});deck.assets.push(asset);
                }deck.slides.push(slide);
            }
            deck.slides[0].elements.push(lectern::model::Element{id:lectern::model::new_id(),rect:lectern::model::Rect{x:80.0,y:610.0,width:800.0,height:30.0},content:lectern::model::Content::Text{text:"**Frozen font** and $\\myExportVector{x} \\in \\R^n$".into(),style:lectern::model::TextStyle{font_size:18.0,..Default::default()}}});
            let project=lectern::project::create_named(&folder,&deck)?;controller.open_path(project.location.directory);
            for _ in 0..600{glib::timeout_future(Duration::from_millis(100)).await;let workspace=controller.workspace.borrow();if workspace.prepared.get()&&workspace.stage.is_ready()&&!controller.is_busy()&&!controller.figures_busy(){break;}}
            let before=controller.deck_snapshot();
            controller.export_path(folder.join("presentation.html"),false).await?;
            controller.export_path(folder.join("presentation.pdf"),true).await?;
            if before!=controller.deck_snapshot(){return Err("Export mutated the authoritative deck.".into());}
            let original_pdf=std::fs::read(folder.join("presentation.pdf")).map_err(|e|e.to_string())?;
            if controller.export_path(sources.join("../sources/figure.pdf"),true).await.is_ok(){return Err("Linked PDF source could be overwritten through a path alias".into());}
            let mut invalid=before.clone();
            if let Some(object)=invalid.slides[0].elements.iter_mut().find(|object|matches!(object.content,lectern::model::Content::Math{..})) {if let lectern::model::Content::Math{latex,..}=&mut object.content {*latex="\\frac{".into();}}
            let invalid_html=lectern::export::Snapshot::freeze(&invalid,None)?.html(false)?;
            match crate::export_ui::Renderer::load(&invalid_html).await {Err(error) if error.contains("equation")=>(),_=>return Err("Invalid math did not block export preparation".into())}
            if std::fs::read(folder.join("presentation.pdf")).map_err(|e|e.to_string())?!=original_pdf{return Err("Failed preparation changed a prior output".into());}
            inspect_html(&folder.join("presentation.html")).await?;
            eprintln!("EXPORT FIXTURE: {}",folder.display());Ok(())
        }.await;
        match result{Ok(())=>{failed.set(false);eprintln!("EXPORT CHECK PASSED");},Err(error)=>eprintln!("EXPORT CHECK FAILED: {error}")};controller.finish_diagnostic();
    });
}
