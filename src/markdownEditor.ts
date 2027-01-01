/**
 * The CodeMirror setup of the prompt editor: Markdown source, styled while
 * you type. The text is never rendered or rewritten, so what is stored and
 * copied is exactly what the user typed.
 */
import { EditorState, RangeSetBuilder, Transaction, type Extension } from "@codemirror/state";
import {
  Decoration,
  EditorView,
  ViewPlugin,
  keymap,
  placeholder,
  type DecorationSet,
  type ViewUpdate,
} from "@codemirror/view";
import {
  history,
  historyKeymap,
  insertNewline,
  redo,
  standardKeymap,
  undo,
} from "@codemirror/commands";
import { HighlightStyle, syntaxHighlighting, syntaxTree } from "@codemirror/language";
import {
  deleteMarkupBackward,
  insertNewlineContinueMarkupCommand,
  markdownLanguage,
} from "@codemirror/lang-markdown";
import { tags } from "@lezer/highlight";
import { touchesListItem, indentListItem, outdentListItem } from "./markdownLists";

export interface EditorOptions {
  /** The accessible name of the text. */
  label: string;
  /** The id of an element that explains the keys, if there is one. */
  describedBy?: string;
  placeholder?: string;
}

// Enter on an empty item always ends the list, also the second item.
const continueList = insertNewlineContinueMarkupCommand({ nonTightLists: false });

// Only the platform's plain editing keys. Everything else (Escape,
// Ctrl+Enter, Alt+arrows, Ctrl+N, ...) goes on to the app.
const keys = keymap.of([
  { key: "Enter", run: (view) => continueList(view) || insertNewline(view), shift: insertNewline },
  { key: "Backspace", run: deleteMarkupBackward },
  ...standardKeymap.filter((binding) => binding.key !== "Enter"),
  // Takes Ctrl+Z also with nothing to undo, so the browser never does.
  ...historyKeymap,
]);

/** Tab and Shift+Tab indent list items, and nothing else. In a list the
 * key stays in the text even when the item cannot move, so that the focus
 * never jumps away mid-list; outside a list it goes on to the app, which
 * moves the focus. Not a keymap entry, since WebKitGTK calls Shift+Tab
 * "Unidentified"; the key code is right. */
const listTab = EditorView.domEventHandlers({
  keydown(event, view) {
    const isTab = event.code === "Tab" && !event.ctrlKey && !event.altKey && !event.metaKey;
    if (!isTab || event.isComposing || !touchesListItem(view.state)) return false;
    event.preventDefault();
    if (event.shiftKey) outdentListItem(view);
    else indentListItem(view);
    return true;
  },
});

const highlight = HighlightStyle.define([
  { tag: tags.heading1, fontSize: "1.4em", fontWeight: "600" },
  { tag: tags.heading2, fontSize: "1.25em", fontWeight: "600" },
  { tag: tags.heading3, fontSize: "1.1em", fontWeight: "600" },
  { tag: [tags.heading4, tags.heading5, tags.heading6], fontWeight: "600" },
  { tag: tags.strong, fontWeight: "600" },
  { tag: tags.emphasis, fontStyle: "italic" },
  { tag: tags.strikethrough, textDecoration: "line-through" },
  { tag: tags.link, color: "var(--accent)" },
  { tag: tags.url, color: "var(--ink-muted)", textDecoration: "underline" },
  { tag: tags.quote, color: "var(--ink-muted)" },
  // The markup itself: #, **, `, >, [ ]( ) and the like. Dimmed, but
  // still well readable.
  { tag: [tags.processingInstruction, tags.labelName, tags.contentSeparator], color: "var(--ink-muted)" },
]);

const codeBlockLine = Decoration.line({ class: "cm-md-code-block" });
const quoteLine = Decoration.line({ class: "cm-md-quote" });
const inlineCode = Decoration.mark({ class: "cm-md-inline-code" });
const listMark = Decoration.mark({ class: "cm-md-list-mark" });

/** What the highlighter cannot do: backgrounds of whole lines, and list
 * markers that look different from the other markup. */
