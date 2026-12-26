//! Small ownership-checked wrapper over Poppler's stable GLib/Cairo ABI.
//! PDF bytes are rendered locally; no PDF scripts or links enter WebKit.
use std::{ffi::c_char, ptr};
use adw::{glib::{self, translate::*}, gtk::{cairo, gdk_pixbuf}};

#[link(name = "libpoppler-glib.so.8", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn poppler_document_new_from_bytes(bytes: *mut glib::ffi::GBytes, password: *const c_char, error: *mut *mut glib::ffi::GError) -> *mut glib::gobject_ffi::GObject;
    fn poppler_document_get_n_pages(document: *mut glib::gobject_ffi::GObject) -> i32;
    fn poppler_document_get_page(document: *mut glib::gobject_ffi::GObject, index: i32) -> *mut glib::gobject_ffi::GObject;
    fn poppler_page_get_size(page: *mut glib::gobject_ffi::GObject, width: *mut f64, height: *mut f64);
    fn poppler_page_render(page: *mut glib::gobject_ffi::GObject, context: *mut cairo::ffi::cairo_t);
}
// Both returned document/page pointers are full GObject references. Keep them
// within this worker call, releasing them on every success/error path.
struct OwnedObject(*mut glib::gobject_ffi::GObject);
impl Drop for OwnedObject {
    fn drop(&mut self) { unsafe { glib::gobject_ffi::g_object_unref(self.0); } }
}

pub(crate) fn validate_dimensions(width: f64, height: f64) -> Result<(), String> {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 || width > 32768.0 || height > 32768.0 {
        return Err("PDF page dimensions are unsupported.".into());
    }
    Ok(())
}

pub fn decode(data: &[u8]) -> Result<crate::figures::Image,String> {
    let bytes = glib::Bytes::from_owned(data.to_vec());
    let mut error = ptr::null_mut();
    // GBytes stays owned here; Poppler also takes its own reference on success.
    let document = unsafe { poppler_document_new_from_bytes(bytes.to_glib_none().0,ptr::null(),&mut error) };
    if document.is_null() {
        if !error.is_null() { let _:glib::Error = unsafe { from_glib_full(error) }; }
        return Err("Cannot open PDF — it may be damaged or password-protected.".into());
    }
    let document = OwnedObject(document);
    let pages = unsafe { poppler_document_get_n_pages(document.0) };
    if pages != 1 { return Err(format!("Choose a single-page PDF figure (this file has {pages} pages).")); }
    let page = unsafe { poppler_document_get_page(document.0,0) };
    if page.is_null() { return Err("Cannot read the PDF page.".into()); }
    let page = OwnedObject(page);
    let (mut width,mut height) = (0.0,0.0);
    unsafe { poppler_page_get_size(page.0,&mut width,&mut height); }
    validate_dimensions(width, height)?;
    let scale = 2048.0/width.max(height);
    let (width,height) = ((width*scale).round().max(1.0) as i32,(height*scale).round().max(1.0) as i32);
    let mut surface = cairo::ImageSurface::create(cairo::Format::Rgb24,width,height).map_err(|_| "Cannot prepare PDF preview.")?;
    let context = cairo::Context::new(&surface).map_err(|_| "Cannot prepare PDF preview.")?;
    context.set_source_rgb(1.0,1.0,1.0); context.paint().map_err(|_| "Cannot prepare PDF preview.")?;
    context.scale(scale,scale);
    unsafe { poppler_page_render(page.0,context.to_raw_none()); }
    context.status().map_err(|_| "Cannot render PDF page.")?;
    drop(context); surface.flush();
    let stride = surface.stride() as usize;
    let pixels = surface.data().map_err(|_| "Cannot read PDF preview.")?;
    let mut rgba = Vec::with_capacity(width as usize*height as usize*4);
    for y in 0..height as usize {
        for x in 0..width as usize {
            let i = y*stride+x*4;
            let pixel = u32::from_ne_bytes(pixels[i..i+4].try_into().unwrap());
            rgba.extend_from_slice(&[(pixel>>16) as u8,(pixel>>8) as u8,pixel as u8,255]);
        }
    }
    drop(pixels);
    let pixbuf = gdk_pixbuf::Pixbuf::from_bytes(&glib::Bytes::from_owned(rgba),gdk_pixbuf::Colorspace::Rgb,true,8,width,height,width*4);
    crate::figures::preview(pixbuf)
}
