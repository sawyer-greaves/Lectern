//! Bounded source input, never executed while linking, reopening or exporting.
use std::path::Path;
use crate::model::{AssetSource,Deck,LinkedAsset,MediaType};
pub const MAX_BYTES:usize=32*1024*1024;
pub const CHILD_POLICY:&str="default-src 'none'; script-src 'unsafe-inline' 'unsafe-eval' data: blob:; style-src 'unsafe-inline' data: blob:; img-src data: blob:; font-src data: blob:; connect-src 'none'; media-src 'none'; frame-src 'none'; object-src 'none'; worker-src 'none'; base-uri 'none'; form-action 'none'";
pub fn validate(bytes:&[u8])->Result<&str,String>{
    if bytes.is_empty() || bytes.len()>MAX_BYTES{return Err("Choose a nonempty HTML file no larger than 32 MiB.".into());}
    let html=std::str::from_utf8(bytes).map_err(|_|"HTML must use UTF-8 encoding.")?;
    if html.contains('\0'){return Err("HTML contains null characters; save it as UTF-8.".into());}
    if !html.contains('<') || !html.contains('>'){return Err("The file does not contain HTML markup.".into());}Ok(html)
}
pub fn load(path:&Path)->Result<String,String>{let bytes=crate::export::read_regular(path,MAX_BYTES).map_err(|e|e.replace("Export source","HTML source").replace("export source","HTML source"))?;Ok(validate(&bytes)?.into())}
pub fn asset_for_path(path:&Path,directory:Option<&Path>)->Result<LinkedAsset,String>{
    if !path.is_absolute() || path.to_str().is_none() || !path.extension().and_then(|e|e.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("html")||s.eq_ignore_ascii_case("htm")){return Err("Choose a local .html or .htm file with a UTF-8 path.".into());}
    let source=directory.and_then(|base|path.strip_prefix(base).ok()).and_then(Path::to_str).filter(|p|crate::model::safe_project_path(p)).map(|path|AssetSource::Project{path:path.into()}).unwrap_or_else(||AssetSource::External{path:path.to_str().unwrap().into()});
    let asset=LinkedAsset{id:crate::model::new_id(),media_type:MediaType::Html,source};let mut check=Deck::blank();check.assets.push(asset.clone());check.validate()?;Ok(asset)
}
/// This policy precedes all imported markup. Later CSPs can only restrict it.
/// The enclosing iframe separately enforces an opaque origin and sandbox flags.
pub fn document(source:&str)->Result<String,String>{validate(source.as_bytes())?;Ok(format!("<!doctype html><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"{CHILD_POLICY}\"><script>addEventListener('keydown',e=>{{if(e.key==='Escape'){{e.preventDefault();e.stopImmediatePropagation();parent.postMessage('lectern-interactive-close','*');}}}},true);</script>{source}"))}
pub fn encoded(source:&str)->Result<String,String>{Ok(adw::glib::base64_encode(document(source)?.as_bytes()).to_string())}
