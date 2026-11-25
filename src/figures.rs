//! Local linked image input. Only decoded PNG previews reach the WebKit stage.
use std::{cell::Cell, fs::{self, OpenOptions}, io::Read, os::unix::{fs::{MetadataExt, OpenOptionsExt}}, path::{Path, PathBuf}, rc::Rc};
use adw::{glib, gtk::gdk_pixbuf, prelude::*};
use crate::model::{AssetSource, Deck, LinkedAsset, MediaType, Rect};

pub const MAX_SOURCE_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_CACHE_BYTES: usize = 128 * 1024 * 1024;
const PREVIEW_EDGE: f64 = 2048.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub png: Vec<u8>,
    pub width: i32,
    pub height: i32,
    pub revision: String,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct View { pub image: Option<Image>, pub message: String, pub bibliography:Option<Vec<crate::citations::Entry>> }
pub type Views = std::collections::BTreeMap<String, View>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp { len: u64, modified: i64, nanos: i64, changed: i64, changed_nanos: i64, inode: u64 }
pub fn stamp(path: &Path) -> Result<Stamp, String> {
    stamp_with_limit(path,MAX_SOURCE_BYTES)
}
pub(crate) fn stamp_with_limit(path: &Path, limit: usize) -> Result<Stamp,String> {
    let meta = fs::symlink_metadata(path).map_err(|error| -> String { match error.kind() {
        std::io::ErrorKind::NotFound => "Figure missing — relink or restore its file.".into(),
        std::io::ErrorKind::PermissionDenied => "Cannot read figure — check file permissions.".into(),
        _ => "Cannot inspect figure file.".into(),
    } })?;
    if !meta.is_file() { return Err("Choose a regular image file, not a folder or symbolic link.".into()); }
    if meta.len() > limit as u64 { return Err("Figure exceeds the 32 MiB file limit.".into()); }
    Ok(Stamp { len:meta.len(), modified:meta.mtime(), nanos:meta.mtime_nsec(), changed:meta.ctime(), changed_nanos:meta.ctime_nsec(), inode:meta.ino() })
}

pub fn media_type(path: &Path) -> Result<MediaType, String> {
    match path.extension().and_then(|ext| ext.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("png") => Ok(MediaType::Png), Some("jpg" | "jpeg") => Ok(MediaType::Jpeg), Some("svg") => Ok(MediaType::Svg), Some("pdf") => Ok(MediaType::Pdf),
        _ => Err("Choose a PNG, JPEG, SVG or single-page PDF figure.".into()),
    }
}

pub fn resolve(asset: &LinkedAsset, directory: Option<&Path>) -> Result<PathBuf, String> {
    match &asset.source {
        AssetSource::External { path } if Path::new(path).is_absolute() => Ok(PathBuf::from(path)),
        AssetSource::Project { path } | AssetSource::Owned { path } if crate::model::safe_project_path(path) => {
            let directory = directory.ok_or("Save or reopen the project to locate this figure.")?;
            // Project asset links cannot escape through symlinked parent directories.
            let joined = directory.join(path);
            let mut parent = joined.parent();
            while let Some(path) = parent.filter(|path| *path != directory) {
                if fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) {
                    return Err("Project figure folders cannot be symbolic links.".into());
                }
                parent = path.parent();
            }
            Ok(joined)
        }
        _ => Err("Invalid figure path.".into()),
    }
}

pub fn asset_for_path(path: &Path, directory: Option<&Path>) -> Result<LinkedAsset, String> {
    if !path.is_absolute() || path.to_str().is_none() { return Err("Choose a local image with a UTF-8 file path.".into()); }
    let source = directory.and_then(|base| path.strip_prefix(base).ok()).and_then(Path::to_str)
        .filter(|relative| crate::model::safe_project_path(relative))
        .map(|path| AssetSource::Project { path:path.into() })
        .unwrap_or_else(|| AssetSource::External { path:path.to_str().unwrap().into() });
    let asset = LinkedAsset { id:crate::model::new_id(), media_type:media_type(path)?, source };
    let mut check = Deck::blank(); check.assets.push(asset.clone()); check.validate()?;
    Ok(asset)
}

