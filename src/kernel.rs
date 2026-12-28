//! Runs an expression in Wolfram Engine and reads the answer back as a formula.

use std::{
    io::Read,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde_json::Value;

use crate::i18n::Msg;
use crate::model::{Node, Row, closing};

#[derive(Debug, PartialEq)]
pub enum Answer {
    Formula(Row),
    /// An answer whose notation cannot be drawn yet, as Wolfram text.
    Text(String),
}

/// Seconds the engine may spend on one expression.
const LIMIT: u64 = 30;
/// What the whole process may take, including starting the engine.
const DEADLINE: Duration = Duration::from_secs(LIMIT + 30);
const MARKER: &str = "mp:";

/// The program around an expression. Strings travel as code points because
/// `wolframscript` garbles other than ASCII output.
fn program(expression: &str) -> String {
    const TEMPLATE: &str = r#"
enc[s_String] := ToCharacterCode[s];
enc[(FormBox | TagBox | StyleBox | InterpretationBox)[b_, ___]] := enc[b];
enc[RowBox[l_List]] := {"row", enc /@ l};
enc[FractionBox[a_, b_, ___]] := {"frac", enc[a], enc[b]};
enc[SuperscriptBox[a_, b_, ___]] := {"sup", enc[a], enc[b]};
enc[SubscriptBox[a_, b_, ___]] := {"sub", enc[a], enc[b]};
enc[SubsuperscriptBox[a_, b_, c_, ___]] := {"subsup", enc[a], enc[b], enc[c]};
enc[SqrtBox[a_, ___]] := {"sqrt", enc[a]};
enc[GridBox[rows_List, ___]] := {"grid", Map[enc, rows, {2}]};
enc[_] := Throw["failed", "enc"];
box[x_] := ToBoxes[If[MatrixQ[x], MatrixForm[x], x], TraditionalForm];
list[items_] := RowBox[{"{", RowBox[Riffle[items, ","]], "}"}];
solution[rules_] := Module[{equations = box /@ (rules /. Rule -> Equal)},
  If[Length[equations] == 1, First[equations], list[equations]]];
answer := Module[{value, boxes},
  value = EXPRESSION;
  Which[
    Head[value] === Equal, value = Solve[value],
    MatchQ[Head[value], Less | Greater], value = Reduce[value]];
  boxes = Which[
    MatchQ[value, {{__Rule} ..}],
      If[Length[value] == 1, solution[First[value]], list[solution /@ value]],
    True, box[value]];
  {Catch[enc[boxes], "enc"], ToString[value, InputForm, CharacterEncoding -> "PrintableASCII"]}];
result = TimeConstrained[answer, LIMIT, "timeout"];
WriteString["stdout", "\nMARKER" <> ExportString[result, "RawJSON", "Compact" -> True] <> "\n"];
"#;
    TEMPLATE
        .replace("LIMIT", &LIMIT.to_string())
        .replace("MARKER", MARKER)
        // Last, so that nothing in the expression is replaced.
        .replace("EXPRESSION", expression)
}

pub fn evaluate(expression: &str) -> Result<Answer, Msg> {
    let executable = std::env::var_os("WOLFRAM_SCRIPT").unwrap_or_else(|| "wolframscript".into());
    let mut command = Command::new(executable);
    command
        .args(["-code", &program(expression)])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // no console

    let mut child = command
        .spawn()
        .map_err(|error| Msg::CouldNotStartEngine(error.to_string()))?;
    // Read while waiting, so a long answer cannot fill a pipe and stall.
    let output = drain(child.stdout.take().ok_or(Msg::EngineNoOutput)?);
    let errors = drain(child.stderr.take().ok_or(Msg::EngineNoOutput)?);

    let start = Instant::now();
    while child
        .try_wait()
        .map_err(|e| Msg::Raw(e.to_string()))?
        .is_none()
    {
        if start.elapsed() > DEADLINE {
            // Failing to kill means it has just exited.
            let _ = child.kill();
            let _ = child.wait();
            return Err(Msg::EngineTookTooLong);
        }
        thread::sleep(Duration::from_millis(20));
    }
    let text = |reader: thread::JoinHandle<std::io::Result<Vec<u8>>>| {
        let bytes = reader
            .join()
            .map_err(|_| Msg::EngineReadFailed)?
            .map_err(|error| Msg::Raw(error.to_string()))?;
        Ok::<_, Msg>(String::from_utf8_lossy(&bytes).into_owned())
    };
    let mut output = text(output)?;
    // What went wrong may only be on stderr; the answer is looked for first.
    output.push('\n');
    output.push_str(&text(errors)?);
    read(&output)
}

fn drain(mut pipe: impl Read + Send + 'static) -> thread::JoinHandle<std::io::Result<Vec<u8>>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes).map(|_| bytes)
    })
}

