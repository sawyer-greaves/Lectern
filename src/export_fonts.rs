//! Resolve and freeze installed font faces without adding an external tool dependency.
use std::{collections::BTreeSet,ffi::{CStr,CString,c_char,c_void},ptr,path::Path};
use crate::model::{Content,Deck};
#[link(name="libfontconfig.so.1",kind="dylib",modifiers="+verbatim")]
unsafe extern "C" {
    fn FcPatternCreate()->*mut c_void;
    fn FcPatternDestroy(pattern:*mut c_void);
    fn FcPatternAddString(pattern:*mut c_void,object:*const c_char,value:*const u8)->i32;
    fn FcPatternAddInteger(pattern:*mut c_void,object:*const c_char,value:i32)->i32;
    fn FcConfigSubstitute(config:*mut c_void,pattern:*mut c_void,kind:i32)->i32;
    fn FcDefaultSubstitute(pattern:*mut c_void);
    fn FcFontMatch(config:*mut c_void,pattern:*mut c_void,result:*mut i32)->*mut c_void;
    fn FcCharSetCreate()->*mut c_void;
    fn FcCharSetDestroy(set:*mut c_void);
    fn FcCharSetAddChar(set:*mut c_void,ch:u32)->i32;
    fn FcCharSetHasChar(set:*const c_void,ch:u32)->i32;
    fn FcPatternAddCharSet(pattern:*mut c_void,object:*const c_char,set:*const c_void)->i32;
    fn FcPatternGetCharSet(pattern:*mut c_void,object:*const c_char,index:i32,set:*mut *mut c_void)->i32;
    fn FcPatternGetInteger(pattern:*mut c_void,object:*const c_char,index:i32,value:*mut i32)->i32;
    fn FcPatternGetString(pattern:*mut c_void,object:*const c_char,index:i32,value:*mut *mut u8)->i32;
}
struct Pattern(*mut c_void);
impl Drop for Pattern {fn drop(&mut self){unsafe{FcPatternDestroy(self.0);}}}
fn table<'a>(bytes:&'a [u8],tag:&[u8;4])->Option<&'a [u8]>{
    let n=u16::from_be_bytes(bytes.get(4..6)?.try_into().ok()?) as usize;
    for i in 0..n {let row=bytes.get(12+i*16..28+i*16)?;if &row[..4]==tag {
        let start=u32::from_be_bytes(row[8..12].try_into().ok()?) as usize;let len=u32::from_be_bytes(row[12..16].try_into().ok()?) as usize;
        return bytes.get(start..start.checked_add(len)?);
    }}None
}
fn face(family:&str,bold:bool,italic:bool,required:Option<u32>,characters:&BTreeSet<u32>)->Result<(String,Vec<u8>,BTreeSet<u32>,bool),String>{
    let query=Pattern(unsafe{FcPatternCreate()});if query.0.is_null(){return Err("Cannot prepare font lookup.".into());}
    let name=CString::new(family).map_err(|_|"Invalid font family.")?;
    if let Some(ch)=required {
        unsafe {let set=FcCharSetCreate();if set.is_null(){return Err("Cannot prepare fallback font lookup.".into());}FcCharSetAddChar(set,ch);FcPatternAddCharSet(query.0,c"charset".as_ptr(),set);FcCharSetDestroy(set);}
    }
    let matched=unsafe {
        FcPatternAddString(query.0,c"family".as_ptr(),name.as_ptr().cast());
        FcPatternAddInteger(query.0,c"weight".as_ptr(),if bold {200}else{80});
        FcPatternAddInteger(query.0,c"slant".as_ptr(),if italic {100}else{0});
        FcConfigSubstitute(ptr::null_mut(),query.0,0);FcDefaultSubstitute(query.0);
        let mut result=0;FcFontMatch(ptr::null_mut(),query.0,&mut result)
    };
    if matched.is_null(){return Err(format!("Cannot resolve export font {family}."));}let matched=Pattern(matched);
    let mut path=ptr::null_mut();if unsafe{FcPatternGetString(matched.0,c"file".as_ptr(),0,&mut path)}!=0 || path.is_null(){return Err(format!("No font file for {family}."));}
    let mut actual=ptr::null_mut();
    if unsafe{FcPatternGetString(matched.0,c"family".as_ptr(),0,&mut actual)}==0 && !actual.is_null() {
        let actual=unsafe{CStr::from_ptr(actual.cast())}.to_string_lossy();
        if required.is_none() && !["sans-serif","sans","serif","monospace","system-ui"].contains(&family.to_ascii_lowercase().as_str()) && !actual.eq_ignore_ascii_case(family) {return Err(format!("Export font {family} is unavailable (resolved to {actual}). Choose an installed font."));}
    }
    let path=unsafe{CStr::from_ptr(path.cast())}.to_str().map_err(|_|"Invalid font file path.")?.to_string();
    let bytes=crate::export::read_regular(Path::new(&path),32*1024*1024).map_err(|error|format!("Cannot embed font {family}: {error}"))?;
    if bytes.get(..4)!=Some(b"OTTO") && bytes.get(..4)!=Some(&[0,1,0,0]) {return Err(format!("Font {family} is not a supported standalone OpenType/TrueType face. Choose another font."));}
    if let Some(os2)=table(&bytes,b"OS/2") {
        let flags=os2.get(8..10).map(|v|u16::from_be_bytes([v[0],v[1]])).unwrap_or(2);
        if flags & (2|512)!=0 {return Err(format!("Font {family} disallows outline embedding. Choose an embeddable font."));}
    }
    let mut charset=ptr::null_mut();
    if unsafe{FcPatternGetCharSet(matched.0,c"charset".as_ptr(),0,&mut charset)}!=0 || charset.is_null(){return Err("Cannot inspect frozen font glyphs.".into());}
    let covered=characters.iter().copied().filter(|ch|unsafe{FcCharSetHasChar(charset,*ch)}!=0).collect();
    let mut slant=0;unsafe{FcPatternGetInteger(matched.0,c"slant".as_ptr(),0,&mut slant);}
    Ok((path,bytes,covered,slant!=0))
}
pub fn css(deck:&Deck)->Result<String,String>{
    let mut families=BTreeSet::from([deck.default_font.clone(),"monospace".into()]);
    for element in deck.slides.iter().flat_map(|s|&s.elements){if let Content::Text{text,style}=&element.content {if text.contains('`'){families.insert(style.code_font_family.clone().unwrap_or_else(||deck.default_code_font.clone()));}if let Some(family)=crate::customization::resolved_text_style(deck,style).font_family {families.insert(family);}}}
    if families.len()>32{return Err("Export supports up to 32 font families.".into());}
    let mut characters:BTreeSet<u32>="0123456789 /LECTRNInstitution logox•☐☑".chars().map(u32::from).collect();
    let mut add=|text:&str|{characters.extend(text.chars().filter(|ch|!ch.is_control()).map(u32::from));};
    for (_,reference) in crate::citations::Context::new(deck,None).references(){add(&reference);}
    add(&deck.template.date);add(&deck.title);
    add(&deck.template.institution);add(&deck.template.department);
    for section in &deck.sections {add(&section.title);}
    for element in deck.slides.iter().flat_map(|slide|&slide.elements){match &element.content {
        Content::Text{text,..}=>add(text),Content::Math{caption,..}|Content::Diagram{caption,..}=>add(caption),_=>(),
    }}
    let mut result=String::new();
    for family in families {
        let mut seen=BTreeSet::new();
        for italic in [false,true] {for bold in [false,true] {
            let mut missing=characters.clone();let mut required=None;let mut attempts=0;
            while !missing.is_empty() {
                let (path,bytes,coverage,actual_italic)=face(&family,bold,italic,required,&missing)?;
                if coverage.is_empty() || required.is_some_and(|ch|!coverage.contains(&ch)) {return Err(format!("No portable glyph font for U+{:04X}. Choose a supported font.",required.unwrap_or(*missing.first().unwrap())));}
                let variable=table(&bytes,b"fvar").is_some();
                // A variable face already emitted at the other requested weight covers both.
                let native_weight=table(&bytes,b"OS/2").and_then(|table|table.get(4..6)).map(|v|u16::from_be_bytes([v[0],v[1]])).filter(|weight|(1..=1000).contains(weight)).unwrap_or(400);
                let weight=if variable {"100 900".to_string()}else{native_weight.to_string()};
                let key=(path,actual_italic,weight.clone(),coverage.iter().copied().collect::<Vec<_>>());
                if seen.insert(key) {
                    let ranges=coverage.iter().map(|ch|format!("U+{ch:X}")).collect::<Vec<_>>().join(",");
                    let mime=if bytes.starts_with(b"OTTO") {"font/otf"}else{"font/ttf"};
                    result.push_str(&format!("@font-face{{font-family:{};font-style:{};font-weight:{weight};unicode-range:{ranges};src:url(data:{mime};base64,{})}}\n",serde_json::to_string(&family).unwrap(),if actual_italic{"italic"}else{"normal"},adw::glib::base64_encode(&bytes)));
                }
                missing.retain(|ch|!coverage.contains(ch));required=missing.first().copied();attempts+=1;
                if result.len()>64*1024*1024 || attempts>32{return Err("Embedded fonts exceed the export budget (64 MiB / 32 fallback faces per style).".into());}
            }
        }}
    }
    Ok(result)
}
