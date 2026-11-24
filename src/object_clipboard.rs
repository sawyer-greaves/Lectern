//! Versioned, bounded object data. Clipboard import never reads linked files.
use std::{path::Path, collections::BTreeMap};
use serde::{Deserialize, Serialize};
use crate::model::*;
pub const MIME: &str = "application/x-lectern-object+json";
pub const MAX_BYTES: usize = 1024 * 1024;

fn commands(source: &str) -> Vec<String> {
    let bytes = source.as_bytes(); let mut names = Vec::new(); let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'\\' { i += 1; continue; }
        let start = i; i += 1;
        while i < bytes.len() && bytes[i].is_ascii_alphabetic() { i += 1; }
        if i > start+1 { names.push(source[start..i].into()); } else { i = (i+1).min(bytes.len()); }
    }
    names
}

/// A paste carries only definitions used by its mathematics, including aliases.
/// Ordinary text/code must not import another presentation's whole macro table.
fn macro_dependencies(content: &Content, definitions: &BTreeMap<String,String>) -> BTreeMap<String,String> {
    let mut pending = match content {
        Content::Math {latex,..} => commands(latex),
        Content::Text {text,..} => {
            let (display,prose)=crate::rich_text::math_and_prose(text);let text=&prose;
            let bytes = text.as_bytes(); let mut pending:Vec<String> = display.iter().flat_map(|s|commands(s)).collect(); let mut i = 0;
            while i < bytes.len() {
                if bytes[i] == b'`' {
                    if let Some(end) = text[i+1..].find('`') { i += end+2; continue; }
                }
                if bytes[i] == b'\\' && bytes.get(i+1) == Some(&b'$') { i += 2; continue; }
                if bytes[i] == b'$' && bytes.get(i+1) == Some(&b'$') { i += 2; continue; }
                if bytes[i] == b'$' {
                    let start = i+1; let mut end = start;
                    while end < bytes.len() && bytes[end] != b'\n' {
                        if bytes[end] == b'\\' { end = (end+2).min(bytes.len()); continue; }
                        if bytes[end] == b'$' { break; }
                        end += 1;
                    }
                    if end > start && bytes.get(end) == Some(&b'$') && bytes.get(end+1) != Some(&b'$') {
                        pending.extend(commands(&text[start..end])); i = end+1; continue;
                    }
                }
                i += 1;
            }
            pending
        }
        _ => Vec::new(),
    };
    let mut used = BTreeMap::new();
    while let Some(name) = pending.pop() {
        if used.contains_key(&name) { continue; }
        if let Some(value) = definitions.get(&name) {
            used.insert(name,value.clone()); pending.extend(commands(value));
        }
    }
    used
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectCopy {
    version: u32,
    source_deck: String,
    source_directory: Option<String>,
    dimensions: Dimensions,
    default_font: String,
    #[serde(default="crate::model::default_code_font")]
    default_code_font:String,
    element: Element,
    assets: Vec<LinkedAsset>,
    macros: BTreeMap<String,String>,
    #[serde(default)]
    palette: Option<crate::customization::Palette>,
}
impl ObjectCopy {
    pub fn capture(deck: &Deck, element: &Element, directory: Option<&Path>) -> Result<Self,String> {
        deck.validate()?;
        let assets=element.content.asset_ids().into_iter().map(|id|deck.assets.iter().find(|a|a.id==id).cloned().ok_or("Object link is missing.")).collect::<Result<Vec<_>,_>>()?;
        let mut element=element.clone();if let Content::Text{style,..}=&mut element.content{*style=crate::customization::resolved_text_style(deck,style);}
        let copy = Self { version:match element.content{Content::Text{..}=>3,Content::InteractiveHtml{..}=>2,_=>1},source_deck:deck.id.clone(),source_directory:directory.map(|path| path.to_string_lossy().into_owned()),
            palette:crate::customization::palette_snapshot(deck),dimensions:deck.dimensions,default_font:deck.default_font.clone(),default_code_font:deck.default_code_font.clone(),element:element.clone(),assets,macros:macro_dependencies(&element.content,&deck.math_macros) };
        copy.validate()?; Ok(copy)
    }
    fn validate(&self) -> Result<(),String> {
        if !(1..=3).contains(&self.version) || self.assets.len() > if self.version==2{2}else{1} || self.source_deck.len() > 128 {
            return Err("Unsupported object clipboard data.".into());
        }
        if self.source_directory.as_ref().is_some_and(|path| path.len()>4096 || path.contains('\0') || !Path::new(path).is_absolute()) {
            return Err("Invalid clipboard project location.".into());
        }
        let mut check = Deck::blank(); check.dimensions = self.dimensions; check.default_font = self.default_font.clone();check.default_code_font=self.default_code_font.clone();
        if let Some(p)=&self.palette {p.validate()?;}
        check.math_macros = self.macros.clone(); check.assets = self.assets.clone(); check.slides[0].elements.push(self.element.clone()); check.validate()
    }
    pub fn encode(&self) -> Result<Vec<u8>,String> {
        self.validate()?;
        let bytes = serde_json::to_vec(self).map_err(|_| "Could not copy the object.")?;
        if bytes.len()>MAX_BYTES { return Err("Object clipboard data is too large.".into()); } Ok(bytes)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self,String> {
        if bytes.len()>MAX_BYTES { return Err("Object clipboard data is too large.".into()); }
        let copy: Self = serde_json::from_slice(bytes).map_err(|_| "Invalid object clipboard data.")?;
        copy.validate()?; Ok(copy)
    }
    pub fn plain_text(&self) -> String {
        match &self.element.content {
            Content::Text { text, .. } => text.clone(), Content::Math { latex, .. } => latex.clone(),
            Content::Diagram { caption, .. } => caption.clone(), Content::Figure { .. } => "Linked figure".into(), Content::Video {..} => "Video".into(), Content::InteractiveHtml{..}=>"Interactive HTML figure".into(),
        }
    }
    pub fn prepare(&self, deck: &Deck, slide_id: &str, directory: Option<&Path>, serial: u32) -> Result<(Operation,String),String> {
        self.validate()?;
        let mut element = self.element.clone(); element.id = new_id();
        if self.source_deck != deck.id {
            let mut source=Deck::blank();
            if let Some(p)=&self.palette {source.theme_id=p.id.clone();source.designs.palettes.push(p.clone());}
            match &mut element.content {
                Content::Text{style,..}=>{if !crate::model::valid_color(&style.background_role){style.background_role=crate::customization::color(&source,&style.background_role).into();}style.color=crate::customization::paint(&source,&style.color).into();style.preset=None;style.preset_overrides=Default::default();},
                Content::Math{style,..}=>{style.color=crate::customization::paint(&source,&style.color).into();if !crate::model::valid_color(&style.background_role){style.background_role=crate::customization::color(&source,&style.background_role).into();}},
                _=>(),
            }
        }
        let size = deck.dimensions;
        if element.rect.width>2.0*size.width as f64 || element.rect.height>2.0*size.height as f64 {
            return Err("The object is larger than the target pasteboard allows.".into());
        }
        let offset = 24.0*f64::from((serial.max(1)-1)%10+1);
        element.rect.x+=offset;element.rect.y+=offset;
        element.rect=crate::canvas::clamp_position(element.rect,size);
        let mut assets = Vec::new();
        if let Content::Text { style, .. } = &mut element.content {
            if style.code_font_family.is_none()&&self.default_code_font!=deck.default_code_font{style.code_font_family=Some(self.default_code_font.clone());}
            if style.font_family.is_none() && self.default_font != deck.default_font { style.font_family = Some(self.default_font.clone()); }
        }
        let ids:Vec<&mut String>=match &mut element.content{Content::Figure{asset_id}|Content::Video{asset_id,..}=>vec![asset_id],Content::InteractiveHtml{asset_id,poster_asset_id}=>vec![asset_id,poster_asset_id],_=>vec![]};
        for asset_id in ids {
            let original = self.assets.iter().find(|asset| &asset.id == asset_id).ok_or("Figure link is missing.")?;
            let same_folder = self.source_directory.as_deref().map(Path::new) == directory;
            let can_reuse = self.source_deck == deck.id && deck.assets.iter().any(|asset| asset == original)
                && (same_folder || matches!(original.source,AssetSource::External { .. }));
            if !can_reuse {
                let mut asset = original.clone(); asset.id = new_id();
                if let AssetSource::Project { path } | AssetSource::Owned { path } = &asset.source {
                    let base = self.source_directory.as_deref().ok_or("Save the source project before pasting its linked figure into another project.")?;
                    asset.source = AssetSource::External { path:Path::new(base).join(path).to_string_lossy().into_owned() };
                }
                *asset_id = asset.id.clone(); assets.push(asset);
            }
        }
        let id = element.id.clone();
        Ok((Operation::Paste { slide_id:slide_id.into(),element,assets,macros:self.macros.clone() },id))
    }
}
