import { describe, expect, it } from "vitest";
import {
  evaluateWithBackend,
  getPreviousResult,
  normalizeLatex,
  type PreviousCalculation,
} from "./normalizeLatex";

describe("normalizeLatex", () => {
  it("converts double equals to a single equals", () => {
    expect(normalizeLatex("55==\\frac{x}{2}")).toBe("55=\\frac{x}{2}");
  });

  it("leaves a single equality unchanged", () => {
    expect(normalizeLatex("\\frac{x}{2}=2")).toBe("\\frac{x}{2}=2");
  });

  it("normalizes every repeated equals sequence", () => {
    expect(normalizeLatex("x===4==2")).toBe("x=4=2");
  });

  it("preserves integral LaTeX", () => {
    const integral = "\\int_0^{\\infty}x{d}x";

    expect(normalizeLatex(integral)).toBe(integral);
  });

  it("normalizes a finite integral without differential spacing", () => {
    expect(normalizeLatex("\\int_0^4xdx")).toBe("\\int_0^4xdx");
  });

  it("normalizes MathLive differential notation", () => {
    expect(normalizeLatex("\\int_2^4x\\,\\mathrm{d}x")).toBe(
      "\\int_2^4x\\,\\mathrm{d}x",
    );
  });

  it("preserves integral bounds and infinity", () => {
    const integral = normalizeLatex("\\int_0^{\\infty}x{d}x");

    expect(integral).toContain("\\int_0^{\\infty}");
    expect(integral).toContain("x{d}x");
    expect(integral).toContain("x");
  });

  it("preserves derivative notation for the backend", () => {
    expect(
      normalizeLatex("\\frac{d}{dx}\\left(x^3 + 5x^2\\right)"),
    ).toBe("\\frac{d}{dx}\\left(x^3 + 5x^2\\right)");
    expect(
      normalizeLatex("\\frac{\\partial^2}{\\partial x^2}(f(x,y))"),
    ).toBe("\\frac{\\partial^2}{\\partial x^2}(f(x,y))");
    expect(normalizeLatex("\\frac{d^2}{dx^2}(f(x))")).toBe(
      "\\frac{d^2}{dx^2}(f(x))",
    );
  });

  it("evaluates every representative equation through the backend contract", async () => {
    const equations = [
      "55==\\frac{x}{2}",
      "55=\\frac{x}{2}",
      "\\frac{x}{2}=2",
      "x^2=9",
      "\\int_2^4 x\\,\\mathrm{d}x",
      "\\int_2^5\\left(x+2\\right)\\mathrm{d}x",
      "\\int_2^5ada",
      "\\frac{d}{dx}\\left(x^3+5x^2\\right)",
      "\\frac{d}{\\mathrm{d}x}\\left(5x+2\\right)",
      "\\frac{d}{\\mathrm{d}x}x",
      "\\frac{d}{dx}\\left(x^3+5x^{}\\right)",
      "\\frac{\\partial^2}{\\partial x^2}(f(x,y))",
      "\\frac{d^2}{dx^2}(f(x))",
    ];

    for (const equation of equations) {
      const invoke = async <T>(
        command: string,
        args: { expression: string },
      ) => {
        expect(command).toBe("evaluate_expression");
        expect(args.expression).toBe(equation.replace(/={2,}/g, "="));
        return "mock result" as T;
      };

      await expect(evaluateWithBackend(invoke, equation)).resolves.toBe(
        "mock result",
      );
    }
  });

  it("restores the previous result for the same normalized input", () => {
    const previousCalculation: PreviousCalculation = {
      input: "55=\\frac{x}{2}",
      result: "x=110",
    };

    expect(getPreviousResult("55==\\frac{x}{2}", previousCalculation)).toBe(
      "x=110",
    );
  });

  it("does not restore a previous result for a changed input", () => {
    const previousCalculation: PreviousCalculation = {
      input: "55=\\frac{x}{2}",
      result: "x=110",
    };

    expect(getPreviousResult("\\frac{x}{2}=2", previousCalculation)).toBe("");
  });
});
