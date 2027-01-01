<script setup lang="ts">
import { computed, ref } from "vue";
import type { Prompt } from "../types/domain";
import PromptCard from "./PromptCard.vue";
import { useClipboardCopy } from "../composables/useClipboardCopy";
import { neighborsAt, useDragReorder } from "../composables/useDragReorder";
import { isTextField } from "../composables/useFocusAreas";

const props = defineProps<{
  /** The name of the bucket the prompts are in. */
  bucketName: string;
  /** Prompts in the currently selected bucket, already position-sorted;
   * undefined until they are loaded. */
  prompts: Prompt[] | undefined;
  /** A prompt's text including edits that are not saved yet. */
  textOf: (prompt: Prompt) => string;
}>();

const emit = defineEmits<{
  create: [];
  duplicate: [prompt: Prompt];
  edit: [prompt: Prompt, text: string];
  /** The text field lost the focus, maybe only because the window did. */
  save: [prompt: Prompt];
  /** The user went on from the text field to something else. */
  leaveText: [prompt: Prompt];
  delete: [prompt: Prompt];
  move: [promptId: string, beforeId: string | null, afterId: string | null];
  /** Collapse or expand these prompts; a view setting, not an edit. */
  setCollapsed: [promptIds: string[], collapsed: boolean];
  /** User wants to go to the bucket list. */
  toBuckets: [];
}>();

const { copyPrompt } = useClipboardCopy();
const list = computed(() => props.prompts ?? []);
const { state, onDragStart, onDragOver, onDragLeave, onDrop, onDragEnd } = useDragReorder(
  () => list.value,
  (promptId, beforeId, afterId) => emit("move", promptId, beforeId, afterId),
);

function dropIndicatorFor(promptId: string): "before" | "after" | null {
  if (state.value.overId !== promptId) return null;
  return state.value.overPosition;
}

const newButton = ref<HTMLButtonElement | null>(null);
const cards = new Map<string, InstanceType<typeof PromptCard>>();

function registerCard(promptId: string, card: unknown) {
  if (card) cards.set(promptId, card as InstanceType<typeof PromptCard>);
  else cards.delete(promptId);
}

// The list is one Tab stop: the prompt that had the focus last.
const focusedId = ref<string | null>(null);
const current = computed(
  () => list.value.find((prompt) => prompt.id === focusedId.value) ?? list.value[0],
);

function onCardFocus(promptId: string) {
  focusedId.value = promptId;
}

/** Focuses a prompt. Without one that exists, the current prompt or, in an
 * empty list, the "New prompt" button. */
function focusCard(promptId: string | null) {
  const card = cards.get(promptId ?? "") ?? cards.get(current.value?.id ?? "");
  if (card) card.focusCard();
  else newButton.value?.focus();
}

defineExpose({
  focusCard,
  focusPane: () => focusCard(null),
  editText: (promptId: string) => cards.get(promptId)?.editText(),
  currentId: () => current.value?.id ?? null,
});

function moveTo(prompt: Prompt, index: number) {
  if (index < 0 || index >= list.value.length) return;
  const { beforeId, afterId } = neighborsAt(list.value, prompt.id, index);
  emit("move", prompt.id, beforeId, afterId);
}

function goTo(index: number) {
  const prompt = list.value[index];
  if (prompt) focusCard(prompt.id);
}

const UP_DOWN: Record<string, number> = { arrowup: -1, k: -1, arrowdown: 1, j: 1 };

/** Keys while a prompt's text is being edited. */
function editAction(event: KeyboardEvent, prompt: Prompt, index: number) {
  const ctrl = event.ctrlKey || event.metaKey;
  const isDone = event.key === "Escape" || (event.key === "Enter" && ctrl);
  if (isDone && !event.isComposing) return () => focusCard(prompt.id);
  if (event.altKey && !ctrl && event.key.startsWith("Arrow")) {
    const step = UP_DOWN[event.key.toLowerCase()];
    if (step) return () => moveTo(prompt, index + step);
  }
  return null;
}

/** Collapses all prompts, or expands all if every one is collapsed already. */
function toggleAll() {
  const collapse = list.value.some((prompt) => !prompt.collapsed);
  const ids = list.value.filter((prompt) => prompt.collapsed !== collapse).map((p) => p.id);
  if (ids.length) emit("setCollapsed", ids, collapse);
}

/** Keys with Ctrl, Alt or Shift while a prompt has the focus. */
function modifiedAction(event: KeyboardEvent, key: string, prompt: Prompt, index: number) {
  if (key === " " && event.shiftKey && !event.ctrlKey && !event.metaKey && !event.altKey) {
    return toggleAll;
  }
  if (event.ctrlKey || event.metaKey) {
    // Text selected with the mouse is what Ctrl+C means then.
    const hasSelection = Boolean(window.getSelection()?.toString());
    if (key !== "c" || event.shiftKey || event.altKey || hasSelection) return null;
    return () => copyPrompt(prompt, props.textOf(prompt));
  }
  const step = UP_DOWN[key];
  const isArrow = key.startsWith("arrow");
  if (step && event.altKey === isArrow) return () => moveTo(prompt, index + step);
  return null;
}

