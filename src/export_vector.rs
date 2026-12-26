//! Convert untrusted SVG/PDF into Cairo-generated, self-contained vector SVG.
use std::{ffi::{c_void,c_char},ptr};
use adw::{glib::{self,translate::*},gtk::cairo};
type Obj=*mut glib::gobject_ffi::GObject;
#[link(name="librsvg-2.so.2",kind="dylib",modifiers="+verbatim")]
unsafe extern "C" {
    fn rsvg_handle_new_from_data(data:*const u8,len:usize,error:*mut *mut glib::ffi::GError)->Obj;
    fn rsvg_handle_render_document(handle:Obj,cr:*mut cairo::ffi::cairo_t,rect:*const Rectangle,error:*mut *mut glib::ffi::GError)->i32;
}
#[link(name="libpoppler-glib.so.8",kind="dylib",modifiers="+verbatim")]
unsafe extern "C" {
    fn poppler_document_new_from_bytes(bytes:*mut glib::ffi::GBytes,password:*const c_char,error:*mut *mut glib::ffi::GError)->Obj;
    fn poppler_document_get_n_pages(document:Obj)->i32;
    fn poppler_document_get_page(document:Obj,index:i32)->Obj;
    fn poppler_page_get_size(page:Obj,width:*mut f64,height:*mut f64);
    fn poppler_page_render_for_printing(page:Obj,cr:*mut cairo::ffi::cairo_t);
}
#[link(name="libcairo.so.2",kind="dylib",modifiers="+verbatim")]
unsafe extern "C" {fn cairo_svg_surface_create_for_stream(write:Option<unsafe extern "C" fn(*mut c_void,*const u8,u32)->i32>,closure:*mut c_void,width:f64,height:f64)->*mut cairo::ffi::cairo_surface_t;}
#[repr(C)]struct Rectangle{x:f64,y:f64,width:f64,height:f64}
struct Object(Obj);impl Drop for Object{fn drop(&mut self){unsafe{glib::gobject_ffi::g_object_unref(self.0);}}}
fn discard(error:*mut glib::ffi::GError){if !error.is_null(){let _:glib::Error=unsafe{from_glib_full(error)};}}
unsafe extern "C" fn write(closure:*mut c_void,bytes:*const u8,len:u32)->i32 {
    let output=unsafe{&mut *(closure as *mut Vec<u8>)};
    if output.len()+len as usize>64*1024*1024{return 11;}
    output.extend_from_slice(unsafe{std::slice::from_raw_parts(bytes,len as usize)});0
}
pub fn convert(bytes:&[u8],pdf:bool,width:f64,height:f64)->Result<Vec<u8>,String>{
    convert_sized(bytes, pdf, width, height).map(|(svg, _, _)| svg)
}
pub(crate) fn convert_sized(bytes:&[u8],pdf:bool,width:f64,height:f64)->Result<(Vec<u8>,f64,f64),String>{
    let mut error=ptr::null_mut();let owned=glib::Bytes::from_owned(bytes.to_vec());
    let object=if pdf {unsafe{poppler_document_new_from_bytes(owned.to_glib_none().0,ptr::null(),&mut error)}}else{unsafe{rsvg_handle_new_from_data(bytes.as_ptr(),bytes.len(),&mut error)}};discard(error);
    if object.is_null(){return Err("Cannot freeze vector figure.".into());}let object=Object(object);
    let page=if pdf {
        if unsafe{poppler_document_get_n_pages(object.0)}!=1{return Err("Choose a single-page PDF figure.".into());}
        let page=unsafe{poppler_document_get_page(object.0,0)};if page.is_null(){return Err("Cannot read PDF figure.".into());}Some(Object(page))
    }else{None};
    let (mut width,mut height)=(width,height);if let Some(page)=&page{unsafe{poppler_page_get_size(page.0,&mut width,&mut height);}}
    if pdf { crate::pdf_figure::validate_dimensions(width, height)?; }
    let mut result=Vec::new();
    // The surface/context are dropped before the callback's output buffer.
    let raw=unsafe{cairo_svg_surface_create_for_stream(Some(write),(&mut result as *mut Vec<u8>).cast(),width,height)};
    let surface=unsafe{cairo::Surface::from_raw_full(raw)}.map_err(|_|"Cannot prepare vector export.")?;
    let context=cairo::Context::new(&surface).map_err(|_|"Cannot prepare vector export.")?;
    if let Some(page)=page {
        // Match the editor's opaque white PDF paper, including overlapping figures.
        context.set_source_rgb(1.0,1.0,1.0);context.paint().map_err(|_|"Cannot paint PDF paper.")?;
        // Poppler's screen renderer can force Cairo to rasterize the entire
        // page at 300 dpi for an interpolated photo, including overlaid text.
        // The printing API targets vector surfaces and preserves JPEG streams.
        unsafe{poppler_page_render_for_printing(page.0,context.to_raw_none());}
    }
    else {
        let viewport=Rectangle{x:0.0,y:0.0,width,height};error=ptr::null_mut();
        let ok=unsafe{rsvg_handle_render_document(object.0,context.to_raw_none(),&viewport,&mut error)};discard(error);
        if ok==0{return Err("Cannot freeze SVG figure.".into());}
    }
    context.status().map_err(|_|"Vector rendering failed.")?;drop(context);surface.finish();surface.status().map_err(|_|"Vector output exceeded its budget or failed.")?;drop(surface);
    Ok((result, width, height))
}
/// Validate final PDF pagination independently of the print callback.
pub fn verify_pdf(bytes:&[u8],pages:usize,width:f64,height:f64)->Result<(),String>{
    let bytes=glib::Bytes::from_owned(bytes.to_vec());let mut error=ptr::null_mut();
    let document=unsafe{poppler_document_new_from_bytes(bytes.to_glib_none().0,ptr::null(),&mut error)};discard(error);
    if document.is_null(){return Err("Exported PDF cannot be opened.".into());}let document=Object(document);
    if unsafe{poppler_document_get_n_pages(document.0)}!=pages as i32{return Err("PDF pagination did not match the slide count.".into());}
    for index in 0..pages {let page=unsafe{poppler_document_get_page(document.0,index as i32)};if page.is_null(){return Err("PDF page is missing.".into());}let page=Object(page);let(mut w,mut h)=(0.0,0.0);unsafe{poppler_page_get_size(page.0,&mut w,&mut h);}
        if (w-width).abs()>1.0 || (h-height).abs()>1.0{return Err(format!("PDF page dimensions are incorrect: {w} × {h}."));}
    }Ok(())
}
