//! Explicit project copies and bounded, standard ZIP sharing. No source is modified.
use std::{collections::{BTreeMap,BTreeSet},fs::{self,File,OpenOptions},io::Write,os::unix::fs::OpenOptionsExt,path::Path};
use crate::model::{AssetSource,Deck,LinkedAsset,MediaType,Operation,new_id};

pub const MAX_PACKAGE_BYTES:usize=256*1024*1024;
#[derive(Default)]
pub struct Files { entries:BTreeMap<String,Vec<u8>>, total:usize }
impl Files {
    fn insert(&mut self,path:String,bytes:Vec<u8>)->Result<(),String>{
        if !crate::model::safe_owned_path(&path){return Err("Invalid owned asset path.".into());}
        if let Some(previous)=self.entries.get(&path){return if previous==&bytes{Ok(())}else{Err("Two owned assets use the same path with different contents.".into())};}
        self.total=self.total.checked_add(bytes.len()).ok_or("Asset size overflow.")?;
        if self.total>MAX_PACKAGE_BYTES{return Err("Project copies and ZIP packages are limited to 256 MiB of source assets.".into());}
        self.entries.insert(path,bytes);Ok(())
    }
    /// Copy all owned files needed by the current deck AND its undo/redo history.
    pub fn owned(deck:&Deck,history:&[LinkedAsset],directory:Option<&Path>)->Result<Self,String>{
        deck.validate()?;let mut files=Self::default();
        for asset in deck.assets.iter().chain(history){if let AssetSource::Owned{path}=&asset.source{
            if !files.entries.contains_key(path){files.insert(path.clone(),read(asset,directory,MAX_PACKAGE_BYTES-files.total)?)?;}
        }}Ok(files)
    }
    /// Never overwrite a file. Failed operations can leave unreferenced copies;
    /// keeping these also makes Undo/Redo and a later Save safe without file deletion.
    pub fn write_to(&self,directory:&Path)->Result<(),String>{
        if self.entries.is_empty(){return Ok(());}
        let root=fs::symlink_metadata(directory).map_err(|e|format!("Cannot inspect project folder: {e}"))?;
        if !root.is_dir(){return Err("The project destination must be a regular folder.".into());}
        for component in ["assets","assets/owned"]{
            let folder=directory.join(component);
            match fs::create_dir(&folder){Ok(())=>(),Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>(),Err(e)=>return Err(format!("Cannot create project asset folder: {e}"))}
            if !fs::symlink_metadata(&folder).is_ok_and(|m|m.is_dir()){return Err("Project asset folders cannot be links or files.".into());}
        }
        for(path,bytes)in &self.entries{
            let target=directory.join(path);
            match OpenOptions::new().write(true).create_new(true).mode(0o600).open(&target){
                Ok(mut file)=>file.write_all(bytes).and_then(|_|file.sync_all()).map_err(|e|format!("Cannot finish project asset copy: {e}"))?,
                Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{
                    if crate::export::read_regular(&target,MAX_PACKAGE_BYTES)?!=*bytes{return Err("An asset filename is already occupied by different data. Nothing was overwritten.".into());}
                }
                Err(e)=>return Err(format!("Cannot copy project asset: {e}")),
            }
        }
        for path in [directory.join("assets/owned"),directory.join("assets"),directory.into()]{File::open(path).and_then(|f|f.sync_all()).map_err(|e|format!("Cannot confirm project asset storage: {e}"))?;}
        Ok(())
    }
}
pub fn used_ids(deck:&Deck)->BTreeSet<String>{
    deck.slides.iter().flat_map(|s|&s.elements).flat_map(|e|e.content.asset_ids()).map(str::to_owned)
        .chain(deck.template.logo_asset_id.iter().cloned()).chain(deck.template.background_asset_id.iter().cloned()).chain(deck.bibliography.iter().map(|b|b.asset_id.clone())).collect()
}
fn read(asset:&LinkedAsset,directory:Option<&Path>,remaining:usize)->Result<Vec<u8>,String>{
    let path=crate::figures::resolve(asset,directory)?;
    let limit=if asset.media_type==MediaType::Bibtex{crate::citations::MAX_BYTES}else if asset.media_type.is_video(){crate::video::MAX_SOURCE_BYTES}else if asset.media_type==MediaType::Html{crate::interactive::MAX_BYTES}else{crate::figures::MAX_SOURCE_BYTES};
    let bytes=crate::export::read_regular(&path,limit.min(remaining)).map_err(|e|format!("Cannot copy asset {}: {e} (256 MiB package budget).",asset.id))?;
    if asset.media_type==MediaType::Bibtex{crate::citations::parse(&bytes)?;}
    else if asset.media_type==MediaType::Html{crate::interactive::validate(&bytes)?;}
    else if asset.media_type.is_video(){crate::video::load(&path,asset.media_type)?;if crate::export::read_regular(&path,limit)?!=bytes{return Err("Video changed while copying; retry the operation.".into());}}
    else{crate::figures::decode(&bytes,asset.media_type)?;}
    Ok(bytes)
}
pub struct Copies {pub operation:Operation,files:Files}
impl Copies {pub fn write_to(&self,directory:&Path)->Result<(),String>{self.files.write_to(directory)}}
/// Prepare every source before creating any file or changing document state.
/// Shared IDs remain shared; a selected HTML object supplies both IDs together.
pub fn copies(deck:&Deck,directory:&Path,ids:&BTreeSet<String>)->Result<Copies,String>{
    deck.validate()?;let mut files=Files::default();let mut sources=Vec::new();
    for id in ids{
        let asset=deck.assets.iter().find(|a|&a.id==id).ok_or("Unknown asset selected for copying.")?;
        if matches!(asset.source,AssetSource::Owned{..}){continue;}
        let bytes=read(asset,Some(directory),MAX_PACKAGE_BYTES-files.total)?;
        let path=format!("assets/owned/{}.{}",new_id(),asset.media_type.extension());
        files.insert(path.clone(),bytes)?;sources.push((id.clone(),AssetSource::Owned{path}));
    }
    let operation=Operation::SetAssetSources{sources};let mut check=deck.clone();check.apply(operation.clone())?;
    Ok(Copies{operation,files})
}

