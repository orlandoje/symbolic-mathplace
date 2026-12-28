//! The command palette's commands and how a typed query filters them.
//! No GPUI types, so all of it is unit-tested.

use crate::editor::{Editor, Relative};
use crate::i18n::{CommandId, Msg};
use crate::layout::{Engine, Layout};
use crate::model::{Node, Row};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Evaluate,
    Undo,
    Redo,
    SelectAll,
    Clear,
    ToggleToolbars,
    /// Opens the size picker (the toolbar's Matrix button); the view's.
    PickMatrix,
    /// Reshapes the matrix the caret is in.
    Matrix(Relative),
    /// Typed into the formula as if from the keyboard, so templates expand as usual.
    Type(&'static str),
}

/// The toolbar groups, left to right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Group {
    Edit,
    Templates,
    Symbols,
}

pub const GROUPS: [Group; 3] = [Group::Edit, Group::Templates, Group::Symbols];

pub struct Command {
    pub id: CommandId,
    /// The toolbar group with a button for it, if any.
    pub toolbar: Option<Group>,
    /// The key or word that does the same by hand.
    pub hint: &'static str,
    pub action: Action,
}

impl Command {
    pub fn name(&self) -> String {
        Msg::CmdName(self.id).text()
    }

    /// A small formula showing what the command makes; none for commands that make nothing.
    pub fn preview(&self) -> Option<Row> {
        use CommandId::*;
        let syms = |text: &str| text.chars().map(Node::Sym).collect::<Row>();
        let with = |base: &str, node: Node| {
            let mut row = syms(base);
            row.push(node);
            row
        };
        Some(match self.id {
            Evaluate | Undo | Redo | SelectAll | Clear | ToggleToolbars | AddRow | AddColumn
            | RemoveRow | RemoveColumn | RemoveRowAbove | RemoveRowBelow | RemoveColumnLeft
            | RemoveColumnRight => return None,
            Fraction => vec![Node::Frac {
                num: syms("a"),
                den: syms("b"),
            }],
            Power => with("x", Node::Sup { exp: syms("2") }),
            Index => with("x", Node::Sub { sub: syms("n") }),
            SquareRoot => vec![Node::Sqrt { body: syms("x") }],
            Integral => vec![Node::Integral {
                lower: syms("0"),
                upper: syms("1"),
                body: syms("x"),
            }],
            Summation | Product => vec![Node::BigOp {
                op: if self.id == Summation { '∑' } else { '∏' },
                lower: syms("k=1"),
                upper: syms("n"),
                body: syms("k"),
            }],
            Matrix => vec![Node::Matrix {
                cols: 2,
                cells: vec![syms("a"), syms("b"), syms("c"), syms("d")],
            }],
            Limit => vec![Node::Limit {
                sub: syms("x→0"),
                body: syms("x"),
            }],
            Pi => syms("π"),
            Infinity => syms("∞"),
        })
    }

    /// What the toolbar button does. A matrix asks for its size there, while the palette
    /// inserts the default 2 × 2, as typing `mat` does.
    pub fn button_action(&self) -> Action {
        match self.id {
            CommandId::Matrix => Action::PickMatrix,
            _ => self.action,
        }
    }

    fn aliases(&self) -> String {
        Msg::CmdAliases(self.id).text()
    }
}

const fn command(
    id: CommandId,
    toolbar: Option<Group>,
    hint: &'static str,
    action: Action,
) -> Command {
    Command {
        id,
        toolbar,
        hint,
        action,
    }
}

/// The commands with a button in `group`, in toolbar order.
pub fn toolbar(group: Group) -> impl Iterator<Item = &'static Command> {
    COMMANDS.iter().filter(move |c| c.toolbar == Some(group))
}