pub fn load(path: &Path, media: MediaType) -> Result<Image, String> {
    let before = stamp(path)?;
    // O_NOFOLLOW rejects final-component links; O_NONBLOCK avoids a replacement FIFO.
    let file = OpenOptions::new().read(true).custom_flags(0o400000 | 0o4000).open(path)
        .map_err(|_| "Cannot open figure — check its file and permissions.".to_string())?;
    if !file.metadata().is_ok_and(|meta| meta.is_file()) { return Err("Choose a regular image file.".into()); }
    let mut data = Vec::new();
    file.take(MAX_SOURCE_BYTES as u64 + 1).read_to_end(&mut data).map_err(|_| "Cannot read figure file.".to_string())?;
    if data.len() > MAX_SOURCE_BYTES { return Err("Figure exceeds the 32 MiB file limit.".into()); }
    let image = decode(&data, media)?;
    if stamp(path)? != before { return Err("Figure is being updated — waiting for a complete file.".into()); }
    Ok(image)
}

pub fn decode(data: &[u8], media: MediaType) -> Result<Image, String> {
    if data.len() > MAX_SOURCE_BYTES { return Err("Figure exceeds the 32 MiB file limit.".into()); }
    if media == MediaType::Pdf { return crate::pdf_figure::decode(data); }
    let kind = match media { MediaType::Png => "png", MediaType::Jpeg => "jpeg", MediaType::Svg => "svg", MediaType::Pdf => unreachable!(), _ => return Err("Use Add Object → Video for animated media.".into()) };
    // No filename/base URI is supplied. The SVG decoder cannot resolve external
    // files; scripts/markup never enter the slide DOM. Embedded images may render.
    let loader = gdk_pixbuf::PixbufLoader::with_type(kind).map_err(|_| format!("The {kind} image decoder is unavailable."))?;
    let oversized = Rc::new(Cell::new(false)); let rejected = oversized.clone();
    loader.connect_size_prepared(move |loader,width,height| {
        if width <= 0 || height <= 0 || width > 32768 || height > 32768 || i64::from(width)*i64::from(height) > 64_000_000 {
            rejected.set(true); loader.set_size(1,1); return;
        }
        let scale = (PREVIEW_EDGE / f64::from(width.max(height))).min(1.0);
        loader.set_size((f64::from(width)*scale).round().max(1.0) as i32, (f64::from(height)*scale).round().max(1.0) as i32);
    });
    let written = loader.write(data); let closed = loader.close();
    if oversized.get() { return Err("Figure dimensions exceed the 64 megapixel/32768 pixel limit.".into()); }
    written.and(closed).map_err(|_| "Cannot decode figure — the file may be incomplete or its format may not match its extension.".to_string())?;
    let pixbuf = loader.pixbuf().ok_or("Figure contains no image.")?;
    let pixbuf = pixbuf.apply_embedded_orientation().unwrap_or(pixbuf);
    preview(pixbuf)
}

pub(crate) fn preview(pixbuf: gdk_pixbuf::Pixbuf) -> Result<Image,String> {
    let png = pixbuf.save_to_bufferv("png", &[]).map_err(|_| "Cannot prepare figure preview.".to_string())?;
    let revision = glib::compute_checksum_for_data(glib::ChecksumType::Sha256,&png).ok_or("Cannot identify figure preview.")?.to_string();
    Ok(Image { width:pixbuf.width(),height:pixbuf.height(),png,revision })
}

pub fn initial_rect(image: &Image, deck: &Deck) -> Rect {
    let size = deck.dimensions;
    fitted_rect(image.width,image.height,Rect {x:size.width as f64*0.2,y:size.height as f64*0.2,width:size.width as f64*0.6,height:size.height as f64*0.6})
}

/// Shrink the frame to its currently visible contain-fitted pixels, without
/// shifting the visible image. Source refresh itself never calls this operation.
pub fn fitted_rect(width: i32, height: i32, rect: Rect) -> Rect {
    let scale = (rect.width/width as f64).min(rect.height/height as f64);
    let width = (width as f64*scale).max(1.0).min(rect.width);
    let height = (height as f64*scale).max(1.0).min(rect.height);
    Rect {x:rect.x+(rect.width-width)/2.0,y:rect.y+(rect.height-height)/2.0,width,height}
}

/// Save As keeps live links pointing at the original files instead of retargeting
/// relative paths into the new folder. No linked file is copied or modified.
pub fn externalize_project_links(deck: &mut Deck, directory: &Path) {
    for asset in &mut deck.assets {
        if let AssetSource::Project { path } = &asset.source {
            asset.source = AssetSource::External { path:directory.join(path).to_string_lossy().into_owned() };
        }
    }
}
