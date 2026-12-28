<script setup lang="ts">
import { ref } from "vue";
import type { Bucket } from "../types/domain";
import BucketCreateButton from "./BucketCreateButton.vue";

defineProps<{
  /** All non-archived buckets, in creation order. */
  buckets: Bucket[];
  /** The currently selected bucket's id, if any. */
  selectedBucketId: string | null;
}>();

const emit = defineEmits<{
  /** User selected a different bucket in the sidebar. */
  select: [bucketId: string];
  /** User confirmed a new bucket's name. */
  create: [name: string];
}>();

const listRef = ref<HTMLUListElement | null>(null);
const createButton = ref<InstanceType<typeof BucketCreateButton> | null>(null);

/** Arrow keys walk through the buckets; Tab and Enter work as usual. */
function onArrow(event: KeyboardEvent, step: 1 | -1) {
  const items = [...(listRef.value?.querySelectorAll("button") ?? [])];
  items[items.indexOf(event.target as HTMLButtonElement) + step]?.focus();
}

function focusPane() {
  const selected = listRef.value?.querySelector<HTMLElement>("[aria-current]");
  if (selected) selected.focus();
  else createButton.value?.focus();
}

defineExpose({ focusPane, startCreating: () => createButton.value?.startCreating() });
</script>

<template>
  <nav class="bucket-list" aria-label="Buckets">
    <ul
      ref="listRef"
      class="bucket-list__items"
      @keydown.up.exact.prevent="onArrow($event, -1)"
      @keydown.down.exact.prevent="onArrow($event, 1)"
    >
      <li v-for="bucket in buckets" :key="bucket.id">
        <button
          class="bucket-list__item"
          :class="{ 'bucket-list__item--active': bucket.id === selectedBucketId }"
          :aria-current="bucket.id === selectedBucketId ? 'true' : undefined"
          @click="emit('select', bucket.id)"
        >
          {{ bucket.name }}
        </button>
      </li>
    </ul>
    <BucketCreateButton ref="createButton" @create="(name) => emit('create', name)" />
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
  width: 100%;
  text-align: left;
  padding: var(--space-2) var(--space-3);
  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--color-text);
  cursor: pointer;
}

.bucket-list__item:focus-visible {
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
