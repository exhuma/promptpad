<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Bucket } from "../types/domain";
import { useLastActiveBucket } from "../composables/useLastActiveBucket";

const text = ref("");
const error = ref<string | null>(null);
const saved = ref(false);
const textareaRef = ref<HTMLTextAreaElement | null>(null);
const buckets = ref<Bucket[]>([]);
const selectedBucketId = ref<string | null>(null);

const lastActiveBucket = useLastActiveBucket();

function focusInput() {
  textareaRef.value?.focus();
}

/** Refreshes the bucket list and the current last-active bucket. Called on
 * mount and every time the window regains focus, since a bucket may have
 * been created or changed in the main window while this one was hidden. */
async function loadBucketState() {
  buckets.value = await invoke<Bucket[]>("list_buckets");

  const remembered = await lastActiveBucket.get();
  selectedBucketId.value = remembered ?? buckets.value[0]?.id ?? null;

  // Nothing was ever explicitly selected (buckets exist, but none has
  // been chosen as last-active yet) -- persist the fallback so it's
  // consistent from here on, same as the main window's own fallback.
  if (!remembered && selectedBucketId.value) {
    await lastActiveBucket.set(selectedBucketId.value);
  }
}

onMounted(() => {
  focusInput();
  void loadBucketState();
  // The window is hidden/shown repeatedly by the global hotkey rather than
  // recreated each time, so `onMounted` alone only fires once — refocus
  // the textarea and refresh bucket state every time the window regains
  // OS-level focus too.
  void getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (focused) {
      focusInput();
      void loadBucketState();
    }
  });
});

/** Persists the user's choice immediately, independent of whether a
 * prompt actually gets saved this time -- so the next quick-capture
 * defaults to it too. */
async function onBucketChange() {
  if (!selectedBucketId.value) return;
  await lastActiveBucket.set(selectedBucketId.value);
}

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
    <div class="capture-box__target">
      <label for="capture-bucket-select">Adding to</label>
      <select
        id="capture-bucket-select"
        v-model="selectedBucketId"
        class="capture-box__bucket-select"
        :disabled="buckets.length === 0"
        @change="onBucketChange"
      >
        <option v-if="buckets.length === 0" :value="null">No buckets yet</option>
        <option v-for="bucket in buckets" :key="bucket.id" :value="bucket.id">
          {{ bucket.name }}
        </option>
      </select>
    </div>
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

.capture-box__target {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  font-size: var(--text-sm);
  color: var(--color-text-muted);
}

.capture-box__bucket-select {
  flex: 1;
  min-width: 0;
  padding: var(--space-1) var(--space-2);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  background: var(--color-bg);
  color: var(--color-text);
  font-size: var(--text-sm);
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
