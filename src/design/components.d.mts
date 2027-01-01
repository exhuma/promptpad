// Types for the parts of components.mjs that promptpad uses. Written by
// hand: the design system ships no types.

export type EdgeLevel = "rest" | "mode" | "problem" | "action";

export interface Edge {
  readonly level: EdgeLevel;
  set(level: EdgeLevel): void;
  calm(): void;
  destroy(): void;
}

export interface Dialog {
  open(from?: Element | null): void;
  close(value?: string): void;
}

export interface BackdropOptions {
  style?: string;
  seed: string;
}

export function moveMark(mark: HTMLElement, target: HTMLElement, animate?: boolean): void;
export function createEdge(host: HTMLElement, options: BackdropOptions): Edge;
export function createDialog(dialog: HTMLDialogElement, options: BackdropOptions): Dialog;
