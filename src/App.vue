<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import BucketList from "./components/BucketList.vue";
import ConfirmDialog from "./components/ConfirmDialog.vue";
import PromptList from "./components/PromptList.vue";
import SearchDialog, { type SearchEntry } from "./components/SearchDialog.vue";
import SettingsDialog from "./components/SettingsDialog.vue";
import ShortcutsDialog from "./components/ShortcutsDialog.vue";
import StatusBar from "./components/StatusBar.vue";
import WorkspaceMissing from "./components/WorkspaceMissing.vue";
import { focusSettled, isTextField, useFocusAreas, type Area } from "./composables/useFocusAreas";
import { useClipboardCopy } from "./composables/useClipboardCopy";
import { useMenu, type MenuCommand } from "./composables/useMenu";
import { useSettings } from "./composables/useSettings";
import { useStatus } from "./composables/useStatus";
import { useUpdateCheck } from "./composables/useUpdateCheck";
import { useWorkspace } from "./composables/useWorkspace";
import type { Bucket, Prompt } from "./types/domain";
import { createEdge, type Edge } from "./design/components.mjs";
import { BACKDROP } from "./backdrop";
import { stepFocusedEditor } from "./markdownEditor";

const {
  buckets,
  promptsByBucket,
  selectedBucketId,
  saveError,
  canUndo,
  canRedo,
  initWorkspace,
  reopenWorkspace,
  changeFolder,
  selectBucket,
  loadAllPrompts,
  setCollapsed,
  createBucket,
  renameBucket,
  deleteBucket,
  createPrompt,
  currentText,
  setText,
  saveNow,
  saveAll,
  deletePrompt,
  discardPrompt,
  stepHistory,
  movePrompt,
} = useWorkspace();
const { settings } = useSettings();
const { attempt, notify } = useStatus();
const { copyPrompt } = useClipboardCopy();
const { checkForUpdate } = useUpdateCheck();

const bucketList = ref<InstanceType<typeof BucketList> | null>(null);
const promptList = ref<InstanceType<typeof PromptList> | null>(null);
const shortcutsDialog = ref<InstanceType<typeof ShortcutsDialog> | null>(null);
const searchDialog = ref<InstanceType<typeof SearchDialog> | null>(null);

const settingsDialog = ref<InstanceType<typeof SettingsDialog> | null>(null);
const missingView = ref<InstanceType<typeof WorkspaceMissing> | null>(null);
const deleteDialog = ref<InstanceType<typeof ConfirmDialog> | null>(null);

function isDialogOpen(): boolean {
  const dialogs = [shortcutsDialog, settingsDialog, deleteDialog, searchDialog];
  return dialogs.some((dialog) => dialog.value?.isOpen());
}

const { area, isEditing, focusNextStop } = useFocusAreas(focusArea, isDialogOpen);

const currentPrompts = computed<Prompt[] | undefined>(() =>
  selectedBucketId.value ? promptsByBucket[selectedBucketId.value] : undefined,
);

function focusArea(target: Area) {
  if (missingView.value) missingView.value.focusPane();
  else if (target === "buckets" || !promptList.value) bucketList.value?.focusPane();
  else promptList.value.focusPane();
}

async function onCreateBucket(name: string) {
  await createBucket(name);
  await nextTick();
  // Unless the user already went elsewhere, go on from the new bucket.
  if (area.value === "buckets") bucketList.value?.focusPane();
}

const selectedBucket = computed(() =>
  buckets.value.find((bucket) => bucket.id === selectedBucketId.value),
);

const deleteConsequence = computed(() => {
  const count = currentPrompts.value?.length ?? 0;
  const what = count === 1 ? "The prompt in it is" : `All ${count} prompts in it are`;
  return `${what} deleted as well. You can undo this until you quit promptpad.`;
});

async function onDeleteBucket(bucket: Bucket) {
  // Prompts that are still loading count as "there may be some".
  const isEmpty = currentPrompts.value?.length === 0;
  if (!isEmpty && !(await deleteDialog.value?.ask())) return;
  await deleteBucket(bucket);
  await nextTick();
  focusArea("buckets");
}

/** Prompts that "new" created and that never had any text. */
const untouchedIds = new Set<string>();
let returnToId: string | null = null;

async function onCreate() {
  if (!selectedBucketId.value) {
    bucketList.value?.startCreating();
    return;
  }
  returnToId = promptList.value?.currentId() ?? null;
  const promptId = await createPrompt();
  if (!promptId) return;
  untouchedIds.add(promptId);
  await nextTick();
  promptList.value?.editText(promptId);
}

async function onDuplicate(prompt: Prompt) {
  const promptId = await createPrompt(prompt);
  await nextTick();
  if (promptId) promptList.value?.editText(promptId);
}

