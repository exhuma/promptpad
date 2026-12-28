<script setup lang="ts">
import { nextTick, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { shortcutFrom } from "../shortcutKeys";
import type { ShortcutAction } from "../composables/useSettings";

const props = defineProps<{
  label: string;
  action: ShortcutAction;
  /** The keys in use, or null if the shortcut is switched off. */
  keys: string | null;
}>();

const emit = defineEmits<{ changed: [] }>();

const isRecording = ref(false);
const problem = ref<string | null>(null);
const recordButton = ref<HTMLButtonElement | null>(null);

async function record() {
  problem.value = null;
  isRecording.value = true;
  // Otherwise pressing the current keys would trigger them.
  await invoke("pause_shortcuts");
}

async function cancel() {
  if (!isRecording.value) return;
  isRecording.value = false;
  await invoke("resume_shortcuts");
}

async function use(keys: string | null) {
  isRecording.value = false;
  problem.value = null;
  try {
    await invoke("set_shortcut", { action: props.action, keys });
    emit("changed");
  } catch (err) {
    problem.value = String(err);
  }
  // "Turn off" goes away once it was pressed.
  await nextTick();
  recordButton.value?.focus();
}

function onKeydown(event: KeyboardEvent) {
  if (!isRecording.value) return;
  const isPlain = !event.ctrlKey && !event.altKey && !event.metaKey;
  // Tab leaves the button, which cancels as well.
  if (event.code === "Tab" && isPlain) return;
  event.preventDefault();
  event.stopPropagation();
  if (event.key === "Escape" && isPlain) return void cancel();
  const keys = shortcutFrom(event);
  if (keys) void use(keys);
}
</script>

<template>
  <div class="shortcut-field">
    <span :id="`shortcut-${action}`" class="shortcut-field__label">{{ label }}</span>
    <button
      ref="recordButton"
      class="shortcut-field__keys"
      :class="{ 'shortcut-field__keys--recording': isRecording }"
      :aria-describedby="`shortcut-${action} shortcut-${action}-problem`"
      title="Change"
      @click="record"
      @keydown="onKeydown"
      @blur="cancel"
    >
      <template v-if="isRecording">Press the new keys…</template>
      <kbd v-else-if="keys">{{ keys }}</kbd>
      <template v-else>Off</template>
    </button>
    <button v-if="keys && !isRecording" class="shortcut-field__off" @click="use(null)">
      Turn off
    </button>
    <span v-else-if="isRecording" class="shortcut-field__hint">Esc cancels</span>
    <p :id="`shortcut-${action}-problem`" role="alert" class="shortcut-field__problem">
      {{ problem }}
    </p>
  </div>
</template>

<style scoped>
.shortcut-field {
  display: grid;
  grid-template-columns: 11rem 13rem 1fr;
  align-items: center;
  gap: 0 var(--space-3);
}

.shortcut-field__keys,
.shortcut-field__off {
  padding: var(--space-1) var(--space-3);
  background: transparent;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  cursor: pointer;
}

.shortcut-field__keys:hover,
.shortcut-field__off:hover {
  background: var(--color-surface-hover);
}

.shortcut-field__keys--recording {
  border-color: var(--color-edit);
  color: var(--color-edit);
}

.shortcut-field__keys kbd {
  font-family: var(--font-mono);
}

.shortcut-field__off {
  justify-self: start;
}

.shortcut-field__hint {
  color: var(--color-text-muted);
}

.shortcut-field__problem {
  grid-column: 2 / -1;
  /* Always one line high, so that nothing moves when it appears. */
  min-height: 1.5em;
  margin: 0;
  color: var(--color-danger);
  font-size: var(--text-sm);
}
</style>
