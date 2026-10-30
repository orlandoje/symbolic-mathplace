import { useRef, useState } from "react";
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
    <main className="mx-auto flex min-h-screen w-[min(100%_-_48px,920px)] flex-col justify-center py-[clamp(48px,10vh,104px)] pb-10 max-[600px]:w-[min(100%_-_28px,920px)] max-[600px]:justify-start max-[600px]:pt-9">
      <div className="mx-auto w-full max-w-[840px]">
        <header className="mb-8 flex items-center gap-4">
          <img
            src="/symbolic-mathplace-logo.png"
            alt=""
            className="size-12 rounded-[14px] object-cover shadow-[0_8px_24px_rgb(0_0_0_/_25%)]"
          />
          <div>
            <p className="m-0 mb-1 text-[0.8rem] font-bold tracking-[0.16em] text-[#8993ad]">
              SYMBOLIC CALCULATOR
            </p>
            <h1 className="m-0 font-bold text-[clamp(1.875rem,4vw,2.5rem)] tracking-[-0.03em] text-[#f8f9fc]">
              Symbolic Mathplace
            </h1>
          </div>
        </header>

        <section className="w-full overflow-hidden rounded-[20px] border border-[#303747] bg-[#1a1e28] shadow-[0_24px_70px_rgb(0_0_0_/_30%)]">
          <div className="flex items-center gap-[9px] px-[22px] pt-[18px] text-base font-[650] uppercase tracking-[0.04em] text-[#8d98b0]">
            <span
              className="size-[7px] rounded-full bg-[#8b7bff] shadow-[0_0_12px_#8b7bff]"
              aria-hidden="true"
            />
            <span>New calculation</span>
          </div>
          <div className="flex items-center gap-4 p-[14px_18px_18px] max-[600px]:items-stretch max-[600px]:flex-col">
            <math-field
              className="min-h-16 min-w-0 flex-1 border-0 bg-transparent p-[14px_12px] text-[clamp(1.75rem,4.5vw,2.5rem)] outline-0 focus-visible:rounded-md focus-visible:outline-2 focus-visible:outline-[#9a8dff] focus-visible:outline-offset-4"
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
            <div className="flex shrink-0 items-center gap-2 max-[600px]:w-full">
              <button
                type="button"
                onClick={evaluateExpression}
                disabled={isEvaluating}
                className="inline-flex min-h-11 items-center gap-2.5 whitespace-nowrap rounded-[11px] border border-[#8b7bff] bg-[#7466ed] px-4 text-lg font-bold text-white transition-[background,transform] duration-150 hover:bg-[#897bff] hover:not-disabled:-translate-y-px disabled:cursor-wait disabled:opacity-65 max-[600px]:w-full max-[600px]:justify-center">
                {isEvaluating ? "Evaluating..." : "Evaluate"}
                <span aria-hidden="true">→</span>
              </button>
            </div>
          </div>

          {(result || error) && (
            <div className="relative px-[22px] pb-[22px]">
              <div className="border-t border-[#303747]" />
              <span className="mt-4 inline-block text-[0.9rem] font-bold uppercase tracking-[0.12em] text-[#8993ad]">
                Result
              </span>
              {error ? (
                <p
                  role="alert"
                  className="m-0 mt-2.5 text-lg leading-normal text-[#ff9a9a]"
                >
                  {error}
                </p>
              ) : (
                <div aria-live="polite">
                  <math-field
                    id="result"
                    className="mt-[5px] block min-h-[58px] w-full bg-transparent pt-2.5 text-[clamp(1.75rem,4vw,2.25rem)]"
                    read-only>
                    {result}
                  </math-field>
                </div>
              )}
            </div>
          )}
        </section>
      </div>
      <p className="m-0 mt-4 text-center text-base text-[#68728a]">
        Press Evaluate to solve your expression
      </p>
    </main>
  );
}

export default App;
