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
    if pdf { simplify_image_masks(&mut result); }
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

// WebKit scales SVG soft masks separately from the pixels they cover. Combine
// single-use, identically transformed PNG pairs before scaling. Inspect only
// Cairo's generated markup. Other masks and vector artwork pass through intact.
fn simplify_image_masks(svg: &mut Vec<u8>) {
    use std::collections::HashMap;
    let Ok(text) = std::str::from_utf8(svg) else { return };
    if !text.contains("<mask ") { return; }
    let mut images = HashMap::new();
    let mut references = HashMap::new();
    let mut masks = HashMap::new();
    // Bound the temporary index even for documents with many small paths.
    let mut lines: Vec<_> = text.lines().take(200_001).collect();
    if lines.len() > 200_000 { return; }
    for (i, line) in lines.iter().enumerate() {
        if let Some((id, _)) = line.strip_prefix("<image id=\"").and_then(|l| l.split_once('"')) {
            images.insert(id, i);
        }
        if let Some((id, _)) = image_use(line) {
            *references.entry(id).or_insert(0) += 1;
        }
        if let Some(id) = line.strip_prefix("<mask id=\"").and_then(|l| l.strip_suffix("\">"))
            && let Some([_, "<g filter=\"url(#filter-remove-color)\">", source, "</g>", "</mask>"]) = lines.get(i..i+5)
            && let Some((image, attrs)) = image_use(source)
            && let Some(transform) = attrs.strip_prefix(" filter=\"url(#filter-color-to-alpha)\"")
        {
            masks.insert(id, (image, transform));
        }
    }

    let mut replacements = HashMap::new();
    let mut budget = 32_000_000usize;
    let mut input_left = 64 * 1024 * 1024usize;
    let mut bytes = svg.len();
    for i in 0..lines.len().saturating_sub(2) {
        let Some(id) = lines[i].strip_prefix("<g mask=\"url(#").and_then(|l| l.strip_suffix(")\">")) else { continue };
        let Some(&(alpha, transform)) = masks.get(id) else { continue };
        let Some((rgb, attrs)) = image_use(lines[i+1]) else { continue };
        if attrs != transform || lines[i+2] != "</g>" || references.get(rgb) != Some(&1) { continue; }
        let (Some(&color), Some(&mask)) = (images.get(rgb), images.get(alpha)) else { continue };
        let Some((prefix, data)) = lines[color].split_once("data:image/png;base64,") else { continue };
        let Some((_, opacity)) = lines[mask].split_once("data:image/png;base64,") else { continue };
        // A mask may be referenced by multiple color images.
        let Some(left) = input_left.checked_sub(data.len() + opacity.len()) else { break };
        input_left = left;
        let Some(png) = masked_png(data, opacity, &mut budget) else { continue };
        let replacement = format!("{prefix}data:image/png;base64,{}\"/>", glib::base64_encode(&png));
        bytes = bytes - lines[color].len() + replacement.len();
        if bytes > 64*1024*1024 { return; }
        replacements.insert(color, replacement);
        lines[i] = "<g>";
    }
    if !replacements.is_empty() {
        for (i, line) in &replacements { lines[*i] = line; }
        *svg = lines.join("\n").into_bytes();
    }
}

fn image_use(line: &str) -> Option<(&str, &str)> {
    line.strip_prefix("<use xlink:href=\"#")?.split_once('"')
}

fn masked_png(rgb: &str, alpha: &str, budget: &mut usize) -> Option<Vec<u8>> {
    use adw::{gtk::gdk_pixbuf::{Colorspace, Pixbuf, PixbufLoader}, prelude::*};
    let decode = |s: &str| Some(glib::base64_decode(s.strip_suffix("\"/>")?));
    let color = decode(rgb)?;
    let mask = decode(alpha)?;
    // Check Cairo's PNG IHDRs before allocating decoded pixels. Require
    // opaque RGB and an 8-bit grayscale mask of exactly the same size.
    if color.get(16..24)? != mask.get(16..24)? || color.get(24..26)? != [8,2]
        || mask.get(24..26)? != [8,0] { return None; }
    let w = u32::from_be_bytes(color[16..20].try_into().ok()?) as usize;
    let h = u32::from_be_bytes(color[20..24].try_into().ok()?) as usize;
    let pixels = w.checked_mul(h)?;
    if pixels > 16_000_000 { return None; }
    *budget = budget.checked_sub(pixels)?;
    let load = |bytes: &[u8]| {
        let loader = PixbufLoader::with_type("png").ok()?;
        let written = loader.write(bytes);
        written.and(loader.close()).ok()?;
        let p = loader.pixbuf()?;
        (p.n_channels() == 3).then_some(p)
    };
    let color = load(&color)?;
    let mask = load(&mask)?;
    let mut rgba = Vec::with_capacity(pixels*4);
    let colors = color.read_pixel_bytes();
    let masks = mask.read_pixel_bytes();
    for (row, opacity) in colors.chunks(color.rowstride() as usize).zip(masks.chunks(mask.rowstride() as usize)) {
        for (p, a) in row.chunks_exact(3).zip(opacity.chunks_exact(3)).take(w) {
            rgba.extend_from_slice(&[p[0],p[1],p[2],a[0]]);
        }
    }
    if rgba.len() != pixels*4 { return None; }
    Pixbuf::from_bytes(&glib::Bytes::from_owned(rgba), Colorspace::Rgb, true, 8,
        w as i32, h as i32, (4*w) as i32).save_to_bufferv("png", &[("compression","2")]).ok()
}
