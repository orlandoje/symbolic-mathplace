//! The symbols the app knows: what is inserted and the `\name` that types it. Commands,
//! the side panel and typing are all made from this table.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SymbolGroup {
    Lowercase,
    Capital,
    Operator,
}

pub const SYMBOL_GROUPS: [SymbolGroup; 3] = [
    SymbolGroup::Lowercase,
    SymbolGroup::Capital,
    SymbolGroup::Operator,
];

pub struct Symbol {
    pub ch: char,
    /// `ch` as text, to be typed into the formula.
    pub text: &'static str,
    /// What typing it by name takes, backslash included.
    pub word: &'static str,
    pub group: SymbolGroup,
}

const fn symbol(ch: char, text: &'static str, word: &'static str, group: SymbolGroup) -> Symbol {
    Symbol {
        ch,
        text,
        word,
        group,
    }
}

pub static SYMBOLS: [Symbol; 43] = [
    symbol('α', "α", "\\alpha", SymbolGroup::Lowercase),
    symbol('β', "β", "\\beta", SymbolGroup::Lowercase),
    symbol('γ', "γ", "\\gamma", SymbolGroup::Lowercase),
    symbol('δ', "δ", "\\delta", SymbolGroup::Lowercase),
    symbol('ε', "ε", "\\epsilon", SymbolGroup::Lowercase),
    symbol('ζ', "ζ", "\\zeta", SymbolGroup::Lowercase),
    symbol('η', "η", "\\eta", SymbolGroup::Lowercase),
    symbol('θ', "θ", "\\theta", SymbolGroup::Lowercase),
    symbol('ι', "ι", "\\iota", SymbolGroup::Lowercase),
    symbol('κ', "κ", "\\kappa", SymbolGroup::Lowercase),
    symbol('λ', "λ", "\\lambda", SymbolGroup::Lowercase),
    symbol('μ', "μ", "\\mu", SymbolGroup::Lowercase),
    symbol('ν', "ν", "\\nu", SymbolGroup::Lowercase),
    symbol('ξ', "ξ", "\\xi", SymbolGroup::Lowercase),
    symbol('π', "π", "\\pi", SymbolGroup::Lowercase),
    symbol('ρ', "ρ", "\\rho", SymbolGroup::Lowercase),
    symbol('σ', "σ", "\\sigma", SymbolGroup::Lowercase),
    symbol('τ', "τ", "\\tau", SymbolGroup::Lowercase),
    symbol('υ', "υ", "\\upsilon", SymbolGroup::Lowercase),
    symbol('φ', "φ", "\\phi", SymbolGroup::Lowercase),
    symbol('χ', "χ", "\\chi", SymbolGroup::Lowercase),
    symbol('ψ', "ψ", "\\psi", SymbolGroup::Lowercase),
    symbol('ω', "ω", "\\omega", SymbolGroup::Lowercase),
    symbol('Γ', "Γ", "\\Gamma", SymbolGroup::Capital),
    symbol('Δ', "Δ", "\\Delta", SymbolGroup::Capital),
    symbol('Θ', "Θ", "\\Theta", SymbolGroup::Capital),
    symbol('Λ', "Λ", "\\Lambda", SymbolGroup::Capital),
    symbol('Ξ', "Ξ", "\\Xi", SymbolGroup::Capital),
    symbol('Π', "Π", "\\Pi", SymbolGroup::Capital),
    symbol('Σ', "Σ", "\\Sigma", SymbolGroup::Capital),
    symbol('Υ', "Υ", "\\Upsilon", SymbolGroup::Capital),
    symbol('Φ', "Φ", "\\Phi", SymbolGroup::Capital),
    symbol('Ψ', "Ψ", "\\Psi", SymbolGroup::Capital),
    symbol('Ω', "Ω", "\\Omega", SymbolGroup::Capital),
    symbol('≤', "≤", "\\le", SymbolGroup::Operator),
    symbol('≥', "≥", "\\ge", SymbolGroup::Operator),
    symbol('≠', "≠", "\\ne", SymbolGroup::Operator),
    symbol('±', "±", "\\pm", SymbolGroup::Operator),
    symbol('∂', "∂", "\\partial", SymbolGroup::Operator),
    symbol('→', "→", "\\to", SymbolGroup::Operator),
    symbol('∞', "∞", "\\inf", SymbolGroup::Operator),
    symbol('·', "·", "\\cdot", SymbolGroup::Operator),
    symbol('×', "×", "\\times", SymbolGroup::Operator),
];

/// Whether a symbol stands for a variable: a Latin or Greek letter other than π.
pub fn is_variable(c: char) -> bool {
    c.is_ascii_alphabetic() || (c != 'π' && matches!(c, 'α'..='ω' | 'Α'..='Ω'))
}

/// Operators that join two sides, spaced apart and ending a fraction's numerator.
pub fn is_binary_operator(c: char) -> bool {
    matches!(
        c,
        '+' | '-' | '=' | '<' | '>' | '*' | '·' | '×' | '≤' | '≥' | '≠' | '±' | '→'
    )
}