function blockDecorations(view: EditorView): DecorationSet {
  const builder = new RangeSetBuilder<Decoration>();
  const { doc } = view.state;
  for (const { from, to } of view.visibleRanges) {
    syntaxTree(view.state).iterate({
      from,
      to,
      enter(node) {
        if (node.name === "InlineCode") builder.add(node.from, node.to, inlineCode);
        else if (node.name === "ListMark" || node.name === "TaskMarker") {
          builder.add(node.from, node.to, listMark);
        }
        const line = { FencedCode: codeBlockLine, Blockquote: quoteLine }[node.name];
        if (!line) return;
        // Line decorations must come in order, before the marks inside.
        const last = doc.lineAt(node.to).number;
        for (let n = doc.lineAt(node.from).number; n <= last; n++) {
          const start = doc.line(n).from;
          builder.add(start, start, line);
        }
        // A code block holds no more markup; a quote may.
        return node.name !== "FencedCode";
      },
    });
  }
  return builder.finish();
}

const decorations = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = blockDecorations(view);
    }
    update(update: ViewUpdate) {
      const treeChanged = syntaxTree(update.state) !== syntaxTree(update.startState);
      if (update.docChanged || update.viewportChanged || treeChanged) {
        this.decorations = blockDecorations(update.view);
      }
    }
  },
  { decorations: (plugin) => plugin.decorations },
);

/** The look of the old text field, from the design tokens, so that both
 * themes work. */
const theme = EditorView.theme({
  "&": { color: "var(--ink)", background: "transparent" },
  "&.cm-focused": { outline: "none" },
  ".cm-scroller": { font: "400 14px/21px var(--font-mono)", overflow: "auto" },
  ".cm-content": { padding: "0", caretColor: "var(--ink)" },
  ".cm-line": { padding: "0" },
  ".cm-placeholder": { color: "var(--ink-muted)" },
  ".cm-md-code-block": { background: "var(--surface-300)" },
  ".cm-md-quote": { borderLeft: "3px solid var(--line-strong)", paddingLeft: "var(--space-2)" },
  ".cm-md-inline-code": { background: "var(--surface-300)", borderRadius: "var(--radius-sm)" },
  // Over the dimmed colour of the markup, whichever span is inside.
  ".cm-md-list-mark, .cm-md-list-mark *": { color: "var(--accent)" },
});

export function editorExtensions(options: EditorOptions): Extension[] {
  const attributes: Record<string, string> = {
    "aria-label": options.label,
    "aria-multiline": "true",
    // CodeMirror turns spell checking off; a text field has it on.
    spellcheck: "true",
  };
  if (options.describedBy) attributes["aria-describedby"] = options.describedBy;
  return [
    listTab,
    keys,
    history(),
    markdownLanguage,
    syntaxHighlighting(highlight),
    decorations,
    theme,
    EditorView.lineWrapping,
    EditorView.contentAttributes.of(attributes),
    options.placeholder ? placeholder(options.placeholder) : [],
  ];
}

export function createEditorState(text: string, extensions: Extension[]): EditorState {
  return EditorState.create({ doc: text, extensions });
}

/**
 * Shows a text that changed elsewhere (a reload, a change on disk). Only
 * the part that differs is replaced, so the cursor stays where it was, and
 * the change is no step of the editor's undo history.
 */
export function replaceText(view: EditorView, text: string) {
  const old = view.state.doc.toString();
  let start = 0;
  while (start < old.length && start < text.length && old[start] === text[start]) start++;
  let end = 0;
  const rest = Math.min(old.length, text.length) - start;
  while (end < rest && old[old.length - 1 - end] === text[text.length - 1 - end]) end++;
  view.dispatch({
    changes: { from: start, to: old.length - end, insert: text.slice(start, text.length - end) },
    annotations: Transaction.addToHistory.of(false),
  });
}

/** Undoes or redoes typing in the editor that has the focus, as Ctrl+Z
 * does there. Returns false if no editor has the focus. */
export function stepFocusedEditor(direction: "undo" | "redo"): boolean {
  const element = document.activeElement?.closest<HTMLElement>(".cm-editor");
  const view = element && EditorView.findFromDOM(element);
  if (!view) return false;
  (direction === "undo" ? undo : redo)(view);
  return true;
}