/** A new prompt that is left empty goes away again. */
async function onLeaveText(prompt: Prompt) {
  if (!untouchedIds.delete(prompt.id) || currentText(prompt).trim()) return;
  await focusSettled();
  const wasLeftWithEscape = promptList.value?.currentId() === prompt.id;
  await discardPrompt(prompt);
  await nextTick();
  if (wasLeftWithEscape) promptList.value?.focusCard(returnToId);
}

function indexOf(promptId: string): number {
  return currentPrompts.value?.findIndex((prompt) => prompt.id === promptId) ?? -1;
}

async function onDelete(prompt: Prompt) {
  const index = indexOf(prompt.id);
  if (!(await deletePrompt(prompt))) return;
  await nextTick();
  const neighbor = currentPrompts.value?.[index] ?? currentPrompts.value?.[index - 1];
  promptList.value?.focusCard(neighbor?.id ?? null);
}

async function onStepHistory(direction: "undo" | "redo") {
  const before = currentPrompts.value ?? [];
  const step = await stepHistory(direction);
  await nextTick();
  if (!step) return;
  const { promptId } = step;
  if (!promptId) return focusArea("buckets");
  // If the step removed the prompt, go to the one that was above it.
  const above = before[before.findIndex((prompt) => prompt.id === promptId) - 1];
  promptList.value?.focusCard(indexOf(promptId) === -1 ? (above?.id ?? null) : promptId);
}

async function onRetrySave() {
  const isSaved = await saveAll();
  await nextTick();
  if (isSaved) focusArea("prompts");
}

async function onReopenWorkspace() {
  await reopenWorkspace();
  await nextTick();
  focusArea("prompts");
}

/** For the view that replaces the lists while the folder can't be used. */
async function onReplaceFolder() {
  await attempt("The folder was not changed", async () => {
    const result = await changeFolder();
    if (result) notify(result);
  });
  await nextTick();
  focusArea("prompts");
}

const searchEntries = computed<SearchEntry[]>(() =>
  buckets.value.flatMap((bucket) =>
    (promptsByBucket[bucket.id] ?? []).map((prompt) => ({ prompt, bucketName: bucket.name })),
  ),
);

function openSearch() {
  searchDialog.value?.open();
  // Buckets that were never opened have no prompts loaded yet.
  void loadAllPrompts();
}

/** Opens the chosen prompt in its bucket. A collapsed one stays so. */
async function onSearchChoose(prompt: Prompt) {
  if (selectedBucketId.value !== prompt.bucket_id) await selectBucket(prompt.bucket_id);
  await nextTick();
  promptList.value?.focusCard(prompt.id);
}

/** The prompt a menu entry is about: the one that had the focus last. */
function currentPrompt(): Prompt | undefined {
  return currentPrompts.value?.find((prompt) => prompt.id === promptList.value?.currentId());
}

function withPrompt(action: (prompt: Prompt) => unknown) {
  const prompt = currentPrompt();
  if (prompt) return action(prompt);
}

/** In a text, the menu undoes typing, just like Ctrl+Z does there. The
 * prompt editor keeps a history of its own, the fields leave it to the
 * browser. */
function onMenuStep(direction: "undo" | "redo") {
  if (stepFocusedEditor(direction)) return;
  if (isEditing.value) document.execCommand(direction);
  else return onStepHistory(direction);
}

const menuActions: Record<MenuCommand, () => unknown> = {
  "new-prompt": onCreate,
  "new-bucket": () => bucketList.value?.startCreating(),
  settings: () => settingsDialog.value?.open(),
  "quit-app": async () => {
    // Unsaved text keeps the app open; the status bar says why.
    if (await saveAll()) await invoke("quit");
  },
  undo: () => onMenuStep("undo"),
  redo: () => onMenuStep("redo"),
  "copy-prompt": () => withPrompt((prompt) => copyPrompt(prompt, currentText(prompt))),
  "duplicate-prompt": () => withPrompt(onDuplicate),
  "delete-prompt": () => withPrompt(onDelete),
  "rename-bucket": () => bucketList.value?.startRenaming(),
  "delete-bucket": () => selectedBucket.value && onDeleteBucket(selectedBucket.value),
  shortcuts: () => shortcutsDialog.value?.open(),
  search: openSearch,
};

useMenu(
  (command) => {
    if (command === "quit-app" || !isDialogOpen()) void menuActions[command]();
  },
  () => {
    const isReady = settings.value !== null && !settings.value.workspaceProblem;
    const hasPrompt = Boolean(currentPrompts.value?.length);
    return {
      "new-prompt": isReady,
      "new-bucket": isReady,
      search: isReady,
      undo: isEditing.value || canUndo.value,
      redo: isEditing.value || canRedo.value,
      "copy-prompt": hasPrompt,
      "duplicate-prompt": hasPrompt,
      "delete-prompt": hasPrompt,
      "rename-bucket": Boolean(selectedBucket.value),
      "delete-bucket": Boolean(selectedBucket.value),
    };
  },
);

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
    focused.focus();
    focused.scrollIntoView({ block: "nearest" });
  }
}

