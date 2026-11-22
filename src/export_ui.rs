//! A separate ephemeral renderer validates exports without disturbing the editor.
use std::{cell::{Cell,RefCell},path::Path,rc::Rc,time::Duration};
use adw::{gio,glib,gtk,prelude::*};
use webkit6::prelude::*;

pub struct Renderer {pub view:webkit6::WebView,external:Rc<Cell<bool>>}
impl Renderer {
    pub fn embedded_only(&self)->bool {!self.external.get()}
    pub async fn load(html:&str)->Result<Self,String>{Self::load_at(html,None).await}
    pub async fn file(path:&Path)->Result<Self,String>{Self::load_at("",Some(path)).await}
    async fn load_at(html:&str,file:Option<&Path>)->Result<Self,String>{
        let session=webkit6::NetworkSession::new_ephemeral();session.connect_download_started(|_,download|download.cancel());
        let settings=webkit6::Settings::builder().enable_javascript(true).enable_media(true).media_playback_requires_user_gesture(false)
            .print_backgrounds(true).allow_file_access_from_file_urls(false).allow_universal_access_from_file_urls(false).enable_html5_local_storage(false)
            .enable_webrtc(false).enable_media_stream(false).enable_webaudio(false).enable_webgl(false).javascript_can_access_clipboard(false).javascript_can_open_windows_automatically(false).build();
        let view=webkit6::WebView::builder().network_session(&session).settings(&settings).build();
        crate::interactive_ui::offline_filter(&view).await?;
        view.connect_create(|_,_|None);view.connect_script_dialog(|_,dialog|{dialog.close();true});
        view.connect_permission_request(|_,request|{request.deny();true});
        let allowed=file.map(|path|gio::File::for_path(path).uri().to_string()).unwrap_or_else(||"about:blank".into());
        let external=Rc::new(Cell::new(false));let observed=external.clone();let initial=allowed.clone();
        view.connect_resource_load_started(move |_,_,request| {
            if request.uri().is_some_and(|uri|uri.as_str()!=initial && !uri.starts_with("data:") && !uri.starts_with("blob:")){observed.set(true);}
        });
        view.connect_decide_policy(move |_,decision,kind|{
            if kind==webkit6::PolicyDecisionType::NavigationAction {
                let uri=decision.downcast_ref::<webkit6::NavigationPolicyDecision>().and_then(|v|v.navigation_action()).and_then(|v|v.request()).and_then(|r|r.uri());
                if uri.as_deref()!=Some(allowed.as_str()) && !uri.as_deref().is_some_and(|u|u.starts_with("blob:")){decision.ignore();return true;}
            }false
        });
        let finished=Rc::new(Cell::new(false));let done=finished.clone();
        view.connect_load_changed(move |_,event|{if event==webkit6::LoadEvent::Finished{done.set(true);}});
        let failure=Rc::new(RefCell::new(None));let failed=failure.clone();
        view.connect_load_failed(move |_,_,_,error|{*failed.borrow_mut()=Some(error.to_string());false});
        if let Some(path)=file {view.load_uri(gio::File::for_path(path).uri().as_str());}else{view.load_html(html,None);}
        for tick in 0..600 {
            if let Some(error)=failure.borrow_mut().take(){return Err(format!("Export renderer: {error}"));}
            if finished.get(){break;}
            if tick==599{return Err("Export renderer timed out loading the frozen snapshot.".into());}
            glib::timeout_future(Duration::from_millis(100)).await;
        }
        // Bound readiness (font/media decoding and math) independently of loading.
        view.call_async_javascript_function_future("return await Promise.race([window.exportReady,new Promise((_,reject)=>setTimeout(()=>reject(Error('Export assets timed out')),30000))]);",None,None,None).await.map_err(|error|format!("Cannot prepare export: {error}"))?;
        if external.get(){return Err("Export requested a resource outside the frozen snapshot.".into());}
        Ok(Self{view,external})
    }
    pub async fn pdf(&self,path:&Path,width:u32,height:u32,pages:usize)->Result<Vec<u8>,String>{
        let operation=webkit6::PrintOperation::new(&self.view);
        let setup=gtk::PageSetup::new();let paper=gtk::PaperSize::new_custom("lectern-slide","Lectern slide",width as f64*0.75,height as f64*0.75,gtk::Unit::Points);
        setup.set_paper_size(&paper);setup.set_top_margin(0.0,gtk::Unit::Points);setup.set_bottom_margin(0.0,gtk::Unit::Points);setup.set_left_margin(0.0,gtk::Unit::Points);setup.set_right_margin(0.0,gtk::Unit::Points);
        operation.set_page_setup(&setup);
        let settings=gtk::PrintSettings::new();settings.set_printer("Print to File");settings.set("output-file-format",Some("pdf"));settings.set("output-uri",Some(gio::File::for_path(path).uri().as_str()));
        settings.set("print-backgrounds",Some("true"));settings.set("print-background-images",Some("true"));settings.set("print-background-colors",Some("true"));settings.set_use_color(true);settings.set_resolution(144);settings.set_scale(100.0);settings.set_n_copies(1);settings.set_number_up(1);settings.set_paper_size(&paper);
        operation.set_print_settings(&settings);
        let done=Rc::new(Cell::new(false));let flag=done.clone();operation.connect_finished(move |_|flag.set(true));
        let failure=Rc::new(RefCell::new(None));let failed=failure.clone();operation.connect_failed(move |_,error|{*failed.borrow_mut()=Some(error.to_string());});
        operation.print();
        for tick in 0..900 {
            if let Some(error)=failure.borrow_mut().take(){return Err(format!("PDF export failed: {error}"));}
            if done.get(){break;}if tick==899{return Err("PDF export timed out. Previous output was preserved.".into());}
            glib::timeout_future(Duration::from_millis(100)).await;
        }
        let bytes=lectern::export::read_regular(path,512*1024*1024)?;
        lectern::export_vector::verify_pdf(&bytes,pages,width as f64*0.75,height as f64*0.75)?;Ok(bytes)
    }
}
