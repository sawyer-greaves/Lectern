//! Frozen, portable exports. No live state, source paths or editor HTML is persisted.
use std::{collections::{BTreeMap,BTreeSet},fs::{self,OpenOptions},io::{Read,Write},os::unix::fs::{MetadataExt,OpenOptionsExt},path::{Path,PathBuf}};
use adw::glib;
use crate::{figures::{Image,View,Views},model::{Deck,MediaType},render};
const MAX_INPUT:usize=128*1024*1024;
const MAX_HTML:usize=256*1024*1024;
pub fn read_regular(path:&Path,limit:usize)->Result<Vec<u8>,String>{
    let before=fs::symlink_metadata(path).map_err(|_|"Export source is missing or unreadable.")?;
    if !before.is_file() || before.len()>limit as u64{return Err("Export source is not a regular file or exceeds its size limit.".into());}
    let mut file=OpenOptions::new().read(true).custom_flags(0o400000|0o4000).open(path).map_err(|_|"Cannot open export source.")?;
    let meta=file.metadata().map_err(|_|"Cannot inspect export source.")?;
    if !meta.is_file() || stamp(&meta)!=stamp(&before){return Err("Export source changed while opening. Retry export.".into());}
    let mut bytes=Vec::new();Read::by_ref(&mut file).take(limit as u64+1).read_to_end(&mut bytes).map_err(|_|"Cannot read export source.")?;
    let after=fs::symlink_metadata(path).map_err(|_|"Export source disappeared.")?;
    if bytes.len()>limit || stamp(&after)!=stamp(&before){return Err("Export source changed while freezing. Retry export.".into());}Ok(bytes)
}
fn stamp(meta:&fs::Metadata)->(u64,u64,i64,i64,i64,i64){(meta.ino(),meta.len(),meta.mtime(),meta.mtime_nsec(),meta.ctime(),meta.ctime_nsec())}
fn uri(mime:&str,bytes:&[u8])->String{format!("data:{mime};base64,{}",glib::base64_encode(bytes))}
pub struct Snapshot {deck:Deck,views:Views,images:BTreeMap<String,String>,media:BTreeMap<String,(String,String)>,fonts:String,html_figures:BTreeMap<String,String>}
impl Snapshot {
    pub fn deck(&self)->&Deck {&self.deck}
    pub fn pptx_media(&self,ids:&[String])->Result<BTreeMap<String,crate::pptx::Media>,String>{
        let mut result=BTreeMap::new();
        for id in ids {
            let asset=self.deck.assets.iter().find(|a|&a.id==id).ok_or("Missing frozen media asset.")?;
            let (_,data)=self.media.get(id).ok_or("Missing frozen media bytes.")?;
            let image=self.views.get(id).and_then(|v|v.image.as_ref()).ok_or("Missing frozen media dimensions.")?;
            let poster=self.images.get(id).and_then(|s|s.strip_prefix("data:image/png;base64,")).ok_or("Missing frozen media poster.")?;
            result.insert(id.clone(),crate::pptx::Media{kind:asset.media_type,bytes:glib::base64_decode(data),poster:glib::base64_decode(poster),width:u32::try_from(image.width).map_err(|_|"Invalid video width.")?,height:u32::try_from(image.height).map_err(|_|"Invalid video height.")?});
        }Ok(result)
    }

    pub fn freeze(deck:&Deck,directory:Option<&Path>)->Result<Self,String>{
        Self::freeze_with_posters(deck, directory, &Views::new())
    }

