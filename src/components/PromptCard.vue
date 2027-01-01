<script setup lang="ts">
import { computed, nextTick, ref } from "vue";
import type { Prompt } from "../types/domain";
import { promptTitle } from "../promptTitle";
import { useClipboardCopy } from "../composables/useClipboardCopy";

const props = defineProps<{
  /** The prompt this card renders and edits. */
  prompt: Prompt;
  /** The prompt's text including edits that are not saved yet. */
  text: string;
  /** Whether this is the one card that Tab reaches. */
  isCurrent: boolean;
  /** Which edge to render the drop-target indicator line on, if this card
   * is currently being dragged over. */
  dropIndicator: "before" | "after" | null;
}>();

const emit = defineEmits<{
  /** The user changed the text. */
  edit: [text: string];
  /** The text field lost the focus: save now rather than after the delay. */
  save: [];
  /** The user went on to something else in this window. */
  leaveText: [];
  /** User wants the prompt gone. No confirmation, since it can be undone. */
  delete: [];
  /** The toggle button, or editing a collapsed prompt, wants this state. */
  setCollapsed: [collapsed: boolean];
  dragstart: [event: DragEvent];
  dragover: [event: DragEvent];
  dragleave: [];
  drop: [event: DragEvent];
  dragend: [];
}>();

const { copiedPromptId, copyPrompt } = useClipboardCopy();

const title = computed(() => promptTitle(props.text));
const isCopied = computed(() => copiedPromptId.value === props.prompt.id);

const cardRef = ref<HTMLElement | null>(null);
const textRef = ref<HTMLTextAreaElement | null>(null);

function reveal() {
  cardRef.value?.scrollIntoView({ block: "nearest" });
}

function focusCard() {
  cardRef.value?.focus();
  reveal();
}

/** Editing shows the full text: a collapsed prompt is expanded for good. */
async function editText() {
  if (props.prompt.collapsed) {
    emit("setCollapsed", false);
    await nextTick();
  }
  const end = props.text.length;
  textRef.value?.focus();
  textRef.value?.setSelectionRange(end, end);
  reveal();
}

function onBlur() {
  emit("save");
  // When only the window lost the focus, the field keeps it inside.
  if (document.activeElement !== textRef.value) emit("leaveText");
}

defineExpose({ focusCard, editText });
</script>

<template>
  <article
    ref="cardRef"
    role="row"
    :tabindex="isCurrent ? 0 : -1"
    :data-prompt-id="prompt.id"
    :aria-labelledby="`title-${prompt.id}`"
    class="prompt-card"
    :class="{
      'prompt-card--collapsed': prompt.collapsed,
      'prompt-card--drop-before': dropIndicator === 'before',
      'prompt-card--drop-after': dropIndicator === 'after',
    }"
    draggable="true"
    @dragstart="emit('dragstart', $event)"
    @dragover="emit('dragover', $event)"
    @dragleave="emit('dragleave')"
    @drop="emit('drop', $event)"
    @dragend="emit('dragend')"
  >
    <div role="gridcell">
      <header class="prompt-card__header">
        <span :id="`title-${prompt.id}`" class="prompt-card__title">{{ title }}</span>
        <div class="prompt-card__actions">
          <button
            class="prompt-card__toggle"
            :aria-label="prompt.collapsed ? 'Expand' : 'Collapse'"
            :aria-expanded="!prompt.collapsed"
            :title="prompt.collapsed ? 'Expand (Space)' : 'Collapse (Space)'"
            aria-keyshortcuts="Space"
            tabindex="-1"
            @click="emit('setCollapsed', !prompt.collapsed)"
          >
            {{ prompt.collapsed ? "▸" : "▾" }}
          </button>
          <button
            class="prompt-card__copy"
            title="Copy prompt (c)"
            aria-keyshortcuts="C"
            tabindex="-1"
            @click="copyPrompt(prompt, text)"
          >
            {{ isCopied ? "Copied ✓" : "Copy" }}
          </button>
          <button
            class="prompt-card__delete"
            aria-label="Delete prompt"
            title="Delete prompt (x)"
            aria-keyshortcuts="X"
            tabindex="-1"
            @click="emit('delete')"
          >
            Delete
          </button>
        </div>
      </header>
      <textarea
        v-show="!prompt.collapsed"
        ref="textRef"
        aria-label="Prompt text"
        tabindex="-1"
        :value="text"
        class="prompt-card__text"
        rows="3"
        @input="emit('edit', ($event.target as HTMLTextAreaElement).value)"
        @blur="onBlur"
      />
    </div>
  </article>
</template>

<style scoped>
.prompt-card {
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  background: var(--surface-200);
  padding: var(--space-3) var(--space-4) var(--space-4);
  position: relative;
}

.prompt-card:focus,
.prompt-card:focus-within {
  outline: 2px solid var(--accent);
  outline-offset: -1px;
}

/* Edit mode is switched on by the user: the support colour, as in the
   status bar and at the edge of the window. */
.prompt-card:has(.prompt-card__text:focus) {
  outline-color: var(--support);
}

.prompt-card--collapsed .prompt-card__header {
  margin-bottom: 0;
}

.prompt-card--drop-before {
  border-top: 2px solid var(--accent);
}

.prompt-card--drop-after {
  border-bottom: 2px solid var(--accent);
}

.prompt-card__header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: var(--space-2);
  gap: var(--space-2);
}

.prompt-card__title {
  font: 600 12px/16px var(--font-sans);
  color: var(--ink-muted);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.prompt-card__actions {
  display: flex;
  gap: var(--space-1);
  flex-shrink: 0;
}

.prompt-card__toggle,
.prompt-card__copy,
.prompt-card__delete {
  flex-shrink: 0;
  height: 28px;
  padding: 0 var(--space-3);
  background: transparent;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-md);
  font: 600 12px/16px var(--font-sans);
  cursor: pointer;
  transition:
    background-color var(--motion-fade),
    border-color var(--motion-fade),
    color var(--motion-fade);
}

.prompt-card__toggle {
  /* A fixed width, so the other buttons stay put. */
  width: 28px;
  padding: 0;
}

.prompt-card__toggle:hover {
  background: var(--surface-300);
}

.prompt-card__copy {
  /* Wide enough for "Copied ✓", so Delete stays put. */
  min-width: 5.5rem;
}

.prompt-card__copy:hover {
  background: var(--surface-300);
}

.prompt-card__delete:hover {
  background: var(--critical-subtle);
  border-color: var(--critical);
  color: var(--critical);
}

.prompt-card__text {
  display: block;
  width: 100%;
  /* Grow with the text. An engine without field-sizing falls back to the
     three rows and the resize handle. */
  field-sizing: content;
  min-height: 2lh;
  max-height: 60vh;
  resize: vertical;
  border: none;
  background: transparent;
  font: 400 14px/21px var(--font-mono);
  padding: 0;
}

/* The card shows the focus instead, see above. */
.prompt-card__text:focus {
  outline: none;
}

@media (prefers-reduced-motion: reduce) {
  .prompt-card__toggle,
  .prompt-card__copy,
  .prompt-card__delete {
    transition: none;
  }
}
</style>
