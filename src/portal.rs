//! Resolve only existing document grants when a root project needs parent access.
use std::{collections::HashMap,os::unix::ffi::OsStringExt,path::{Component,Path,PathBuf}};
use adw::{gio,prelude::*};
use crate::project::{self,Location};
struct Document {id:String,tail:PathBuf}
fn mount_relative(path:&Path)->Option<&Path>{
    let runtime=adw::glib::user_runtime_dir().join("doc");
    path.strip_prefix("/run/flatpak/doc").or_else(|_|path.strip_prefix(runtime)).ok()
}
fn document(path:&Path)->Option<Document>{
    let relative=mount_relative(path)?;
    let mut parts=relative.components();
    let Component::Normal(id)=parts.next()? else{return None};let id=id.to_str()?;
    if id.is_empty() || id.len()>64 || !id.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
    let Component::Normal(_name)=parts.next()? else{return None};
    let tail:PathBuf=parts.collect();if tail.components().any(|p|!matches!(p,Component::Normal(_))){return None;}
    Some(Document{id:id.into(),tail})
}
pub fn is_document_path(path:&Path)->bool{document(path).is_some()}
pub fn needs_parent_access(directory:&Path)->bool{document(directory).is_some_and(|d|d.tail.as_os_str().is_empty())}
fn origin_path(mut bytes:Vec<u8>,tail:&Path)->Result<PathBuf,String>{
    if bytes.last()==Some(&0){bytes.pop();}
    if bytes.is_empty() || bytes.len()>4096 || bytes.contains(&0){return Err("Portal returned an invalid project location.".into());}
    let path=PathBuf::from(std::ffi::OsString::from_vec(bytes));
    if !path.is_absolute() || path.components().any(|p|matches!(p,Component::ParentDir)){return Err("Portal returned an invalid project location.".into());}
    Ok(path.join(tail))
}
async fn origin(path:&Path)->Result<PathBuf,String>{
    let Some(doc)=document(path) else{return project::folder(path)};
    let bus=gio::bus_get_future(gio::BusType::Session).await.map_err(|e|format!("Cannot verify portal access: {e}"))?;
    let reply=bus.call_future(Some("org.freedesktop.portal.Documents"),"/org/freedesktop/portal/documents","org.freedesktop.portal.Documents","GetHostPaths",
        Some(&(vec![doc.id.clone()],).to_variant()),None,gio::DBusCallFlags::NONE,5000).await
        .map_err(|e|format!("Cannot verify the project location through this portal. Use Save As or retry choosing its containing folder. {e}"))?;
    let (mut paths,)=reply.get::<(HashMap<String,Vec<u8>>,)>().ok_or("Portal returned an invalid location response.")?;
    origin_path(paths.remove(&doc.id).ok_or("The project grant is unavailable. Reopen the project.")?,&doc.tail)
}
/// A host picker cannot resolve /run/flatpak/doc paths from the app namespace.
/// Hints convey a location only; they do not grant the app access to that path.
/// If translation is unavailable, omit the hint and let the picker choose a default.
pub async fn chooser_hint(project_directory:&Path,parent:bool)->Option<PathBuf>{
    let directory=origin(project_directory).await.ok()?;
    let hint=if parent{directory.parent()?.to_path_buf()}else{directory};
    if mount_relative(&hint).is_some(){None}else{Some(hint)}
}

/// The folder picker grants `parent`; verify it is the existing project's actual
/// parent before loading an alias through it. No save or rename happens here.
pub async fn through_parent(previous:&Location,parent:&Path)->Result<Location,String>{
    let old=origin(&previous.directory).await?;let selected=origin(parent).await?;
    if old.parent()!=Some(selected.as_path()){return Err("Choose the folder containing this project. Nothing was renamed.".into());}
    let name=old.file_name().ok_or("The project folder has no name.")?;
    let loaded=project::load(&parent.join(name))?;
    if loaded.location.revision!=previous.revision{return Err("The project changed on disk. Reopen it before renaming; nothing was overwritten.".into());}
    Ok(loaded.location)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn only_document_roots_need_parent_grants(){
  assert!(needs_parent_access(Path::new("/run/flatpak/doc/a01b/Project")));
  assert!(!needs_parent_access(Path::new("/run/flatpak/doc/a01b/Parent/Project")));
  for p in ["/tmp/doc/a01b/Project","/run/flatpak/doc/../Project","/run/flatpak/doc/xyz/Project","/run/flatpak/doc/a01b","/run/flatpak/doc/a01b/Project/../Other"]{assert!(document(Path::new(p)).is_none(),"{p}");}
 }
 #[test]fn portal_origins_are_absolute_bounded_and_cannot_traverse(){
  assert_eq!(origin_path(b"/host/parent\0".to_vec(),Path::new("Project")).unwrap(),Path::new("/host/parent/Project"));
  for bytes in [b"relative".as_slice(),b"/host/../other",b"/host\0hidden",b""]{assert!(origin_path(bytes.to_vec(),Path::new("")).is_err());}
 }
}
