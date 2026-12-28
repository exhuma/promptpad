<script setup lang="ts">
import { computed } from "vue";
import type { Prompt } from "../types/domain";
import { promptTitle } from "../promptTitle";
import { useClipboardCopy } from "../composables/useClipboardCopy";

const props = defineProps<{
  /** The prompt this card renders and edits. */
  prompt: Prompt;
  /** The prompt's text including edits that are not saved yet. */
  text: string;
  /** Which edge to render the drop-target indicator line on, if this card
   * is currently being dragged over. */
  dropIndicator: "before" | "after" | null;
}>();

const emit = defineEmits<{
  /** The user changed the text. */
  edit: [text: string];
  /** The user left the text field: save now rather than after the delay. */
  leave: [];
  /** User confirmed they want this prompt archived (removed from view). */
  archive: [];
  dragstart: [event: DragEvent];
  dragover: [event: DragEvent];
  dragleave: [];
  drop: [event: DragEvent];
  dragend: [];
}>();

const { copiedPromptId, copyPrompt } = useClipboardCopy();

const title = computed(() => promptTitle(props.text));
const isCopied = computed(() => copiedPromptId.value === props.prompt.id);

// A native confirm(), not a custom dialog: this is the one destructive
// action in an otherwise modal-free UI, and module-ux-principles calls
// for confirming destructive acts. Archiving is reversible in principle
// (the data isn't destroyed -- see AGENTS.md), but there's no undo
// exposed in this slice's UI yet, so a lightweight guard against a
// misclick is worth the one line.
function onDeleteClick() {
  if (window.confirm(`Delete "${title.value}"?`)) {
    emit("archive");
  }
}
</script>

<template>
  <article
    class="prompt-card"
    :class="{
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
    <header class="prompt-card__header">
      <span class="prompt-card__title">{{ title }}</span>
      <div class="prompt-card__actions">
        <button class="prompt-card__copy" @click="copyPrompt(prompt, text)">
          {{ isCopied ? "Copied ✓" : "Copy" }}
        </button>
        <button
          class="prompt-card__delete"
          aria-label="Delete prompt"
          title="Delete prompt"
          @click="onDeleteClick"
        >
          Delete
        </button>
      </div>
    </header>
    <textarea
      :value="text"
      class="prompt-card__text"
      rows="3"
      @input="emit('edit', ($event.target as HTMLTextAreaElement).value)"
      @blur="emit('leave')"
    />
  </article>
</template>

<style scoped>
.prompt-card {
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  background: var(--color-surface);
  padding: var(--space-3);
  position: relative;
}

.prompt-card--drop-before {
  border-top: 2px solid var(--color-accent);
}

.prompt-card--drop-after {
  border-bottom: 2px solid var(--color-accent);
}

.prompt-card__header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: var(--space-2);
  gap: var(--space-2);
}

.prompt-card__title {
  font-size: var(--text-sm);
  color: var(--color-text-muted);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.prompt-card__actions {
  display: flex;
  gap: var(--space-1);
  flex-shrink: 0;
}

.prompt-card__copy,
.prompt-card__delete {
  flex-shrink: 0;
  padding: var(--space-1) var(--space-2);
  background: transparent;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: var(--text-sm);
  transition:
    background var(--transition-fast),
    color var(--transition-fast);
}

.prompt-card__copy:hover {
  background: var(--color-surface-hover);
}

.prompt-card__delete:hover {
  background: var(--color-danger);
  color: var(--color-accent-contrast);
  border-color: var(--color-danger);
}

.prompt-card__text {
  width: 100%;
  resize: vertical;
  border: none;
  background: transparent;
  font-family: var(--font-mono);
  font-size: var(--text-base);
  line-height: var(--leading-normal);
  padding: 0;
}

.prompt-card__text:focus {
  outline: none;
}
</style>
