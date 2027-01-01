import type { ChangeSpec, EditorState } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { syntaxTree } from "@codemirror/language";

/** Leading spaces, then a bullet or a number, then a space or the end. */
const LIST_ITEM = /^( *)([-*+]|\d{1,9}[.)])( +|$)/;

interface ListLine {
  /** Where the line starts in the document. */
  from: number;
  /** Columns before the marker. */
  indent: number;
  /** The column where the text of the item starts. */
  content: number;
}

/** The list item that starts on this line, or null. The syntax tree has the
 * last word, so that a "- " inside a code block is no list item. */
function listLineAt(state: EditorState, lineNumber: number): ListLine | null {
  const line = state.doc.line(lineNumber);
  const match = LIST_ITEM.exec(line.text);
  if (!match) return null;
  const indent = match[1].length;
  const node = syntaxTree(state).resolveInner(line.from + indent, 1);
  if (node.name !== "ListMark") return null;
  return { from: line.from, indent, content: match[0].length };
}

/** The numbers of the lines that the selection touches, once each. */
function selectedLines(state: EditorState): number[] {
  const numbers = new Set<number>();
  for (const range of state.selection.ranges) {
    const last = state.doc.lineAt(range.to).number;
    for (let n = state.doc.lineAt(range.from).number; n <= last; n++) numbers.add(n);
  }
  return [...numbers];
}

/** The list items above this line, nearest first, up to the end of the
 * list: a line of text at the left margin that is no list item. */
function* itemsAbove(state: EditorState, lineNumber: number): Generator<ListLine> {
  for (let n = lineNumber - 1; n >= 1; n--) {
    const item = listLineAt(state, n);
    if (item) yield item;
    else if (/^\S/.test(state.doc.line(n).text)) return;
  }
}

/** The indent that makes the item a child of the item above it, if there is
 * one on the same level. */
function deeperIndent(state: EditorState, lineNumber: number, item: ListLine): number | null {
  for (const above of itemsAbove(state, lineNumber)) {
    if (above.indent === item.indent) return above.content;
    if (above.indent < item.indent) return null;
  }
  return null;
}

/** The indent of the parent item, or the left margin without one. */
function shallowerIndent(state: EditorState, lineNumber: number, item: ListLine): number | null {
  if (item.indent === 0) return null;
  for (const above of itemsAbove(state, lineNumber)) {
    if (above.indent < item.indent) return above.indent;
  }
  return 0;
}

type NewIndent = typeof deeperIndent;

/** Moves each selected list item to the indent that `newIndent` picks.
 * Returns false, and changes nothing, if no item moves. */
function reindent(view: EditorView, newIndent: NewIndent, userEvent: string): boolean {
  const { state } = view;
  const changes: ChangeSpec[] = [];
  for (const lineNumber of selectedLines(state)) {
    const item = listLineAt(state, lineNumber);
    const indent = item && newIndent(state, lineNumber, item);
    if (item && indent !== null && indent !== item.indent) {
      changes.push({ from: item.from, to: item.from + item.indent, insert: " ".repeat(indent) });
    }
  }
  if (!changes.length) return false;
  view.dispatch(state.update({ changes, userEvent, scrollIntoView: true }));
  return true;
}

/** Whether the selection touches a list item, where Tab belongs to the
 * list even when the item cannot move. */
export function touchesListItem(state: EditorState): boolean {
  return selectedLines(state).some((n) => listLineAt(state, n) !== null);
}

/** Tab: nests the selected list items under the item above them. */
export const indentListItem = (view: EditorView) => reindent(view, deeperIndent, "input.indent");

/** Shift+Tab: moves the selected list items one level out. */
export const outdentListItem = (view: EditorView) =>
  reindent(view, shallowerIndent, "delete.dedent");
