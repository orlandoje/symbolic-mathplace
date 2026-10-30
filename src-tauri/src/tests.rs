use super::{derivative_code, evaluate_expression, normalize_latex, wolfram_character_codes};

#[test]
fn normalizes_double_equals_and_mathlive_differentials() {
    assert_eq!(normalize_latex(r"55==\frac{x}{2}"), r"55=\frac{x}{2}");
    assert_eq!(
        normalize_latex(r"\int_0^{\infty}x{d}x"),
        r"\int_0^{\infty}x\,dx"
    );
    assert_eq!(normalize_latex(r"\int_0^4xdx"), r"\int_0^4x\,dx");
    assert_eq!(
        normalize_latex(r"\int_2^5\left(x+2\right)\mathrm{d}x"),
        r"\int_2^5\left(x+2\right)\,dx"
    );
    assert_eq!(normalize_latex(r"\int_2^5ada"), r"\int_2^5a\,da");
    assert_eq!(normalize_latex(r"x^{}+y_{}"), r"x+y");
}

#[test]
fn preserves_integral_bounds_and_infinity() {
    let expression = normalize_latex(r"\int_2^4 x\,\mathrm{d}x");

    assert!(expression.starts_with(r"\int_2^4"));
    assert!(expression.contains(r"\,d"));
    assert!(expression.contains('4'));
}

#[test]
fn encodes_latex_without_shell_sensitive_characters() {
    let encoded = wolfram_character_codes(r"\frac{x}{2}");

    assert_eq!(encoded, "92,102,114,97,99,123,120,125,123,50,125");
    assert!(!encoded.contains('\\'));
    assert!(!encoded.contains('"'));
}

#[test]
fn converts_derivative_notation_to_wolfram_derivatives() {
    let first = derivative_code(r"\frac{d}{dx}\left(x^3+5x^2\right)").unwrap();
    let roman_d = derivative_code(r"\frac{d}{\mathrm{d}x}\left(5x+2\right)").unwrap();
    let partial = derivative_code(r"\frac{\partial^2}{\partial x^2}(f(x,y))").unwrap();
    let second = derivative_code(r"\frac{d^2}{dx^2}(f(x))").unwrap();
    let bare = derivative_code(r"\frac{d}{\mathrm{d}x}x").unwrap();
    let empty_power = derivative_code(r"\frac{d}{dx}\left(x^3+5x^{}\right)").unwrap();

    assert!(first.contains("D["));
    assert!(first.contains(", x]"));
    assert!(first.contains("FromCharacterCode"));
    assert!(roman_d.contains("D["));
    assert!(roman_d.contains(", x]"));
    assert!(partial.contains(", {x, 2}]"));
    assert!(second.contains(", {x, 2}]"));
    assert!(bare.contains(", x]"));
    assert!(empty_power.contains("D["));
    assert!(empty_power.contains(", x]"));
}

#[test]
#[ignore = "requires a locally installed Wolfram Engine"]
fn evaluates_representative_equations() {
    for expression in [
        r"55=\frac{x}{2}",
        r"\frac{x}{2}=2",
        r"x^2=9",
        r"\int_2^4 x\,\mathrm{d}x",
        r"\int_2^5\left(x+2\right)\mathrm{d}x",
        r"\int_2^5ada",
        r"\frac{d}{dx}\left(x^3+5x^2\right)",
        r"\frac{d}{\mathrm{d}x}\left(5x+2\right)",
        r"\frac{d}{\mathrm{d}x}x",
        r"\frac{d}{dx}\left(x^3+5x^{}\right)",
        r"\frac{\partial^2}{\partial x^2}(f(x,y))",
        r"\frac{d^2}{dx^2}(f(x))",
    ] {
        let result = evaluate_expression(expression.to_string()).unwrap_or_else(|error| {
            panic!("Wolfram should evaluate {expression:?}: {error}");
        });
        assert!(
            !result.is_empty(),
            "Wolfram returned no LaTeX for {expression}"
        );
    }
}
