<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import { EditorView } from "@codemirror/view";
import { createEditorState, editorExtensions, replaceText } from "../markdownEditor";

/**
 * A text field for Markdown: it always shows and edits the raw text,
 * styled while you type. There is no preview that could move the cursor
 * or change the height.
 */
const props = defineProps<{
  modelValue: string;
  /** The accessible name of the text. */
  label: string;
  /** The id of an element that explains the keys, if there is one. */
  describedBy?: string;
  placeholder?: string;
}>();

const emit = defineEmits<{
  "update:modelValue": [text: string];
  /** The text lost the focus, maybe only because the window did. */
  blur: [];
}>();

const hostRef = ref<HTMLElement | null>(null);
let view: EditorView | undefined;

function newState(text: string) {
  return createEditorState(text, [
    ...editorExtensions(props),
    EditorView.updateListener.of((update) => {
      const text = update.state.doc.toString();
      if (update.docChanged && text !== props.modelValue) emit("update:modelValue", text);
    }),
    EditorView.domEventHandlers({ blur: () => emit("blur") }),
  ]);
}

watch(
  () => props.modelValue,
  (text) => {
    if (!view || text === view.state.doc.toString()) return;
    // An emptied text, as after quick capture saved it, starts a new undo
    // history: Ctrl+Z must not bring the saved text back.
    if (text === "") view.setState(newState(text));
    else replaceText(view, text);
  },
);

onMounted(() => {
  view = new EditorView({ state: newState(props.modelValue), parent: hostRef.value! });
});
onBeforeUnmount(() => view?.destroy());

/** Puts the cursor at the end of the text. */
function focusAtEnd() {
  if (!view) return;
  view.focus();
  const end = view.state.doc.length;
  view.dispatch({ selection: { anchor: end }, scrollIntoView: true });
}

/** Whether the text has the focus in this document, also while the
 * window itself does not. */
function hasFocus(): boolean {
  return Boolean(view) && document.activeElement === view!.contentDOM;
}

defineExpose({ focus: () => view?.focus(), focusAtEnd, hasFocus });
</script>

<template>
  <div ref="hostRef" class="markdown-editor" />
</template>
