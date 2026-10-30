import { useRef, useState } from "react";
import "./App.css";
import "mathlive";
import { invoke } from "@tauri-apps/api/core";
import {
  evaluateWithBackend,
  getPreviousResult,
  normalizeLatex,
  type PreviousCalculation,
} from "./normalizeLatex";

function App() {
  const [value, setValue] = useState("$$ \\int x\\,\\mathrm{d}x $$");
  const [result, setResult] = useState("");
  const [error, setError] = useState("");
  const [isEvaluating, setIsEvaluating] = useState(false);
  const previousCalculation = useRef<PreviousCalculation | null>(null);

  async function evaluateExpression() {
    setIsEvaluating(true);
    setError("");

    try {
      const latex = await evaluateWithBackend(invoke, value);
      setResult(latex);
      previousCalculation.current = {
        input: normalizeLatex(value),
        result: latex,
      };
    } catch (evaluationError) {
      setError(String(evaluationError));
      setResult("");
    } finally {
      setIsEvaluating(false);
    }
  }

  return (
    <main className="flex flex-col items-center justify-center min-h-screen p-4 w-full h-full">
      <math-field
        className="text-4xl"
        onFocus={() => {
          setResult("");
          setError("");
        }}
        onBlur={() => {
          setResult(getPreviousResult(value, previousCalculation.current));
        }}
        onInput={(evt: any) => setValue(normalizeLatex(evt.target.value))}>
        {value}
      </math-field>

      <button
        type="button"
        onClick={evaluateExpression}
        disabled={isEvaluating}
        className="border-2 px-4 py-2">
        {isEvaluating ? "Evaluating..." : "Evaluate"}
      </button>

      <label htmlFor="result">
        <strong>Output:</strong>
      </label>
      <math-field
        id="result"
        className="text-4xl text-wrap w1/2 overflow-hidden"
        read-only>
        {result}
      </math-field>
      {error && <p role="alert">{error}</p>}
    </main>
  );
}

export default App;
