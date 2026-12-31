//! The Wolfram program that wraps an expression and encodes its result.

use super::{LIMIT, MARKER};

/// The vector and matrix operations the expression may call.
const VECTORS: &str = include_str!("vectors.wl");

/// The program around an expression. Strings travel as code points because
/// `wolframscript` garbles other than ASCII output.
pub(super) fn program(expression: &str) -> String {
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
enc[OverscriptBox[a_, "\[RightVector]", ___]] := {"vec", enc[a]};
enc[TemplateBox[{a_}, "Abs", ___]] := {"abs", enc[a]};
enc[_] := Throw["failed", "enc"];
box[x_] := ToBoxes[Which[MatrixQ[x], MatrixForm[x], VectorQ[x] && x =!= {}, mpList[x], True, x],
  TraditionalForm];
list[items_] := RowBox[{"{", RowBox[Riffle[items, ","]], "}"}];
box[mpEither[a_, b_]] := list[{box[a], box[b]}];
solution[rules_] := Module[{equations = box /@ (rules /. Rule -> Equal)},
  If[Length[equations] == 1, First[equations], list[equations]]];
answer := Module[{value, boxes},
  value = EXPRESSION;
  Which[
    Head[value] === Equal, value = Solve[value],
    MatchQ[Head[value], Less | Greater | LessEqual | GreaterEqual | Unequal], value = Reduce[value],
    (* The two readings of a ± relation. *)
    Head[value] === Or,
      value = If[AllTrue[List @@ value, Head[#] === Equal &], Solve[value], Reduce[value]]];
  boxes = Which[
    MatchQ[value, {{__Rule} ..}],
      If[Length[value] == 1, solution[First[value]], list[solution /@ value]],
    True, box[value]];
  {Catch[enc[boxes], "enc"], ToCharacterCode[ToString[mpReadable[value], InputForm]]}];
result = TimeConstrained[Catch[answer, "mp"], LIMIT, "timeout"];
WriteString["stdout", "\nMARKER" <> ExportString[result, "RawJSON", "Compact" -> True] <> "\n"];
"#;
    let template = TEMPLATE
        .replace("LIMIT", &LIMIT.to_string())
        .replace("MARKER", MARKER);
    // Last, so that nothing in the expression is replaced.
    format!("{VECTORS}{}", template.replace("EXPRESSION", expression))
}