    /// Only the native presenter supplies already decoded editor posters.
    pub fn freeze_with_posters(deck:&Deck, directory:Option<&Path>, posters:&Views) -> Result<Self,String> {
        deck.validate()?;let mut used=BTreeSet::new();
        for object in deck.slides.iter().flat_map(|slide|&slide.elements){for id in object.content.asset_ids(){used.insert(id);}}
        if let Some(id)=&deck.template.logo_asset_id {if deck.template.id=="academic" || crate::customization::layout(deck).is_some_and(|t|t.shared_components.header.visible){used.insert(id);}}
        if let Some(id)=&deck.template.background_asset_id {used.insert(id);}
        if let Some(b)=&deck.bibliography{used.insert(&b.asset_id);}
        let mut frozen_deck=deck.clone();
        let mut views=Views::new();let mut images=BTreeMap::new();let mut media=BTreeMap::new();let mut total=0;let mut encoded=0;let mut html_figures=BTreeMap::new();
        for id in used {
            let asset=deck.assets.iter().find(|asset|asset.id==id).ok_or("Export asset is missing.")?;
            let path=crate::figures::resolve(asset,directory)?;
            let label=path.file_name().and_then(|name|name.to_str()).unwrap_or("linked asset");
            let video_stamp = asset.media_type.is_video().then(|| crate::video::stamp(&path)).transpose()?;
            let source=read_regular(&path,if asset.media_type==MediaType::Bibtex{crate::citations::MAX_BYTES}else if asset.media_type.is_video(){crate::video::MAX_SOURCE_BYTES}else{crate::figures::MAX_SOURCE_BYTES}).map_err(|error|format!("Cannot export {label}: {error}"))?;
            total+=source.len();if total>MAX_INPUT{return Err("Frozen media exceeds the 128 MiB export budget. Use smaller source files.".into());}
            if asset.media_type==MediaType::Bibtex {
                let entries=crate::citations::parse(&source)?;
                if let Some(b)=&mut frozen_deck.bibliography{b.entries=entries.clone();}
                views.insert(id.to_string(),View{bibliography:Some(entries),image:None,message:String::new()});continue;
            }
            if asset.media_type==MediaType::Html {let data=crate::interactive::encoded(crate::interactive::validate(&source)?)?;encoded+=data.len();if encoded>192*1024*1024{return Err("Interactive HTML exceeds the export budget.".into());}html_figures.insert(id.to_string(),data);continue;}
            let (mut image, frozen) = if let Some(before) = video_stamp {
                let revision = crate::video::revision(&before)?;
                let cached = posters.get(id).and_then(|v| v.image.as_ref())
                    .filter(|image| image.revision == revision);
                let image = match cached {
                    Some(poster) => poster.clone(),
                    None => crate::video::load(&path,asset.media_type)
                        .map_err(|error|format!("Cannot export {label}: {error}"))?,
                };
                if image.revision != revision || crate::video::stamp(&path)? != before {
                    return Err("Video changed while freezing. Retry export.".into());
                }
                media.insert(id.to_string(),(asset.media_type.mime().into(),glib::base64_encode(&source).to_string()));
                let frozen = uri("image/png", &image.png);
                (image, frozen)
            } else if asset.media_type == MediaType::Pdf {
                // The original PDF is already validated and measured by Poppler
                // here. Never render a second, unused editor PNG for this view.
                let (svg, w, h) = crate::export_vector::convert_sized(&source,true,0.,0.)
                    .map_err(|error|format!("Cannot export {label}: {error}"))?;
                let revision = glib::compute_checksum_for_data(glib::ChecksumType::Sha256,&source)
                    .ok_or("Cannot identify PDF.")?.to_string();
                (Image { png: Vec::new(), width: w.ceil() as i32, height: h.ceil() as i32, revision },
                    uri("image/svg+xml", &svg))
            } else {
                let image = crate::figures::decode(&source,asset.media_type)
                    .map_err(|error|format!("Cannot export {label}: {error}"))?;
                let frozen = if asset.media_type == MediaType::Svg {
                    uri("image/svg+xml",&crate::export_vector::convert(&source,false,image.width as f64,image.height as f64)
                        .map_err(|error|format!("Cannot export {label}: {error}"))?)
                } else {
                    uri(asset.media_type.mime(),&source)
                };
                (image, frozen)
            };
            encoded+=frozen.len()+media.get(id).map_or(0,|(_,data)|data.len());
            if encoded>192*1024*1024{return Err("Frozen vector/media data exceeds the 192 MiB export budget.".into());}
            // The shared renderer needs dimensions/revision, not a duplicate PNG buffer.
            image.png=Vec::new();
            images.insert(id.to_string(),frozen);views.insert(id.to_string(),View{bibliography:None,image:Some(image),message:String::new()});
        }
        crate::citations::Context::new(&frozen_deck,None).strict()?;
        let fonts=crate::export_fonts::css(&frozen_deck)?;
        Ok(Self{deck:frozen_deck,views,images,media,fonts,html_figures})
    }
    pub fn html(&self,pdf:bool)->Result<String,String>{
        let mut slides=String::new();
        for index in 0..self.deck.slides.len(){
            let mut body=render::slide_body(&self.deck,index,&self.views).ok_or("Cannot render export slide.")?;
            body=body.replace(&format!("src=\"{}\"",render::DEFAULT_LOGO_URI),&format!("src=\"{}\"",render::default_logo_export_uri()));
            for (id,view) in &self.views {
                let Some(image)=view.image.as_ref() else {continue;};
                let old=format!("lectern://app/figures/asset-{id}/{}.png",image.revision);
                let src = format!("src=\"{old}\"");
                if !body.contains(&src) { continue; }
                body=body.replace(&src,&format!("src=\"{}\"",self.images[id]));
                if self.media.contains_key(id){let media_type=self.deck.assets.iter().find(|a|a.id==*id).unwrap().media_type;
                    body=body.replace(&format!("data-media=\"lectern://app/media/asset-{id}/{}.{}\"",image.revision,media_type.extension()),&format!("data-media-id=\"{}\"",render::escape(id)));
                }
            }
            body=body.replace("class=\"preview-video\"","class=\"play-media\"").replace("Preview video</button>","Play video</button>").replace("Preview GIF</button>","Play GIF</button>");
            slides.push_str(&body);if slides.len()>MAX_HTML{return Err("Export exceeds the 256 MiB HTML budget.".into());}
        }
        let mut katex_css=include_str!("../assets/vendor/katex/katex.min.css").to_string();
        // Embedded at compile time, so installed apps never read the source tree.
        for (name,bytes) in KATEX_FONTS {katex_css=katex_css.replace(&format!("url(fonts/{name})"),&format!("url({})",uri(if name.ends_with("woff2"){"font/woff2"}else if name.ends_with("woff"){"font/woff"}else{"font/ttf"},bytes)));}
        let dimensions=self.deck.dimensions;
        let css=format!("{}\n{}\n{}\n{}\n@page{{size:{}px {}px;margin:0}}",include_str!("../assets/stage/stage.css"),katex_css,self.fonts,include_str!("../assets/export/export.css"),dimensions.width,dimensions.height);
        let media=if pdf {"{}".to_string()}else{serde_json::to_string(&self.media).map_err(|_|"Cannot freeze playback data.")?};
        let html_figures=if pdf{"{}".to_string()}else{serde_json::to_string(&self.html_figures).map_err(|_|"Cannot freeze interactive HTML.")?};
        let interactive=format!("{}\n{}",include_str!("../assets/interactive/interactive.js"),include_str!("../assets/export/appearances.js"));
        let scripts=format!("{}\n{}\nwindow.lecternMedia={media};window.lecternHTML={html_figures};window.lecternPDF={pdf};\n{interactive}\n{}",include_str!("../assets/vendor/katex/katex.min.js"),include_str!("../assets/stage/math.js"),include_str!("../assets/export/export.js"));
        let frames=if !pdf && !self.html_figures.is_empty(){"blob:"}else{"'none'"};
        let extra_scripts=if !pdf && !self.html_figures.is_empty(){" 'unsafe-eval' data: blob:"}else{""};
        let resources=if !pdf && !self.html_figures.is_empty(){" data: blob:"}else{""};
        let font_resources=if !pdf && !self.html_figures.is_empty(){" blob:"}else{""};
        let html=format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline'{extra_scripts}; style-src 'unsafe-inline'{resources}; img-src data: blob:; font-src data:{font_resources}; media-src blob: data:; connect-src 'none'; frame-src {frames}; object-src 'none'; base-uri 'none'; form-action 'none'; worker-src 'none'\"><title>{}</title><style>{css}</style></head><body><main id=\"slides\">{slides}</main><nav id=\"viewer-controls\" aria-label=\"Presentation\"><button id=\"previous\" type=\"button\">Previous</button><output id=\"slide-count\"></output><button id=\"next\" type=\"button\">Next</button><button id=\"fullscreen\" type=\"button\">Fullscreen</button></nav><p id=\"export-status\" role=\"status\"></p><script>{}</script></body></html>",render::escape(&self.deck.title),scripts.replace("</script", "<\\/script"));
        if html.len()>MAX_HTML{return Err("Export exceeds the 256 MiB HTML budget.".into());}Ok(html)
    }
}
include!(concat!(env!("OUT_DIR"),"/export_fonts.rs"));