/** Single keys while a prompt has the focus. */
function commandAction(key: string, prompt: Prompt, index: number) {
  const commands: Record<string, () => unknown> = {
    home: () => goTo(0),
    end: () => goTo(list.value.length - 1),
    enter: () => cards.get(prompt.id)?.editText(),
    " ": () => emit("setCollapsed", [prompt.id], !prompt.collapsed),
    c: () => copyPrompt(prompt, props.textOf(prompt)),
    d: () => emit("duplicate", prompt),
    x: () => emit("delete", prompt),
  };
  commands.y = commands.c;
  commands.delete = commands.x;
  const step = UP_DOWN[key];
  return step ? () => goTo(index + step) : (commands[key] ?? null);
}

function actionFor(event: KeyboardEvent): (() => unknown) | null {
  const target = event.target as HTMLElement;
  const cardId = target.closest<HTMLElement>("[data-prompt-id]")?.dataset.promptId;
  const index = list.value.findIndex((prompt) => prompt.id === cardId);
  const prompt = list.value[index];
  const key = event.key.toLowerCase();

  if (prompt && isTextField(target)) return editAction(event, prompt, index);
  if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) {
    return prompt ? modifiedAction(event, key, prompt, index) : null;
  }
  if (key === "n") return () => emit("create");
  if (key === "arrowleft" || key === "h") return () => emit("toBuckets");
  // Enter and Space on a button press the button.
  const pressesButton = key === "enter" || key === " ";
  if (!prompt || (pressesButton && target instanceof HTMLButtonElement)) return null;
  return commandAction(key, prompt, index);
}

function onKeydown(event: KeyboardEvent) {
  const action = actionFor(event);
  if (!action) return;
  event.preventDefault();
  // Holding a key may go through the list or move a prompt, but it must not
  // delete or duplicate one prompt after the other.
  if (!event.repeat || event.key.toLowerCase() in UP_DOWN) void action();
}
</script>

<template>
  <section class="prompt-list" aria-label="Prompts" data-area="prompts" @keydown="onKeydown">
    <div class="prompt-list__head">
      <h2 class="prompt-list__name">{{ bucketName }}</h2>
      <span v-if="prompts" class="prompt-list__count">{{ prompts.length }}</span>
      <button
        ref="newButton"
        class="prompt-list__new ma-button ma-button--primary"
        title="New prompt (n, or Ctrl+N while editing)"
        aria-keyshortcuts="Control+N"
        :tabindex="list.length === 0 ? 0 : -1"
        @click="emit('create')"
      >
        + New prompt
      </button>
    </div>
    <!-- A grid, so that screen readers pass the single keys on to us. -->
    <div class="prompt-list__items" :role="list.length ? 'grid' : undefined" aria-label="Prompts">
      <PromptCard
        v-for="prompt in list"
        :key="prompt.id"
        :ref="(card) => registerCard(prompt.id, card)"
        :prompt="prompt"
        :text="textOf(prompt)"
        :is-current="prompt.id === current?.id"
        :drop-indicator="dropIndicatorFor(prompt.id)"
        @edit="(text) => emit('edit', prompt, text)"
        @save="emit('save', prompt)"
        @leave-text="emit('leaveText', prompt)"
        @delete="emit('delete', prompt)"
        @set-collapsed="(collapsed) => emit('setCollapsed', [prompt.id], collapsed)"
        @focusin="onCardFocus(prompt.id)"
        @dragstart="(e) => onDragStart(prompt.id, e)"
        @dragover="(e) => onDragOver(prompt.id, e)"
        @dragleave="() => onDragLeave(prompt.id)"
        @drop="(e) => onDrop(prompt.id, e)"
        @dragend="onDragEnd"
      />
      <p v-if="prompts?.length === 0" class="prompt-list__empty">
        No prompts in this bucket yet. Press n to write one.
      </p>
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

/* Name top left and count top right, as on a card. */
.prompt-list__head {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  flex-shrink: 0;
  margin-bottom: var(--space-3);
}

.prompt-list__name {
  margin: 0;
  font: 600 19px/26px var(--font-sans);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.prompt-list__count {
  font: 400 14px/21px var(--font-mono);
  font-variant-numeric: tabular-nums;
  color: var(--ink-muted);
}

.prompt-list__new {
  flex-shrink: 0;
  margin-left: auto;
}

.prompt-list__items {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  scrollbar-gutter: stable;
  /* Room for the focus frame of the cards, which the scrolling would cut. */
  padding: var(--space-1) var(--space-1) var(--space-4);
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.prompt-list__empty {
  margin: 0;
  color: var(--ink-muted);
}
</style>
