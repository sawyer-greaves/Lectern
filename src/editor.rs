//! Validated edits and bounded session history; saved decks contain no history.
use std::collections::VecDeque;
use crate::model::{Deck, Operation};

#[derive(Default)]
pub struct History {
    undo: VecDeque<Deck>,
    redo: VecDeque<Deck>,
    notes_group: Option<(String, std::time::Instant)>,
}
impl History {
    // A single large deck can exceed the budget; retain at most that one entry.
    fn trim(stack: &mut VecDeque<Deck>) {
        while stack.len() > 50 || (stack.len() > 1 && stack.iter()
            .map(|deck| serde_json::to_vec(deck).map_or(0, |bytes| bytes.len())).sum::<usize>() > 16 * 1024 * 1024) {
            stack.pop_front();
        }
    }
    pub fn finish_notes(&mut self) { self.notes_group = None; }

    pub fn edit_notes(&mut self, deck: &mut Deck, slide_id: String, notes: String) -> Result<(), String> {
        let continuation = self.notes_group.as_ref().is_some_and(|(id, time)|
            id == &slide_id && time.elapsed() < std::time::Duration::from_secs(2));
        let op = Operation::SetSlideNotes { slide_id: slide_id.clone(), notes };
        if continuation {
            deck.apply(op)?;
            if self.undo.back() == Some(deck) {
                self.undo.pop_back();
                self.finish_notes();
                return Ok(());
            }
        } else if !self.apply(deck, op)? {
            return Ok(());
        }
        self.notes_group = Some((slide_id, std::time::Instant::now()));
        Ok(())
    }

    pub fn apply(&mut self, deck: &mut Deck, operation: Operation) -> Result<bool, String> {
        let mut candidate = deck.clone();
        candidate.apply(operation)?;
        if candidate == *deck { return Ok(false); }
        self.finish_notes();
        self.undo.push_back(std::mem::replace(deck, candidate));
        Self::trim(&mut self.undo);
        self.redo.clear();
        Ok(true)
    }
    pub fn record_session(&mut self, previous: Deck, current: &Deck) {
        if previous == *current { return; }
        self.finish_notes();
        self.undo.push_back(previous);
        Self::trim(&mut self.undo);
        self.redo.clear();
    }
    pub fn rebase_title(&mut self, title: &str) {
        for deck in self.undo.iter_mut().chain(self.redo.iter_mut()) { deck.title = title.into(); }
    }
    pub fn externalize_project_links(&mut self, directory: &std::path::Path) {
        for deck in self.undo.iter_mut().chain(self.redo.iter_mut()) { crate::figures::externalize_project_links(deck,directory); }
    }
    pub fn owned_assets(&self) -> Vec<crate::model::LinkedAsset> {
        self.undo.iter().chain(self.redo.iter()).flat_map(|d| &d.assets)
            .filter(|a| matches!(a.source,crate::model::AssetSource::Owned {..})).cloned().collect()
    }
    pub fn can_undo(&self) -> bool { !self.undo.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo.is_empty() }
    pub fn undo(&mut self, deck: &mut Deck) -> bool {
        self.finish_notes();
        let Some(previous) = self.undo.pop_back() else { return false; };
        self.redo.push_back(std::mem::replace(deck, previous));
        Self::trim(&mut self.redo);
        true
    }
    pub fn redo(&mut self, deck: &mut Deck) -> bool {
        self.finish_notes();
        let Some(next) = self.redo.pop_back() else { return false; };
        self.undo.push_back(std::mem::replace(deck, next));
        Self::trim(&mut self.undo);
        true
    }
}

/// Only these messages may cross the stage boundary. Unknown fields fail closed.
#[derive(Debug)]
pub struct Message { pub session: String, pub request: Request }
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Interact { id:String },
    Select { id: Option<String> },
    Nudge { direction: NudgeDirection },
    Align { id: String, align: crate::model::Alignment },
    Rect { id: String, rect: crate::model::Rect },
    Text { id: String, text: String },
    Editing { active: bool },
    Playback { active: bool },
    CancelEditing,
    Undo, Redo, Delete, Previous, Next,
}
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NudgeDirection { Left, Right, Up, Down }

/// One slide unit, stopping at the pasteboard edge without changing object size.
pub fn nudged_rect(mut rect: crate::model::Rect, dimensions: crate::model::Dimensions, direction: NudgeDirection) -> crate::model::Rect {
    match direction {
        NudgeDirection::Left => rect.x -= 1.0,
        NudgeDirection::Right => rect.x += 1.0,
        NudgeDirection::Up => rect.y -= 1.0,
        NudgeDirection::Down => rect.y += 1.0,
    }
    crate::canvas::clamp_position(rect,dimensions)
}

