//! Finding commands by a typed query: letters in order, by name or by alias.

use super::{COMMANDS, Command};

/// How well `query` matches `name`: every letter of the query must appear in
/// order. Lower is better: where the match starts, then how spread out it is.
pub(super) fn score(query: &str, name: &str) -> Option<(usize, usize)> {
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

/// How a command ranks: its class; found only by an alias; how tight the match; name length.
type Rank = (u8, bool, (usize, usize), usize);

/// Operations come before symbols, and a command named exactly by the query before both:
/// an operation by its name, an alias or its `\name`, then a symbol by its name or `\name`.
fn class(command: &Command, query: &str) -> u8 {
    let query = query.trim();
    let named = |name: &str| query.eq_ignore_ascii_case(name.trim());
    // The typed name, with or without its backslash; its case tells γ from Γ.
    let by_word = command
        .symbol()
        .is_some_and(|s| query == s.word || query == &s.word[1..]);
    if command.ranks_as_symbol() {
        if named(&command.name()) || by_word {
            1
        } else {
            3
        }
    } else if by_word || named(&command.name()) || command.aliases().split(',').any(named) {
        0
    } else {
        2
    }
}

/// The commands that match, best first. A command is found by its name or by any
/// alias; a match on the name outranks one on an alias.
pub fn matching(query: &str) -> Vec<&'static Command> {
    let typed = !query.trim().is_empty();
    // By rank, then the list's order.
    let mut found: Vec<(Rank, &Command)> = COMMANDS
        .iter()
        .filter_map(|c| {
            let name = c.name();
            let by_name = score(query, &name).map(|s| (false, s));
            let by_alias = || {
                let aliases = c.aliases();
                aliases
                    .split(',')
                    .chain(c.symbol().map(|s| s.word))
                    .filter_map(|alias| score(query, alias.trim()))
                    .min()
                    .map(|s| (true, s))
            };
            let (alias, how) = by_name.or_else(by_alias)?;
            let length = if typed { name.chars().count() } else { 0 };
            Some(((class(c, query), alias, how, length), c))
        })
        .collect();
    found.sort_by_key(|(key, _)| *key);
    found.into_iter().map(|(_, c)| c).collect()
}
