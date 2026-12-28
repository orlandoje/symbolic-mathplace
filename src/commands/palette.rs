//! The open command palette: its query, caret and chosen match.

use super::{Action, matching};

/// The open palette: what was typed and which match is chosen.
#[derive(Default)]
pub struct Palette {
    pub query: String,
    /// The caret, in characters from the start of the query.
    pub cursor: usize,
    pub selected: usize,
}

/// What a key does to an open palette.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Stay,
    Close,
    Run(Action),
}

impl Palette {
    /// A click on match number `index`.
    pub fn choose(&mut self, index: usize) -> Outcome {
        match matching(&self.query).get(index) {
            Some(command) => {
                self.selected = index;
                Outcome::Run(command.action)
            }
            None => Outcome::Stay,
        }
    }

    fn chars(&self) -> Vec<char> {
        self.query.chars().collect()
    }

    fn length(&self) -> usize {
        self.query.chars().count()
    }

    /// Deletes the characters `from..to` and puts the caret at `from`.
    fn remove(&mut self, from: usize, to: usize) {
        let mut chars = self.chars();
        let to = to.min(chars.len());
        if from < to {
            chars.drain(from..to);
            self.query = chars.into_iter().collect();
            self.selected = 0;
        }
        self.cursor = from.min(self.length());
    }

    /// The start of the word before the caret, skipping spaces first.
    fn word_before(&self) -> usize {
        let chars = self.chars();
        let mut at = self.cursor.min(chars.len());
        while at > 0 && chars[at - 1].is_whitespace() {
            at -= 1;
        }
        while at > 0 && !chars[at - 1].is_whitespace() {
            at -= 1;
        }
        at
    }

    /// The end of the word after the caret, skipping spaces first.
    fn word_after(&self) -> usize {
        let chars = self.chars();
        let mut at = self.cursor.min(chars.len());
        while at < chars.len() && chars[at].is_whitespace() {
            at += 1;
        }
        while at < chars.len() && !chars[at].is_whitespace() {
            at += 1;
        }
        at
    }

    /// `text` is what the key types, if it is not part of a chord.
    pub fn key(&mut self, key: &str, text: Option<&str>) -> Outcome {
        let count = matching(&self.query).len();
        match key {
            "escape" => return Outcome::Close,
            "up" => self.selected = self.selected.saturating_sub(1),
            "down" => self.selected = (self.selected + 1).min(count.saturating_sub(1)),
            "enter" => {
                return match matching(&self.query).get(self.selected) {
                    Some(command) => Outcome::Run(command.action),
                    None => Outcome::Stay,
                };
            }
            "left" => self.cursor = self.cursor.saturating_sub(1),
            "right" => self.cursor = (self.cursor + 1).min(self.length()),
            "home" => self.cursor = 0,
            "end" => self.cursor = self.length(),
            "ctrl-left" => self.cursor = self.word_before(),
            "ctrl-right" => self.cursor = self.word_after(),
            "backspace" => self.remove(self.cursor.saturating_sub(1), self.cursor),
            "delete" => self.remove(self.cursor, self.cursor + 1),
            "ctrl-backspace" => self.remove(self.word_before(), self.cursor),
            "ctrl-delete" => self.remove(self.cursor, self.word_after()),
            _ => {
                let typed: Vec<char> = text
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| !c.is_control())
                    .collect();
                if !typed.is_empty() {
                    let mut chars = self.chars();
                    chars.splice(self.cursor..self.cursor, typed.iter().copied());
                    self.query = chars.into_iter().collect();
                    self.cursor += typed.len();
                    self.selected = 0;
                }
            }
        }
        Outcome::Stay
    }
}