/// A number without the precision mark Wolfram puts on machine reals.
fn unmarked(text: &str) -> String {
    match text.split_once('`') {
        Some((digits, rest)) if digits.starts_with(|c: char| c.is_ascii_digit()) => {
            let rest =
                rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '`');
            format!("{digits}{rest}")
        }
        _ => text.to_string(),
    }
}

fn read(output: &str) -> Result<Answer, Msg> {
    let Some(json) = output.lines().find_map(|line| line.strip_prefix(MARKER)) else {
        let message = output.lines().map(str::trim).find(|line| !line.is_empty());
        return Err(message.map_or(Msg::EngineNoAnswer, |line| Msg::Raw(line.to_string())));
    };
    let value: Value = serde_json::from_str(json).map_err(|error| Msg::Raw(error.to_string()))?;
    if value == "timeout" {
        return Err(Msg::NoAnswerAfter(LIMIT));
    }
    let text = value[1].as_str().ok_or(Msg::UnreadableAnswer)?;
    Ok(match formula(&value[0]) {
        Some(row) => Answer::Formula(row),
        None => Answer::Text(text.to_string()),
    })
}

/// The text of a box that is a plain string.
fn string(value: &Value) -> Option<String> {
    value
        .as_array()?
        .iter()
        .map(|code| char::from_u32(code.as_u64()?.try_into().ok()?))
        .collect()
}

/// How a character from Wolfram is drawn; `Some(None)` is one that is not.
fn symbol(c: char) -> Option<Option<char>> {
    const FORMAL: [(u32, char); 7] = [
        (63516, 'C'),
        (63517, 'D'),
        (63518, 'E'),
        (63522, 'I'),
        (63524, 'K'),
        (63527, 'N'),
        (63528, 'O'),
    ];
    if let Some(&(_, letter)) = FORMAL.iter().find(|(code, _)| *code == c as u32) {
        return Some(Some(letter));
    }
    Some(match c as u32 {
        // Exponential e, imaginary i, differential d.
        63309 => Some('e'),
        63310 => Some('i'),
        63308 => Some('d'),
        62754 => Some('→'),
        62513 | 63449 => Some('='),
        // Spaces and invisible operators.
        32 | 0x2060..=0x2064 | 63341 => None,
        // Other private characters have no glyph in the math font.
        0xE000..=0xF8FF => return None,
        _ => Some(c),
    })
}

