<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

const text = ref("");
const error = ref<string | null>(null);
const saved = ref(false);
const textareaRef = ref<HTMLTextAreaElement | null>(null);

function focusInput() {
  textareaRef.value?.focus();
}

onMounted(() => {
  focusInput();
  // The window is hidden/shown repeatedly by the global hotkey rather than
  // recreated each time, so `onMounted` alone only fires once — refocus
  // the textarea every time the window regains OS-level focus too.
  void getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (focused) focusInput();
  });
});

async function submit() {
  const trimmed = text.value.trim();
  if (!trimmed) return;

  error.value = null;
  try {
    await invoke("capture_quick_prompt", { text: trimmed });
    saved.value = true;
    text.value = "";
    setTimeout(async () => {
      saved.value = false;
      await getCurrentWindow().hide();
    }, 300);
  } catch (err) {
    error.value = String(err);
  }
}

async function cancel() {
  text.value = "";
  error.value = null;
  await getCurrentWindow().hide();
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "Escape") {
    event.preventDefault();
    void cancel();
  } else if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
    event.preventDefault();
    void submit();
  }
  // Plain Enter is intentionally left alone — it stays a newline, since
  // prompts are multi-line.
}
</script>

<template>
  <div class="capture-box" @keydown="onKeydown">
    <textarea
      ref="textareaRef"
      v-model="text"
      class="capture-box__text"
      placeholder="Capture a thought... (Ctrl+Enter to save, Esc to cancel)"
      rows="4"
    />
    <p v-if="error" class="capture-box__error">{{ error }}</p>
    <p v-if="saved" class="capture-box__saved">Saved</p>
  </div>
</template>

<style scoped>
.capture-box {
  padding: var(--space-3);
  height: 100%;
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.capture-box__text {
  flex: 1;
  width: 100%;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  padding: var(--space-2);
  background: var(--color-surface);
  font-family: var(--font-mono);
  resize: none;
}

.capture-box__text:focus {
  outline: 2px solid var(--color-accent);
  outline-offset: -1px;
}

.capture-box__error {
  color: var(--color-danger);
  font-size: var(--text-sm);
  margin: 0;
}

.capture-box__saved {
  color: var(--color-accent);
  font-size: var(--text-sm);
  margin: 0;
}
</style>
