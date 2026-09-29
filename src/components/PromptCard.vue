<script setup lang="ts">
import { ref, computed, watch } from "vue";
import type { Prompt } from "../types/domain";
import { useClipboardCopy } from "../composables/useClipboardCopy";

const props = defineProps<{
  /** The prompt this card renders and edits. */
  prompt: Prompt;
  /** Which edge to render the drop-target indicator line on, if this card
   * is currently being dragged over. */
  dropIndicator: "before" | "after" | null;
}>();

const emit = defineEmits<{
  /** Debounced autosave: the prompt's text changed. */
  edit: [text: string];
  dragstart: [event: DragEvent];
  dragover: [event: DragEvent];
  dragleave: [];
  drop: [event: DragEvent];
  dragend: [];
}>();

const { copiedPromptId, copyPrompt } = useClipboardCopy();

const text = ref(props.prompt.text);
watch(
  () => props.prompt.text,
  (next) => {
    // Only an external change (e.g. syncing in a hotkey-captured edit via
    // "prompts-changed") should overwrite local in-progress typing.
    if (next !== text.value) text.value = next;
  },
);

let debounceTimer: ReturnType<typeof setTimeout> | undefined;
function onInput() {
  if (debounceTimer) clearTimeout(debounceTimer);
  debounceTimer = setTimeout(() => emit("edit", text.value), 600);
}

function onBlur() {
  if (debounceTimer) clearTimeout(debounceTimer);
  emit("edit", text.value);
}

/** First line of the raw text — a deterministic placeholder title, per
 * spec v2 section 6's fallback. Never stored; recomputed at render time. */
const placeholderTitle = computed(() => text.value.split("\n")[0]?.trim() || "Untitled");
const isCopied = computed(() => copiedPromptId.value === props.prompt.id);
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
      <span class="prompt-card__title">{{ placeholderTitle }}</span>
      <button class="prompt-card__copy" @click="copyPrompt(prompt)">
        {{ isCopied ? "Copied ✓" : "Copy" }}
      </button>
    </header>
    <textarea
      v-model="text"
      class="prompt-card__text"
      rows="3"
      @input="onInput"
      @blur="onBlur"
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

.prompt-card__copy {
  flex-shrink: 0;
  padding: var(--space-1) var(--space-2);
  background: transparent;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: var(--text-sm);
  transition: background var(--transition-fast);
}

.prompt-card__copy:hover {
  background: var(--color-surface-hover);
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