pub static COMMANDS: [Command; 25] = [
    command(
        CommandId::Evaluate,
        Some(Group::Edit),
        "Enter",
        Action::Evaluate,
    ),
    command(CommandId::Undo, Some(Group::Edit), "Ctrl+Z", Action::Undo),
    command(CommandId::Redo, Some(Group::Edit), "Ctrl+Y", Action::Redo),
    command(CommandId::SelectAll, None, "Ctrl+A", Action::SelectAll),
    command(CommandId::Clear, None, "", Action::Clear),
    command(CommandId::ToggleToolbars, None, "", Action::ToggleToolbars),
    command(
        CommandId::Fraction,
        Some(Group::Templates),
        "/",
        Action::Type("/"),
    ),
    command(
        CommandId::Power,
        Some(Group::Templates),
        "^",
        Action::Type("^"),
    ),
    command(
        CommandId::Index,
        Some(Group::Templates),
        "_",
        Action::Type("_"),
    ),
    command(
        CommandId::SquareRoot,
        Some(Group::Templates),
        "sqrt",
        Action::Type("sqrt"),
    ),
    command(
        CommandId::Integral,
        Some(Group::Templates),
        "int",
        Action::Type("int"),
    ),
    command(
        CommandId::Summation,
        Some(Group::Templates),
        "sum",
        Action::Type("sum"),
    ),
    command(
        CommandId::Product,
        Some(Group::Templates),
        "prod",
        Action::Type("prod"),
    ),
    command(
        CommandId::Limit,
        Some(Group::Templates),
        "lim",
        Action::Type("lim"),
    ),
    command(
        CommandId::Matrix,
        Some(Group::Templates),
        "mat",
        Action::Type("mat"),
    ),
    command(
        CommandId::AddRow,
        None,
        "Alt+↓",
        Action::Matrix(Relative::RowBelow),
    ),
    command(
        CommandId::AddColumn,
        None,
        "Alt+→",
        Action::Matrix(Relative::ColumnRight),
    ),
    command(
        CommandId::RemoveRow,
        None,
        "",
        Action::Matrix(Relative::RemoveRow),
    ),
    command(
        CommandId::RemoveColumn,
        None,
        "",
        Action::Matrix(Relative::RemoveColumn),
    ),
    command(
        CommandId::RemoveRowAbove,
        None,
        "Alt+Shift+↑",
        Action::Matrix(Relative::RemoveRowAbove),
    ),
    command(
        CommandId::RemoveRowBelow,
        None,
        "Alt+Shift+↓",
        Action::Matrix(Relative::RemoveRowBelow),
    ),
    command(
        CommandId::RemoveColumnLeft,
        None,
        "Alt+Shift+←",
        Action::Matrix(Relative::RemoveColumnLeft),
    ),
    command(
        CommandId::RemoveColumnRight,
        None,
        "Alt+Shift+→",
        Action::Matrix(Relative::RemoveColumnRight),
    ),
    command(
        CommandId::Pi,
        Some(Group::Symbols),
        "pi",
        Action::Type("pi"),
    ),
    command(
        CommandId::Infinity,
        Some(Group::Symbols),
        "inf",
        Action::Type("inf"),
    ),
];

/// How well `query` matches `name`: every letter of the query must appear in
/// order. Lower is better: where the match starts, then how spread out it is.
fn score(query: &str, name: &str) -> Option<(usize, usize)> {
    let name: Vec<char> = name.to_lowercase().chars().collect();
    let mut at = 0;
    let (mut first, mut last) = (None, 0);
    for letter in query.to_lowercase().chars().filter(|c| !c.is_whitespace()) {
        let found = name[at..].iter().position(|&c| c == letter)? + at;
        first.get_or_insert(found);
        last = found;
        at = found + 1;
    }
    // An empty query matches everything equally.
    Some(first.map_or((0, 0), |first| (first, last - first)))
}

/// How a command ranks: found only by an alias, how tight the match, name length.
type Rank = (bool, (usize, usize), usize);

/// The commands that match, best first. A command is found by its name or by any
/// alias; a match on the name outranks one on an alias.
pub fn matching(query: &str) -> Vec<&'static Command> {
    let typed = !query.trim().is_empty();
    // (found by alias only, how well, name length), then the list's order.
    let mut found: Vec<(Rank, &Command)> = COMMANDS
        .iter()
        .filter_map(|c| {
            let name = c.name();
            let by_name = score(query, &name).map(|s| (false, s));
            let by_alias = || {
                c.aliases()
                    .split(',')
                    .filter_map(|alias| score(query, alias.trim()))
                    .min()
                    .map(|s| (true, s))
            };
            let (alias, how) = by_name.or_else(by_alias)?;
            let length = if typed { name.chars().count() } else { 0 };
            Some(((alias, how, length), c))
        })
        .collect();
    found.sort_by_key(|(key, _)| *key);
    found.into_iter().map(|(_, c)| c).collect()
}

