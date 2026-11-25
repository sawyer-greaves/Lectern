//! Bounded, validated project I/O and atomic replacement on the target filesystem.
use std::{fs::{self, File, OpenOptions}, io::{Read, Write}, os::{fd::AsRawFd, unix::fs::OpenOptionsExt}, path::{Path, PathBuf}};
use crate::model::{self, Deck, SCHEMA_VERSION};
use adw::{gio, prelude::*};

pub const MAX_DECK_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Location { pub directory: PathBuf, pub revision: Vec<u8> }

pub struct Loaded { pub deck: Deck, pub location: Location }
pub struct Saved { pub location: Location, pub durability_warning: Option<String> }

pub fn decode(data: &[u8]) -> Result<Deck, String> {
    if data.len() > MAX_DECK_BYTES { return Err("The deck is larger than this app can safely open (8 MiB).".into()); }
    let mut value: serde_json::Value = serde_json::from_slice(data).map_err(|error|
        format!("Invalid deck JSON at line {}, column {}: {}", error.line(), error.column(), error))?;
    let version = value.get("schema_version").and_then(|value| value.as_u64())
        .ok_or("The deck is missing a valid schema_version.")?;
    if !(1..=u64::from(SCHEMA_VERSION)).contains(&version) {
        return Err(format!("Unsupported deck schema {version}. This app supports schema {SCHEMA_VERSION}; the project was not changed."));
    }
    // Upgrade only in memory. Opening a legacy project never rewrites its file.
    if version < u64::from(SCHEMA_VERSION) { value["schema_version"] = SCHEMA_VERSION.into(); }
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
    if path.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("zip")) && !path.is_dir() {
        return Err("Lectern opens extracted project folders, not ZIP archives. Extract the ZIP first, then open the folder containing deck.json.".into());
    }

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

fn optional_directory(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => Ok(()),
        Ok(_) => Err(format!("{} must be a folder, not a link or file.", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("Could not inspect {}: {error}", path.display())),
    }
}

// Keep descriptor-scoped POSIX exclusion across native paths and document-portal
// aliases. Also retain flock where supported, for compatibility with older app
// versions. Portal FUSE supports OFD locks but returns ENOSYS for flock.
struct ProjectLock { file: File, ofd: bool, flock: bool }
fn ofd_lock(file: &File, kind: libc::c_short) -> std::io::Result<()> {
    // SAFETY: flock consists of integer fields; zero is a valid starting value.
    let mut lock: libc::flock = unsafe { std::mem::zeroed() };
    lock.l_type = kind;
    lock.l_whence = libc::SEEK_SET as libc::c_short;
    // SAFETY: a live owned descriptor and initialized flock are valid for this
    // nonblocking kernel call. The descriptor remains open for the guard lifetime.
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &lock) } == -1 {
        Err(std::io::Error::last_os_error())
    } else { Ok(()) }
}
fn unsupported_lock(error: &std::io::Error) -> bool {
    matches!(error.raw_os_error(), Some(libc::ENOSYS | libc::EOPNOTSUPP))
}
impl ProjectLock {
    fn acquire(file: File) -> std::io::Result<Self> {
        let mut guard = Self { file, ofd: false, flock: false };
        match ofd_lock(&guard.file, libc::F_WRLCK as libc::c_short) {
            Ok(()) => guard.ofd = true,
            Err(error) if unsupported_lock(&error) => (),
            Err(error) => return Err(error),
        }
        match guard.file.try_lock() {
            Ok(()) => guard.flock = true,
            Err(std::fs::TryLockError::Error(error)) if guard.ofd && unsupported_lock(&error) => (),
            Err(std::fs::TryLockError::Error(error)) => return Err(error),
            Err(std::fs::TryLockError::WouldBlock) => return Err(std::io::ErrorKind::WouldBlock.into()),
        }
        Ok(guard)
    }
}
impl Drop for ProjectLock {
    fn drop(&mut self) {
        // Explicit release also handles a concurrently inherited/cloned FD that
        // shares the open-file description; closing just this FD is insufficient.
        if self.flock { let _ = self.file.unlock(); }
        if self.ofd { let _ = ofd_lock(&self.file, libc::F_UNLCK as libc::c_short); }
    }
}

struct PendingFile(PathBuf);
impl Drop for PendingFile {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}

/// Human-readable folder names, never paths. Existing projects remain readable.
pub fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.trim() != name || name.len() > 200 || [".", ".."].contains(&name)
        || name.chars().any(|character| character.is_control() || ['/', '\\'].contains(&character)) {
        return Err("Use a short project name without slashes or control characters. Names cannot be '.' or '..'.".into());
    }
    Ok(())
}

