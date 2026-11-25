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
pub struct Palette { pub format: String, pub version: u32, pub kind: String, pub id: String, pub name: String, pub description: String, #[serde(default,deserialize_with="unique_styles",skip_serializing_if="BTreeMap::is_empty")] pub text_styles:BTreeMap<String,TextPreset>, #[serde(deserialize_with = "unique_colors")] pub colors: BTreeMap<String,String> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub format: String, pub version: u32, pub kind: String, pub id: String, pub name: String, pub description: String,
    pub slide: ReferenceSlide, pub coordinate_system: String, pub content_area: Rect,
    pub shared_components: Components, pub new_object_defaults: Defaults,
    #[serde(default,skip_serializing_if="Option::is_none")] pub placements: Option<Vec<PlacedComponent>>,
    #[serde(default)] pub academic_edge: bool,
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
#[derive(Clone, Debug, PartialEq)]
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
fn unique_styles<'de,D:serde::Deserializer<'de>>(d:D)->Result<BTreeMap<String,TextPreset>,D::Error>{
    struct Colors;
    impl<'de> serde::de::Visitor<'de> for Colors {
        type Value=BTreeMap<String,TextPreset>;
        fn expecting(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{f.write_str("unique text style keys")}
        fn visit_map<M:serde::de::MapAccess<'de>>(self,mut map:M)->Result<Self::Value,M::Error>{
            let mut colors=BTreeMap::new();
            while let Some((k,v))=map.next_entry::<String,TextPreset>()?{if colors.insert(k,v).is_some(){return Err(serde::de::Error::custom("Duplicate text style key."));}}
            Ok(colors)
        }
    }d.deserialize_map(Colors)
}
fn check(ok: bool, message: &str) -> Result<(),String> { if ok {Ok(())} else {Err(message.into())} }
fn metadata(format:&str, version:u32, kind:&str, expected:&str, id:&str, name:&str, description:&str) -> Result<(),String> {
    check(format=="lectern-design" && (version==1 || version==2) && kind==expected,"Unsupported design format, version or kind. Use lectern-design version 1 or 2.")?;
    check(!id.is_empty() && id.len()<=64 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b==b'-') && !["blank","academic","lectern-default","lectern-dark"].contains(&id),"Design ID must use 1–64 lowercase letters, digits or hyphens and cannot use a built-in ID.")?;
    check(!name.trim().is_empty() && name.len()<=128 && description.len()<=2048 && !name.chars().chain(description.chars()).any(|c|c.is_control()),"Design name/description is empty, too long or contains control characters.")
}
fn role(value:&str)->Result<(),String>{check(ROLES.contains(&value),"Unknown palette role.")}
fn rect(r:Rect)->Result<(),String>{check([r.x,r.y,r.width,r.height].iter().all(|v|v.is_finite()) && r.x>=0.0 && r.y>=0.0 && r.width>=0.01 && r.height>=0.01 && r.x+r.width<=1.0 && r.y+r.height<=1.0,"Layout rectangles must be finite, on-slide fractions with sizes at least 0.01.")}
fn font(v:f64)->Result<(),String>{check(v.is_finite() && (4.0..=512.0).contains(&v),"Font sizes must be between 4 and 512 reference slide units.")}
impl Palette { pub fn validate(&self)->Result<(),String>{
    metadata(&self.format,self.version,&self.kind,"palette",&self.id,&self.name,&self.description)?;
    if self.version==1 && !self.text_styles.is_empty(){return Err("Text styles require palette version 2.".into());}
    if self.version==2 {
        check(self.text_styles.len()==4 && ["title","heading","body","caption"].iter().all(|k|self.text_styles.contains_key(*k)),"Version 2 themes require title, heading, body and caption text_styles.")?;
        for p in self.text_styles.values(){font(p.font_size)?;role(&p.color_role)?;check(p.font_family.as_ref().is_none_or(|f|crate::model::valid_font(f)),"Invalid text style font family.")?;}
    }
    check(self.colors.len()==ROLES.len() && ROLES.iter().all(|r|self.colors.get(*r).is_some_and(|v|crate::model::valid_color(v))),"A palette requires exactly the twelve supported roles, each a six-digit hex color.")
} }
impl Layout { pub fn validate(&self)->Result<(),String>{
    metadata(&self.format,self.version,&self.kind,"template",&self.id,&self.name,&self.description)?;
    check(self.slide.aspect_ratio==[16,9] && self.slide.reference_size==[1280,720] && self.coordinate_system=="fractional-top-left","Only fractional-top-left 16:9 layouts at reference size 1280×720 are supported.")?;
    rect(self.content_area)?;
    if self.version==2 {check(self.placements.is_some(),"Visual templates require placements.")?;}
    if let Some(parts)=&self.placements {
        check(self.version==2 && parts.len()<=9,"Use version 2 and at most nine components.")?;
        let mut kinds=std::collections::HashSet::new();
        for part in parts {check(kinds.insert(part.kind),"Each built-in component can appear once.")?;rect(part.rect)?;font(part.font_size)?;check(ROLES.contains(&part.color_role.as_str())||crate::model::valid_color(&part.color_role),"Invalid component foreground color.")?;check(part.background.as_ref().is_none_or(|p|valid_paint(p)),"Invalid component surface color.")?;check((100..=1000).contains(&part.font_weight) && part.letter_spacing.is_finite() && (0.0..=20.0).contains(&part.letter_spacing),"Invalid component typography.")?;}
    }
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
    if deck.theme_id=="lectern-dark" {return ROLES.iter().position(|r|*r==role).map(|i|DARK_COLORS[i]).unwrap_or("#edf3f0");}
    match role {"paper"=>"#fffefb","ink"=>"#223a3c","muted"=>"#63706c","accent"|"task_fill"=>"#3f796b","divider"=>"#dfe5de","surface"=>"#f3f6ef","surface_border"=>"#e3e8df","code_surface"=>"#edf2ef","code_border"=>"#cfdbd4","task_border"=>"#839a8e","task_mark"=>"#ffffff",_=>"#223a3c"}
}
pub fn paint<'a>(deck:&'a Deck,value:&'a str)->&'a str{value.strip_prefix("role:").map_or(value,|r|color(deck,r))}
fn lectern_layout()->&'static Layout {
    static LECTERN: std::sync::LazyLock<Layout> = std::sync::LazyLock::new(||match decode(include_bytes!("../assets/designs/lectern-layout.json")).expect("Valid Lectern layout"){Imported::Template(t)=>t,_=>unreachable!()});
    &LECTERN
}
pub fn layout(deck:&Deck)->Option<&Layout>{
    deck.designs.templates.iter().find(|t|t.id==deck.template.id).or_else(||(deck.template.id=="academic").then(lectern_layout))
}
pub fn new_element(deck:&Deck,equation:bool)->Element{
    let (w,h)=(deck.dimensions.width as f64,deck.dimensions.height as f64);
    let mut e=Element{id:new_id(),rect:Rect{x:w/16.0,y:h/4.0,width:480.0_f64.min(w*0.6),height:160.0_f64.min(h/3.0)},content:if equation {Content::Math{latex:"E = mc^2".into(),caption:String::new(),style:MathStyle{font_size:32.0,color:"role:ink".into(),panel:false,align:Alignment::Center,background_role:"surface".into()}}}else{Content::Text{text:"Your text".into(),style:TextStyle{color:"role:ink".into(),..Default::default()}}}};
    if let Some(t)=layout(deck){let (ew,eh,fs,cr)=if equation{let d=&t.new_object_defaults.equation;(d.width,d.height,d.font_size,&d.color_role)}else{let d=&t.new_object_defaults.text;(d.width,d.height,d.font_size,&d.color_role)};
        e.rect=Rect{x:t.content_area.x*w,y:t.content_area.y*h,width:ew*w,height:eh*h};
        match &mut e.content{Content::Text{style,..}=>{style.font_size=fs;style.color=format!("role:{cr}");},Content::Math{style,..}=>{style.font_size=fs;style.color=format!("role:{cr}");style.background_role=t.new_object_defaults.equation.background_role.clone();},_=>()}
    } e
}
pub fn media_box(deck:&Deck,video:bool)->Option<Rect>{let t=layout(deck)?;let d=if video{&t.new_object_defaults.video}else{&t.new_object_defaults.figure};Some(Rect{x:t.content_area.x*deck.dimensions.width as f64,y:t.content_area.y*deck.dimensions.height as f64,width:d.max_width*deck.dimensions.width as f64,height:d.max_height*deck.dimensions.height as f64})}

