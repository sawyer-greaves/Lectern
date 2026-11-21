//! Bounded, validated project I/O and atomic replacement on the target filesystem.
use std::{fs::{self, File, OpenOptions}, io::{Read, Write}, os::unix::fs::OpenOptionsExt, path::{Path, PathBuf}};
use crate::model::{self, Deck, SCHEMA_VERSION};

pub const MAX_DECK_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Location { pub directory: PathBuf, pub revision: Vec<u8> }

pub struct Loaded { pub deck: Deck, pub location: Location }
pub struct Saved { pub location: Location, pub durability_warning: Option<String> }

pub fn decode(data: &[u8]) -> Result<Deck, String> {
    if data.len() > MAX_DECK_BYTES { return Err("The deck is larger than this app can safely open (8 MiB).".into()); }
    let value: serde_json::Value = serde_json::from_slice(data).map_err(|error|
        format!("Invalid deck JSON at line {}, column {}: {}", error.line(), error.column(), error))?;
    let version = value.get("schema_version").and_then(|value| value.as_u64())
        .ok_or("The deck is missing a valid schema_version.")?;
    if version != u64::from(SCHEMA_VERSION) {
        return Err(format!("Unsupported deck schema {version}. This app supports schema {SCHEMA_VERSION}; the project was not changed."));
    }
    let deck: Deck = serde_json::from_value(value).map_err(|error| format!("Invalid deck structure: {error}"))?;
    deck.validate()?;
    Ok(deck)
}

fn read_plain_file(path: &Path) -> Result<Option<Vec<u8>>, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not inspect {}: {error}", path.display())),
    };
    if !metadata.file_type().is_file() { return Err(format!("{} must be a regular file, not a link or directory.", path.display())); }
    if metadata.len() > MAX_DECK_BYTES as u64 { return Err("The deck exceeds the 8 MiB size limit.".into()); }
    let mut data = Vec::new();
    File::open(path).map_err(|error| format!("Could not open {}: {error}", path.display()))?
        .take(MAX_DECK_BYTES as u64 + 1).read_to_end(&mut data)
        .map_err(|error| format!("Could not read {}: {error}", path.display()))?;
    if data.len() > MAX_DECK_BYTES { return Err("The deck exceeds the 8 MiB size limit.".into()); }
    Ok(Some(data))
}

pub fn folder(path: &Path) -> Result<PathBuf, String> {
    let directory = if !path.is_dir() && path.file_name().is_some_and(|name| name == "deck.json") {
        path.parent().unwrap_or(Path::new("."))
    } else { path };
    let canonical = directory.canonicalize().map_err(|error| format!("Could not open the project folder: {error}"))?;
    if !canonical.is_dir() { return Err("Choose a project folder or its deck.json file.".into()); }
    Ok(canonical)
}

pub fn existing_revision(directory: &Path) -> Result<Option<Vec<u8>>, String> {
    read_plain_file(&directory.join("deck.json"))
}

pub fn load(path: &Path) -> Result<Loaded, String> {
    let directory = folder(path)?;
    let revision = existing_revision(&directory)?.ok_or("This folder does not contain deck.json.")?;
    let deck = decode(&revision)?;
    Ok(Loaded { deck, location: Location { directory, revision } })
}

fn require_revision(directory: &Path, expected: Option<&[u8]>) -> Result<(), String> {
    let actual = existing_revision(directory)?;
    match (expected, actual.as_deref()) {
        (None, None) => Ok(()),
        (Some(expected), Some(actual)) if expected == actual => Ok(()),
        (None, Some(_)) => Err("This folder already contains a deck. Confirm replacement or choose another folder.".into()),
        _ => Err("The project changed on disk. Reopen it or save to a different folder to avoid overwriting those changes.".into()),
    }
}

fn plain_directory(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => Ok(()),
        Ok(_) => Err(format!("{} must be a folder, not a link or file.", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound =>
            fs::create_dir(path).map_err(|error| format!("Could not create {}: {error}", path.display())),
        Err(error) => Err(format!("Could not inspect {}: {error}", path.display())),
    }
}

struct PendingFile(PathBuf);
impl Drop for PendingFile {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}

pub fn save(directory: &Path, deck: &Deck, expected: Option<&[u8]>) -> Result<Saved, String> {
    deck.validate()?;
    let mut data = serde_json::to_vec_pretty(deck).map_err(|error| format!("Could not encode deck: {error}"))?;
    data.push(b'\n');
    if data.len() > MAX_DECK_BYTES { return Err("The deck exceeds the 8 MiB size limit.".into()); }
    let directory = folder(directory)?;
    let lock_path = directory.join(".lectern.lock");
    if let Ok(metadata) = fs::symlink_metadata(&lock_path) {
        if !metadata.file_type().is_file() { return Err("The project's lock path is not a regular file.".into()); }
    }
    let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600)
        .open(&lock_path).map_err(|error| format!("Could not lock the project: {error}"))?;
    lock.try_lock().map_err(|error| format!("The project is busy or cannot be locked: {error}"))?;
    require_revision(&directory, expected)?;
    let destination = directory.join("deck.json");
    let old_permissions = fs::metadata(&destination).ok().map(|metadata| metadata.permissions());
    if old_permissions.as_ref().is_some_and(|permissions| permissions.readonly()) {
        return Err("The deck file is read-only. Choose a different project folder.".into());
    }
    plain_directory(&directory.join("assets"))?;
    plain_directory(&directory.join("exports"))?;
    let pending = PendingFile(directory.join(format!(".deck-{}.tmp", model::new_id())));
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600)
        .open(&pending.0).map_err(|error| format!("Could not create a temporary deck file: {error}"))?;
    if let Some(permissions) = old_permissions {
        file.set_permissions(permissions).map_err(|error| format!("Could not preserve deck permissions: {error}"))?;
    }
    file.write_all(&data).and_then(|_| file.sync_all())
        .map_err(|error| format!("Could not finish writing the deck: {error}"))?;
    drop(file);
    // Check again after writing, while the stable per-project advisory lock is held.
    require_revision(&directory, expected)?;
    fs::rename(&pending.0, &destination).map_err(|error| format!("Could not replace deck.json: {error}"))?;
    let durability_warning = File::open(&directory).and_then(|directory| directory.sync_all()).err()
        .map(|error| format!("The deck was saved, but storage could not confirm the folder update: {error}"));
    Ok(Saved { location: Location { directory, revision: data }, durability_warning })
}
