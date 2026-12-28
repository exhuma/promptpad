<script setup lang="ts">
import { ref } from "vue";
import type { Prompt } from "../types/domain";
import PromptCard from "./PromptCard.vue";
import { useClipboardCopy } from "../composables/useClipboardCopy";
import { neighborsAt, useDragReorder } from "../composables/useDragReorder";

const props = defineProps<{
  /** Prompts in the currently selected bucket, already position-sorted. */
  prompts: Prompt[];
  /** A prompt's text including edits that are not saved yet. */
  textOf: (prompt: Prompt) => string;
}>();

const emit = defineEmits<{
  create: [];
  edit: [prompt: Prompt, text: string];
  leave: [prompt: Prompt];
  delete: [prompt: Prompt];
  move: [promptId: string, beforeId: string | null, afterId: string | null];
}>();

const { copyPrompt } = useClipboardCopy();
const { state, onDragStart, onDragOver, onDragLeave, onDrop, onDragEnd } = useDragReorder(
  () => props.prompts,
  (promptId, beforeId, afterId) => emit("move", promptId, beforeId, afterId),
);

function dropIndicatorFor(promptId: string): "before" | "after" | null {
  if (state.value.overId !== promptId) return null;
  return state.value.overPosition;
}

const newButton = ref<HTMLButtonElement | null>(null);
const cards = new Map<string, InstanceType<typeof PromptCard>>();
let lastFocusedId: string | null = null;

function onCardFocus(promptId: string) {
  lastFocusedId = promptId;
}

function registerCard(promptId: string, card: unknown) {
  if (card) cards.set(promptId, card as InstanceType<typeof PromptCard>);
  else cards.delete(promptId);
}

function focusText(promptId: string) {
  cards.get(promptId)?.focusText();
}

/** Focuses a prompt's card, or the "New prompt" button without one. */
function focusCard(promptId: string | null) {
  const card = promptId ? cards.get(promptId) : undefined;
  if (card) card.focusCard();
  else newButton.value?.focus();
}

function focusPane() {
  const promptId =
    lastFocusedId && cards.has(lastFocusedId) ? lastFocusedId : props.prompts[0]?.id;
  if (promptId) focusText(promptId);
  else newButton.value?.focus();
}

defineExpose({ focusText, focusCard, focusPane });

function goTo(index: number, event: KeyboardEvent) {
  const target = props.prompts[index];
  if (!target) return;
  if (event.target instanceof HTMLTextAreaElement) focusText(target.id);
  else focusCard(target.id);
}

function moveTo(prompt: Prompt, index: number) {
  if (index < 0 || index >= props.prompts.length) return;
  const { beforeId, afterId } = neighborsAt(props.prompts, prompt.id, index);
  emit("move", prompt.id, beforeId, afterId);
}

function onCardKeydown(event: KeyboardEvent, prompt: Prompt, index: number) {
  const ctrl = event.ctrlKey || event.metaKey;
  const step = { ArrowUp: -1, ArrowDown: 1 }[event.key];

  if (step && ctrl && !event.altKey && !event.shiftKey) {
    goTo(index + step, event);
  } else if (step && event.altKey && !ctrl && !event.shiftKey) {
    moveTo(prompt, index + step);
  } else if (ctrl && event.shiftKey && event.key.toLowerCase() === "c") {
    void copyPrompt(prompt, props.textOf(prompt));
  } else if (ctrl && event.shiftKey && event.key === "Backspace") {
    // Not on repeat: a held key would delete one prompt after the other.
    if (!event.repeat) emit("delete", prompt);
  } else {
    return;
  }
  event.preventDefault();
}
</script>

<template>
  <section class="prompt-list" aria-label="Prompts">
    <button
      ref="newButton"
      class="prompt-list__new"
      title="New prompt (Ctrl+N)"
      aria-keyshortcuts="Control+N"
      @click="emit('create')"
    >
      + New prompt
    </button>
    <div class="prompt-list__items">
      <PromptCard
        v-for="(prompt, index) in prompts"
        :key="prompt.id"
        :ref="(card) => registerCard(prompt.id, card)"
        :prompt="prompt"
        :text="textOf(prompt)"
        :drop-indicator="dropIndicatorFor(prompt.id)"
        @edit="(text) => emit('edit', prompt, text)"
        @leave="emit('leave', prompt)"
        @delete="emit('delete', prompt)"
        @keydown="(e: KeyboardEvent) => onCardKeydown(e, prompt, index)"
        @focusin="onCardFocus(prompt.id)"
        @dragstart="(e) => onDragStart(prompt.id, e)"
        @dragover="(e) => onDragOver(prompt.id, e)"
        @dragleave="() => onDragLeave(prompt.id)"
        @drop="(e) => onDrop(prompt.id, e)"
        @dragend="onDragEnd"
      />
      <p v-if="prompts.length === 0" class="prompt-list__empty">No prompts in this bucket yet.</p>
    </div>
  </section>
</template>

<style scoped>
.prompt-list {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}

.prompt-list__new {
  align-self: flex-start;
  flex-shrink: 0;
  margin: var(--space-4) var(--space-4) var(--space-3);
  padding: var(--space-2) var(--space-3);
  background: var(--color-accent);
  color: var(--color-accent-contrast);
  border: none;
  border-radius: var(--radius-sm);
  cursor: pointer;
}

.prompt-list__items {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  scrollbar-gutter: stable;
  padding: 0 var(--space-4) var(--space-4);
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.prompt-list__empty {
  margin: 0;
  color: var(--color-text-muted);
}
</style>
