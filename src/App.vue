<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from "vue";
import BucketList from "./components/BucketList.vue";
import PromptList from "./components/PromptList.vue";
import ShortcutsDialog from "./components/ShortcutsDialog.vue";
import StatusBar from "./components/StatusBar.vue";
import { useWorkspace } from "./composables/useWorkspace";
import type { Prompt } from "./types/domain";

const {
  buckets,
  promptsByBucket,
  selectedBucketId,
  workspacePath,
  saveError,
  lastDeleted,
  initWorkspace,
  selectBucket,
  createBucket,
  createPrompt,
  currentText,
  setText,
  saveNow,
  retrySaves,
  deletePrompt,
  undoDelete,
  movePrompt,
} = useWorkspace();

const bucketList = ref<InstanceType<typeof BucketList> | null>(null);
const promptList = ref<InstanceType<typeof PromptList> | null>(null);
const statusBar = ref<InstanceType<typeof StatusBar> | null>(null);
const shortcutsDialog = ref<InstanceType<typeof ShortcutsDialog> | null>(null);

const currentPrompts = computed<Prompt[]>(() =>
  selectedBucketId.value ? (promptsByBucket[selectedBucketId.value] ?? []) : [],
);

async function onCreateBucket(name: string) {
  await createBucket(name);
  await nextTick();
  // The name field is gone. Unless the user already went elsewhere, go on
  // from the new bucket instead of losing the keyboard position.
  if (document.activeElement === document.body) bucketList.value?.focusPane();
}

async function newPrompt() {
  if (!selectedBucketId.value) {
    bucketList.value?.startCreating();
    return;
  }
  const promptId = await createPrompt("");
  await nextTick();
  if (promptId) promptList.value?.focusText(promptId);
}

async function onDelete(prompt: Prompt) {
  const index = currentPrompts.value.findIndex((p) => p.id === prompt.id);
  if (!(await deletePrompt(prompt))) return;
  await nextTick();
  const neighbor = currentPrompts.value[index] ?? currentPrompts.value[index - 1];
  // The card, not its text field: Ctrl+Z then undoes the delete.
  promptList.value?.focusCard(neighbor?.id ?? null);
}

async function onUndoDelete() {
  const promptId = await undoDelete();
  await nextTick();
  if (promptId) promptList.value?.focusCard(promptId);
}

async function onRetrySave() {
  await retrySaves();
  await nextTick();
  // The button is gone after a success; don't lose the keyboard position.
  if (document.activeElement === document.body) promptList.value?.focusPane();
}

let isMoving = false;
async function onMove(promptId: string, beforeId: string | null, afterId: string | null) {
  // A held key repeats faster than the list reloads.
  if (isMoving) return;
  isMoving = true;
  const focused = document.activeElement;
  await movePrompt(promptId, beforeId, afterId);
  await nextTick();
  isMoving = false;
  // Reordering the DOM drops the focus of the element that moved.
  if (focused instanceof HTMLElement && focused.isConnected) {
    if (document.activeElement === document.body) focused.focus();
    focused.scrollIntoView({ block: "nearest" });
  }
}

/** F6: go round the areas of the window, as in browsers and editors. */
function focusNextPane(step: 1 | -1) {
  const panes = [bucketList.value, promptList.value, statusBar.value].filter((p) => p !== null);
  const current = panes.findIndex((pane) => pane.$el.contains(document.activeElement));
  const next = current === -1 ? 0 : (current + step + panes.length) % panes.length;
  panes[next].focusPane();
}

function isTextField(target: EventTarget | null): boolean {
  return target instanceof HTMLTextAreaElement || target instanceof HTMLInputElement;
}

/** The action for a window-wide shortcut, or null if the key is not one. */
function shortcutFor(event: KeyboardEvent): (() => unknown) | null {
  if (event.key === "F1") return () => shortcutsDialog.value?.open();
  if (event.key === "F6") return () => focusNextPane(event.shiftKey ? -1 : 1);

  if (!(event.ctrlKey || event.metaKey) || event.altKey) return null;
  const key = event.key.toLowerCase();
  if (key === "n") return event.shiftKey ? () => bucketList.value?.startCreating() : newPrompt;
  // In a text field Ctrl+Z belongs to the text.
  if (key === "z" && !event.shiftKey && lastDeleted.value && !isTextField(event.target)) {
    return onUndoDelete;
  }
  return null;
}

function onKeydown(event: KeyboardEvent) {
  if (event.defaultPrevented || shortcutsDialog.value?.isOpen()) return;
  const action = shortcutFor(event);
  if (!action) return;
  event.preventDefault();
  if (!event.repeat) void action();
}

onMounted(() => {
  void initWorkspace();
  window.addEventListener("keydown", onKeydown);
});
onUnmounted(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <div class="app">
    <div class="app__main">
      <BucketList
        ref="bucketList"
        :buckets="buckets"
        :selected-bucket-id="selectedBucketId"
        @select="selectBucket"
        @create="onCreateBucket"
      />
      <PromptList
        v-if="selectedBucketId"
        ref="promptList"
        :key="selectedBucketId"
        :prompts="currentPrompts"
        :text-of="currentText"
        @create="newPrompt"
        @edit="setText"
        @leave="(prompt) => saveNow(prompt.id)"
        @delete="onDelete"
        @move="onMove"
      />
      <p v-else class="app__empty">Create a bucket to get started (Ctrl+Shift+N).</p>
    </div>
    <StatusBar
      ref="statusBar"
      :workspace-path="workspacePath"
      :save-error="saveError"
      :can-undo="lastDeleted !== null"
      @retry-save="onRetrySave"
      @undo="onUndoDelete"
      @show-shortcuts="shortcutsDialog?.open()"
    />
    <ShortcutsDialog ref="shortcutsDialog" />
  </div>
</template>

<style scoped>
.app {
  display: flex;
  flex-direction: column;
  height: 100vh;
}

.app__main {
  display: flex;
  flex: 1;
  /* Without this, flex children with their own scroll areas (PromptList)
     would grow instead of scrolling internally. */
  min-height: 0;
}

.app__empty {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-text-muted);
}
</style>
