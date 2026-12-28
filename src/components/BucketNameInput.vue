<script setup lang="ts">
import { onMounted, ref } from "vue";

const props = defineProps<{
  /** The current name, if the bucket already has one. */
  initialName?: string;
}>();

const emit = defineEmits<{
  /** User is done. The name is trimmed and may be empty. */
  confirm: [name: string];
  /** User backed out with Escape. */
  cancel: [];
}>();

const name = ref(props.initialName ?? "");
const inputRef = ref<HTMLInputElement | null>(null);
let isDone = false;

/** Runs once: Chromium also fires blur when Enter or Escape removes the
 * focused input. */
function finish(report: () => void) {
  if (isDone) return;
  isDone = true;
  report();
}

const confirm = () => finish(() => emit("confirm", name.value.trim()));
const cancel = () => finish(() => emit("cancel"));

onMounted(() => inputRef.value?.select());

defineExpose({ focus: () => inputRef.value?.focus() });
</script>

<template>
  <input
    ref="inputRef"
    v-model="name"
    class="bucket-name"
    aria-label="Bucket name"
    placeholder="Bucket name"
    @keydown.enter="confirm"
    @keydown.escape="cancel"
    @blur="confirm"
  />
</template>

<style scoped>
.bucket-name {
  width: 100%;
  padding: var(--space-2) var(--space-3);
  border: 1px solid var(--color-accent);
  border-radius: var(--radius-sm);
  background: var(--color-bg);
}

.bucket-name:focus-visible {
  /* Inside, because the scrolling list would cut it off. */
  outline-offset: -2px;
}
</style>
