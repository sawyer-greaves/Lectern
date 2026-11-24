//! One welcome demo per app profile. Explicit file opening always wins.
use std::{fs::{self,OpenOptions},io::Write,os::unix::fs::OpenOptionsExt,path::Path};
use crate::model::Deck;
pub const MARKER:&str="first-launch-seen";
/// Pre-existing Lectern data is evidence of a returning profile. The marker is
/// version-independent; neither upgrades nor New reset the welcome experience.
pub fn prepare(root:&Path,opening_file:bool)->Result<Option<Deck>,String>{
    let existing=match fs::symlink_metadata(root){
        Ok(m) if m.is_dir()=>true,
        Ok(_)=>return Err("Lectern's profile location must be a regular folder.".into()),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>false,
        Err(e)=>return Err(format!("Cannot inspect the Lectern profile: {e}")),
    };
    let demo=if !existing&&!opening_file{Some(crate::demo::prepare(&crate::demo::source_directory_at(root))?)}else{None};
    fs::create_dir_all(root).map_err(|e|format!("Cannot create the Lectern profile: {e}"))?;
    match OpenOptions::new().write(true).create_new(true).mode(0o600).open(root.join(MARKER)){
        Ok(mut file)=>file.write_all(b"seen\n").and_then(|_|file.sync_all()).map_err(|e|format!("Cannot remember the first launch: {e}"))?,
        Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>(),
        Err(e)=>return Err(format!("Cannot remember the first launch: {e}")),
    }
    Ok(demo)
}
