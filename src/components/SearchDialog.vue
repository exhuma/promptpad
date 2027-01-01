<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import type { Prompt } from "../types/domain";
import { useBackdropDialog } from "../composables/useBackdropDialog";
import { searchPrompts } from "../promptSearch";

export interface SearchEntry {
  prompt: Prompt;
  bucketName: string;
}

const props = defineProps<{
  /** Every live prompt, in the order of the buckets and the prompts. */
  entries: SearchEntry[];
  /** A prompt's text including edits that are not saved yet. */
  textOf: (prompt: Prompt) => string;
}>();

const emit = defineEmits<{
  /** The user chose a prompt; the dialog has closed already. */
  choose: [prompt: Prompt];
}>();

const dialogRef = ref<HTMLDialogElement | null>(null);
const listRef = ref<HTMLUListElement | null>(null);
const dialog = useBackdropDialog(dialogRef);
const query = ref("");
const activeIndex = ref(0);
let chosen: Prompt | null = null;

const hits = computed(() =>
  searchPrompts(props.entries, (entry) => props.textOf(entry.prompt), query.value),
);

const status = computed(() => {
  if (!query.value.trim()) return "Type to search the prompts of all buckets";
  const count = hits.value.length;
  if (count === 0) return "No prompts match";
  return count === 1 ? "1 prompt matches" : `${count} prompts match`;
});

const optionId = (index: number) => `search-hit-${index}`;
const activeId = computed(() => (hits.value.length ? optionId(activeIndex.value) : undefined));

watch(query, () => (activeIndex.value = 0));

async function moveActive(step: number) {
  const count = hits.value.length;
  if (!count) return;
  activeIndex.value = Math.min(Math.max(activeIndex.value + step, 0), count - 1);
  await nextTick();
  listRef.value?.querySelector(`#${activeId.value}`)?.scrollIntoView({ block: "nearest" });
}

function choose(index: number) {
  const hit = hits.value[index];
  if (!hit) return;
  chosen = hit.item.prompt;
  dialog.close();
}

function onKeydown(event: KeyboardEvent) {
  if (event.isComposing) return;
  const steps: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 };
  if (event.key in steps) {
    event.preventDefault();
    void moveActive(steps[event.key]);
  } else if (event.key === "Enter") {
    event.preventDefault();
    choose(activeIndex.value);
  }
}

// Only once the dialog is closed: the browser gives the focus back to where
// it was, and the chosen prompt must get it after that.
function onClose() {
  const prompt = chosen;
  chosen = null;
  if (prompt) emit("choose", prompt);
}

defineExpose({
  open: () => {
    if (dialog.isOpen()) return;
    query.value = "";
    dialog.open();
  },
  isOpen: dialog.isOpen,
});
</script>

<template>
  <dialog ref="dialogRef" class="search ma-dialog" aria-labelledby="search-label" @close="onClose">
    <label id="search-label" class="search__label ma-field__label" for="search-input">
      Search prompts
    </label>
    <input
      id="search-input"
      v-model="query"
      class="search__input ma-input"
      type="text"
      role="combobox"
      autocomplete="off"
      spellcheck="false"
      aria-autocomplete="list"
      aria-controls="search-results"
      :aria-expanded="hits.length > 0"
      :aria-activedescendant="activeId"
      autofocus
      @keydown="onKeydown"
    />
    <p class="search__status" role="status">{{ status }}</p>
    <ul id="search-results" ref="listRef" class="search__results" role="listbox" aria-labelledby="search-label">
      <li
        v-for="(hit, index) in hits"
        :id="optionId(index)"
        :key="hit.item.prompt.id"
        class="search__hit"
        :class="{ 'search__hit--active': index === activeIndex }"
        role="option"
        :aria-selected="index === activeIndex"
        @mousedown.prevent
        @click="choose(index)"
      >
        <span class="search__head">
          <span class="search__title">{{ hit.title }}</span>
          <span class="search__bucket">{{ hit.item.bucketName }}</span>
        </span>
        <span class="search__excerpt">{{ hit.excerpt.before }}<mark>{{ hit.excerpt.match }}</mark>{{ hit.excerpt.after }}</span>
      </li>
    </ul>
  </dialog>
</template>

<style scoped>
.search {
  width: min(40rem, calc(100vw - 32px));
  font-size: 14px;
  line-height: 21px;
}

.search__label {
  display: block;
  margin-bottom: var(--space-2);
}

.search__input {
  width: 100%;
}

.search__status {
  margin: var(--space-2) 0;
  color: var(--ink-muted);
  font-size: 12px;
  line-height: 16px;
}

/* A fixed height, so that the dialog keeps its size while the user types. */
.search__results {
  height: min(24rem, calc(100dvh - 12rem));
  overflow-y: auto;
  margin: 0;
  padding: 0;
  list-style: none;
}

.search__hit {
  display: flex;
  flex-direction: column;
  padding: var(--space-2) var(--space-3);
  border: 1px solid transparent;
  border-radius: var(--radius-md);
  cursor: pointer;
}

.search__hit--active {
  border-color: var(--accent);
  background: var(--surface-200);
}

.search__head {
  display: flex;
  gap: var(--space-3);
  justify-content: space-between;
}

.search__title,
.search__excerpt {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.search__title {
  font-weight: 600;
}

.search__bucket {
  flex-shrink: 0;
  color: var(--ink-muted);
}

.search__excerpt {
  color: var(--ink-muted);
}

.search__excerpt mark {
  background: color-mix(in srgb, var(--accent) 30%, transparent);
  color: var(--ink);
  border-radius: 2px;
}
</style>
