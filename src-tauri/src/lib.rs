use std::process::Command;

fn wolfram_character_codes(value: &str) -> String {
    value
        .chars()
        .map(|character| (character as u32).to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn normalize_latex(value: &str) -> String {
    let mut normalized = String::with_capacity(value.len());
    let mut previous_was_equals = false;

    for character in value.chars() {
        if character == '=' {
            if previous_was_equals {
                continue;
            }
            previous_was_equals = true;
        } else {
            previous_was_equals = false;
        }
        normalized.push(character);
    }

    let normalized = normalized
        .replace("\\!", "")
        .replace("\\mathrm{d}", "d")
        .replace("{d}", "\\,d")
        .replace("^{}", "")
        .replace("_{}", "")
        .replace("\\,", "");

    let mut result = String::with_capacity(normalized.len());
    let characters: Vec<char> = normalized.chars().collect();
    for (index, character) in characters.iter().enumerate() {
        if *character == 'd'
            && characters
                .get(index + 1)
                .is_some_and(|next| next.is_ascii_alphabetic())
            && !result.ends_with('\\')
        {
            result.push_str("\\,");
        }
        result.push(*character);
    }

    result
}

fn derivative_code(expression: &str) -> Option<String> {
    fn extract_group(value: &str) -> Option<(&str, &str)> {
        let value = value.strip_prefix('{')?;
        let mut depth = 1;
        for (index, character) in value.char_indices() {
            match character {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some((&value[..index], &value[index + 1..]));
                    }
                }
                _ => {}
            }
        }
        None
    }

    let normalized_expression = expression
        .trim()
        .replace("\\mathrm{d}", "d")
        .replace("^{}", "")
        .replace("_{}", "")
        .replace("\\,", "");
    let expression = normalized_expression.trim().strip_prefix(r"\frac")?;
    let (numerator, remainder) = extract_group(expression)?;
    let (denominator, argument) = extract_group(remainder)?;
    let denominator = denominator.replace(r"\,", "").replace(' ', "");
    let argument = argument.trim().replace(r"\left", "").replace(r"\right", "");
    let argument = argument.trim();

    let numerator_order = numerator
        .strip_prefix(r"d^")
        .or_else(|| numerator.strip_prefix(r"\partial^"))
        .and_then(|value| value.parse::<u32>().ok())
        .or_else(|| (numerator == "d" || numerator == r"\partial").then_some(1))?;
    let (variable, variable_part) = if let Some(value) = denominator.strip_prefix('d') {
        (value.chars().next()?, &value[1..])
    } else if let Some(value) = denominator.strip_prefix(r"\partial") {
        (value.chars().next()?, &value[1..])
    } else {
        return None;
    };
    let denominator_order = variable_part
        .strip_prefix('^')
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(1);
    if numerator_order != denominator_order {
        return None;
    }
    let argument = argument
        .strip_prefix('(')
        .and_then(|value| value.strip_suffix(')'))
        .unwrap_or(argument)
        .trim();
    let argument_codes = wolfram_character_codes(argument);
    let derivative = if denominator_order == 1 {
        format!("D[ToExpression[FromCharacterCode[{{{argument_codes}}}], TeXForm], {variable}]")
    } else {
        format!(
            "D[ToExpression[FromCharacterCode[{{{argument_codes}}}], TeXForm], {{{variable}, {denominator_order}}}]"
        )
    };

    Some(derivative)
}

#[tauri::command]
fn evaluate_expression(expression: String) -> Result<String, String> {
    if expression.trim().is_empty() {
        return Err("Enter an expression before evaluating it.".to_string());
    }

    let wolfram_script =
        std::env::var_os("WOLFRAM_SCRIPT").unwrap_or_else(|| "wolframscript".into());
    let normalized = normalize_latex(&expression);
    let input = wolfram_character_codes(&normalized);
    let parse_code = derivative_code(&normalized)
        .unwrap_or_else(|| format!("ToExpression[FromCharacterCode[{{{input}}}], TeXForm]"));
    let code = format!(
        "parsed = Quiet[Check[{parse_code}, $Failed]]; \
         result = If[parsed === $Failed, $Failed, \
            If[! FreeQ[parsed, _Equal], Quiet[Check[Solve[parsed], $Failed]], parsed]]; \
         result = If[MatchQ[result, {{{{_Rule}}}}], First[First[result]], result]; \
         If[result === $Failed, \
            WriteString[\"stderr\", \"Wolfram could not parse or solve the TeX expression: \" <> input]; \
            Exit[1]]; \
         WriteString[\"stdout\", ToString[result, TeXForm]]; \
         Exit[0]"
    );

    let output = Command::new(wolfram_script)
        .args(["-code", &code])
        .output()
        .map_err(|error| {
            format!(
                "Could not start Wolfram Engine. Ensure wolframscript is installed and on PATH: {error}"
            )
        })?;

    if !output.status.success() {
        let details = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if details.is_empty() {
            "Wolfram Engine could not evaluate the expression.".to_string()
        } else {
            details
        });
    }

    let result = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if result.is_empty() {
        return Err("Wolfram Engine returned an empty result.".to_string());
    }

    Ok(result)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![evaluate_expression])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests;