/// Freeze an editable copy, not presentation HTML. Unused metadata is excluded;
/// current slide data (including private notes) and embedded designs are retained.
pub fn archive(deck:&Deck,directory:Option<&Path>)->Result<Vec<u8>,String>{
    deck.validate()?;let used=used_ids(deck);let mut frozen=deck.clone();frozen.assets.retain(|a|used.contains(&a.id));
    let mut files=Files::default();
    for (index,asset) in frozen.assets.iter_mut().enumerate(){
        let bytes=read(asset,directory,MAX_PACKAGE_BYTES-files.total)?;
        let path=format!("assets/owned/source-{}.{}",index+1,asset.media_type.extension());
        files.insert(path.clone(),bytes)?;asset.source=AssetSource::Owned{path};
    }
    if let Some(b)=&mut frozen.bibliography {let asset=frozen.assets.iter().find(|a|a.id==b.asset_id).ok_or("Bibliography source is missing.")?;if let AssetSource::Owned{path}=&asset.source {b.entries=crate::citations::parse(&files.entries[path])?;}}
    frozen.validate()?;let mut json=serde_json::to_vec_pretty(&frozen).map_err(|e|e.to_string())?;json.push(b'\n');
    if json.len()>crate::project::MAX_DECK_BYTES{return Err("Packaged deck exceeds 8 MiB.".into());}
    let mut entries=vec![("deck.json".to_string(),json),("README.txt".to_string(),b"Lectern editable project\nExtract into a folder named for your presentation, then open that folder in Lectern 1.7.\nIncludes presenter notes. Font families are saved; install matching fonts separately if needed.\nHTML objects retain their existing offline isolation and require explicit interaction.\n".to_vec())];
    entries.extend(files.entries);
    zip(entries)
}
fn crc32(bytes:&[u8])->u32{
    let table:[u32;256]=std::array::from_fn(|n|{let mut c=n as u32;for _ in 0..8{c=if c&1!=0{0xedb88320^(c>>1)}else{c>>1};}c});
    !bytes.iter().fold(!0u32,|c,b|table[((c^u32::from(*b))&255)as usize]^(c>>8))
}
fn u16le(out:&mut Vec<u8>,n:u16){out.extend(n.to_le_bytes());}
fn u32le(out:&mut Vec<u8>,n:u32){out.extend(n.to_le_bytes());}
/// ZIP32 STORE: existing media is generally compressed already. Bounded sizes
/// and generated ASCII member paths need neither ZIP64 nor an extraction parser.
pub(crate) fn zip(entries:Vec<(String,Vec<u8>)>)->Result<Vec<u8>,String>{
    let count=u16::try_from(entries.len()).map_err(|_|"Too many archive members.")?;
    let mut out=Vec::new();let mut central=Vec::new();
    for(name,data)in entries{
        let offset=u32::try_from(out.len()).map_err(|_|"Archive too large.")?;let size=u32::try_from(data.len()).map_err(|_|"Asset too large.")?;
        let name_len=u16::try_from(name.len()).map_err(|_|"Archive name too long.")?;let crc=crc32(&data);
        u32le(&mut out,0x04034b50);for n in [20,0x800,0,0,33]{u16le(&mut out,n);}u32le(&mut out,crc);u32le(&mut out,size);u32le(&mut out,size);u16le(&mut out,name_len);u16le(&mut out,0);out.extend(name.as_bytes());out.extend(data);
        u32le(&mut central,0x02014b50);for n in [20,20,0x800,0,0,33]{u16le(&mut central,n);}u32le(&mut central,crc);u32le(&mut central,size);u32le(&mut central,size);for n in [name_len,0,0,0,0]{u16le(&mut central,n);}u32le(&mut central,0);u32le(&mut central,offset);central.extend(name.as_bytes());
    }
    let start=out.len() as u32;let size=central.len()as u32;out.extend(central);u32le(&mut out,0x06054b50);for n in [0,0,count,count]{u16le(&mut out,n);}u32le(&mut out,size);u32le(&mut out,start);u16le(&mut out,0);Ok(out)
}

/// Export never targets document data, any current source, or the owned-file
/// store (which can also contain files retained only for Undo/Redo).
pub fn write_archive(deck:&Deck,directory:Option<&Path>,path:&Path)->Result<(),String>{
    if path.extension().and_then(|s|s.to_str()).map(str::to_ascii_lowercase).as_deref()!=Some("zip"){return Err("Choose a .zip filename.".into());}
    let canonical=|p:&Path|p.canonicalize().ok().or_else(||Some(p.parent()?.canonicalize().ok()?.join(p.file_name()?)));
    let output=canonical(path).ok_or("Choose an existing ZIP destination folder.")?;
    if directory.and_then(|d|d.canonicalize().ok()).is_some_and(|d|output.starts_with(d.join("assets"))||output==d.join("deck.json")||output==d.join(".lectern.lock"))
        || deck.assets.iter().filter_map(|a|crate::figures::resolve(a,directory).ok()).filter_map(|p|canonical(&p)).any(|p|p==output){return Err("Choose a ZIP destination separate from the project data and source assets.".into());}
    let destination=crate::export::Destination::inspect(path)?;let bytes=archive(deck,directory)?;destination.write_private(&bytes)
}
