//! Bounded local history, independent of document/library history.
use std::collections::VecDeque;
#[derive(Clone)]
pub struct History<T> {
    current: T,
    undo: VecDeque<T>,
    redo: VecDeque<T>,
}
impl<T: Clone + PartialEq> History<T> {
    pub fn new(current: T) -> Self {
        Self {
            current,
            undo: VecDeque::new(),
            redo: VecDeque::new(),
        }
    }
    pub fn reset(&mut self, current: T) {
        *self = Self::new(current);
    }
    pub fn record(&mut self, next: T, merge: bool) -> bool {
        if next == self.current {
            return false;
        }
        if !merge || self.undo.is_empty() {
            self.undo.push_back(self.current.clone());
            if self.undo.len() > 100 {
                self.undo.pop_front();
            }
        }
        self.current = next;
        self.redo.clear();
        true
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo(&mut self) -> Option<T> {
        let previous = self.undo.pop_back()?;
        self.redo
            .push_back(std::mem::replace(&mut self.current, previous));
        Some(self.current.clone())
    }
    pub fn redo(&mut self) -> Option<T> {
        let next = self.redo.pop_back()?;
        self.undo
            .push_back(std::mem::replace(&mut self.current, next));
        Some(self.current.clone())
    }
}
