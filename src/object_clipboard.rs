//! Versioned, bounded object data. Clipboard import never reads linked files.
use std::{path::Path, collections::BTreeMap};
use serde::{Deserialize, Serialize};
use crate::model::*;
pub const MIME: &str = "application/x-lectern-object+json";
pub const MAX_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectCopy {
    version: u32,
    source_deck: String,
    source_directory: Option<String>,
    dimensions: Dimensions,
    default_font: String,
    element: Element,
    assets: Vec<LinkedAsset>,
    macros: BTreeMap<String,String>,
}
impl ObjectCopy {
    pub fn capture(deck: &Deck, element: &Element, directory: Option<&Path>) -> Result<Self,String> {
        deck.validate()?;
        let assets = match &element.content {
            Content::Figure { asset_id } => vec![deck.assets.iter().find(|asset| &asset.id == asset_id).ok_or("Figure link is missing.")?.clone()],
            Content::Text { .. } | Content::Math { .. } | Content::Diagram { .. } => Vec::new(),
        };
        let copy = Self { version:1,source_deck:deck.id.clone(),source_directory:directory.map(|path| path.to_string_lossy().into_owned()),
            dimensions:deck.dimensions,default_font:deck.default_font.clone(),element:element.clone(),assets,macros:if matches!(element.content,Content::Text { .. } | Content::Math { .. }) { deck.math_macros.clone() } else { BTreeMap::new() } };
        copy.validate()?; Ok(copy)
    }
    fn validate(&self) -> Result<(),String> {
        if self.version != 1 || self.assets.len() > 1 || self.source_deck.len() > 128 {
            return Err("Unsupported object clipboard data.".into());
        }
        if self.source_directory.as_ref().is_some_and(|path| path.len()>4096 || path.contains('\0') || !Path::new(path).is_absolute()) {
            return Err("Invalid clipboard project location.".into());
        }
        let mut check = Deck::blank(); check.dimensions = self.dimensions; check.default_font = self.default_font.clone();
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
            Content::Diagram { caption, .. } => caption.clone(), Content::Figure { .. } => "Linked figure".into(),
        }
    }
    pub fn prepare(&self, deck: &Deck, slide_id: &str, directory: Option<&Path>, serial: u32) -> Result<(Operation,String),String> {
        self.validate()?;
        let mut element = self.element.clone(); element.id = new_id();
        let size = deck.dimensions;
        if element.rect.width>size.width as f64 || element.rect.height>size.height as f64 {
            return Err("The object is larger than the target slide.".into());
        }
        let offset = 24.0*f64::from(serial.max(1));
        let shifted = |position:f64, extent:f64| if extent>0.0 { (position+offset) % extent } else { 0.0 };
        element.rect.x = shifted(element.rect.x,size.width as f64-element.rect.width);
        element.rect.y = shifted(element.rect.y,size.height as f64-element.rect.height);
        let mut assets = Vec::new();
        if let Content::Text { style, .. } = &mut element.content {
            if style.font_family.is_none() && self.default_font != deck.default_font { style.font_family = Some(self.default_font.clone()); }
        }
        if let Content::Figure { asset_id } = &mut element.content {
            let original = self.assets.iter().find(|asset| &asset.id == asset_id).ok_or("Figure link is missing.")?;
            let same_folder = self.source_directory.as_deref().map(Path::new) == directory;
            let can_reuse = self.source_deck == deck.id && deck.assets.iter().any(|asset| asset == original)
                && (same_folder || matches!(original.source,AssetSource::External { .. }));
            if !can_reuse {
                let mut asset = original.clone(); asset.id = new_id();
                if let AssetSource::Project { path } = &asset.source {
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
