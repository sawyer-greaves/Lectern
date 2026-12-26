//! First launch and the per-profile index of recent projects.
use adw::{gio, prelude::*};
use std::{fs::{self, OpenOptions}, io::{Read, Write}, os::unix::fs::OpenOptionsExt, path::{Path, PathBuf}};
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


const RECENTS: &str = "recent-projects.json";
const LIMIT: usize = 10;
const MAX_BYTES: u64 = 320 * 1024;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Recent {
    pub title: String,
    pub directory: PathBuf,
}

impl Recent {
    fn valid(&self) -> bool {
        self.directory.is_absolute() && self.directory.as_os_str().len() <= 4096
            && self.directory.to_str().is_some_and(|s| !s.contains('\0'))
            && self.title.len() <= 512 && !self.title.contains('\0')
    }
}

// Do not stat or load projects until the user chooses one. A removable drive
// or an expired portal grant should never delay the chooser.
pub fn recents(root: &Path) -> std::io::Result<Vec<Recent>> {
    let file = match OpenOptions::new().read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(root.join(RECENTS)) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e),
    };
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return Err(std::io::Error::other("Invalid recent projects file"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    // This is a disposable index. A truncated list can be rebuilt on the next save.
    let mut entries: Vec<Recent> = serde_json::from_slice(&bytes).unwrap_or_default();
    let mut seen = std::collections::HashSet::new();
    entries.retain(|entry| entry.valid() && seen.insert(entry.directory.clone()));
    entries.truncate(LIMIT);
    Ok(entries)
}

pub fn update_recents(root: &Path, add: Option<Recent>, remove: Option<&Path>) -> Result<(), String> {
    if !fs::symlink_metadata(root).is_ok_and(|m| m.is_dir()) {
        return Err("The Lectern profile folder is unavailable.".into());
    }
    let mut entries = recents(root).map_err(|e| e.to_string())?;
    entries.retain(|entry| Some(entry.directory.as_path()) != remove);
    if let Some(entry) = add {
        if !entry.valid() { return Err("Cannot store this recent project path.".into()); }
        entries.retain(|other| other.directory != entry.directory);
        entries.insert(0, entry);
        entries.truncate(LIMIT);
    }
    let bytes = serde_json::to_vec(&entries).map_err(|e| e.to_string())?;
    gio::File::for_path(root.join(RECENTS)).replace_contents(
        &bytes, None, false, gio::FileCreateFlags::PRIVATE | gio::FileCreateFlags::REPLACE_DESTINATION,
        gio::Cancellable::NONE,
    ).map_err(|e| e.to_string())?;
    Ok(())
}
