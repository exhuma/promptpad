<script setup lang="ts">
import { ref, nextTick } from "vue";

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
const name = ref("");
const buttonRef = ref<HTMLButtonElement | null>(null);
const inputRef = ref<HTMLInputElement | null>(null);

async function startCreating() {
  if (isEditing.value) return;
  isEditing.value = true;
  name.value = "";
  await nextTick();
  inputRef.value?.focus();
}

/** Also runs on blur, and Chromium fires blur when Enter or Escape removes
 * the focused input -- hence the guard. */
function confirm() {
  if (!isEditing.value) return;
  isEditing.value = false;
  const trimmed = name.value.trim();
  if (trimmed) {
    emit("create", trimmed);
  }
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
    <input
      v-if="isEditing"
      ref="inputRef"
      v-model="name"
      class="bucket-create__input"
      aria-label="Bucket name"
      placeholder="Bucket name"
      @keydown.enter="confirm"
      @keydown.escape="cancel"
      @blur="confirm"
    />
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
.bucket-create__button {
  width: 100%;
  padding: var(--space-2) var(--space-3);
  background: transparent;
  border: 1px dashed var(--color-border);
  border-radius: var(--radius-sm);
  color: var(--color-text-muted);
  cursor: pointer;
  text-align: left;
}

.bucket-create__button:hover {
  background: var(--color-surface-hover);
  color: var(--color-text);
}

.bucket-create__input {
  width: 100%;
  padding: var(--space-2) var(--space-3);
  border: 1px solid var(--color-accent);
  border-radius: var(--radius-sm);
  background: var(--color-bg);
}
</style>
