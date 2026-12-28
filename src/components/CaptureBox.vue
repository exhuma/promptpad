<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Bucket } from "../types/domain";
import { useLastActiveBucket } from "../composables/useLastActiveBucket";

const SAVED_VISIBLE_MS = 600;

const text = ref("");
const error = ref<string | null>(null);
const saved = ref(false);
const isSaving = ref(false);
const textareaRef = ref<HTMLTextAreaElement | null>(null);
const buckets = ref<Bucket[]>([]);
const selectedBucketId = ref<string | null>(null);

const lastActiveBucket = useLastActiveBucket();

let storingBucket: Promise<void> = Promise.resolve();

function showError(err: unknown) {
  error.value = String(err);
}

function focusInput() {
  textareaRef.value?.focus();
}

/** Refreshes the bucket list and the current last-active bucket. Called on
 * mount and every time the window regains focus, since a bucket may have
 * been created or changed in the main window while this one was hidden. */
async function loadBucketState() {
  // A choice that is still being stored must not be read back as the old one.
  await storingBucket;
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
  loadBucketState().catch(showError);
  // The window is hidden/shown repeatedly by the global hotkey rather than
  // recreated each time, so `onMounted` alone only fires once — refocus
  // the textarea and refresh bucket state every time the window regains
  // OS-level focus too.
  void getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (focused) {
      // The select's own popup can take the window focus for a moment.
      if (!(document.activeElement instanceof HTMLSelectElement)) focusInput();
      loadBucketState().catch(showError);
    }
  });
});

/** Persists the user's choice immediately, independent of whether a
 * prompt actually gets saved this time -- so the next quick-capture
 * defaults to it too. */
function onBucketChange() {
  if (!selectedBucketId.value) return;
  storingBucket = lastActiveBucket.set(selectedBucketId.value).catch(showError);
}

async function hide() {
  error.value = null;
  // So that the next capture starts in the text, whatever was focused.
  focusInput();
  await getCurrentWindow().hide();
}

async function submit() {
  const submitted = text.value;
  if (!submitted.trim() || isSaving.value) return;

  error.value = null;
  isSaving.value = true;
  try {
    await storingBucket;
    await invoke("capture_quick_prompt", { text: submitted.trim() });
    // Keep what was typed while saving.
    if (text.value === submitted) text.value = "";
    saved.value = true;
    setTimeout(() => {
      saved.value = false;
      hide().catch(showError);
    }, SAVED_VISIBLE_MS);
  } catch (err) {
    showError(err);
  } finally {
    isSaving.value = false;
  }
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "Escape") {
    event.preventDefault();
    // The text stays: Escape puts the thought aside, it does not discard it.
    hide().catch(showError);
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
      aria-label="Prompt text"
      aria-describedby="capture-hint"
      placeholder="Capture a thought…"
    />
    <!-- One line that is always there, so nothing moves or overflows. -->
    <div class="capture-box__footer">
      <span role="alert" class="capture-box__error" :title="error ?? undefined">{{ error }}</span>
      <span role="status" class="capture-box__saved">{{ saved ? "Saved ✓" : "" }}</span>
      <span v-show="!error && !saved" id="capture-hint">
        <kbd>Ctrl+Enter</kbd> save · <kbd>Esc</kbd> close, keeps the text ·
        <kbd>Shift+Tab</kbd> bucket
      </span>
    </div>
  </div>
</template>

<style scoped>
.capture-box {
  padding: var(--space-3);
  height: 100vh;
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
  min-height: 0;
  width: 100%;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  padding: var(--space-2);
  background: var(--color-surface);
  font-family: var(--font-mono);
  resize: none;
}

.capture-box__footer {
  height: 1.25rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--text-sm);
  color: var(--color-text-muted);
}

.capture-box__footer kbd {
  font-family: var(--font-mono);
}

.capture-box__error {
  color: var(--color-danger);
}

.capture-box__saved {
  color: var(--color-accent);
}
</style>
