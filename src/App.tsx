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
    <main className="app-shell">
      <header className="app-header">
        <img
          src="/symbolic-mathplace-logo.png"
          alt=""
          className="app-logo"
        />
        <div>
          <p className="eyebrow">SYMBOLIC CALCULATOR</p>
          <h1>Symbolic Mathplace</h1>
        </div>
      </header>

      <section className={`calculator-card${result || error ? " has-output" : ""}`}>
        <div className="prompt-header">
          <span className="prompt-dot" aria-hidden="true" />
          <span>New calculation</span>
        </div>
        <div className="prompt-row">
          <math-field
            className="prompt-field"
            aria-label="Math expression"
            onFocus={() => {
              setResult("");
              setError("");
            }}
            onBlur={() => {
              setResult(getPreviousResult(value, previousCalculation.current));
            }}
            onInput={(evt) => setValue(normalizeLatex(evt.target.value))}>
            {value}
          </math-field>
          <button
            type="button"
            onClick={evaluateExpression}
            disabled={isEvaluating}
            className="evaluate-button">
            {isEvaluating ? "Evaluating..." : "Evaluate"}
            <span aria-hidden="true">→</span>
          </button>
        </div>

        {(result || error) && (
          <div className="result-section">
            <div className="result-divider" />
            <span className="result-label">Result</span>
            {error ? (
              <p role="alert" className="error-message">{error}</p>
            ) : (
              <div aria-live="polite">
                <math-field id="result" className="result-field" read-only>
                  {result}
                </math-field>
              </div>
            )}
          </div>
        )}
      </section>
      <p className="hint">Press Evaluate to solve your expression</p>
    </main>
  );
}

export default App;
