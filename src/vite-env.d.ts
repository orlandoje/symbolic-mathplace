/// <reference types="vite/client" />

import type { DetailedHTMLProps, HTMLAttributes } from "react";

interface MathFieldElement extends HTMLElement {
  value: string;
}

type MathFieldInputEvent = Event & {
  target: MathFieldElement;
};

declare module "react" {
  namespace JSX {
    interface IntrinsicElements {
      "math-field": DetailedHTMLProps<
        Omit<HTMLAttributes<MathFieldElement>, "onInput"> & {
          value?: string;
          onInput?: (event: MathFieldInputEvent) => void;
        },
        MathFieldElement
      >;
    }
  }
}