<script setup lang="ts">
import { nextTick, ref } from "vue";
import BucketNameInput from "./BucketNameInput.vue";

const emit = defineEmits<{
  /** User confirmed a new bucket's trimmed, non-empty name. */
  create: [name: string];
  /** User backed out with Escape. */
  cancel: [];
}>();

defineProps<{
  /** Whether Tab reaches the button. With buckets around, "n" does its job. */
  isTabStop: boolean;
}>();

const isEditing = ref(false);
const buttonRef = ref<HTMLButtonElement | null>(null);
const inputRef = ref<InstanceType<typeof BucketNameInput> | null>(null);

function startCreating() {
  isEditing.value = true;
}

function confirm(name: string) {
  isEditing.value = false;
  if (name) emit("create", name);
}

async function cancel() {
  isEditing.value = false;
  await nextTick();
  emit("cancel");
}

defineExpose({ startCreating, focus: () => (inputRef.value ?? buttonRef.value)?.focus() });
</script>

<template>
  <div class="bucket-create">
    <BucketNameInput v-if="isEditing" ref="inputRef" @confirm="confirm" @cancel="cancel" />
    <button
      v-else
      ref="buttonRef"
      class="bucket-create__button"
      title="New bucket (n in the bucket list)"
      :tabindex="isTabStop ? 0 : -1"
      @click="startCreating"
    >
      + New bucket
    </button>
  </div>
</template>

<style scoped>
/* Outlined like a free slot: there is room for one more. */
.bucket-create__button {
  width: 100%;
  padding: var(--space-2) var(--space-3);
  background: transparent;
  border: 1px dashed var(--line-strong);
  border-radius: var(--radius-md);
  color: var(--ink-muted);
  cursor: pointer;
  text-align: left;
}

.bucket-create__button:hover {
  background: var(--surface-300);
  color: var(--ink);
}
</style>
