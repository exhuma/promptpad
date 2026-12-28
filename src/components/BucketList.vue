<script setup lang="ts">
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
</script>

<template>
  <nav class="bucket-list">
    <ul class="bucket-list__items">
      <li v-for="bucket in buckets" :key="bucket.id">
        <button
          class="bucket-list__item"
          :class="{ 'bucket-list__item--active': bucket.id === selectedBucketId }"
          @click="emit('select', bucket.id)"
        >
          {{ bucket.name }}
        </button>
      </li>
    </ul>
    <BucketCreateButton @create="(name) => emit('create', name)" />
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

.bucket-list__item:hover {
  background: var(--color-surface-hover);
}

.bucket-list__item--active {
  background: var(--color-surface);
  font-weight: 600;
}
</style>