fn encode(deck: &Deck) -> Result<Vec<u8>, String> {
    deck.validate()?;
    let mut data = serde_json::to_vec_pretty(deck).map_err(|error| format!("Could not encode deck: {error}"))?;
    data.push(b'\n');
    if data.len() > MAX_DECK_BYTES { return Err("The deck exceeds the 8 MiB size limit.".into()); }
    Ok(data)
}

/// Create exactly one named project beneath the user-selected parent; never reuse it.
pub fn create_named(parent: &Path, deck: &Deck) -> Result<Saved, String> {
    create_named_with_assets(parent,deck,&crate::portable::Files::default())
}
pub fn create_named_with_assets(parent:&Path,deck:&Deck,assets:&crate::portable::Files)->Result<Saved,String>{
    validate_name(&deck.title)?;
    encode(deck)?;
    let parent = folder(parent)?;
    let directory = parent.join(&deck.title);
    fs::create_dir(&directory).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            "A folder with that project name already exists here. Choose another name or location, or open the existing project.".into()
        } else { format!("Could not create the project folder: {error}") }
    })?;
    assets.write_to(&directory).map_err(|e|format!("{e} The incomplete copy is at {}. The source project is unchanged.",directory.display()))?;
    let mut saved = save(&directory, deck, None).map_err(|error| {
        // Only remove our newly created directory if it is still empty.
        let _ = fs::remove_dir(&directory);
        format!("{error}\nThe attempted project location was {}. The current presentation is still open.", directory.display())
    })?;
    if let Err(error) = File::open(&parent).and_then(|directory| directory.sync_all()) {
        let warning = format!("The deck was saved, but storage could not confirm creation of the project folder: {error}");
        saved.durability_warning = Some(match saved.durability_warning {
            Some(previous) => format!("{previous} {warning}"), None => warning,
        });
    }
    Ok(saved)
}

/// Read-only collision inspection; never follows a named child symlink.
pub fn named_collision(parent: &Path, name: &str) -> Result<Option<Location>, String> {
    validate_name(name)?;
    let target = folder(parent)?.join(name);
    match fs::symlink_metadata(&target) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Could not inspect the project location: {error}")),
        Ok(metadata) if metadata.file_type().is_dir() => load(&target).map(|loaded| Some(loaded.location)),
        Ok(_) => Err("The destination must be a project folder, not a link or file.".into()),
    }
}

/// Replace only deck.json after explicit UI approval of this exact revision.
pub fn replace_confirmed(location: &Location, deck: &Deck) -> Result<Saved, String> {
    replace_confirmed_with_assets(location,deck,&crate::portable::Files::default())
}
pub fn replace_confirmed_with_assets(location:&Location,deck:&Deck,assets:&crate::portable::Files)->Result<Saved,String>{
    encode(deck)?;
    let metadata = fs::symlink_metadata(&location.directory).map_err(|error| format!("Could not inspect destination: {error}"))?;
    if !metadata.file_type().is_dir() { return Err("The destination is no longer a regular project folder.".into()); }
    require_revision(&location.directory,Some(&location.revision))?;
    assets.write_to(&location.directory)?;
    save(&location.directory, deck, Some(&location.revision))
}

pub fn save(directory: &Path, deck: &Deck, expected: Option<&[u8]>) -> Result<Saved, String> {
    save_internal(directory, deck, expected, false)
}

pub fn save_renamed(location: &Location, deck: &Deck) -> Result<Saved, String> {
    validate_name(&deck.title)?;
    save_internal(&location.directory, deck, Some(&location.revision), true)
}

fn move_folder(source: &Path, destination: &Path) -> Result<(), String> {
    // No overwrite and no copy/delete fallback. Both paths are siblings.
    gio::File::for_path(source).move_(&gio::File::for_path(destination),
        gio::FileCopyFlags::NO_FALLBACK_FOR_MOVE, gio::Cancellable::NONE, None)
        .map_err(|error| format!("Could not rename the project folder: {error}"))
}