/// Built-in identifiers stay stable; legacy lectern-default is now labelled Lectern Light.
pub const THEMES:[(&str,&str);2]=[("lectern-default","Lectern Light"),("lectern-dark","Lectern Dark")];
pub const DARK_COLORS:[&str;12]=["#182b2d","#edf3f0","#b5c8c1","#8bd5bd","#49645c","#263e38","#49645c","#30483f","#5b776b","#a6bfb1","#8bd5bd","#182b2d"];
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextPreset {pub font_family:Option<String>,pub font_size:f64,pub color_role:String}
pub fn text_preset(deck:&Deck,kind:crate::model::TextKind)->TextPreset {
    if let Some(p)=deck.designs.palettes.iter().find(|p|p.id==deck.theme_id).and_then(|p|p.text_styles.get(kind.key())){return p.clone();}
    TextPreset{font_family:None,font_size:match kind{crate::model::TextKind::Title=>48.0,crate::model::TextKind::Heading=>32.0,crate::model::TextKind::Body=>24.0,crate::model::TextKind::Caption=>16.0},color_role:if kind==crate::model::TextKind::Caption{"muted"}else{"ink"}.into()}
}
pub fn resolved_text_style(deck:&Deck,style:&TextStyle)->TextStyle{
    let mut result=style.clone();if let Some(kind)=style.preset{let p=text_preset(deck,kind);
        if !style.preset_overrides.font_family{result.font_family=p.font_family;}
        if !style.preset_overrides.font_size{result.font_size=p.font_size;}
        if !style.preset_overrides.color{result.color=format!("role:{}",p.color_role);}
    }result
}
pub fn apply_text_preset(deck:&Deck,style:&TextStyle,kind:Option<crate::model::TextKind>)->TextStyle{
    let mut result=resolved_text_style(deck,style);result.preset=kind;result.preset_overrides=Default::default();resolved_text_style(deck,&result)
}
pub fn palette_snapshot(deck:&Deck)->Option<Palette>{
    if let Some(p)=deck.designs.palettes.iter().find(|p|p.id==deck.theme_id){return Some(p.clone());}
    (deck.theme_id=="lectern-dark").then(||Palette{format:"lectern-design".into(),version:1,kind:"palette".into(),id:"lectern-dark-snapshot".into(),name:"Lectern Dark snapshot".into(),description:String::new(),colors:ROLES.iter().zip(DARK_COLORS).map(|(k,v)|(k.to_string(),v.to_string())).collect(),text_styles:BTreeMap::new()})
}