fn formula(value: &Value) -> Option<Row> {
    let items = value.as_array()?;
    let Some(kind) = items.first().and_then(Value::as_str) else {
        let text = string(value)?;
        let text = text
            .strip_prefix('"')
            .and_then(|t| t.strip_suffix('"'))
            .unwrap_or(&text);
        let text = unmarked(text);
        // Wolfram's `*^` is scientific notation.
        if let Some((digits, power)) = text.split_once("*^") {
            let syms = |t: &str| t.chars().map(Node::Sym).collect::<Row>();
            let mut row = syms(digits.trim_end_matches('.'));
            row.extend(syms("×10"));
            row.push(Node::Sup { exp: syms(power) });
            return Some(row);
        }
        let symbols: Option<Vec<_>> = text.chars().map(symbol).collect();
        return Some(symbols?.into_iter().flatten().map(Node::Sym).collect());
    };
    let part = |i: usize| formula(items.get(i)?);
    Some(match kind {
        "row" => row(items.get(1)?.as_array()?)?,
        "frac" => vec![Node::Frac {
            num: part(1)?,
            den: part(2)?,
        }],
        "sqrt" => vec![Node::Sqrt { body: part(1)? }],
        "sup" => {
            let mut base = part(1)?;
            base.push(Node::Sup { exp: part(2)? });
            base
        }
        "sub" => {
            let mut base = part(1)?;
            base.push(Node::Sub { sub: part(2)? });
            base
        }
        "subsup" => {
            let mut base = part(1)?;
            base.push(Node::Sub { sub: part(2)? });
            base.push(Node::Sup { exp: part(3)? });
            base
        }
        "grid" => {
            let rows = items.get(1)?.as_array()?;
            let cols = rows.first()?.as_array()?.len();
            let cells: Option<Vec<Row>> = rows
                .iter()
                .map(|row| {
                    let row = row.as_array().filter(|cells| cells.len() == cols)?;
                    row.iter().map(formula).collect::<Option<Vec<_>>>()
                })
                .collect::<Option<Vec<_>>>()
                .map(|rows| rows.into_iter().flatten().collect());
            vec![Node::Matrix {
                cols,
                cells: cells.filter(|cells| cols > 0 && !cells.is_empty())?,
            }]
        }
        _ => return None,
    })
}

/// A sequence of boxes, pairing brackets into fences.
fn row(items: &[Value]) -> Option<Row> {
    // The fences still open, and the row each one is inside.
    let mut open: Vec<(char, Row)> = Vec::new();
    let mut current = Row::new();
    for (i, item) in items.iter().enumerate() {
        // An integral takes the rest of its row as its body.
        if let Some((lower, upper)) = integral_sign(item) {
            current.push(Node::Integral {
                lower,
                upper,
                body: row(&items[i + 1..])?,
            });
            break;
        }
        match string(item).as_deref() {
            Some(bracket @ ("(" | "[" | "{")) => {
                let bracket = bracket.chars().next()?;
                open.push((bracket, std::mem::take(&mut current)));
            }
            Some(bracket @ (")" | "]" | "}"))
                if open
                    .last()
                    .is_some_and(|(o, _)| bracket.starts_with(closing(*o))) =>
            {
                let (bracket, outer) = open.pop()?;
                let body = std::mem::replace(&mut current, outer);
                // Wolfram draws a matrix's own brackets around it; the matrix draws its own.
                if bracket == '(' && matches!(body[..], [Node::Matrix { .. }]) {
                    current.extend(body);
                } else {
                    current.push(Node::Fence {
                        open: bracket,
                        body,
                    });
                }
            }
            _ => current.extend(formula(item)?),
        }
    }
    // Brackets that never closed stay ordinary symbols.
    while let Some((bracket, mut outer)) = open.pop() {
        outer.push(Node::Sym(bracket));
        outer.append(&mut current);
        current = outer;
    }
    Some(current)
}

/// The limits of an integral sign, if that is what this box is.
fn integral_sign(value: &Value) -> Option<(Row, Row)> {
    let is_sign = |v: &Value| string(v).as_deref() == Some("∫");
    if is_sign(value) {
        return Some((Row::new(), Row::new()));
    }
    let items = value.as_array()?;
    if items.first()?.as_str()? != "subsup" || !is_sign(items.get(1)?) {
        return None;
    }
    Some((formula(items.get(2)?)?, formula(items.get(3)?)?))
}

#[cfg(test)]
mod tests;
