<script setup lang="ts">
import type { Prompt } from "../types/domain";
import PromptCard from "./PromptCard.vue";
import { useDragReorder } from "../composables/useDragReorder";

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
  archive: [prompt: Prompt];
  move: [promptId: string, beforeId: string | null, afterId: string | null];
}>();

const { state, onDragStart, onDragOver, onDragLeave, onDrop, onDragEnd } = useDragReorder(
  () => props.prompts,
  (promptId, beforeId, afterId) => emit("move", promptId, beforeId, afterId),
);

function dropIndicatorFor(promptId: string): "before" | "after" | null {
  if (state.value.overId !== promptId) return null;
  return state.value.overPosition;
}
</script>

<template>
  <section class="prompt-list">
    <button class="prompt-list__new" @click="emit('create')">+ New prompt</button>
    <div class="prompt-list__items">
      <PromptCard
        v-for="prompt in prompts"
        :key="prompt.id"
        :prompt="prompt"
        :text="textOf(prompt)"
        :drop-indicator="dropIndicatorFor(prompt.id)"
        @edit="(text) => emit('edit', prompt, text)"
        @leave="emit('leave', prompt)"
        @archive="() => emit('archive', prompt)"
        @dragstart="(e) => onDragStart(prompt.id, e)"
        @dragover="(e) => onDragOver(prompt.id, e)"
        @dragleave="() => onDragLeave(prompt.id)"
        @drop="(e) => onDrop(prompt.id, e)"
        @dragend="onDragEnd"
      />
    </div>
  </section>
</template>

<style scoped>
.prompt-list {
  flex: 1;
  padding: var(--space-4);
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  overflow-y: auto;
}

.prompt-list__new {
  align-self: flex-start;
  padding: var(--space-2) var(--space-3);
  background: var(--color-accent);
  color: var(--color-accent-contrast);
  border: none;
  border-radius: var(--radius-sm);
  cursor: pointer;
}

.prompt-list__items {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}
</style>
