//! Personal design catalog. Decks always retain their own independent definitions.
use std::{fs::{self,File,OpenOptions},io::{Read,Write},os::unix::fs::OpenOptionsExt,path::{Path,PathBuf}};
use serde::{Serialize,Deserialize};
use crate::customization::{Designs,Imported,DesignChange};
const MAX_BYTES:usize=4*1024*1024;
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Library {version:u32,designs:Designs}
pub fn path()->PathBuf {
    if std::env::var_os("LECTERN_VERIFY_RENDER").is_some(){
        if std::env::var_os("LECTERN_VERIFY_1_8").is_some(){static PATH:std::sync::LazyLock<PathBuf>=std::sync::LazyLock::new(||std::env::current_dir().unwrap().join(format!(".cache/verification-design-library/1.8-{}/designs.json",crate::model::new_id())));return PATH.clone();}
        if std::env::var_os("LECTERN_VERIFY_BUNDLES").is_some(){static PATH:std::sync::LazyLock<PathBuf>=std::sync::LazyLock::new(||std::env::current_dir().unwrap().join(format!(".cache/verification-design-library/bundles-{}/designs.json",crate::model::new_id())));return PATH.clone();}
        if std::env::var_os("LECTERN_VERIFY_1_7").is_some(){static PATH:std::sync::LazyLock<PathBuf>=std::sync::LazyLock::new(||std::env::current_dir().unwrap().join(format!(".cache/verification-design-library/1.7-{}/designs.json",crate::model::new_id())));return PATH.clone();}
        if std::env::var_os("LECTERN_VERIFY_1_6").is_some(){static PATH:std::sync::LazyLock<PathBuf>=std::sync::LazyLock::new(||std::env::current_dir().unwrap().join(format!(".cache/verification-design-library/1.6-{}/designs.json",crate::model::new_id())));return PATH.clone();}
        return std::env::current_dir().unwrap().join(".cache/verification-design-library/designs.json");
    }
    adw::glib::user_data_dir().join("lectern/designs.json")
}
pub fn load(path:&Path)->Result<Designs,String>{
    let f=match OpenOptions::new().read(true).custom_flags(0o400000|0o4000).open(path){Ok(f)=>f,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(Designs::default()),Err(e)=>return Err(format!("Cannot open personal design library: {e}"))};
    if !f.metadata().is_ok_and(|m|m.is_file() && m.len()<=MAX_BYTES as u64){return Err("Personal design library must be a regular file under 4 MiB.".into());}
    let mut bytes=vec![];f.take(MAX_BYTES as u64+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    if bytes.len()>MAX_BYTES{return Err("Personal design library exceeds 4 MiB.".into());}
    let library:Library=serde_json::from_slice(&bytes).map_err(|e|format!("Invalid personal design library; original file retained: {e}"))?;
    if library.version!=1{return Err("Unsupported personal library version; original file retained.".into());}library.designs.validate()?;Ok(library.designs)
}
struct Lock(File);impl Drop for Lock{fn drop(&mut self){let _=self.0.unlock();}}
struct Pending(PathBuf);impl Drop for Pending{fn drop(&mut self){let _=fs::remove_file(&self.0);}}
/// Merge under a lock so simultaneous app instances cannot lose each other's imports.
pub fn remember(path:&Path,designs:Vec<Imported>)->Result<(),String>{
    remember_changes(path,designs.into_iter().map(DesignChange::new).collect())
}
pub fn remember_changes(path:&Path,changes:Vec<DesignChange>)->Result<(),String>{update(path,changes,None)}
/// Delete only the revision the user reviewed; embedded project definitions are independent.
pub fn forget(path:&Path,expected:Imported)->Result<(),String>{update(path,vec![],Some(expected))}
fn update(path:&Path,designs:Vec<DesignChange>,remove:Option<Imported>)->Result<(),String>{
    if designs.is_empty() && remove.is_none(){return Ok(());}
    let parent=path.parent().ok_or("Invalid library location.")?;fs::create_dir_all(parent).map_err(|e|format!("Cannot create personal library folder: {e}"))?;
    let lock=OpenOptions::new().read(true).write(true).create(true).truncate(false).custom_flags(0o400000|0o4000).mode(0o600).open(parent.join(".designs.lock")).map_err(|e|e.to_string())?;
    if !lock.metadata().is_ok_and(|m|m.is_file()){return Err("Library lock must be a regular file.".into());}
    lock.try_lock().map_err(|_|"The personal library is busy; retry Apply.".to_string())?;let _lock=Lock(lock);
    let previous=load(path)?;let mut next=previous.clone();for d in designs{d.apply(&mut next).map_err(|e|format!("Personal library: {e}"))?;}
    if let Some(expected)=remove {
        match expected {
            Imported::Palette(p)=>{if let Some(old)=next.palettes.iter().find(|v|v.id==p.id){if old!=&p{return Err("Theme changed in another window; reopen before deleting.".into());}}next.palettes.retain(|v|v.id!=p.id);},
            Imported::Template(t)=>{if let Some(old)=next.templates.iter().find(|v|v.id==t.id){if old!=&t{return Err("Template changed in another window; reopen before deleting.".into());}}next.templates.retain(|v|v.id!=t.id);},
        }
    }
    if next==previous{return Ok(());}
    let bytes=serde_json::to_vec_pretty(&Library{version:1,designs:next}).map_err(|e|e.to_string())?;if bytes.len()>MAX_BYTES{return Err("Personal library exceeds 4 MiB.".into());}
    let temporary=parent.join(format!(".designs-{}.tmp",crate::model::new_id()));let _pending=Pending(temporary.clone());
    let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).open(&temporary).map_err(|e|e.to_string())?;
    f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|format!("Cannot save personal library; previous library retained: {e}"))?;
    fs::rename(&temporary,path).map_err(|e|format!("Cannot replace personal library: {e}"))?;
    // Rename is committed. A directory sync failure cannot truthfully be reported as rollback.
    if let Err(e)=File::open(parent).and_then(|f|f.sync_all()){eprintln!("Design library saved, but directory sync could not be confirmed: {e}");}Ok(())
}
/// Presentation definitions win ID conflicts. Conflicting library entries are not overwritten.
pub fn catalog(deck:&Designs,library:&Designs)->(Designs,bool){
    let mut result=deck.clone();let mut conflict=false;
    for d in library.palettes.iter().cloned().map(Imported::Palette).chain(library.templates.iter().cloned().map(Imported::Template)){
        let id=match &d{Imported::Palette(p)=>&p.id,Imported::Template(t)=>&t.id};
        let existing=result.palettes.iter().find(|p|&p.id==id).cloned().map(Imported::Palette).or_else(||result.templates.iter().find(|t|&t.id==id).cloned().map(Imported::Template));
        if let Some(old)=existing{let same=match(old,&d){(Imported::Palette(a),Imported::Palette(b))=>a==*b,(Imported::Template(a),Imported::Template(b))=>a==*b,_=>false};conflict|=!same;}else{match d{Imported::Palette(p)=>result.palettes.push(p),Imported::Template(t)=>result.templates.push(t)}}
    }(result,conflict)
}

/// Deck and personal entries retain their identities when a new bundled design shares an ID.
/// Selecting a bundled entry embeds it through the normal validated Apply operation.
pub fn selection_catalog(deck:&Designs, library:&Designs)->(Designs,bool){
    let (personal,conflict)=catalog(deck,library);
    let (all,_)=catalog(&personal,&crate::customization::bundled_designs());
    (all,conflict)
}