/// The size picker the toolbar's Matrix button opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatrixPicker {
    pub rows: usize,
    pub cols: usize,
}

#[derive(Debug, PartialEq)]
pub enum PickerOutcome {
    Stay,
    Close,
    Insert { rows: usize, cols: usize },
}

impl MatrixPicker {
    /// The most rows or columns it offers; a matrix can be grown further after it is inserted.
    pub const MAX: usize = 8;

    /// The pointer is over the cell at `row`, `col` (from 0): the size reaches it.
    pub fn hover(&mut self, row: usize, col: usize) {
        self.rows = (row + 1).clamp(1, Self::MAX);
        self.cols = (col + 1).clamp(1, Self::MAX);
    }

    pub fn key(&mut self, key: &str) -> PickerOutcome {
        match key {
            "escape" => return PickerOutcome::Close,
            "enter" => {
                return PickerOutcome::Insert {
                    rows: self.rows,
                    cols: self.cols,
                };
            }
            "up" => self.rows = self.rows.saturating_sub(1).max(1),
            "down" => self.rows = (self.rows + 1).min(Self::MAX),
            "left" => self.cols = self.cols.saturating_sub(1).max(1),
            "right" => self.cols = (self.cols + 1).min(Self::MAX),
            _ => {}
        }
        PickerOutcome::Stay
    }
}

impl Default for MatrixPicker {
    /// The same as typing `mat`.
    fn default() -> Self {
        Self { rows: 2, cols: 2 }
    }
}

/// A preview laid out to fit `height` pixels, at most `size` pixels for the text.
pub fn preview_layout(engine: &Engine, row: &Row, size: f32, height: f32) -> Layout {
    let mut layout = engine.layout(row, size);
    let tall = layout.ascent + layout.descent;
    if tall > height {
        layout = engine.layout(row, size * height / tall);
    }
    // A preview is read-only: an absent limit is just absent.
    layout.placeholders.clear();
    layout
}

