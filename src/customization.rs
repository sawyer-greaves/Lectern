//! Strict data-only design contract and resolution. Imported sources are never linked.
use std::{collections::BTreeMap, io::Read, path::Path};
use serde::{Deserialize, Serialize};
use crate::model::{Deck, Rect, Content, Element, TextStyle, MathStyle, Alignment, new_id};

pub const ROLES: [&str;12] = ["paper","ink","muted","accent","divider","surface","surface_border","code_surface","code_border","task_border","task_fill","task_mark"];
pub const MAX_IMPORT_BYTES: usize = 64 * 1024;
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Designs { pub palettes: Vec<Palette>, pub templates: Vec<Layout> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette { pub format: String, pub version: u32, pub kind: String, pub id: String, pub name: String, pub description: String, #[serde(deserialize_with = "unique_colors")] pub colors: BTreeMap<String,String> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub format: String, pub version: u32, pub kind: String, pub id: String, pub name: String, pub description: String,
    pub slide: ReferenceSlide, pub coordinate_system: String, pub content_area: Rect,
    pub shared_components: Components, pub new_object_defaults: Defaults,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceSlide { pub aspect_ratio: [u32;2], pub reference_size: [u32;2] }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Components { pub header: Header, pub footer: Footer, pub roadmap: Roadmap }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header { pub visible: bool, pub rect: Rect, pub institution_binding: String, pub section_binding: String, pub logo_binding: String, pub logo_size: Size, pub font_size: f64, pub color_role: String, pub divider_role: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Footer { pub visible: bool, pub rect: Rect, pub department_binding: String, pub number_binding: String, pub font_size: f64, pub color_role: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roadmap { pub visible: bool, pub rect: Rect, pub sections_binding: String, pub active_binding: String, pub font_size: f64, pub past_color_role: String, pub current_color_role: String, pub future_color_role: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size { pub width: f64, pub height: f64 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Defaults { pub text: TextDefault, pub equation: EquationDefault, pub figure: MediaDefault, pub video: MediaDefault }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextDefault { pub width: f64, pub height: f64, pub font_size: f64, pub color_role: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquationDefault { pub width: f64, pub height: f64, pub font_size: f64, pub color_role: String, pub background_role: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MediaDefault { pub max_width: f64, pub max_height: f64, pub fit: String, pub preserve_aspect: bool }
#[derive(Clone, Debug)]
pub enum Imported { Palette(Palette), Template(Layout) }
fn unique_colors<'de,D:serde::Deserializer<'de>>(d:D)->Result<BTreeMap<String,String>,D::Error>{
    struct Colors;
    impl<'de> serde::de::Visitor<'de> for Colors {
        type Value=BTreeMap<String,String>;
        fn expecting(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{f.write_str("unique palette role keys")}
        fn visit_map<M:serde::de::MapAccess<'de>>(self,mut map:M)->Result<Self::Value,M::Error>{
            let mut colors=BTreeMap::new();
            while let Some((k,v))=map.next_entry::<String,String>()?{if colors.insert(k,v).is_some(){return Err(serde::de::Error::custom("Duplicate palette color role."));}}
            Ok(colors)
        }
    }d.deserialize_map(Colors)
}
fn check(ok: bool, message: &str) -> Result<(),String> { if ok {Ok(())} else {Err(message.into())} }
fn metadata(format:&str, version:u32, kind:&str, expected:&str, id:&str, name:&str, description:&str) -> Result<(),String> {
    check(format=="lectern-design" && version==1 && kind==expected,"Unsupported design format, version or kind. Expected lectern-design version 1.")?;
    check(!id.is_empty() && id.len()<=64 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b==b'-') && !["blank","academic","lectern-default"].contains(&id),"Design ID must use 1–64 lowercase letters, digits or hyphens and cannot use a built-in ID.")?;
    check(!name.trim().is_empty() && name.len()<=128 && description.len()<=2048 && !name.chars().chain(description.chars()).any(|c|c.is_control()),"Design name/description is empty, too long or contains control characters.")
}
fn role(value:&str)->Result<(),String>{check(ROLES.contains(&value),"Unknown palette role.")}
fn rect(r:Rect)->Result<(),String>{check([r.x,r.y,r.width,r.height].iter().all(|v|v.is_finite()) && r.x>=0.0 && r.y>=0.0 && r.width>=0.01 && r.height>=0.01 && r.x+r.width<=1.0 && r.y+r.height<=1.0,"Layout rectangles must be finite, on-slide fractions with sizes at least 0.01.")}
fn font(v:f64)->Result<(),String>{check(v.is_finite() && (4.0..=512.0).contains(&v),"Font sizes must be between 4 and 512 reference slide units.")}
impl Palette { pub fn validate(&self)->Result<(),String>{
    metadata(&self.format,self.version,&self.kind,"palette",&self.id,&self.name,&self.description)?;
    check(self.colors.len()==ROLES.len() && ROLES.iter().all(|r|self.colors.get(*r).is_some_and(|v|crate::model::valid_color(v))),"A palette requires exactly the twelve supported roles, each a six-digit hex color.")
} }
impl Layout { pub fn validate(&self)->Result<(),String>{
    metadata(&self.format,self.version,&self.kind,"template",&self.id,&self.name,&self.description)?;
    check(self.slide.aspect_ratio==[16,9] && self.slide.reference_size==[1280,720] && self.coordinate_system=="fractional-top-left","Only fractional-top-left 16:9 layouts at reference size 1280×720 are supported.")?;
    rect(self.content_area)?;
    let c=&self.shared_components; rect(c.header.rect)?;rect(c.footer.rect)?;rect(c.roadmap.rect)?;
    check(c.header.institution_binding=="deck.template.institution" && c.header.section_binding=="current_section.title" && c.header.logo_binding=="deck.template.logo_asset_id" && c.footer.department_binding=="deck.template.department" && c.footer.number_binding=="derived_slide_index_and_count" && c.roadmap.sections_binding=="deck.sections" && c.roadmap.active_binding=="slide.section_id","Unsupported semantic binding; use the fixed names in the template starter.")?;
    let h=&c.header;check(h.logo_size.width.is_finite() && h.logo_size.height.is_finite() && h.logo_size.width>=0.001 && h.logo_size.height>=0.001 && h.logo_size.width<=h.rect.width/2.0 && h.logo_size.height<=h.rect.height,"Logo must fit within the header (at most half its width).")?;
    for size in [h.font_size,c.footer.font_size,c.roadmap.font_size,self.new_object_defaults.text.font_size,self.new_object_defaults.equation.font_size]{font(size)?;}
    for value in [&h.color_role,&h.divider_role,&c.footer.color_role,&c.roadmap.past_color_role,&c.roadmap.current_color_role,&c.roadmap.future_color_role,&self.new_object_defaults.text.color_role,&self.new_object_defaults.equation.color_role,&self.new_object_defaults.equation.background_role]{role(value)?;}
    let d=&self.new_object_defaults;
    for (w,h) in [(d.text.width,d.text.height),(d.equation.width,d.equation.height),(d.figure.max_width,d.figure.max_height),(d.video.max_width,d.video.max_height)]{
        check(w.is_finite() && h.is_finite() && w>=0.01 && h>=0.01 && w<=self.content_area.width && h<=self.content_area.height,"New-object sizes must fit within the content area and be at least 0.01.")?;
    }
    for m in [&d.figure,&d.video]{check(m.fit=="contain" && m.preserve_aspect,"Media defaults require contain fitting with preserved aspect ratio.")?;} Ok(())
} }
impl Designs {
    pub fn validate(&self)->Result<(),String>{
        check(self.palettes.len()<=32 && self.templates.len()<=32,"Keep at most 32 palettes and 32 templates per presentation.")?;
        let mut ids=std::collections::HashSet::new();
        for p in &self.palettes{p.validate()?;check(ids.insert(&p.id),"Duplicate design ID.")?;}
        for t in &self.templates{t.validate()?;check(ids.insert(&t.id),"Duplicate design ID.")?;} Ok(())
    }
    pub fn import(&mut self, design:Imported)->Result<(String,bool),String>{
        let mut draft=self.clone();
        let (id,palette)=match design {
            Imported::Palette(p)=>{p.validate()?;let id=p.id.clone();if let Some(old)=draft.palettes.iter().find(|v|v.id==id){check(old==&p,"Palette ID conflicts with a different saved definition. Change the imported ID to keep both designs.")?;}else{draft.palettes.push(p);} (id,true)},
            Imported::Template(t)=>{t.validate()?;let id=t.id.clone();if let Some(old)=draft.templates.iter().find(|v|v.id==id){check(old==&t,"Template ID conflicts with a different saved definition. Change the imported ID to keep both designs.")?;}else{draft.templates.push(t);} (id,false)},
        };draft.validate()?;*self=draft;Ok((id,palette))
    }
}
pub fn decode(bytes:&[u8])->Result<Imported,String>{
    check(bytes.len()<=MAX_IMPORT_BYTES,"Design file exceeds 64 KiB.")?;
    // Typed deserialization rejects duplicate and unknown fields, including nested ones.
    #[derive(Deserialize)] struct Kind { kind:String }
    let kind:Kind=serde_json::from_slice(bytes).map_err(|e|format!("Invalid design JSON: {e}"))?;
    let result=match kind.kind.as_str(){
        "palette"=>Imported::Palette(serde_json::from_slice(bytes).map_err(|e|format!("Invalid palette: {e}"))?),
        "template"=>Imported::Template(serde_json::from_slice(bytes).map_err(|e|format!("Invalid template: {e}"))?),
        _=>return Err("Choose a palette or template design file.".into()),
    }; match &result {Imported::Palette(p)=>p.validate()?,Imported::Template(t)=>t.validate()?};Ok(result)
}
pub fn read(path:&Path)->Result<Imported,String>{
    use std::os::unix::fs::OpenOptionsExt;
    let file=std::fs::OpenOptions::new().read(true).custom_flags(0o400000|0o4000).open(path).map_err(|e|format!("Cannot open design: {e}"))?;
    check(file.metadata().is_ok_and(|m|m.is_file() && m.len()<=MAX_IMPORT_BYTES as u64),"Choose a regular design file no larger than 64 KiB.")?;
    let mut bytes=Vec::new();file.take(MAX_IMPORT_BYTES as u64+1).read_to_end(&mut bytes).map_err(|e|format!("Cannot read design: {e}"))?;decode(&bytes)
}
pub fn valid_paint(value:&str)->bool{crate::model::valid_color(value) || value.strip_prefix("role:").is_some_and(|r|ROLES.contains(&r))}
pub fn color<'a>(deck:&'a Deck, role:&str)->&'a str{
    if let Some(p)=deck.designs.palettes.iter().find(|p|p.id==deck.theme_id){if let Some(c)=p.colors.get(role){return c;}}
    match role {"paper"=>"#fffefb","ink"=>"#223a3c","muted"=>"#63706c","accent"|"task_fill"=>"#3f796b","divider"=>"#dfe5de","surface"=>"#f3f6ef","surface_border"=>"#e3e8df","code_surface"=>"#edf2ef","code_border"=>"#cfdbd4","task_border"=>"#839a8e","task_mark"=>"#ffffff",_=>"#223a3c"}
}
pub fn paint<'a>(deck:&'a Deck,value:&'a str)->&'a str{value.strip_prefix("role:").map_or(value,|r|color(deck,r))}
pub fn layout(deck:&Deck)->Option<&Layout>{deck.designs.templates.iter().find(|t|t.id==deck.template.id)}
pub fn new_element(deck:&Deck,equation:bool)->Element{
    let (w,h)=(deck.dimensions.width as f64,deck.dimensions.height as f64);
    let mut e=Element{id:new_id(),rect:Rect{x:w/16.0,y:h/4.0,width:480.0_f64.min(w*0.6),height:160.0_f64.min(h/3.0)},content:if equation {Content::Math{latex:"E = mc^2".into(),caption:String::new(),style:MathStyle{font_size:32.0,color:"role:ink".into(),panel:false,align:Alignment::Center,background_role:"surface".into()}}}else{Content::Text{text:"Your text".into(),style:TextStyle{color:"role:ink".into(),..Default::default()}}}};
    if let Some(t)=layout(deck){let (ew,eh,fs,cr)=if equation{let d=&t.new_object_defaults.equation;(d.width,d.height,d.font_size,&d.color_role)}else{let d=&t.new_object_defaults.text;(d.width,d.height,d.font_size,&d.color_role)};
        e.rect=Rect{x:t.content_area.x*w,y:t.content_area.y*h,width:ew*w,height:eh*h};
        match &mut e.content{Content::Text{style,..}=>{style.font_size=fs;style.color=format!("role:{cr}");},Content::Math{style,..}=>{style.font_size=fs;style.color=format!("role:{cr}");style.background_role=t.new_object_defaults.equation.background_role.clone();},_=>()}
    } e
}
pub fn media_box(deck:&Deck,video:bool)->Option<Rect>{let t=layout(deck)?;let d=if video{&t.new_object_defaults.video}else{&t.new_object_defaults.figure};Some(Rect{x:t.content_area.x*deck.dimensions.width as f64,y:t.content_area.y*deck.dimensions.height as f64,width:d.max_width*deck.dimensions.width as f64,height:d.max_height*deck.dimensions.height as f64})}
