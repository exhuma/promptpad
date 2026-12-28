<script setup lang="ts">
import { nextTick, ref } from "vue";
import type { Bucket } from "../types/domain";
import { isTextField } from "../composables/useFocusAreas";
import BucketCreateButton from "./BucketCreateButton.vue";

const props = defineProps<{
  /** All non-archived buckets, in creation order. */
  buckets: Bucket[];
  /** The currently selected bucket's id, if any. */
  selectedBucketId: string | null;
}>();

const emit = defineEmits<{
  /** User went to a different bucket; it opens at once. */
  select: [bucketId: string];
  /** User confirmed a new bucket's name. */
  create: [name: string];
  /** User wants to go on to the prompts of the selected bucket. */
  toPrompts: [];
}>();

const listRef = ref<HTMLUListElement | null>(null);
const createButton = ref<InstanceType<typeof BucketCreateButton> | null>(null);

function focusPane() {
  const selected = listRef.value?.querySelector<HTMLElement>("[aria-selected=true]");
  if (selected) selected.focus();
  else createButton.value?.focus();
}

function startCreating() {
  void createButton.value?.startCreating();
}

defineExpose({ focusPane, startCreating });

async function goTo(index: number) {
  const bucket = props.buckets[index];
  if (!bucket) return;
  emit("select", bucket.id);
  await nextTick();
  focusPane();
}

function actionFor(event: KeyboardEvent): (() => unknown) | null {
  if (isTextField(event.target)) return null;
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  const isOption = (event.target as HTMLElement).role === "option";
  if (event.shiftKey || (!isOption && event.key.toLowerCase() !== "n")) return null;
  const index = props.buckets.findIndex((bucket) => bucket.id === props.selectedBucketId);
  switch (event.key.toLowerCase()) {
    case "arrowdown":
    case "j":
      return () => goTo(index + 1);
    case "arrowup":
    case "k":
      return () => goTo(index - 1);
    case "home":
      return () => goTo(0);
    case "end":
      return () => goTo(props.buckets.length - 1);
    case "enter":
    case "arrowright":
    case "l":
      return () => emit("toPrompts");
    case "n":
      return startCreating;
    default:
      return null;
  }
}

function onKeydown(event: KeyboardEvent) {
  const action = actionFor(event);
  if (!action) return;
  event.preventDefault();
  void action();
}
</script>

<template>
  <nav class="bucket-list" aria-label="Buckets" data-area="buckets" @keydown="onKeydown">
    <!-- One Tab stop; the arrow keys go through the buckets. -->
    <ul
      ref="listRef"
      class="bucket-list__items"
      role="listbox"
      aria-label="Buckets"
    >
      <li
        v-for="bucket in buckets"
        :key="bucket.id"
        role="option"
        class="bucket-list__item"
        :class="{ 'bucket-list__item--active': bucket.id === selectedBucketId }"
        :aria-selected="bucket.id === selectedBucketId"
        :tabindex="bucket.id === selectedBucketId ? 0 : -1"
        @click="emit('select', bucket.id)"
      >
        {{ bucket.name }}
      </li>
    </ul>
    <BucketCreateButton
      ref="createButton"
      :is-tab-stop="buckets.length === 0"
      @create="(name) => emit('create', name)"
      @cancel="focusPane"
    />
  </nav>
</template>

<style scoped>
.bucket-list {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  padding: var(--space-4);
  border-right: 1px solid var(--color-border);
  min-width: 200px;
}

.bucket-list__items {
  list-style: none;
  margin: 0;
  padding: 0;
  min-height: 0;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
}

.bucket-list__item {
  flex-shrink: 0;
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-sm);
  color: var(--color-text);
  cursor: pointer;
}

.bucket-list__item:focus {
  outline: 2px solid var(--color-accent);
  /* Inside, because the scrolling list would cut it off. */
  outline-offset: -2px;
}

.bucket-list__item:hover {
  background: var(--color-surface-hover);
}

.bucket-list__item--active {
  background: var(--color-surface);
  font-weight: 600;
}
</style>
