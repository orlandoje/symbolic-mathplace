/// <reference types="vite/client" />

declare global {
  namespace JSX {
    interface IntrinsicElements {
      'math-field': React.DetailedHTMLProps<
        React.HTMLAttributes<HTMLElement> & {
          value?: string;
          onInput?: (evt: any) => void;
        },
        HTMLElement
      >;
    }
  }
}