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