/// Capture the chosen destination revision. Recheck it before atomically replacing.
pub struct Destination {pub path:PathBuf,previous:Option<(u64,u64,i64,i64,i64,i64)>}
impl Destination {
    pub fn inspect(path:&Path)->Result<Self,String>{
        if !path.is_absolute(){return Err("Choose an absolute local export path.".into());}
        let previous=match fs::symlink_metadata(path){Ok(meta) if meta.is_file()=>Some(stamp(&meta)),Ok(_)=>return Err("Export destination must be a regular file, not a link or folder.".into()),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,Err(_)=>return Err("Cannot inspect export destination.".into())};
        Ok(Self{path:path.into(),previous})
    }
    pub fn write(&self,bytes:&[u8])->Result<(),String>{self.write_mode(bytes,0o666)}
    pub fn write_private(&self,bytes:&[u8])->Result<(),String>{self.write_mode(bytes,0o600)}
    fn write_mode(&self,bytes:&[u8],mode:u32)->Result<(),String>{
        let parent=self.path.parent().ok_or("Choose an export folder.")?;
        let temporary=parent.join(format!(".lectern-export-{}.tmp",crate::model::new_id()));
        let mut file=OpenOptions::new().write(true).create_new(true).mode(mode).open(&temporary).map_err(|_|"Cannot create export in this folder.")?;
        struct Cleanup(PathBuf);impl Drop for Cleanup{fn drop(&mut self){let _=fs::remove_file(&self.0);}}
        let _cleanup=Cleanup(temporary.clone());
        file.write_all(bytes).and_then(|_|file.sync_all()).map_err(|_|"Cannot finish export. Previous output was preserved.")?;
        let now=Self::inspect(&self.path)?;if now.previous!=self.previous{return Err("Export destination changed. Choose it again; previous output was preserved.".into());}
        fs::rename(&temporary,&self.path).map_err(|_|"Cannot replace export. Previous output was preserved.")?;
        Ok(())
    }
}
