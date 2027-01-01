<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Bucket } from "../types/domain";
import { useLastActiveBucket } from "../composables/useLastActiveBucket";
import { createEdge } from "../design/components.mjs";
import { BACKDROP } from "../backdrop";
import MarkdownEditor from "./MarkdownEditor.vue";

const SAVED_VISIBLE_MS = 600;

const text = ref("");
const error = ref<string | null>(null);
const saved = ref(false);
const isSaving = ref(false);
const editorRef = ref<InstanceType<typeof MarkdownEditor> | null>(null);
const frameRef = ref<HTMLElement | null>(null);
const buckets = ref<Bucket[]>([]);
const selectedBucketId = ref<string | null>(null);

const lastActiveBucket = useLastActiveBucket();

let storingBucket: Promise<void> = Promise.resolve();

function showError(err: unknown) {
  error.value = String(err);
}

function focusInput() {
  editorRef.value?.focus();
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
  // promptpad's backdrop in the margin ties this window to the main one.
  createEdge(frameRef.value!, BACKDROP);
  focusInput();
  loadBucketState().catch(showError);
  // The window is hidden/shown repeatedly by the global hotkey rather than
  // recreated each time, so `onMounted` alone only fires once — refocus
  // the text and refresh bucket state every time the window regains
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

/** Ctrl+Tab / Ctrl+Shift+Tab: picks the next / previous bucket without
 * leaving the text, wrapping around at both ends. */
function cycleBucket(step: 1 | -1) {
  const count = buckets.value.length;
  if (count < 2) return;
  const current = buckets.value.findIndex((b) => b.id === selectedBucketId.value);
  selectedBucketId.value = buckets.value[(current + step + count) % count].id;
  onBucketChange();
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
  } else if (event.code === "Tab" && event.ctrlKey) {
    // `code`, not `key`: WebKitGTK reports a wrong `key` with Shift.
    event.preventDefault();
    cycleBucket(event.shiftKey ? -1 : 1);
  } else if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
    event.preventDefault();
    void submit();
  }
  // Plain Enter is intentionally left alone — it stays a newline, since
  // prompts are multi-line.
}
</script>

<template>
  <div ref="frameRef" class="capture ma-edge-host" @keydown="onKeydown">
    <h1 class="capture__name"><b>promptpad</b> · Quick capture</h1>
    <div class="capture-box">
      <div class="capture-box__target">
        <label for="capture-bucket-select">Adding to</label>
        <select
          id="capture-bucket-select"
          v-model="selectedBucketId"
          class="capture-box__bucket-select ma-input"
          :disabled="buckets.length === 0"
          @change="onBucketChange"
        >
          <option v-if="buckets.length === 0" :value="null">No buckets yet</option>
          <option v-for="bucket in buckets" :key="bucket.id" :value="bucket.id">
            {{ bucket.name }}
          </option>
        </select>
      </div>
      <MarkdownEditor
        ref="editorRef"
        v-model="text"
        class="capture-box__text ma-input"
        label="Prompt text"
        described-by="capture-hint"
        placeholder="Capture a thought…"
      />
      <!-- One line that is always there, so nothing moves or overflows. -->
      <div class="capture-box__footer">
        <span role="alert" class="capture-box__error" :title="error ?? undefined">{{ error }}</span>
        <span role="status" class="capture-box__saved">{{ saved ? "Saved ✓" : "" }}</span>
        <span v-show="!error && !saved" id="capture-hint">
          <kbd>Ctrl+Enter</kbd> save · <kbd>Esc</kbd> close, keeps the text ·
          <kbd>Ctrl+Tab</kbd> bucket
        </span>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* The window has no frame from the system. A border of its own sets it
   off from what is behind it, and the name sits on promptpad's backdrop,
   above the card. */
.capture {
  height: 100vh;
  display: flex;
  flex-direction: column;
  padding: var(--space-1) 10px 10px;
  border: 1px solid var(--line-strong);
  background: var(--surface-100);
}

.capture__name {
  margin: 0;
  padding: var(--space-1) 2px 6px;
  font: 600 12px/16px var(--font-sans);
  letter-spacing: 0.8px;
  text-transform: uppercase;
  color: var(--ink-muted);
}

.capture__name b {
  color: var(--ink);
  font-weight: 600;
}

.capture-box {
  flex: 1;
  min-height: 0;
  padding: var(--space-2) var(--space-3);
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  background: var(--surface-200);
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
}

.capture-box__target {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  color: var(--ink-muted);
}

/* Native select lists are opaque flyouts already, as the rules ask. */
.capture-box__bucket-select {
  flex: 1;
  min-width: 0;
  height: 32px;
  padding: 0 var(--space-2);
}

/* The padding belongs to the text, so that a click into it edits. */
.capture-box__text {
  flex: 1;
  min-height: 0;
  width: 100%;
  height: auto;
  padding: 0;
  overflow: hidden;
}

.capture-box__text:focus-within {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.capture-box__text :deep(.cm-editor) {
  height: 100%;
}

.capture-box__text :deep(.cm-content) {
  padding: var(--space-2) var(--space-3);
}

.capture-box__footer {
  height: 16px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 12px;
  line-height: 16px;
  color: var(--ink-muted);
}

.capture-box__footer kbd {
  font-family: var(--font-mono);
}

.capture-box__error {
  color: var(--critical);
}

.capture-box__saved {
  color: var(--good);
}
</style>