/// Bundled authoring definitions use the same validation and embedding path as imports.
/// They are fallbacks in the selector, never replacements for saved definitions.
pub fn bundled_designs() -> Designs {
    static DESIGNS: std::sync::LazyLock<Designs> = std::sync::LazyLock::new(|| {
        let mut designs = Designs::default();
        for bytes in [
            include_bytes!("../assets/designs/adwaita-light.json").as_slice(),
            include_bytes!("../assets/designs/adwaita-dark.json").as_slice(),
            include_bytes!("../assets/designs/university-red-light.json").as_slice(),
            include_bytes!("../assets/designs/university-red-dark.json").as_slice(),
            include_bytes!("../assets/designs/adwaita-layout.json").as_slice(),
            include_bytes!("../assets/designs/lectern-top-roadmap.json").as_slice(),
            include_bytes!("../assets/designs/midnight-plum.json").as_slice(),
            include_bytes!("../assets/designs/warm-sand.json").as_slice(),
        ] {
            designs.import(decode(bytes).expect("Valid bundled design")).expect("Unique bundled design");
        }
        designs
    });
    DESIGNS.clone()
}

/// Fixed semantic library; no expressions, arbitrary HTML or custom components.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ComponentKind {Logo,Institution,Department,Roadmap,Section,SlideNumber,Divider,Title,Date}
impl ComponentKind {
    pub const ALL:[Self;9]=[Self::Logo,Self::Institution,Self::Department,Self::Roadmap,Self::Section,Self::SlideNumber,Self::Divider,Self::Title,Self::Date];
    pub fn label(self)->&'static str {match self {Self::Logo=>"Logo",Self::Institution=>"Institution",Self::Department=>"Department",Self::Roadmap=>"Roadmap",Self::Section=>"Section indicator",Self::SlideNumber=>"Slide number",Self::Divider=>"Divider",Self::Title=>"Presentation title",Self::Date=>"Date"}}
}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedComponent {pub kind:ComponentKind,pub rect:Rect,pub font_size:f64,pub color_role:String,
 #[serde(default="left_alignment")] pub align:Alignment,
 #[serde(default)] pub vertical_align:VerticalAlign,
 #[serde(default)] pub background:Option<String>,
 #[serde(default="normal_weight")] pub font_weight:u16,
 #[serde(default)] pub letter_spacing:f64,
}
fn left_alignment()->Alignment{Alignment::Left}
fn normal_weight()->u16{400}
#[derive(Clone,Copy,Debug,Default,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum VerticalAlign {#[default] Top,Center,Bottom}
/// Friendly duplicate names remain distinguishable without exposing internal IDs.
pub fn display_names(names:Vec<String>)->Vec<String>{
 let mut used=std::collections::HashSet::new();names.into_iter().map(|name|{let mut next=name.clone();let mut n=2;while !used.insert(next.clone()){next=format!("{name} ({n})");n+=1;}next}).collect()
}

