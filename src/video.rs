//! Bounded local media inspection and poster extraction. No network URI is accepted.
use std::{ffi::{c_char,c_void,CString}, fs::{File,OpenOptions}, io::{Read,Seek,SeekFrom}, os::unix::{fs::OpenOptionsExt,io::AsRawFd}, path::Path, ptr, sync::OnceLock};
use adw::{gio,glib::{self,translate::*},gtk::gdk_pixbuf,prelude::*};
use crate::{figures::{self,Image,Stamp},model::{AssetSource,Deck,LinkedAsset,MediaType}};
pub const MAX_SOURCE_BYTES: usize=512*1024*1024;
const SECOND:u64=1_000_000_000;
type Obj=*mut glib::gobject_ffi::GObject;
#[link(name="libgstreamer-1.0.so.0",kind="dylib",modifiers="+verbatim")]
unsafe extern "C" {
    fn gst_init_check(argc:*mut i32,argv:*mut *mut *mut c_char,error:*mut *mut glib::ffi::GError)->i32;
    fn gst_element_factory_make(factory:*const c_char,name:*const c_char)->Obj;
    fn gst_element_set_state(element:Obj,state:i32)->i32;
    fn gst_caps_from_string(value:*const c_char)->*mut c_void;
    fn gst_mini_object_unref(value:*mut c_void);
    fn gst_sample_get_buffer(sample:*mut c_void)->*mut c_void;
    fn gst_buffer_get_size(buffer:*mut c_void)->usize;
    fn gst_buffer_extract(buffer:*mut c_void,offset:usize,destination:*mut c_void,size:usize)->usize;
}
#[link(name="libgstpbutils-1.0.so.0",kind="dylib",modifiers="+verbatim")]
unsafe extern "C" {
    fn gst_discoverer_new(timeout:u64,error:*mut *mut glib::ffi::GError)->Obj;
    fn gst_discoverer_discover_uri(discoverer:Obj,uri:*const c_char,error:*mut *mut glib::ffi::GError)->Obj;
    fn gst_discoverer_info_get_result(info:Obj)->i32;
    fn gst_discoverer_info_get_video_streams(info:Obj)->*mut glib::ffi::GList;
    fn gst_discoverer_stream_info_list_free(list:*mut glib::ffi::GList);
    fn gst_discoverer_video_info_get_width(info:Obj)->u32;
    fn gst_discoverer_video_info_get_height(info:Obj)->u32;
}
#[link(name="libgstapp-1.0.so.0",kind="dylib",modifiers="+verbatim")]
unsafe extern "C" {
    fn gst_app_sink_set_caps(sink:Obj,caps:*mut c_void);
    fn gst_app_sink_try_pull_preroll(sink:Obj,timeout:u64)->*mut c_void;
}
struct Object(Obj);
impl Drop for Object {fn drop(&mut self){unsafe{glib::gobject_ffi::g_object_unref(self.0);}}}
struct Mini(*mut c_void);
impl Drop for Mini {fn drop(&mut self){unsafe{gst_mini_object_unref(self.0);}}}
struct Pipeline(Object);
impl Drop for Pipeline {fn drop(&mut self){unsafe{gst_element_set_state(self.0.0,1);}}}
fn error_free(error:*mut glib::ffi::GError){if !error.is_null(){let _:glib::Error=unsafe{from_glib_full(error)};}}
fn init()->Result<(),String>{
    static INIT:OnceLock<Result<(),String>>=OnceLock::new();
    INIT.get_or_init(||{let mut error=ptr::null_mut();let ok=unsafe{gst_init_check(ptr::null_mut(),ptr::null_mut(),&mut error)};error_free(error);if ok!=0{Ok(())}else{Err("The local video decoder could not start.".into())}}).clone()
}
fn element(factory:&str)->Result<Object,String>{
    let factory=CString::new(factory).unwrap();let object=unsafe{gst_element_factory_make(factory.as_ptr(),ptr::null())};
    if object.is_null(){return Err("A required local video decoder component is unavailable.".into());}
    unsafe{glib::gobject_ffi::g_object_ref_sink(object);} Ok(Object(object))
}
pub fn media_type(path:&Path)->Result<MediaType,String>{match path.extension().and_then(|ext|ext.to_str()).map(str::to_ascii_lowercase).as_deref(){
    Some("mp4"|"m4v")=>Ok(MediaType::Mp4),Some("gif")=>Ok(MediaType::Gif),Some("webm")=>Ok(MediaType::Webm),_=>Err("Choose an MP4, animated GIF or WebM file.".into())}}