/** The action for a window-wide key, or null if the key is not one. */
function actionFor(event: KeyboardEvent): (() => unknown) | null {
  const key = event.key.toLowerCase();
  const ctrl = event.ctrlKey || event.metaKey;

  if (key === "," && ctrl) return () => settingsDialog.value?.open();
  if (key === "f1") return () => shortcutsDialog.value?.open();
  // WebKitGTK calls Shift+Tab "Unidentified"; the key code is right.
  if (event.code === "Tab" && !ctrl && !event.altKey) return () => focusNextStop(event.shiftKey ? -1 : 1);
  // Like the close button: the window hides and promptpad keeps running.
  // In a text, Escape stops editing instead.
  const isPlain = !ctrl && !event.altKey && !event.shiftKey;
  if (key === "escape" && isPlain && !isTextField(event.target)) return () => getCurrentWindow().close();
  if (missingView.value) return null;
  if (key === "n" && ctrl && !event.shiftKey) return onCreate;
  // Everything else belongs to the text while there is one being edited.
  if (isTextField(event.target) || event.altKey) return null;

  if (key === (ctrl ? "z" : "u")) return () => onStepHistory(event.shiftKey ? "redo" : "undo");
  if (key === "?" && !ctrl) return () => shortcutsDialog.value?.open();
  if (key === "k" && ctrl && !event.shiftKey) return openSearch;
  return null;
}

function onKeydown(event: KeyboardEvent) {
  if (event.defaultPrevented || isDialogOpen()) return;
  // Should the focus ever get lost, any key brings it back.
  if (document.activeElement === document.body) focusArea(area.value);
  const action = actionFor(event);
  if (!action) return;
  event.preventDefault();
  if (!event.repeat || event.code === "Tab") void action();
}

// The edge tells the situation of the whole window: edit mode is the
// only one so far. The status bar names it in words.
const appRef = ref<HTMLElement | null>(null);
let edge: Edge | undefined;
watch(isEditing, (editing) => edge?.set(editing ? "mode" : "rest"));

onMounted(async () => {
  edge = createEdge(appRef.value!, BACKDROP);
  window.addEventListener("keydown", onKeydown);
  await initWorkspace();
  // In the background: nothing waits for GitHub.
  if (settings.value?.checkForUpdates) void checkForUpdate();
  await nextTick();
  if (document.activeElement === document.body) focusArea("prompts");
});
onUnmounted(() => {
  window.removeEventListener("keydown", onKeydown);
  edge?.destroy();
});
</script>

<template>
  <div ref="appRef" class="app ma-edge-host">
    <WorkspaceMissing
      v-if="settings?.workspaceProblem"
      ref="missingView"
      :path="settings.workspacePath"
      :problem="settings.workspaceProblem"
      @retry="onReopenWorkspace"
      @choose="onReplaceFolder"
    />
    <div v-else class="app__main">
      <BucketList
        ref="bucketList"
        :buckets="buckets"
        :selected-bucket-id="selectedBucketId"
        @select="selectBucket"
        @create="onCreateBucket"
        @rename="renameBucket"
        @delete="onDeleteBucket"
        @to-prompts="focusArea('prompts')"
      />
      <PromptList
        v-if="selectedBucketId"
        ref="promptList"
        :key="selectedBucketId"
        :bucket-name="selectedBucket?.name ?? ''"
        :prompts="currentPrompts"
        :text-of="currentText"
        @create="onCreate"
        @duplicate="onDuplicate"
        @edit="setText"
        @save="(prompt) => saveNow(prompt.id)"
        @leave-text="onLeaveText"
        @delete="onDelete"
        @move="onMove"
        @set-collapsed="setCollapsed"
        @to-buckets="focusArea('buckets')"
      />
      <p v-else class="app__empty">Create a bucket to get started: press n.</p>
    </div>
    <StatusBar
      :is-editing="isEditing"
      :area="area"
      :save-error="saveError"
      @retry-save="onRetrySave"
    />
    <ShortcutsDialog ref="shortcutsDialog" />
    <SearchDialog
      ref="searchDialog"
      :entries="searchEntries"
      :text-of="currentText"
      @choose="onSearchChoose"
    />
    <SettingsDialog ref="settingsDialog" :change-folder="changeFolder" />
    <ConfirmDialog
      ref="deleteDialog"
      :question="`Delete “${selectedBucket?.name}”?`"
      :consequence="deleteConsequence"
      action="Delete bucket"
    />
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
  gap: var(--space-4);
  padding: var(--space-4) var(--space-4) 0;
  /* Without this, flex children with their own scroll areas (PromptList)
     would grow instead of scrolling internally. */
  min-height: 0;
}

.app__empty {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--ink-muted);
}
</style>
