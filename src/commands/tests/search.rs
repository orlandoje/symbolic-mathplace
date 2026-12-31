use super::super::search::score;
use super::*;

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
        found.iter().position(|n| n == "Summation") < found.iter().position(|n| n == "Square root")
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
        ("cube root", "n-th root"),
        ("nth", "n-th root"),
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
