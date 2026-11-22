//! Validated edits and bounded session history; saved decks contain no history.
use std::collections::VecDeque;
use crate::model::{Deck, Operation};

#[derive(Default)]
pub struct History {
    undo: VecDeque<Deck>,
    redo: VecDeque<Deck>,
}
impl History {
    // A single large deck can exceed the budget; retain at most that one entry.
    fn trim(stack: &mut VecDeque<Deck>) {
        while stack.len() > 50 || (stack.len() > 1 && stack.iter()
            .map(|deck| serde_json::to_vec(deck).map_or(0, |bytes| bytes.len())).sum::<usize>() > 16 * 1024 * 1024) {
            stack.pop_front();
        }
    }
    pub fn apply(&mut self, deck: &mut Deck, operation: Operation) -> Result<bool, String> {
        let mut candidate = deck.clone();
        candidate.apply(operation)?;
        if candidate == *deck { return Ok(false); }
        self.undo.push_back(std::mem::replace(deck, candidate));
        Self::trim(&mut self.undo);
        self.redo.clear();
        Ok(true)
    }
    pub fn record_session(&mut self, previous: Deck, current: &Deck) {
        if previous == *current { return; }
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
    pub fn can_undo(&self) -> bool { !self.undo.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo.is_empty() }
    pub fn undo(&mut self, deck: &mut Deck) -> bool {
        let Some(previous) = self.undo.pop_back() else { return false; };
        self.redo.push_back(std::mem::replace(deck, previous));
        Self::trim(&mut self.redo);
        true
    }
    pub fn redo(&mut self, deck: &mut Deck) -> bool {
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

/// One slide unit, stopping at the paper edge without changing object size.
pub fn nudged_rect(mut rect: crate::model::Rect, dimensions: crate::model::Dimensions, direction: NudgeDirection) -> crate::model::Rect {
    match direction {
        NudgeDirection::Left => rect.x = (rect.x - 1.0).max(0.0),
        NudgeDirection::Right => rect.x = (rect.x + 1.0).min(f64::from(dimensions.width) - rect.width),
        NudgeDirection::Up => rect.y = (rect.y - 1.0).max(0.0),
        NudgeDirection::Down => rect.y = (rect.y + 1.0).min(f64::from(dimensions.height) - rect.height),
    }
    rect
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
    let n = marker.chars().count();
    let bold_boundary = marker == "*" && before.ends_with("**") && !before.ends_with("***");
    if !bold_boundary && before.ends_with(marker) && after.starts_with(marker) {
        (format!("{}{}{}", &before[..before.len()-marker.len()], selected, &after[marker.len()..]), a-n, b-n)
    } else {
        (format!("{before}{marker}{selected}{marker}{after}"), a+n, b+n)
    }
}


/// UI coordinates use the object's center; stored rectangles stay top-left based.
pub fn fractional_center(rect: crate::model::Rect, size: crate::model::Dimensions) -> [f64; 2] {
    [(rect.x + rect.width / 2.0) / size.width as f64, (rect.y + rect.height / 2.0) / size.height as f64]
}

/// Only explicitly changed fields are converted, avoiding drift from rounded UI text.
/// Width/height alone keep the existing top-left, matching canvas resizing.
pub fn apply_fractional_fields(mut rect: crate::model::Rect, size: crate::model::Dimensions, fields: [Option<f64>; 4]) -> crate::model::Rect {
    if let Some(width) = fields[2] { rect.width = width; }
    if let Some(height) = fields[3] { rect.height = height; }
    if let Some(x) = fields[0] { rect.x = x * size.width as f64 - rect.width / 2.0; }
    if let Some(y) = fields[1] { rect.y = y * size.height as f64 - rect.height / 2.0; }
    rect
}

/// Convert a gap between rows into an index after removing the dragged row.
pub fn reorder_destination(source: usize, boundary: usize, count: usize) -> Option<usize> {
    if source >= count || boundary > count { return None; }
    Some(if boundary > source { boundary - 1 } else { boundary })
}