pub fn component_color<'a>(deck:&'a Deck,value:&'a str)->&'a str{if crate::model::valid_color(value){value}else{color(deck,value)}}


impl Imported {
 pub fn id(&self)->&str {match self{Self::Palette(p)=>&p.id,Self::Template(t)=>&t.id}}
 pub fn name(&self)->&str {match self{Self::Palette(p)=>&p.name,Self::Template(t)=>&t.name}}
 pub fn is_bundled(&self)->bool {let bundled=bundled_designs();match self{Self::Palette(p)=>bundled.palettes.contains(p),Self::Template(t)=>t==lectern_layout()||bundled.templates.contains(t)}}
}
/// An explicitly reviewed replacement, kept separate from conflict-refusing imports.
#[derive(Clone,Debug,PartialEq)]
pub struct DesignChange {pub expected:Option<Imported>,pub value:Imported}
impl DesignChange {
 pub fn new(value:Imported)->Self{Self{expected:None,value}}
 pub fn apply(&self,designs:&mut Designs)->Result<(),String>{
  let Some(before)=&self.expected else{return designs.import(self.value.clone()).map(|_|());};
  check(before.id()==self.value.id() && matches!((before,&self.value),(Imported::Palette(_),Imported::Palette(_))|(Imported::Template(_),Imported::Template(_))),"An edit must retain its design ID and kind.")?;
  check(!before.is_bundled(),"Bundled designs must be saved as custom copies.")?;
  let mut next=designs.clone();
  let existing=next.palettes.iter().find(|v|v.id==before.id()).cloned().map(Imported::Palette).or_else(||next.templates.iter().find(|v|v.id==before.id()).cloned().map(Imported::Template));
  if let Some(old)=existing {check(old==*before||old==self.value,"The saved design differs from the version you edited. Reopen before retrying, or rename your edit to keep both. The saved definition was retained.")?;}
  match &self.value {
   Imported::Palette(p)=>if let Some(old)=next.palettes.iter_mut().find(|v|v.id==p.id){*old=p.clone();}else{next.palettes.push(p.clone());},
   Imported::Template(t)=>if let Some(old)=next.templates.iter_mut().find(|v|v.id==t.id){*old=t.clone();}else{next.templates.push(t.clone());},
  }
  next.validate()?;*designs=next;Ok(())
 }
}
