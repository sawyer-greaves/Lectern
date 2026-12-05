//! Authoritative, versioned presentation data. No rendered HTML is persisted.
use std::{collections::{BTreeMap, HashSet}, path::{Component, Path}};
use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 13;
pub const MAX_SLIDES: usize = 256;
pub const MAX_SLIDE_NOTES_BYTES:usize=32_768;
pub const MAX_NOTES_BYTES:usize=1_048_576;
pub const MAX_ELEMENTS: usize = 10_000;

pub fn new_id() -> String { adw::glib::uuid_string_random().to_string() }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deck {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    #[serde(default = "default_font")]
    pub default_font: String,
    #[serde(default = "default_code_font")]
    pub default_code_font:String,
    pub dimensions: Dimensions,
    pub theme_id: String,
    #[serde(default)]
    pub designs: crate::customization::Designs,
    pub template: Template,
    pub sections: Vec<Section>,
    pub assets: Vec<LinkedAsset>,
    pub math_macros: BTreeMap<String, String>,
    #[serde(default)] pub bibliography:Option<crate::citations::Bibliography>,
    pub slides: Vec<Slide>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dimensions { pub width: u32, pub height: u32 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Template {
    pub id: String,
    pub institution: String,
    pub department: String,
    #[serde(default)] pub date:String,
    pub logo_asset_id: Option<String>,
    #[serde(default)] pub background_asset_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section { pub id: String, pub title: String }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slide {
    #[serde(default)]
    pub appearances: Vec<RevealStep>,
    #[serde(default,skip_serializing_if="String::is_empty")]
    pub notes:String,
    pub id: String,
    pub title: String,
    pub section_id: Option<String>,
    pub elements: Vec<Element>,
}

/// One instant reveal step; video playback and HTML interaction are opt-in in this step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevealStep { pub objects: Vec<RevealObject> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevealObject {pub object_id:String, #[serde(default)] pub play:bool, #[serde(default)] pub interact:bool}
impl RevealStep {
    pub fn objects(ids:impl IntoIterator<Item=String>)->Self{Self{objects:ids.into_iter().map(|object_id|RevealObject{object_id,play:false,interact:false}).collect()}}
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rect { pub x: f64, pub y: f64, pub width: f64, pub height: f64 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Element { pub id: String, pub rect: Rect, pub content: Content }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Content {
    InteractiveHtml { asset_id:String, poster_asset_id:String },
    Text { text: String, style: TextStyle },
    Math { latex: String, caption: String, style: MathStyle },
    Diagram { diagram: Diagram, caption: String },
    Figure { asset_id: String },
    Video { asset_id: String, #[serde(default)] playback: VideoPlayback },
}

impl Content {
    pub fn asset_ids(&self)->Vec<&str>{match self{Self::Figure{asset_id}|Self::Video{asset_id,..}=>vec![asset_id],Self::InteractiveHtml{asset_id,poster_asset_id}=>vec![asset_id,poster_asset_id],_=>vec![]}}
    pub fn poster_id(&self)->Option<&str>{match self{Self::Figure{asset_id}|Self::Video{asset_id,..}=>Some(asset_id),Self::InteractiveHtml{poster_asset_id,..}=>Some(poster_asset_id),_=>None}}
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VideoPlayback { pub looping: bool, pub muted: bool, #[serde(default)] pub placement: VideoPlacement }
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum VideoPlacement { #[default] Fullscreen, Slide }
impl VideoPlacement {pub fn key(self)->&'static str{match self{Self::Fullscreen=>"fullscreen",Self::Slide=>"slide"}}}
impl Default for VideoPlayback { fn default() -> Self { Self {looping:false,muted:true,placement:VideoPlacement::default()} } }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Diagram { Gaussian }

#[derive(Clone,Copy,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum TextKind {Title,Heading,Body,Caption}
impl TextKind {pub fn key(self)->&'static str{match self{Self::Title=>"title",Self::Heading=>"heading",Self::Body=>"body",Self::Caption=>"caption"}}}
#[derive(Clone,Debug,Default,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextOverrides {pub font_family:bool,pub font_size:bool,pub color:bool}
fn no_overrides(v:&TextOverrides)->bool{*v==TextOverrides::default()}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextStyle {
    #[serde(default)] pub panel: bool,
    #[serde(default = "surface_role")] pub background_role: String,
    #[serde(default)] pub code_font_family: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")] pub preset:Option<TextKind>,
    #[serde(default,skip_serializing_if="no_overrides")] pub preset_overrides:TextOverrides,
    #[serde(default)]
    pub font_family: Option<String>,
    pub font_size: f64,
    pub weight: u16,
    pub color: String,
    pub line_height: f64,
    pub letter_spacing: f64,
    pub align: Alignment,
    pub italic: bool,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self { panel:false,background_role:surface_role(),code_font_family:None,preset:None,preset_overrides:Default::default(),font_family: None, font_size: 24.0, weight: 400, color: "#223a3c".into(), line_height: 1.4,
            letter_spacing: 0.0, align: Alignment::Left, italic: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Alignment { Left, Center, Right }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MathStyle {
    pub font_size: f64, pub color: String, pub panel: bool,
    #[serde(default = "center_alignment", skip_serializing_if = "is_center")]
    pub align: Alignment,
    #[serde(default = "surface_role")]
    pub background_role: String,
}
pub fn default_code_font() -> String {"monospace".into()}
fn surface_role() -> String { "surface".into() }
fn center_alignment() -> Alignment { Alignment::Center }
fn is_center(value: &Alignment) -> bool { *value == Alignment::Center }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkedAsset {
    pub id: String,
    pub media_type: MediaType,
    pub source: AssetSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaType { Png, Jpeg, Svg, Pdf, Mp4, Gif, Webm, Html, Bibtex }
impl MediaType {
    pub fn is_static(self)->bool{!self.is_video() && !matches!(self,Self::Html|Self::Bibtex)}
    pub fn is_video(self) -> bool {matches!(self,Self::Mp4|Self::Gif|Self::Webm)}
    pub fn extension(self) -> &'static str {match self {Self::Bibtex=>"bib",Self::Html=>"html",Self::Mp4=>"mp4",Self::Gif=>"gif",Self::Webm=>"webm",Self::Png=>"png",Self::Jpeg=>"jpg",Self::Svg=>"svg",Self::Pdf=>"pdf"}}
    pub fn mime(self) -> &'static str {match self {Self::Bibtex=>"application/x-bibtex",Self::Html=>"text/html",Self::Mp4=>"video/mp4",Self::Gif=>"image/gif",Self::Webm=>"video/webm",Self::Png=>"image/png",Self::Jpeg=>"image/jpeg",Self::Svg=>"image/svg+xml",Self::Pdf=>"application/pdf"}}
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AssetSource { Project { path: String }, Owned { path: String }, External { path: String } }

#[derive(Clone, Debug)]
pub enum Operation {
    SetBibliography {bibliography:Option<crate::citations::Bibliography>,asset:Option<LinkedAsset>,references:bool},
    SetAssetSources { sources: Vec<(String, AssetSource)> },
    SetAppearances { slide_id: String, order: Vec<RevealStep> },
    SetInteractiveSources {slide_id:String,element_id:String,asset:LinkedAsset,poster:LinkedAsset},
    SetSlideNotes {slide_id:String,notes:String},
    SetCustomization { designs: crate::customization::Designs, theme_id: String, template: Template, logo: Option<LinkedAsset>, background: Option<LinkedAsset> },
    SetDesigns { designs: crate::customization::Designs, theme_id: String, template_id: String },
    DeleteSlide { slide_id: String },
    DuplicateSlide { slide_id: String },
    SetAlignment { slide_id: String, element_id: String, align: Alignment },
    SetTemplate { template: Template, logo: Option<LinkedAsset>, background: Option<LinkedAsset> },
    SetSections { sections: Vec<Section> },
    AssignSection { slide_id: String, section_id: Option<String> },
    AddFigure { slide_id: String, element: Element, asset: LinkedAsset },
    AddVideo { slide_id: String, element: Element, asset: LinkedAsset },
    RelinkVideo { slide_id: String, element_id: String, asset: LinkedAsset },
    RelinkFigure { slide_id: String, element_id: String, asset: LinkedAsset },
    SetMathMacros { macros: BTreeMap<String, String> },
    SetDefaultFont { family: String },
    SetDefaultCodeFont {family:String},
    Paste { slide_id: String, element: Element, assets: Vec<LinkedAsset>, macros: BTreeMap<String,String> },
    Replace { slide_id: String, element: Element },
    Add { slide_id: String, element: Element },
    Remove { slide_id: String, element_id: String },
    SetRect { slide_id: String, element_id: String, rect: Rect },
    SetText { slide_id: String, element_id: String, text: String },
    SetTextStyle { slide_id: String, element_id: String, style: TextStyle },
    AddSlide { slide: Slide },
    ReorderSlide { slide_id: String, index: usize },
    ReorderElement { slide_id: String, element_id: String, index: usize },
    Move { slide_id: String, element_id: String, x: f64, y: f64 },
    Resize { slide_id: String, element_id: String, width: f64, height: f64 },
}

fn text(value: &str, limit: usize, field: &str) -> Result<(), String> {
    if value.len() > limit || value.contains('\0') { return Err(format!("{field} is too long or contains a null character.")); }
    Ok(())
}

fn identifier(value: &str) -> bool {
    !value.is_empty() && value.len() <= 128 && value.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

pub fn valid_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|c| c.is_ascii_hexdigit())
}

pub fn default_font() -> String { "Adwaita Sans".into() }
/// One definition per line; split only at the first equals sign (LaTeX may use =).
pub fn parse_math_macros(source: &str) -> Result<BTreeMap<String, String>, String> {
    if source.len() > 256 * 8322 { return Err("Macro definitions are too long.".into()); }
    let mut macros = BTreeMap::new();
    for (index, line) in source.lines().enumerate() {
        if line.trim().is_empty() { continue; }
        let (name, value) = line.split_once('=').ok_or_else(|| format!("Line {}: use \\name = definition.", index+1))?;
        let name = name.trim(); let value = value.trim();
        if macros.insert(name.to_string(), value.to_string()).is_some() {
            return Err(format!("Line {}: duplicate macro {name}.", index+1));
        }
    }
    let mut deck = Deck::blank(); deck.math_macros = macros.clone(); deck.validate()?;
    Ok(macros)
}
pub fn valid_font(family: &str) -> bool {
    !family.is_empty() && family.len() <= 128 && family.trim() == family
        && family.chars().all(|ch| ch.is_alphanumeric() || " -_.".contains(ch))
}

fn between(value: f64, min: f64, max: f64) -> bool { value.is_finite() && value >= min && value <= max }

pub fn safe_project_path(value: &str) -> bool {
    let path = Path::new(value);
    !value.is_empty() && !value.contains(['\0', '\\']) && value.len() <= 4096
        && !path.is_absolute()
        && path.components().all(|part| matches!(part, Component::Normal(_)))
        && path.starts_with("assets") && path.components().count() >= 2
}

pub fn safe_owned_path(path:&str)->bool { safe_project_path(path) && path.starts_with("assets/owned/") && path.split('/').count()==3 && Path::new(path).components().count()==3 }

impl Deck {
    pub fn blank() -> Self {
        Self { schema_version: SCHEMA_VERSION, id: new_id(), title: "Untitled presentation".into(), default_font: default_font(), default_code_font:default_code_font(),
            dimensions: Dimensions { width: 1280, height: 720 }, designs: Default::default(), theme_id: "lectern-default".into(),
            template: Template { id: "academic".into(), institution: String::new(), department: String::new(), date:String::new(), logo_asset_id: None, background_asset_id:None },
            sections: Vec::new(), assets: Vec::new(), math_macros: BTreeMap::new(), bibliography:None,
            slides: vec![Slide { appearances:Vec::new(), notes:String::new(),id: new_id(), title: "Blank slide".into(), section_id: None, elements: Vec::new() }] }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(format!("Unsupported deck schema {}. This app supports schema {SCHEMA_VERSION}.", self.schema_version));
        }
        if !identifier(&self.id) { return Err("The presentation ID is invalid.".into()); }
        text(&self.title, 512, "Presentation title")?;
        if !valid_font(&self.default_font)||!valid_font(&self.default_code_font) { return Err("Invalid presentation font.".into()); }
        let size = self.dimensions;
        if size.width < 320 || size.width > 16384 || size.height < 180 || size.height > 9216
            || u64::from(size.width) * 9 != u64::from(size.height) * 16 {
            return Err("Slide dimensions must be a supported 16:9 size.".into());
        }
        self.designs.validate()?;
        if (!crate::customization::THEMES.iter().any(|(id,_)|*id==self.theme_id) && !self.designs.palettes.iter().any(|p|p.id==self.theme_id)) || (!["blank", "academic"].contains(&self.template.id.as_str()) && !self.designs.templates.iter().any(|t|t.id==self.template.id)) {
            return Err("This presentation references an unsupported theme or template.".into());
        }
        text(&self.template.institution, 512, "Institution")?;
        text(&self.template.department, 512, "Department")?;
        text(&self.template.date,512,"Presentation date")?;
        if self.slides.is_empty() || self.slides.len() > MAX_SLIDES {
            return Err(format!("A presentation must contain between 1 and {MAX_SLIDES} slides."));
        }
        if self.sections.len() > MAX_SLIDES || self.assets.len() > MAX_ELEMENTS || self.math_macros.len() > 256 {
            return Err("The presentation contains too much metadata.".into());
        }
        let mut ids = HashSet::new();
        ids.insert(self.id.clone());
        let mut add_id = |id: &str| -> Result<(), String> {
            if !identifier(id) || !ids.insert(id.to_string()) { return Err(format!("Invalid or duplicate ID: {id}")); }
            Ok(())
        };
        for section in &self.sections { add_id(&section.id)?; text(&section.title, 512, "Section title")?; }
        for asset in &self.assets {
            add_id(&asset.id)?;
            let valid = match &asset.source {
                AssetSource::Project { path } => safe_project_path(path),
                AssetSource::Owned { path } => safe_owned_path(path),
                AssetSource::External { path } => path.len() <= 4096 && !path.contains('\0') && Path::new(path).is_absolute(),
            };
            if !valid { return Err(format!("Asset {} has an invalid path.", asset.id)); }
        }
        if let Some(b)=&self.bibliography {
            crate::citations::validate(&b.entries)?;
            if !self.assets.iter().any(|a|a.id==b.asset_id&&a.media_type==MediaType::Bibtex){return Err("Bibliography source asset is missing or has the wrong type.".into());}
            if let Some(id)=&b.references_slide {if !self.slides.iter().any(|s|s.id==*id){return Err("References slide is missing.".into());}}
        }
        let asset_exists = |id: &str| self.assets.iter().any(|asset| asset.id == id);
        if let Some(id)=&self.template.background_asset_id {
            if !asset_exists(id) {return Err("The presentation background asset is missing.".into());}
            if self.assets.iter().any(|a| &a.id==id && !a.media_type.is_static()) {return Err("Presentation backgrounds must be static figures.".into());}
        }
        if self.template.logo_asset_id.as_deref().is_some_and(|id| !asset_exists(id)) {
            return Err("The template references an unknown logo asset.".into());
        }
        if self.template.logo_asset_id.as_ref().is_some_and(|id|self.assets.iter().any(|asset|&asset.id==id && !asset.media_type.is_static())) {return Err("Template logos must be static figures.".into());}
        for (name, value) in &self.math_macros {
            text(name, 128, "Macro name")?; text(value, 8192, "Macro definition")?;
            if !name.starts_with('\\') || name.len() < 2 || !name[1..].bytes().all(|ch| ch.is_ascii_alphabetic()) {
                return Err("Macro names must be a backslash followed by letters, such as \\R.".into());
            }
        }
        let mut note_bytes=0usize;
        let mut elements = 0;
        for slide in &self.slides {
            add_id(&slide.id)?;
            text(&slide.notes,MAX_SLIDE_NOTES_BYTES,"Presenter notes")?;note_bytes+=slide.notes.len();if note_bytes>MAX_NOTES_BYTES{return Err("Presenter notes exceed the 1 MiB presentation limit.".into());}
            text(&slide.title, 512, "Slide title")?;
            if slide.section_id.as_deref().is_some_and(|id| !self.sections.iter().any(|section| section.id == id)) {
                return Err(format!("Slide {} references an unknown section.", slide.title));
            }
            let object_ids:BTreeMap<_,_>=slide.elements.iter().map(|e|(e.id.as_str(),e)).collect();
            let mut appearances=HashSet::new();
            if slide.appearances.len()>slide.elements.len(){return Err("Too many reveal steps.".into());}
            for step in &slide.appearances {
                if step.objects.is_empty()||step.objects.len()>slide.elements.len(){return Err("Reveal steps must contain objects.".into());}
                for reveal in &step.objects {
                    let element=object_ids.get(reveal.object_id.as_str()).ok_or("Reveal order references an unknown object.")?;
                    if !appearances.insert(&reveal.object_id){return Err("An object can only belong to one reveal step.".into());}
                    if reveal.interact&&!matches!(element.content,Content::InteractiveHtml{..}){return Err("Reveal and interact requires an HTML object.".into());}
                    if reveal.play&&!matches!(element.content,Content::Video{..}){return Err("Reveal and play requires a video object.".into());}
                }
            }
            elements += slide.elements.len();
            if elements > MAX_ELEMENTS { return Err("The presentation has too many elements.".into()); }
            for element in &slide.elements {
                add_id(&element.id)?;
                let r = element.rect;
                if !crate::canvas::valid_rect(r,size) {
                    return Err("Object exceeds the pasteboard limits".into());
                }
                match &element.content {
                    Content::Text { text: content, style } => {
                        text(content, 100_000, "Text element")?;
                        if style.code_font_family.as_ref().is_some_and(|f|!valid_font(f)) || !(crate::customization::ROLES.contains(&style.background_role.as_str()) || valid_color(&style.background_role)) || style.font_family.as_ref().is_some_and(|font| !valid_font(font)) { return Err("Invalid text font.".into()); }
                        if !between(style.font_size, 4.0, 512.0) || !(100..=900).contains(&style.weight)
                            || !between(style.line_height, 0.8, 3.0) || !between(style.letter_spacing, -5.0, 20.0) || !crate::customization::valid_paint(&style.color) {
                            return Err(format!("Element {} has invalid text styling.", element.id));
                        }
                    }
                    Content::Math { latex, caption, style } => {
                        text(latex, 100_000, "Equation")?; text(caption, 4096, "Equation caption")?;
                        if !between(style.font_size, 4.0, 512.0) || !crate::customization::valid_paint(&style.color) || !(crate::customization::ROLES.contains(&style.background_role.as_str()) || valid_color(&style.background_role)) {
                            return Err(format!("Element {} has invalid math styling.", element.id));
                        }
                    }
                    Content::Diagram { caption, .. } => text(caption, 4096, "Diagram caption")?,
                    Content::Figure { asset_id } if !asset_exists(asset_id) => return Err("Figure references an unknown asset.".into()),
                    Content::Figure {asset_id} => {if self.assets.iter().any(|asset|asset.id==*asset_id && !asset.media_type.is_static()){return Err("Static figures require PNG, JPEG, SVG or PDF assets.".into());}}
                    Content::InteractiveHtml {asset_id,poster_asset_id} => {if !self.assets.iter().any(|a|a.id==*asset_id && a.media_type==MediaType::Html) || !self.assets.iter().any(|a|a.id==*poster_asset_id && a.media_type.is_static()){return Err("Interactive HTML requires an HTML source and a static companion figure.".into());}},
                    Content::Video {asset_id,..} => {if !self.assets.iter().any(|asset|asset.id==*asset_id && asset.media_type.is_video()){return Err("Video references an unknown or unsupported media asset.".into());}}
                }
            }
        }
        Ok(())
    }

    pub fn apply(&mut self, operation: Operation) -> Result<(), String> {
        let mut candidate = self.clone();
        match operation {
            Operation::SetBibliography{mut bibliography,asset,references}=>{
                if let Some(asset)=asset {
                    if asset.media_type!=MediaType::Bibtex||bibliography.as_ref().is_none_or(|b|b.asset_id!=asset.id){return Err("Bibliography and source do not match.".into());}
                    if let Some(old)=candidate.assets.iter_mut().find(|a|a.id==asset.id){*old=asset;}else{candidate.assets.push(asset);}
                }
                let old=candidate.bibliography.take();let existing=old.as_ref().and_then(|b|b.references_slide.clone());
                if let Some(b)=&mut bibliography {
                    b.references_slide=if references {
                        Some(if let Some(id)=existing.clone(){id}else{
                            let id=new_id();candidate.slides.push(Slide{id:id.clone(),title:"References".into(),notes:String::new(),section_id:None,elements:vec![],appearances:vec![]});id
                        })
                    }else{None};
                }
                if existing.as_ref().is_some_and(|id|bibliography.as_ref().and_then(|b|b.references_slide.as_ref())!=Some(id)) {
                    candidate.slides.retain(|s|Some(&s.id)!=existing.as_ref()||!s.elements.is_empty()||!s.notes.is_empty());
                    if candidate.slides.is_empty(){candidate.slides=Deck::blank().slides;}
                }
                if let Some(id)=old.as_ref().map(|b|&b.asset_id) {if bibliography.as_ref().is_none_or(|b|b.asset_id!=*id){candidate.assets.retain(|a|a.id!=*id);}}
                candidate.bibliography=bibliography;
            }

            Operation::SetAssetSources { sources } => {
                let mut changed = HashSet::new();
                for (id, source) in sources {
                    if !changed.insert(id.clone()) { return Err("Duplicate asset source update.".into()); }
                    candidate.assets.iter_mut().find(|a| a.id==id).ok_or("The asset no longer exists.")?.source=source;
                }
            }
            Operation::SetAppearances {slide_id,order} => {
                candidate.slides.iter_mut().find(|s|s.id==slide_id).ok_or("The slide no longer exists.")?.appearances=order;
            }
            Operation::SetInteractiveSources{slide_id,element_id,asset,poster}=>{let element=candidate.slides.iter_mut().find(|s|s.id==slide_id).and_then(|s|s.elements.iter_mut().find(|e|e.id==element_id)).ok_or("The interactive figure no longer exists.")?;if !matches!(element.content,Content::InteractiveHtml{..}){return Err("Select an interactive HTML object.".into());}element.content=Content::InteractiveHtml{asset_id:asset.id.clone(),poster_asset_id:poster.id.clone()};candidate.assets.extend([asset,poster]);},
            Operation::SetSlideNotes{slide_id,notes}=>{candidate.slides.iter_mut().find(|s|s.id==slide_id).ok_or("The slide no longer exists.")?.notes=notes;},
            Operation::SetCustomization {designs,theme_id,template,logo,background} => {candidate.designs=designs;candidate.theme_id=theme_id;candidate.apply(Operation::SetTemplate{template,logo,background})?;}
            Operation::SetDesigns {designs,theme_id,template_id} => {candidate.designs=designs;candidate.theme_id=theme_id;candidate.template.id=template_id;}
            Operation::DeleteSlide { slide_id } => {
                if candidate.slides.len() == 1 { return Err("Keep at least one slide in the presentation.".into()); }
                let index = candidate.slides.iter().position(|slide| slide.id == slide_id).ok_or("The slide no longer exists.")?;
                candidate.slides.remove(index);
                if let Some(b)=&mut candidate.bibliography {if b.references_slide.as_ref()==Some(&slide_id){b.references_slide=None;}}
            }
            Operation::DuplicateSlide { slide_id } => {
                if candidate.bibliography.as_ref().and_then(|b|b.references_slide.as_ref())==Some(&slide_id){return Err("The References slide is generated. Manage it in Citations.".into());}
                let index = candidate.slides.iter().position(|slide| slide.id == slide_id).ok_or("The slide no longer exists.")?;
                let mut slide = candidate.slides[index].clone(); slide.id = new_id();
                let mut remapped = BTreeMap::new();
                for element in &mut slide.elements {
                    let id = new_id();remapped.insert(element.id.clone(),id.clone());element.id=id;
                }
                for step in &mut slide.appearances {for reveal in &mut step.objects {reveal.object_id=remapped.get(&reveal.object_id).cloned().ok_or("Reveal order references an unknown object.")?;}}
                candidate.slides.insert(index + 1, slide);
            }
            Operation::SetAlignment { slide_id, element_id, align } => {
                let element = candidate.slides.iter_mut().find(|slide| slide.id == slide_id)
                    .and_then(|slide|slide.elements.iter_mut().find(|element|element.id == element_id)).ok_or("The object no longer exists.")?;
                match &mut element.content {
                    Content::Text {style,..} => style.align = align,
                    Content::Math {style,..} => style.align = align,
                    _ => return Err("Select text or an equation to align.".into()),
                }
            }
            Operation::SetTemplate { template, logo, background } => {
                if let Some(asset) = logo {
                    if template.logo_asset_id.as_ref() != Some(&asset.id) { return Err("Logo and template do not match.".into()); }
                    candidate.assets.push(asset);
                }
                if let Some(asset) = background {
                    if template.background_asset_id.as_ref()!=Some(&asset.id) {return Err("Background and template do not match.".into());}
                    candidate.assets.push(asset);
                }
                let previous = std::mem::replace(&mut candidate.template, template);
                for old in [previous.logo_asset_id,previous.background_asset_id].into_iter().flatten() {
                    if candidate.template.logo_asset_id.as_ref() != Some(&old) && candidate.template.background_asset_id.as_ref()!=Some(&old) && !candidate.slides.iter().flat_map(|slide| &slide.elements)
                        .any(|element| element.content.asset_ids().contains(&old.as_str())) {
                        candidate.assets.retain(|asset| asset.id != old);
                    }
                }
            }
            Operation::SetSections { sections } => {
                for slide in &mut candidate.slides {
                    if slide.section_id.as_ref().is_some_and(|id| !sections.iter().any(|section| &section.id == id)) {
                        slide.section_id = None;
                    }
                }
                candidate.sections = sections;
            }
            Operation::AssignSection { slide_id, section_id } => {
                candidate.slides.iter_mut().find(|slide| slide.id == slide_id)
                    .ok_or("The slide no longer exists.")?.section_id = section_id;
            }
            Operation::AddVideo { slide_id, element, asset } => {
                if !asset.media_type.is_video() || !matches!(&element.content,Content::Video {asset_id,..} if *asset_id==asset.id) {return Err("Video and media link do not match.".into());}
                candidate.assets.push(asset);
                candidate.slides.iter_mut().find(|slide|slide.id==slide_id).ok_or("The slide no longer exists.")?.elements.push(element);
            }
            Operation::RelinkVideo {slide_id,element_id,asset} => {
                if !asset.media_type.is_video(){return Err("Choose a video file.".into());}
                let element=candidate.slides.iter_mut().find(|slide|slide.id==slide_id).and_then(|slide|slide.elements.iter_mut().find(|element|element.id==element_id)).ok_or("The video no longer exists.")?;
                let Content::Video {asset_id,..}=&mut element.content else{return Err("Select a video to relink.".into());};
                *asset_id=asset.id.clone();candidate.assets.push(asset);
            }
            Operation::AddFigure { slide_id, element, asset } => {
                if !matches!(&element.content, Content::Figure {asset_id} if *asset_id == asset.id) {
                    return Err("Figure and image link do not match.".into());
                }
                candidate.assets.push(asset);
                candidate.slides.iter_mut().find(|slide| slide.id == slide_id).ok_or("The slide no longer exists.")?.elements.push(element);
            }
            Operation::RelinkFigure { slide_id, element_id, asset } => {
                let element = candidate.slides.iter_mut().find(|slide| slide.id == slide_id)
                    .and_then(|slide| slide.elements.iter_mut().find(|element| element.id == element_id)).ok_or("The figure no longer exists.")?;
                let Content::Figure { asset_id } = &mut element.content else { return Err("Select a figure to relink.".into()); };
                let old = std::mem::replace(asset_id,asset.id.clone());
                candidate.assets.push(asset);
                if candidate.template.logo_asset_id.as_ref() != Some(&old) && candidate.template.background_asset_id.as_ref()!=Some(&old) && !candidate.slides.iter().flat_map(|slide| &slide.elements)
                    .any(|element| element.content.asset_ids().contains(&old.as_str())) {
                    candidate.assets.retain(|asset| asset.id != old);
                }
            }
            Operation::SetMathMacros { macros } => candidate.math_macros = macros,
            Operation::SetDefaultFont { family } => candidate.default_font = family,
            Operation::SetDefaultCodeFont {family} => candidate.default_code_font=family,
            Operation::Paste { slide_id, element, assets, macros } => {
                for (name,value) in macros {
                    if candidate.math_macros.get(&name).is_some_and(|existing| existing != &value) { return Err("Equation macros conflict with the destination presentation.".into()); }
                    candidate.math_macros.insert(name,value);
                }
                candidate.assets.extend(assets);
                candidate.slides.iter_mut().find(|slide| slide.id == slide_id).ok_or("The slide no longer exists.")?.elements.push(element);
            }
            Operation::ReorderSlide { slide_id, index } => {
                if index >= candidate.slides.len() { return Err("Invalid slide position.".into()); }
                let old = candidate.slides.iter().position(|slide| slide.id == slide_id).ok_or("The slide no longer exists.")?;
                let slide = candidate.slides.remove(old);
                candidate.slides.insert(index, slide);
            }
            Operation::ReorderElement { slide_id, element_id, index } => {
                let slide = candidate.slides.iter_mut().find(|slide| slide.id == slide_id)
                    .ok_or("The slide no longer exists.")?;
                if index >= slide.elements.len() { return Err("Invalid object layer position.".into()); }
                let old = slide.elements.iter().position(|element| element.id == element_id)
                    .ok_or("The element no longer exists.")?;
                let element = slide.elements.remove(old);
                slide.elements.insert(index, element);
            }
            Operation::AddSlide { slide } => candidate.slides.push(slide),
            Operation::Replace { slide_id, element } => {
                let target = candidate.slides.iter_mut().find(|slide| slide.id == slide_id)
                    .and_then(|slide| slide.elements.iter_mut().find(|item| item.id == element.id))
                    .ok_or("The element no longer exists.")?;
                *target = element;
            }
            Operation::Add { slide_id, element } => {
                candidate.slides.iter_mut().find(|slide| slide.id == slide_id)
                    .ok_or("The slide no longer exists.")?.elements.push(element);
            }
            operation => {
                let (slide_id, element_id) = match &operation {
                    Operation::Move { slide_id, element_id, .. } | Operation::Resize { slide_id, element_id, .. }
                    | Operation::SetRect { slide_id, element_id, .. } | Operation::SetText { slide_id, element_id, .. }
                    | Operation::SetTextStyle { slide_id, element_id, .. } | Operation::Remove { slide_id, element_id } => (slide_id, element_id),
                    _ => unreachable!(),
                };
                let slide = candidate.slides.iter_mut().find(|slide| &slide.id == slide_id)
                    .ok_or("The slide no longer exists.")?;
                let index = slide.elements.iter().position(|element| &element.id == element_id)
                    .ok_or("The element no longer exists.")?;
                let element = &mut slide.elements[index];
                match operation {
                    Operation::Move { x, y, .. } => { element.rect.x = x; element.rect.y = y; }
                    Operation::Resize { width, height, .. } => { element.rect.width = width; element.rect.height = height; }
                    Operation::SetRect { rect, .. } => element.rect = rect,
                    Operation::SetText { text, .. } => match &mut element.content {
                        Content::Text { text: value, .. } => *value = text,
                        _ => return Err("Select a text object to edit its text.".into()),
                    },
                    Operation::SetTextStyle { style, .. } => match &mut element.content {
                        Content::Text { style: value, .. } => *value = style,
                        _ => return Err("Select a text object to edit its style.".into()),
                    },
                    Operation::Remove { .. } => { let removed=slide.elements.remove(index); for step in &mut slide.appearances {step.objects.retain(|r|r.object_id!=removed.id);}slide.appearances.retain(|s|!s.objects.is_empty()); }
                    _ => unreachable!(),
                }
            }
        }
        candidate.validate()?;
        *self = candidate;
        Ok(())
    }
}
