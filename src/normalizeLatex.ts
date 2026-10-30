export type PreviousCalculation = {
  input: string;
  result: string;
};

export function normalizeLatex(value: string) {
  return value.replace(/={2,}/g, "=");
}

export function evaluationRequest(value: string) {
  return { expression: normalizeLatex(value) };
}

export function evaluateWithBackend(
  invokeFunction: <T>(
    command: string,
    args: { expression: string },
  ) => Promise<T>,
  value: string,
) {
  return invokeFunction<string>("evaluate_expression", evaluationRequest(value));
}

export function getPreviousResult(
  input: string,
  previousCalculation: PreviousCalculation | null,
) {
  return previousCalculation?.input === normalizeLatex(input)
    ? previousCalculation.result
    : "";
}