pub fn parse_message(value: &str) -> Result<Message, String> {
    if value.len() > 650_000 { return Err("Editor message is too large.".into()); }
    let invalid = || "Invalid editor request.".to_string();
    let mut fields = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(value).map_err(|_| invalid())?;
    let session = fields.remove("session").and_then(|value| value.as_str().map(str::to_owned))
        .filter(|value| !value.is_empty() && value.len() <= 128).ok_or_else(invalid)?;
    if fields.get("kind").and_then(|value| value.as_str()).is_some_and(|kind|
        ["undo", "redo", "delete", "previous", "next", "cancel_editing"].contains(&kind)) && fields.len() != 1 {
        return Err(invalid());
    }
    let request = serde_json::from_value(serde_json::Value::Object(fields)).map_err(|_| invalid())?;
    Ok(Message { session, request })
}

/// Toggle Markdown delimiters around a selection; GTK offsets count characters.
pub fn toggle_format(source: &str, start: usize, end: usize, marker: &str) -> (String, usize, usize) {
    let chars: Vec<char> = source.chars().collect();
    let a = start.min(chars.len()); let b = end.max(a).min(chars.len());
    let before: String = chars[..a].iter().collect();
    let selected: String = chars[a..b].iter().collect();
    let after: String = chars[b..].iter().collect();
    if marker=="$$"||marker=="```" {
        let open=format!("{marker}\n");let close=format!("\n{marker}");
        if before.ends_with(&open)&&after.starts_with(&close){return(format!("{}{}{}",&before[..before.len()-open.len()],selected,&after[close.len()..]),a-open.chars().count(),b-open.chars().count());}
        let prefix=format!("{}{open}",if !before.is_empty()&&!before.ends_with('\n'){"\n"}else{""});
        let suffix=format!("{close}{}",if !after.is_empty()&&!after.starts_with('\n'){"\n"}else{""});
        return(format!("{before}{prefix}{selected}{suffix}{after}"),a+prefix.chars().count(),b+prefix.chars().count());
    }
    let n = marker.chars().count();
    let bold_boundary = marker == "*" && before.ends_with("**") && !before.ends_with("***");
    if !bold_boundary && before.ends_with(marker) && after.starts_with(marker) {
        (format!("{}{}{}", &before[..before.len()-marker.len()], selected, &after[marker.len()..]), a-n, b-n)
    } else {
        (format!("{before}{marker}{selected}{marker}{after}"), a+n, b+n)
    }
}


/// Inspector-only choice; stored rectangles always retain their top-left origin.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum ReferencePoint {TopLeft,Top,TopRight,Left,#[default] Center,Right,BottomLeft,Bottom,BottomRight}
impl ReferencePoint {
    pub const ALL:[Self;9]=[Self::TopLeft,Self::Top,Self::TopRight,Self::Left,Self::Center,Self::Right,Self::BottomLeft,Self::Bottom,Self::BottomRight];
    pub fn index(self)->usize{Self::ALL.iter().position(|p|*p==self).unwrap()}
    pub fn factors(self)->[f64;2]{let i=self.index();[(i%3) as f64/2.0,(i/3) as f64/2.0]}
    pub fn label(self)->&'static str{["Top left","Top center","Top right","Middle left","Center","Middle right","Bottom left","Bottom center","Bottom right"][self.index()]}
}
pub fn fractional_position(rect:crate::model::Rect,size:crate::model::Dimensions,point:ReferencePoint)->[f64;2]{let [x,y]=point.factors();[(rect.x+rect.width*x)/size.width as f64,(rect.y+rect.height*y)/size.height as f64]}
/// Only explicitly edited fields are converted; size-only edits retain top-left.
pub fn apply_reference_fields(mut rect:crate::model::Rect,size:crate::model::Dimensions,point:ReferencePoint,fields:[Option<f64>;4])->crate::model::Rect{
    if let Some(w)=fields[2]{rect.width=w;}if let Some(h)=fields[3]{rect.height=h;}
    let [x,y]=point.factors();if let Some(value)=fields[0]{rect.x=value*size.width as f64-rect.width*x;}if let Some(value)=fields[1]{rect.y=value*size.height as f64-rect.height*y;}rect
}
pub fn fractional_center(rect:crate::model::Rect,size:crate::model::Dimensions)->[f64;2]{fractional_position(rect,size,ReferencePoint::Center)}
pub fn apply_fractional_fields(rect:crate::model::Rect,size:crate::model::Dimensions,fields:[Option<f64>;4])->crate::model::Rect{apply_reference_fields(rect,size,ReferencePoint::Center,fields)}

/// Convert a gap between rows into an index after removing the dragged row.
pub fn reorder_destination(source: usize, boundary: usize, count: usize) -> Option<usize> {
    if source >= count || boundary > count { return None; }
    Some(if boundary > source { boundary - 1 } else { boundary })
}
