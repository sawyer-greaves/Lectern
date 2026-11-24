//! Opt-in muted media diagnostic. Uses generated sources and app-only snapshots.
use std::{rc::Rc,cell::Cell,time::Duration};
use adw::{glib,prelude::*};use webkit6::prelude::*;
use crate::project_ui::ProjectWindow;
async fn wait(controller:&ProjectWindow)->Result<(),String>{
    for _ in 0..400{glib::timeout_future(Duration::from_millis(100)).await;let workspace=controller.workspace.borrow();if !controller.is_busy()&&!controller.figures_busy()&&workspace.prepared.get()&&workspace.stage.is_ready()&&!workspace.inspector.pending.get(){return Ok(());}}
    let w=controller.workspace.borrow();
    Err(format!("Video workspace did not settle: busy={} figures={} prepared={} ready={} navigating={} previewing={} pending={} error={} slide={} frozen={}",controller.is_busy(),controller.figures_busy(),w.prepared.get(),w.stage.is_ready(),w.stage.is_navigating(),w.stage.previewing.get(),w.inspector.pending.get(),w.inspector.error.text(),w.stage.index(),w.frozen.is_visible()))
}
async fn script(controller:&ProjectWindow,source:&str)->Result<(),String>{
    let view=controller.workspace.borrow().stage.view.clone();view.call_async_javascript_function_future(source,None,None,Some("lectern://app/video-check")).await.map_err(|error|error.to_string())?;glib::timeout_future(Duration::from_millis(150)).await;Ok(())
}
async fn capture(controller:&ProjectWindow,name:&str)->Result<(),String>{
    std::fs::create_dir_all(".cache/screenshots").map_err(|error|error.to_string())?;
    let view=controller.workspace.borrow().stage.view.clone();view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|error|error.to_string())?.save_to_png(format!(".cache/screenshots/{name}.png")).map_err(|error|error.to_string())
}
async fn video_frame(controller:&ProjectWindow)->Result<(),String>{
    script(controller,r#"
        const video=document.querySelector('video.preview-player');
        const canvas=document.createElement('canvas');canvas.width=video.videoWidth;canvas.height=video.videoHeight;
        const context=canvas.getContext('2d');context.drawImage(video,0,0);
        const pixels=context.getImageData(0,0,canvas.width,canvas.height).data;
        let dark=false,light=false;for(let i=0;i<pixels.length;i+=4){dark ||= pixels[i]<30;light ||= pixels[i]>200;}
        if(!dark||!light)throw Error('Decoded fixture video frame has no expected contrast: '+JSON.stringify({dark,light,time:video.currentTime,width:video.videoWidth,height:video.videoHeight,quality:video.getVideoPlaybackQuality(),sample:[...pixels.slice(0,16)]}));return true;
    "#).await
}
pub fn run(controller:&Rc<ProjectWindow>,failed:Rc<Cell<bool>>){
    let controller=controller.clone();glib::spawn_future_local(async move {
        let result:Result<(),String>=async{
            wait(&controller).await?;
            if std::env::var_os("LECTERN_VERIFY_VIDEO_REOPEN").is_some(){
                let last=controller.deck_snapshot().slides.len()-1;let list=controller.workspace.borrow().slides.clone();list.select_row(list.row_at_index(last as i32).as_ref());wait(&controller).await?;
                script(&controller,"const objects=[...document.querySelectorAll('.video-element')];if(objects.length!==4||objects.some(object=>!object.querySelector('img').naturalWidth))throw Error('Reopened posters missing');objects.find(object=>object.dataset.kind==='mp4').querySelector('button').click();return true;").await?;
                script(&controller,"const video=document.querySelector('video.preview-player');for(let i=0;i<60&&video.readyState<2&&!video.error;i++)await new Promise(resolve=>setTimeout(resolve,100));if(video.error||video.readyState<2||!video.muted)throw Error('Cold MP4 reopen');await video.play();await new Promise(resolve=>setTimeout(resolve,250));if(!video.currentTime)throw Error('Cold video did not advance');return true;").await?;
                video_frame(&controller).await?;capture(&controller,"video-reopened").await?;script(&controller,"window.closeMediaPreview();return true;").await?;return Ok(());
            }
            let root=crate::verification::directory().map_err(|error|format!("Video diagnostic working directory: {error}"))?;
            let parent=root.join(".cache").join(format!("video-check-{}",lectern::model::new_id()));std::fs::create_dir(&parent).map_err(|error|error.to_string())?;
            let source=parent.join("sources");std::fs::create_dir(&source).map_err(|error|error.to_string())?;
            for name in ["video.gif","video.webm","video.mp4"]{std::fs::copy(root.join("tests/fixtures").join(name),source.join(name)).map_err(|error|error.to_string())?;}
            let add=controller.workspace.borrow().inspector.add_slide.clone();add.emit_clicked();wait(&controller).await?;
            controller.set_video_path(source.join("video.gif"),false).await?;wait(&controller).await?;
            script(&controller,"if(document.querySelector('.video-element')?.dataset.kind!=='gif'||document.querySelector('img.video-poster')?.naturalWidth!==2)throw Error('GIF poster');document.querySelector('.preview-video').click();return true;").await?;
            script(&controller,"await document.querySelector('img.preview-player').decode();return true;").await?;
            async fn center_pixel(controller:&ProjectWindow)->Result<[u8;4],String>{
                let view=controller.workspace.borrow().stage.view.clone();let texture=view.snapshot_future(webkit6::SnapshotRegion::Visible,webkit6::SnapshotOptions::NONE).await.map_err(|error|error.to_string())?;
                let (width,height)=(texture.width() as usize,texture.height() as usize);let mut pixels=vec![0;width*height*4];texture.download(&mut pixels,width*4);
                let i=((height/2)*width+width/2)*4;Ok(pixels[i..i+4].try_into().unwrap())
            }
            let first=center_pixel(&controller).await?;let mut changed=false;
            for _ in 0..12{glib::timeout_future(Duration::from_millis(150)).await;if center_pixel(&controller).await?!=first{changed=true;break;}}
            if !changed{return Err("GIF rendered frames did not animate".into());}
            if !controller.workspace.borrow().stage.previewing.get()||controller.workspace.borrow().slides.is_sensitive(){return Err("Preview did not protect editing/navigation".into());}
            capture(&controller,"video-gif-preview").await?;eprintln!("VIDEO CHECK: GIF rendered animation and preview gating passed");
            script(&controller,"window.closeMediaPreview();return true;").await?;wait(&controller).await?;
            controller.set_video_path(source.join("video.webm"),false).await?;wait(&controller).await?;
            script(&controller,"document.querySelectorAll('.preview-video')[1].click();return true;").await?;
            script(&controller,r#"
                const video=document.querySelector('video.preview-player');
                for(let i=0;i<60&&video.readyState<2&&!video.error;i++)await new Promise(resolve=>setTimeout(resolve,100));
                if(video.error)throw Error('WebM playback: '+video.error.code+' '+video.error.message);
                if(video.readyState<2||!video.videoWidth||!video.muted)throw Error('WebM not ready/muted');
                await video.play();const before=video.currentTime;await new Promise(resolve=>setTimeout(resolve,350));if(video.currentTime<=before)throw Error('WebM did not advance');return true;
            "#).await?;video_frame(&controller).await?;capture(&controller,"video-webm-preview").await?;eprintln!("VIDEO CHECK: muted WebM playback and decoded frame passed");
            script(&controller,"window.closeMediaPreview();return true;").await?;wait(&controller).await?;
            controller.set_video_path(source.join("video.mp4"),false).await?;wait(&controller).await?;
            let inspector=controller.workspace.borrow().inspector.clone();inspector.video_loop.set_active(true);wait(&controller).await?;
            let before=controller.deck_snapshot();
            script(&controller,"document.querySelectorAll('.preview-video')[2].click();return true;").await?;
            script(&controller,r#"
                const video=document.querySelector('video.preview-player');
                for(let i=0;i<60&&video.readyState<2&&!video.error;i++)await new Promise(resolve=>setTimeout(resolve,100));
                if(video.error)throw Error('MP4 playback: '+video.error.code+' '+video.error.message);
                if(video.readyState<2||video.videoWidth!==160||!video.muted||!video.loop)throw Error('MP4 metadata/settings');
                await video.play();await new Promise(resolve=>setTimeout(resolve,300));if(!video.currentTime)throw Error('MP4 did not advance');
                video.pause();const target=Math.min(1,video.duration/2);
                const sought=new Promise(resolve=>video.addEventListener('seeked',resolve,{once:true}));video.currentTime=target;
                await Promise.race([sought,new Promise((_,reject)=>setTimeout(()=>reject(Error('MP4 seek timeout')),5000))]);
                if(Math.abs(video.currentTime-target)>.15)throw Error('MP4 seeking failed: '+JSON.stringify({time:video.currentTime,target,duration:video.duration,seeking:video.seeking}));return true;
            "#).await?;video_frame(&controller).await?;capture(&controller,"video-mp4-preview").await?;crate::verification::snapshot_after_frame(&controller.window,"video-native-preview").await?;eprintln!("VIDEO CHECK: muted MP4 playback, decoded frame, loop setting and seek completed");
            script(&controller,"document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));return true;").await?;wait(&controller).await?;
            eprintln!("VIDEO CHECK: Escape returned from preview");
            if controller.deck_snapshot()!=before||controller.workspace.borrow().stage.previewing.get(){return Err("Playback changed saved deck or stayed active".into());}
            script(&controller,"document.querySelectorAll('.preview-video')[2].click();window.closeMediaPreview();document.querySelectorAll('.preview-video')[1].click();return true;").await?;
            script(&controller,"const video=document.querySelector('video.preview-player');for(let i=0;i<60&&video.readyState<2&&!video.error;i++)await new Promise(resolve=>setTimeout(resolve,100));if(video.error||video.readyState<2)throw Error('Rapid preview cancellation/reopen');window.closeMediaPreview();return true;").await?;wait(&controller).await?;

            eprintln!("VIDEO CHECK: rapid preview close/reopen completed");
            let asset=match &before.slides.last().unwrap().elements.last().unwrap().content{lectern::model::Content::Video{asset_id,..}=>asset_id.clone(),_=>return Err("No selected MP4".into())};
            let revision=controller.workspace.borrow().stage.figures.borrow().get(&asset).unwrap().image.as_ref().unwrap().revision.clone();
            let bytes=std::fs::read(source.join("video.mp4")).map_err(|error|error.to_string())?;std::fs::write(source.join("video.mp4"),bytes).map_err(|error|error.to_string())?;
            glib::timeout_future(Duration::from_millis(1100)).await;wait(&controller).await?;
            eprintln!("VIDEO CHECK: source refresh settled");
            let refreshed=controller.workspace.borrow().stage.figures.borrow().get(&asset).and_then(|view|view.image.as_ref()).map(|image|image.revision.clone());
            if refreshed.as_deref()==Some(&revision)||controller.deck_snapshot()!=before{return Err("Video refresh did not update revision without geometry changes".into());}
            std::fs::rename(source.join("video.mp4"),source.join("held.mp4")).map_err(|error|error.to_string())?;
            glib::timeout_future(Duration::from_millis(1100)).await;wait(&controller).await?;
            script(&controller,"if(!document.querySelector('.figure-placeholder')?.textContent.includes('missing'))throw Error('Missing video placeholder');return true;").await?;
            std::fs::rename(source.join("held.mp4"),source.join("video.mp4")).map_err(|error|error.to_string())?;
            glib::timeout_future(Duration::from_millis(1100)).await;wait(&controller).await?;
            if controller.deck_snapshot()!=before{return Err("Video source recovery changed deck".into());}

            controller.window.lookup_action("copy-object").unwrap().activate(None);controller.window.lookup_action("paste-object").unwrap().activate(None);wait(&controller).await?;
            controller.window.lookup_action("undo").unwrap().activate(None);wait(&controller).await?;
            if controller.deck_snapshot()!=before{return Err("Video clipboard undo differed".into());}
            controller.window.lookup_action("redo").unwrap().activate(None);wait(&controller).await?;
            let deck=controller.deck_snapshot();let last=deck.slides.len()-1;let rect=deck.slides[last].elements.last().unwrap().rect;
            script(&controller,"const element=[...document.querySelectorAll('.element')].at(-1);element.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,button:0,pointerId:92}));document.querySelector('.slide').dispatchEvent(new PointerEvent('pointerup',{bubbles:true,pointerId:92}));return true;").await?;

            controller.set_video_path(source.join("video.webm"),true).await?;wait(&controller).await?;
            if controller.deck_snapshot().slides[last].elements.last().unwrap().rect!=rect{return Err("Video relink changed geometry".into());}
            let mut saved=controller.deck_snapshot();saved.title="Video project".into();let expected=saved.clone();let saved=lectern::project::create_named(&parent,&saved)?;
            if lectern::project::load(&saved.location.directory)?.deck!=expected{return Err("Video save/reopen differs".into());}
            capture(&controller,"video-posters").await?;
            eprintln!("VIDEO FIXTURE: {}",saved.location.directory.display());
            Ok(())
        }.await;
        match result{Ok(())=>{failed.set(false);eprintln!("VIDEO CHECK PASSED");},Err(error)=>{let _=capture(&controller,"video-failure").await;eprintln!("VIDEO CHECK FAILED: {error}");}}
        controller.finish_diagnostic();
    });
}