pub fn stamp(path:&Path)->Result<Stamp,String>{figures::stamp_with_limit(path,MAX_SOURCE_BYTES).map_err(|error|error.replace("Figure","Video").replace("figure","video").replace("image","media").replace("32 MiB","512 MiB"))}
pub fn asset_for_path(path:&Path,directory:Option<&Path>)->Result<LinkedAsset,String>{
    if !path.is_absolute()||path.to_str().is_none(){return Err("Choose a local video with a UTF-8 path.".into());}
    let source=directory.and_then(|base|path.strip_prefix(base).ok()).and_then(Path::to_str).filter(|path|crate::model::safe_project_path(path))
        .map(|path|AssetSource::Project{path:path.into()}).unwrap_or_else(||AssetSource::External{path:path.to_str().unwrap().into()});
    let asset=LinkedAsset{id:crate::model::new_id(),media_type:media_type(path)?,source};let mut deck=Deck::blank();deck.assets.push(asset.clone());deck.validate()?;Ok(asset)
}
pub fn open(path:&Path)->Result<File,String>{
    stamp(path)?;let file=OpenOptions::new().read(true).custom_flags(0o400000|0o4000).open(path).map_err(|_|"Cannot open video — check its file and permissions.")?;
    let meta=file.metadata().map_err(|_|"Cannot inspect video.")?;
    if !meta.is_file()||meta.len()>MAX_SOURCE_BYTES as u64{return Err("Choose a regular video no larger than 512 MiB.".into());}Ok(file)
}
pub fn load(path:&Path,media:MediaType)->Result<Image,String>{
    if !media.is_video(){return Err("Choose a video file.".into());}
    let before=stamp(path)?;let mut file=open(path)?;
    let mut signature=[0;12]; let count=file.read(&mut signature).map_err(|_|"Cannot read video header.")?;
    let valid=match media {MediaType::Gif=>count>=6 && (&signature[..6]==b"GIF87a"||&signature[..6]==b"GIF89a"),MediaType::Mp4=>count>=8 && &signature[4..8]==b"ftyp",MediaType::Webm=>count>=4 && signature[..4]==[0x1a,0x45,0xdf,0xa3],_=>false};
    if !valid{return Err("Video format does not match its extension, or the file is damaged.".into());}
    file.seek(SeekFrom::Start(0)).map_err(|_|"Cannot seek video.")?;
    let mut image=if media==MediaType::Gif{
        // GIFs have a smaller byte limit because animated image decoding retains frames.
        if file.metadata().map_err(|_|"Cannot read GIF.")?.len()>32*1024*1024{return Err("GIF exceeds the 32 MiB animation limit.".into());}
        let mut bytes=Vec::new();file.read_to_end(&mut bytes).map_err(|_|"Cannot read GIF.")?;
        gif_poster(&bytes)?
    }else{poster(&file)?};
    if stamp(path)?!=before{return Err("Video is being updated — waiting for a complete file.".into());}
    image.revision=revision(&before)?;Ok(image)
}
pub fn revision(stamp:&Stamp)->Result<String,String>{Ok(glib::compute_checksum_for_data(glib::ChecksumType::Sha256,format!("{stamp:?}").as_bytes()).ok_or("Cannot identify video revision.")?.to_string())}
fn validate_gif(bytes:&[u8])->Result<(),String>{
    let invalid=||"GIF data is incomplete or invalid.".to_string();
    if bytes.len()<13{return Err(invalid());}
    let width=u16::from_le_bytes([bytes[6],bytes[7]]) as u64;let height=u16::from_le_bytes([bytes[8],bytes[9]]) as u64;
    if width==0||height==0||width>8192||height>8192||width*height>16_000_000{return Err("GIF dimensions exceed the 16 megapixel/8192 pixel limit.".into());}
    let mut offset=13+if bytes[10]&0x80!=0{3*(1usize<<((bytes[10]&7)+1))}else{0};let mut frames=0u64;
    let blocks=|offset:&mut usize|->Result<(),String>{loop{let size=*bytes.get(*offset).ok_or_else(invalid)? as usize;*offset+=1;if size==0{return Ok(());}*offset=offset.checked_add(size).filter(|end|*end<=bytes.len()).ok_or_else(invalid)?;}};
    loop{let marker=*bytes.get(offset).ok_or_else(invalid)?;offset+=1;match marker{
        0x3b=>break,
        0x21=>{offset+=1;blocks(&mut offset)?;},
        0x2c=>{let descriptor=bytes.get(offset..offset+9).ok_or_else(invalid)?;let w=u16::from_le_bytes([descriptor[4],descriptor[5]]) as u64;let h=u16::from_le_bytes([descriptor[6],descriptor[7]]) as u64;
            let left=u16::from_le_bytes([descriptor[0],descriptor[1]]) as u64;let top=u16::from_le_bytes([descriptor[2],descriptor[3]]) as u64;
            if w==0||h==0||left+w>width||top+h>height{return Err(invalid());}
            let packed=descriptor[8];offset+=9;if packed&0x80!=0{offset+=3*(1usize<<((packed&7)+1));}
            let code=*bytes.get(offset).ok_or_else(invalid)?;if !(2..=8).contains(&code){return Err(invalid());}offset+=1;blocks(&mut offset)?;frames+=1;
            if frames>2048||frames*width*height>128_000_000{return Err("GIF animation exceeds the 128 megapixel total-frame budget. Use MP4 or WebM for longer animations.".into());}
        }
        _=>return Err(invalid()),
    }}
    if frames==0{return Err("GIF contains no image frames.".into());}Ok(())
}
fn gif_poster(bytes:&[u8])->Result<Image,String>{
    validate_gif(bytes)?;
    let loader=gdk_pixbuf::PixbufLoader::with_type("gif").map_err(|_|"The GIF decoder is unavailable.")?;
    let rejected=std::rc::Rc::new(std::cell::Cell::new(false));let flag=rejected.clone();
    loader.connect_size_prepared(move |loader,w,h|{if w<=0||h<=0||w>8192||h>8192||i64::from(w)*i64::from(h)>16_000_000{flag.set(true);loader.set_size(1,1);}else{let factor=(1024.0/w.max(h) as f64).min(1.0);loader.set_size((w as f64*factor).round().max(1.0) as i32,(h as f64*factor).round().max(1.0) as i32);}});
    let written=loader.write(bytes);let closed=loader.close();if rejected.get(){return Err("GIF dimensions exceed the 16 megapixel/8192 pixel limit.".into());}
    written.and(closed).map_err(|_|"Cannot decode GIF — the file may be damaged.")?;
    let image=loader.animation().map(|animation|animation.static_image()).flatten().or_else(||loader.pixbuf()).ok_or("GIF contains no image.")?;
    figures::preview(image)
}
fn poster(file:&File)->Result<Image,String>{
    init()?;
    // A private descriptor pins the chosen file throughout discovery and decoding.
    let uri=CString::new(gio::File::for_path(format!("/proc/self/fd/{}",file.as_raw_fd())).uri().as_str()).unwrap();
    let mut error=ptr::null_mut();let discoverer=unsafe{gst_discoverer_new(5*SECOND,&mut error)};error_free(error);
    if discoverer.is_null(){return Err("Cannot prepare video inspection.".into());}let discoverer=Object(discoverer);
    error=ptr::null_mut();let info=unsafe{gst_discoverer_discover_uri(discoverer.0,uri.as_ptr(),&mut error)};error_free(error);
    if info.is_null(){return Err("Cannot read video — its format or codec may be unsupported.".into());}let info=Object(info);
    let result=unsafe{gst_discoverer_info_get_result(info.0)};
    if result!=0{return Err(if result==5{"A decoder for this video's encoding is unavailable. Try a supported MP4/WebM encoding."}else{"Cannot decode video — it may be damaged, unsupported or too slow to inspect."}.into());}
    let streams=unsafe{gst_discoverer_info_get_video_streams(info.0)};
    if streams.is_null(){return Err("This file contains no video stream.".into());}
    let stream=unsafe{(*streams).data as Obj};let (width,height)=unsafe{(gst_discoverer_video_info_get_width(stream),gst_discoverer_video_info_get_height(stream))};
    unsafe{gst_discoverer_stream_info_list_free(streams);}
    if width==0||height==0||width>32768||height>32768||u64::from(width)*u64::from(height)>64_000_000{return Err("Video dimensions exceed the 64 megapixel/32768 pixel limit.".into());}
    let scale=(1024.0/width.max(height) as f64).min(1.0);let width=(width as f64*scale).round().max(1.0) as i32;let height=(height as f64*scale).round().max(1.0) as i32;
    let player=Pipeline(element("playbin")?);let sink=element("appsink")?;let audio=element("fakesink")?;
    let caps=unsafe{gst_caps_from_string(CString::new(format!("video/x-raw,format=RGBA,width={width},height={height},pixel-aspect-ratio=1/1")).unwrap().as_ptr())};
    if caps.is_null(){return Err("Cannot prepare video poster dimensions.".into());}let caps=Mini(caps);
    unsafe{
        gst_app_sink_set_caps(sink.0,caps.0);
        glib::gobject_ffi::g_object_set(sink.0,c"max-buffers".as_ptr(),1u32,c"sync".as_ptr(),0i32,ptr::null::<c_char>());
        glib::gobject_ffi::g_object_set(player.0.0,c"uri".as_ptr(),uri.as_ptr(),c"video-sink".as_ptr(),sink.0,c"audio-sink".as_ptr(),audio.0,c"flags".as_ptr(),1u32,ptr::null::<c_char>());
    }
    if unsafe{gst_element_set_state(player.0.0,3)}==0{return Err("Cannot prepare video playback.".into());}
    let sample=unsafe{gst_app_sink_try_pull_preroll(sink.0,5*SECOND)};
    if sample.is_null(){return Err("Cannot decode the first video frame. Check its format/codec.".into());}let sample=Mini(sample);
    let buffer=unsafe{gst_sample_get_buffer(sample.0)};let expected=width as usize*height as usize*4;
    if buffer.is_null()||unsafe{gst_buffer_get_size(buffer)}!=expected{return Err("The video decoder returned an unsupported frame layout.".into());}
    let mut pixels=vec![0;expected];if unsafe{gst_buffer_extract(buffer,0,pixels.as_mut_ptr().cast(),expected)}!=expected{return Err("Cannot read the video poster.".into());}
    figures::preview(gdk_pixbuf::Pixbuf::from_bytes(&glib::Bytes::from_owned(pixels),gdk_pixbuf::Colorspace::Rgb,true,8,width,height,width*4))
}
/// Single-range responses for local media seeking. No multipart or unbounded allocation.
pub fn byte_range(value:Option<&str>,length:u64)->Result<(u64,u64,bool),String>{
    if length==0{return Err("Video is empty.".into());}let Some(value)=value else{return Ok((0,length-1,false));};
    let value=value.strip_prefix("bytes=").ok_or("Unsupported media range.")?;let (start,end)=value.split_once('-').ok_or("Invalid media range.")?;
    if value.contains(','){return Err("Multiple media ranges are unsupported.".into());}
    let (start,end)=if start.is_empty(){let count=end.parse::<u64>().map_err(|_|"Invalid media range.")?;if count==0{return Err("Invalid media range.".into());}(length.saturating_sub(count),length-1)}else{let start=start.parse::<u64>().map_err(|_|"Invalid media range.")?;let end=if end.is_empty(){length-1}else{end.parse::<u64>().map_err(|_|"Invalid media range.")?.min(length-1)};(start,end)};
    if start>=length||end<start{return Err("Media range is outside the file.".into());}Ok((start,end,true))
}
pub fn read_range(path:&Path,range:Option<&str>)->Result<(Vec<u8>,u64,u64,u64,bool),String>{
    let mut file=open(path)?;let length=file.metadata().map_err(|_|"Cannot inspect video.")?.len();let (start,end,partial)=byte_range(range,length)?;
    // Respond to large open-ended ranges in bounded chunks. WebKit can request the next range.
    let end=if partial{end.min(start+8*1024*1024-1)}else{end};
    if end-start+1>32*1024*1024{return Err("Video streaming requires a byte-range request for files over 32 MiB.".into());}
    file.seek(SeekFrom::Start(start)).map_err(|_|"Cannot seek video.")?;let mut bytes=vec![0;(end-start+1) as usize];file.read_exact(&mut bytes).map_err(|_|"Cannot read video range.")?;Ok((bytes,start,end,length,partial))
}