/// Runs an action that only changes the formula; `Evaluate` is the view's.
pub fn apply(editor: &mut Editor, action: Action) {
    match action {
        Action::Evaluate | Action::ToggleToolbars | Action::PickMatrix => {}
        Action::Matrix(change) => {
            editor.matrix_relative(change);
        }
        Action::Undo => editor.undo(),
        Action::Redo => editor.redo(),
        Action::SelectAll => editor.select_all(),
        Action::Clear => editor.clear(),
        Action::Type(text) => text.chars().for_each(|c| editor.type_char(c)),
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn names(query: &str) -> Vec<String> {
        matching(query).into_iter().map(|c| c.name()).collect()
    }

    #[test]
    fn an_empty_query_lists_everything_in_order() {
        assert_eq!(names("").len(), COMMANDS.len());
        assert_eq!(names("")[0], "Evaluate");
    }

    #[test]
    fn letters_must_appear_in_order_ignoring_case() {
        assert_eq!(names("sqr"), ["Square root"]);
        assert_eq!(names("SQROOT"), ["Square root"]);
        assert!(names("rtoo").is_empty());
        assert!(names("zzz").is_empty());
    }

    #[test]
    fn earlier_and_tighter_matches_come_first() {
        let found = names("su");
        assert_eq!(found[0], "Summation");
        // The same start, a tighter match wins.
        assert!(score("su", "Summation") < score("su", "Square root"));
        assert!(
            found.iter().position(|n| n == "Summation")
                < found.iter().position(|n| n == "Square root")
        );
        // A match on a name beats one on an alias: Power's alias "superscript" matches
        // "su" at the front too, but only through the alias.
        assert!(
            found.iter().position(|n| n == "Square root") < found.iter().position(|n| n == "Power")
        );
        assert!(
            names("pr").iter().position(|n| n == "Product")
                < names("pr").iter().position(|n| n == "Power")
        );
    }

    #[test]
    fn commands_are_found_by_their_mathematical_and_everyday_names() {
        for (query, expected) in [
            ("power", "Power"),
            ("superscript", "Power"),
            ("exponent", "Power"),
            ("subscript", "Index"),
            ("radical", "Square root"),
            ("sqrt", "Square root"),
            ("sigma", "Summation"),
            ("sum", "Summation"),
            ("quotient", "Fraction"),
            ("antiderivative", "Integral"),
            ("calculate", "Evaluate"),
            ("circle", "Pi"),
            ("tends", "Limit"),
        ] {
            assert_eq!(
                names(query).first().map(String::as_str),
                Some(expected),
                "{query}"
            );
        }
    }

    #[test]
    fn a_name_outranks_an_alias_that_matches_as_well() {
        // "pow" fits the name Power and nothing else as well.
        assert_eq!(names("pow")[0], "Power");
        // "in" fits the names Index and Infinity, and Pi only through an alias.
        let found = names("in");
        let at = |name: &str| found.iter().position(|n| n == name);
        assert!(at("Index").is_some() && at("Pi").is_some());
        assert!(at("Index") < at("Pi") && at("Infinity") < at("Pi"));
    }

    #[test]
    fn spaces_in_the_query_are_ignored() {
        assert_eq!(names("sel all"), ["Select all"]);
    }

    #[test]
    fn commands_change_the_formula_like_the_keys_do() {
        let mut editor = Editor::default();
        apply(&mut editor, Action::Type("sum"));
        assert_eq!(editor.root.len(), 1);
        // Undoing the expansion gives back the typed letters.
        apply(&mut editor, Action::Undo);
        assert_eq!(editor.root.len(), 3);
        apply(&mut editor, Action::Redo);
        assert_eq!(editor.root.len(), 1);
        apply(&mut editor, Action::Clear);
        assert!(editor.root.is_empty());
        // Clearing can be undone.
        apply(&mut editor, Action::Undo);
        assert_eq!(editor.root.len(), 1);
    }

    #[test]
    fn a_fraction_takes_what_is_before_it() {
        let mut editor = Editor::default();
        apply(&mut editor, Action::Type("ab"));
        apply(&mut editor, Action::Type("/"));
        assert!(matches!(editor.root[..], [crate::model::Node::Frac { .. }]));
        apply(&mut editor, Action::Clear);
        apply(&mut editor, Action::Type("xy"));
        apply(&mut editor, Action::SelectAll);
        assert_eq!(editor.selection(), Some(0..2));
    }

    #[test]
    fn every_template_command_makes_its_template() {
        use crate::model::Node;
        let expected = |id: CommandId, node: &Node| match id {
            CommandId::Fraction => matches!(node, Node::Frac { .. }),
            CommandId::Power => matches!(node, Node::Sup { .. }),
            CommandId::Index => matches!(node, Node::Sub { .. }),
            CommandId::SquareRoot => matches!(node, Node::Sqrt { .. }),
            CommandId::Integral => matches!(node, Node::Integral { .. }),
            CommandId::Summation => matches!(node, Node::BigOp { op: '∑', .. }),
            CommandId::Product => matches!(node, Node::BigOp { op: '∏', .. }),
            CommandId::Limit => matches!(node, Node::Limit { .. }),
            CommandId::Matrix => matches!(node, Node::Matrix { .. }),
            CommandId::Pi => *node == Node::Sym('π'),
            CommandId::Infinity => *node == Node::Sym('∞'),
            other => panic!("{other:?} is not a template"),
        };
        for command in COMMANDS
            .iter()
            .filter(|c| matches!(c.action, Action::Type(_)))
        {
            let mut by_command = Editor::default();
            let mut by_hand = Editor::default();
            for editor in [&mut by_command, &mut by_hand] {
                // A fraction or script needs something before it.
                editor.type_char('x');
            }
            apply(&mut by_command, command.action);
            let Action::Type(text) = command.action else {
                unreachable!()
            };
            text.chars().for_each(|c| by_hand.type_char(c));
            assert_eq!(by_command.root, by_hand.root, "{:?}", command.id);
            assert!(
                by_command.root.iter().any(|n| expected(command.id, n)),
                "{:?}",
                command.id
            );
        }
    }

    fn typed_into(palette: &mut Palette, text: &str) {
        for c in text.chars() {
            palette.key(&c.to_string(), Some(&c.to_string()));
        }
    }

    #[test]
    fn typing_filters_and_resets_the_choice() {
        let mut palette = Palette::default();
        palette.key("down", None);
        palette.key("down", None);
        assert_eq!(palette.selected, 2);
        typed_into(&mut palette, "su");
        assert_eq!(palette.query, "su");
        assert_eq!(palette.selected, 0);
        palette.key("backspace", None);
        assert_eq!(palette.query, "s");
    }

    #[test]
    fn the_choice_stays_inside_the_list() {
        let mut palette = Palette::default();
        palette.key("up", None);
        assert_eq!(palette.selected, 0);
        for _ in 0..COMMANDS.len() + 3 {
            palette.key("down", None);
        }
        assert_eq!(palette.selected, COMMANDS.len() - 1);
        typed_into(&mut palette, "sum");
        assert_eq!(palette.selected, 0);
        palette.key("down", None);
        palette.key("down", None);
        assert!(palette.selected < matching("sum").len());
    }

    #[test]
    fn enter_runs_the_chosen_command_and_escape_closes() {
        let mut palette = Palette::default();
        typed_into(&mut palette, "undo");
        assert_eq!(palette.key("enter", None), Outcome::Run(Action::Undo));
        assert_eq!(palette.key("escape", None), Outcome::Close);
        let mut none = Palette::default();
        typed_into(&mut none, "zzz");
        assert_eq!(none.key("enter", None), Outcome::Stay);
    }

    #[test]
    fn control_characters_and_chords_are_not_typed() {
        let mut palette = Palette::default();
        palette.key("z", Some("\u{1a}"));
        palette.key("a", None);
        assert_eq!(palette.query, "");
    }

    #[test]
    fn a_click_runs_the_command_under_it() {
        let mut palette = Palette::default();
        typed_into(&mut palette, "undo");
        assert_eq!(palette.choose(0), Outcome::Run(Action::Undo));
        assert_eq!(palette.choose(9), Outcome::Stay);
        let mut all = Palette::default();
        assert_eq!(all.choose(2), Outcome::Run(Action::Redo));
        assert_eq!(all.selected, 2);
    }

    #[test]
    fn commands_that_make_something_have_a_preview() {
        for command in COMMANDS.iter() {
            let makes_something = matches!(command.action, Action::Type(_));
            assert_eq!(
                command.preview().is_some(),
                makes_something,
                "{:?}",
                command.id
            );
        }
    }

    #[test]
    fn previews_fit_their_row() {
        let engine = Engine::new(crate::layout::FONT).unwrap();
        for command in COMMANDS.iter() {
            let Some(row) = command.preview() else {
                continue;
            };
            let layout = preview_layout(&engine, &row, 22.0, 30.0);
            assert!(layout.ascent + layout.descent <= 30.5, "{:?}", command.id);
            assert!(layout.width > 0.0 && layout.placeholders.is_empty());
        }
    }

    #[test]
    fn the_preview_is_what_the_command_types() {
        // Typing the command's word into an empty formula gives the same node kind.
        for command in COMMANDS.iter() {
            let (Some(preview), Action::Type(text)) = (command.preview(), command.action) else {
                continue;
            };
            let mut editor = Editor::default();
            editor.type_char('x');
            text.chars().for_each(|c| editor.type_char(c));
            let kind = |row: &Row| row.iter().map(std::mem::discriminant).collect::<Vec<_>>();
            let made = kind(&editor.root);
            let shown = kind(&preview);
            assert!(
                made.iter().any(|m| shown.contains(m)),
                "{:?}: made {made:?}, shown {shown:?}",
                command.id
            );
        }
    }

    #[test]
    fn control_backspace_deletes_a_word() {
        let mut palette = Palette::default();
        typed_into(&mut palette, "square root");
        palette.selected = 3;
        palette.key("ctrl-backspace", None);
        assert_eq!(palette.query, "square ");
        assert_eq!(palette.selected, 0);
        palette.key("ctrl-backspace", None);
        assert_eq!(palette.query, "");
        // Nothing to delete is not an error.
        palette.key("ctrl-backspace", None);
        assert_eq!(palette.query, "");
        typed_into(&mut palette, "sum  ");
        palette.key("ctrl-backspace", None);
        assert_eq!(palette.query, "");
    }

    #[test]
    fn the_caret_moves_by_letter_and_by_word() {
        let mut palette = Palette::default();
        typed_into(&mut palette, "square root");
        assert_eq!(palette.cursor, 11);
        palette.key("left", None);
        palette.key("left", None);
        assert_eq!(palette.cursor, 9);
        palette.key("ctrl-left", None);
        assert_eq!(palette.cursor, 7);
        palette.key("ctrl-left", None);
        assert_eq!(palette.cursor, 0);
        palette.key("left", None);
        assert_eq!(palette.cursor, 0);
        palette.key("ctrl-right", None);
        assert_eq!(palette.cursor, 6);
        palette.key("ctrl-right", None);
        assert_eq!(palette.cursor, 11);
        palette.key("right", None);
        assert_eq!(palette.cursor, 11);
        palette.key("home", None);
        assert_eq!(palette.cursor, 0);
        palette.key("end", None);
        assert_eq!(palette.cursor, 11);
    }

    #[test]
    fn typing_and_deleting_happen_at_the_caret() {
        let mut palette = Palette::default();
        typed_into(&mut palette, "sqre");
        palette.key("left", None);
        palette.key("left", None);
        typed_into(&mut palette, "ua");
        assert_eq!((palette.query.as_str(), palette.cursor), ("square", 4));
        palette.key("backspace", None);
        assert_eq!((palette.query.as_str(), palette.cursor), ("squre", 3));
        palette.key("delete", None);
        assert_eq!((palette.query.as_str(), palette.cursor), ("sque", 3));
        palette.key("end", None);
        palette.key("delete", None);
        assert_eq!(palette.query, "sque");
        palette.key("home", None);
        palette.key("backspace", None);
        assert_eq!((palette.query.as_str(), palette.cursor), ("sque", 0));
    }

    #[test]
    fn control_deletes_whole_words_around_the_caret() {
        let mut palette = Palette::default();
        typed_into(&mut palette, "one two three");
        palette.key("ctrl-left", None);
        palette.key("ctrl-backspace", None);
        assert_eq!((palette.query.as_str(), palette.cursor), ("one three", 4));
        palette.key("ctrl-delete", None);
        assert_eq!((palette.query.as_str(), palette.cursor), ("one ", 4));
    }

    #[test]
    fn text_with_accents_is_edited_by_character() {
        let mut palette = Palette::default();
        typed_into(&mut palette, "año");
        palette.key("left", None);
        palette.key("backspace", None);
        assert_eq!((palette.query.as_str(), palette.cursor), ("ao", 1));
    }

    /// The command that makes a node; a new `Node` variant does not compile until it
    /// is listed here, which is the reminder to give it a command and a button.
    fn made_by(node: &Node) -> Option<CommandId> {
        match node {
            Node::Sym(_) => None,
            Node::Frac { .. } => Some(CommandId::Fraction),
            Node::Sup { .. } => Some(CommandId::Power),
            Node::Sub { .. } => Some(CommandId::Index),
            Node::Sqrt { .. } => Some(CommandId::SquareRoot),
            // Brackets are typed, `(` `[` `{`; no command yet.
            Node::Fence { .. } => None,
            Node::Integral { .. } => Some(CommandId::Integral),
            Node::BigOp { op: '∑', .. } => Some(CommandId::Summation),
            Node::BigOp { .. } => Some(CommandId::Product),
            Node::Limit { .. } => Some(CommandId::Limit),
            Node::Matrix { .. } => Some(CommandId::Matrix),
        }
    }

    #[test]
    fn every_template_has_a_command_and_a_button() {
        let samples = [
            Node::Frac {
                num: vec![],
                den: vec![],
            },
            Node::Sup { exp: vec![] },
            Node::Sub { sub: vec![] },
            Node::Sqrt { body: vec![] },
            Node::Integral {
                lower: vec![],
                upper: vec![],
                body: vec![],
            },
            Node::BigOp {
                op: '∑',
                lower: vec![],
                upper: vec![],
                body: vec![],
            },
            Node::BigOp {
                op: '∏',
                lower: vec![],
                upper: vec![],
                body: vec![],
            },
            Node::Limit {
                sub: vec![],
                body: vec![],
            },
        ];
        for node in samples {
            let id = made_by(&node).expect("a template has a command");
            let command = COMMANDS.iter().find(|c| c.id == id).expect("in COMMANDS");
            assert!(command.preview().is_some(), "{id:?} has no preview");
            assert_eq!(command.toolbar, Some(Group::Templates), "{id:?}");
        }
    }

    #[test]
    fn the_toolbar_is_grouped_in_order() {
        let ids = |g| toolbar(g).map(|c| c.id).collect::<Vec<_>>();
        assert_eq!(
            ids(Group::Edit),
            [CommandId::Evaluate, CommandId::Undo, CommandId::Redo]
        );
        assert_eq!(ids(Group::Templates).len(), 9);
        assert_eq!(ids(Group::Symbols), [CommandId::Pi, CommandId::Infinity]);
        // Every command's id appears once.
        for command in COMMANDS.iter() {
            assert_eq!(COMMANDS.iter().filter(|c| c.id == command.id).count(), 1);
        }
    }

    #[test]
    fn every_group_has_buttons_and_is_listed() {
        for group in [Group::Edit, Group::Templates, Group::Symbols] {
            assert!(GROUPS.contains(&group), "{group:?} is not in GROUPS");
            assert!(toolbar(group).next().is_some(), "{group:?} is empty");
        }
        // Each button runs its command's own action.
        for group in GROUPS {
            for command in toolbar(group) {
                assert_eq!(command.toolbar, Some(group));
            }
        }
    }

    #[test]
    fn the_picker_starts_at_two_by_two_like_typing_mat() {
        assert_eq!(MatrixPicker::default(), MatrixPicker { rows: 2, cols: 2 });
    }

    #[test]
    fn the_picker_follows_the_pointer_and_stays_in_range() {
        let mut picker = MatrixPicker::default();
        picker.hover(2, 4);
        assert_eq!(picker, MatrixPicker { rows: 3, cols: 5 });
        picker.hover(99, 99);
        assert_eq!(
            (picker.rows, picker.cols),
            (MatrixPicker::MAX, MatrixPicker::MAX)
        );
    }

    #[test]
    fn the_picker_keys_resize_insert_and_cancel() {
        let mut picker = MatrixPicker::default();
        assert_eq!(picker.key("right"), PickerOutcome::Stay);
        assert_eq!(picker.key("down"), PickerOutcome::Stay);
        assert_eq!(
            picker.key("enter"),
            PickerOutcome::Insert { rows: 3, cols: 3 }
        );
        for _ in 0..10 {
            picker.key("up");
            picker.key("left");
        }
        assert_eq!((picker.rows, picker.cols), (1, 1), "never below one");
        for _ in 0..20 {
            picker.key("down");
            picker.key("right");
        }
        assert_eq!(
            (picker.rows, picker.cols),
            (MatrixPicker::MAX, MatrixPicker::MAX)
        );
        assert_eq!(picker.key("x"), PickerOutcome::Stay);
        assert_eq!(picker.key("escape"), PickerOutcome::Close);
    }

    #[test]
    fn the_toolbar_asks_for_a_size_but_the_palette_inserts_two_by_two() {
        let matrix = COMMANDS.iter().find(|c| c.id == CommandId::Matrix).unwrap();
        assert_eq!(matrix.button_action(), Action::PickMatrix);
        assert_eq!(matrix.action, Action::Type("mat"));
        // Every other command's button does what its palette entry does.
        for command in COMMANDS.iter().filter(|c| c.id != CommandId::Matrix) {
            assert_eq!(command.button_action(), command.action);
        }
    }

    #[test]
    fn matrix_commands_work_on_the_matrix_around_the_caret() {
        let mut editor = Editor::default();
        apply(&mut editor, Action::Type("mat"));
        apply(&mut editor, Action::Matrix(Relative::RowBelow));
        apply(&mut editor, Action::Matrix(Relative::ColumnRight));
        assert!(matches!(&editor.root[..], [Node::Matrix { cols: 3, cells }] if cells.len() == 9));
        apply(&mut editor, Action::Matrix(Relative::RemoveRow));
        apply(&mut editor, Action::Matrix(Relative::RemoveColumn));
        assert!(matches!(&editor.root[..], [Node::Matrix { cols: 2, cells }] if cells.len() == 4));
        // Outside any matrix they do nothing.
        let mut plain = Editor::default();
        apply(&mut plain, Action::Type("x"));
        apply(&mut plain, Action::Matrix(Relative::RowBelow));
        assert_eq!(plain.root.len(), 1);
    }
}