fn save_internal(directory: &Path, deck: &Deck, expected: Option<&[u8]>, rename: bool) -> Result<Saved, String> {
    let data = encode(deck)?;
    let original = folder(directory)?;
    let target = if rename {
        original.parent().ok_or("This folder cannot be renamed. Use Save As to create a named project instead.")?.join(&deck.title)
    } else { original.clone() };
    let renaming = target != original;
    if renaming {
        match fs::symlink_metadata(&target) {
            Ok(_) => return Err("A folder or file with that project name already exists. Choose another name; nothing was replaced.".into()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(format!("Could not inspect the new project location: {error}")),
        }
    }
    let lock_path = original.join(".lectern.lock");
    if let Ok(metadata) = fs::symlink_metadata(&lock_path) {
        if !metadata.file_type().is_file() { return Err("The project's lock path is not a regular file.".into()); }
    }
    let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600)
        .open(&lock_path).map_err(|error| format!("Could not lock the project: {error}"))?;
    let _lock = ProjectLock::acquire(lock).map_err(|error| format!("The project is busy or cannot be locked: {error}"))?;
    require_revision(&original, expected)?;
    let old_permissions = fs::metadata(original.join("deck.json")).ok().map(|metadata| metadata.permissions());
    if old_permissions.as_ref().is_some_and(|permissions| permissions.readonly()) {
        return Err("The deck file is read-only. Choose a different project folder.".into());
    }
    optional_directory(&original.join("assets"))?;
    optional_directory(&original.join("exports"))?;
    let temporary_name = format!(".deck-{}.tmp", model::new_id());
    let mut pending = PendingFile(original.join(&temporary_name));
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600)
        .open(&pending.0).map_err(|error| format!("Could not create a temporary deck file: {error}"))?;
    if let Some(permissions) = old_permissions {
        file.set_permissions(permissions).map_err(|error| format!("Could not preserve deck permissions: {error}"))?;
    }
    file.write_all(&data).and_then(|_| file.sync_all())
        .map_err(|error| format!("Could not finish writing the deck: {error}"))?;
    drop(file);
    require_revision(&original, expected)?;
    if renaming {
        move_folder(&original, &target)?;
        pending.0 = target.join(&temporary_name);
    }
    if let Err(error) = fs::rename(&pending.0, target.join("deck.json")) {
        if renaming {
            match move_folder(&target, &original) {
                Ok(()) => pending.0 = original.join(&temporary_name),
                Err(rollback) => return Err(format!("Could not replace deck.json: {error}. {rollback}. The previous saved deck is at {}. Reopen it before saving again.", target.display())),
            }
        }
        return Err(format!("Could not replace deck.json: {error}"));
    }
    let mut warnings = Vec::new();
    if let Err(error) = File::open(&target).and_then(|directory| directory.sync_all()) {
        warnings.push(format!("Storage could not confirm the project folder update: {error}"));
    }
    if renaming {
        if let Err(error) = File::open(target.parent().unwrap()).and_then(|directory| directory.sync_all()) {
            warnings.push(format!("Storage could not confirm the folder rename: {error}"));
        }
    }
    let durability_warning = (!warnings.is_empty()).then(|| format!("The deck was saved. {}", warnings.join(" ")));
    Ok(Saved { location: Location { directory: target, revision: data }, durability_warning })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_lock_excludes_independent_descriptors_and_partial_acquisition_unwinds() {
        let path = std::env::temp_dir().join(format!("lectern-ofd-test-{}", model::new_id()));
        let open = || OpenOptions::new().read(true).write(true).create(true).truncate(false).mode(0o600).open(&path).unwrap();
        let legacy = open(); legacy.try_lock().unwrap();
        assert!(ProjectLock::acquire(open()).is_err()); // OFD acquired, flock fails.
        let probe = open(); ofd_lock(&probe, libc::F_WRLCK as libc::c_short).unwrap();
        ofd_lock(&probe, libc::F_UNLCK as libc::c_short).unwrap();
        legacy.unlock().unwrap();
        let held = ProjectLock::acquire(open()).unwrap();
        drop(open()); // Closing an unrelated FD must not drop descriptor-owned locks.
        assert!(ofd_lock(&probe, libc::F_WRLCK as libc::c_short).is_err());
        assert!(ProjectLock::acquire(open()).is_err());
        drop(held);
        let next = ProjectLock::acquire(open()).unwrap(); drop(next);
        drop(probe); drop(legacy); fs::remove_file(path).unwrap();
    }

    #[test]
    fn releasing_a_project_lock_does_not_wait_for_an_inherited_descriptor() {
        let path = std::env::temp_dir().join(format!("lectern-lock-test-{}", model::new_id()));
        let file = OpenOptions::new().read(true).write(true).create_new(true).mode(0o600).open(&path).unwrap();
        let guard = ProjectLock::acquire(file).unwrap();
        // A cloned descriptor shares the same kernel open-file description,
        // as an inherited descriptor does during another thread's process spawn.
        let inherited = guard.file.try_clone().unwrap();
        drop(guard);
        let reopened = OpenOptions::new().read(true).write(true).open(&path).unwrap();
        let reopened = ProjectLock::acquire(reopened).expect("Save must release both locks even while another descriptor exists");
        drop(inherited);
        drop(reopened);
        fs::remove_file(path).unwrap();
    }
}
