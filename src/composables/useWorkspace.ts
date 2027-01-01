import { ref, reactive } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Bucket, Prompt } from "../types/domain";
import { promptTitle } from "../promptTitle";
import { createAutosave } from "./autosave";
import { createUndoHistory, type UndoStep } from "./undoHistory";
import { neighborsAt } from "./useDragReorder";
import { useSettings } from "./useSettings";
import { useLastActiveBucket } from "./useLastActiveBucket";
import { useStatus } from "./useStatus";

// Module-level singleton, per Quartermaster's Vue state-management rule
// (no Pinia/Vuex): a ref/reactive defined at module scope, returned from
// a use* function, shared by every component in the main window.
const buckets = ref<Bucket[]>([]);
const promptsByBucket = reactive<Record<string, Prompt[]>>({});
const selectedBucketId = ref<string | null>(null);
let initialized = false;

const history = createUndoHistory();
const lastActiveBucket = useLastActiveBucket();
const { attempt, notify, reportError, warn } = useStatus();
const { settings, loadSettings } = useSettings();

const autosave = createAutosave(async (bucketId, promptId, text) => {
  const saved = await invoke<Prompt>("edit_prompt", { bucketId, promptId, text });
  promptsByBucket[bucketId] = (promptsByBucket[bucketId] ?? []).map((prompt) =>
    prompt.id === promptId ? saved : prompt,
  );
});

async function refreshBuckets() {
  buckets.value = await invoke<Bucket[]>("list_buckets");
}

async function refreshPrompts(bucketId: string) {
  promptsByBucket[bucketId] = await invoke<Prompt[]>("list_prompts", { bucketId });
}

async function selectBucket(bucketId: string): Promise<void> {
  selectedBucketId.value = bucketId;
  await attempt("Could not open the bucket", async () => {
    await refreshPrompts(bucketId);
    // Going quickly through the buckets must not leave an older one behind.
    if (selectedBucketId.value === bucketId) await lastActiveBucket.set(bucketId);
  });
}

/** Loads the prompts of the buckets that were not opened yet, for the
 * search across all buckets. */
async function loadAllPrompts(): Promise<void> {
  const missing = buckets.value.filter((bucket) => !promptsByBucket[bucket.id]);
  await attempt("Could not load the prompts to search", async () => {
    await Promise.all(missing.map((bucket) => refreshPrompts(bucket.id)));
  });
}

async function createBucket(name: string): Promise<void> {
  let created: Bucket | undefined;
  await attempt("Could not create the bucket", async () => {
    created = await invoke<Bucket>("create_bucket", { name });
    await refreshBuckets();
  });
  if (created) await selectBucket(created.id);
}

function archive(bucketId: string, promptId: string) {
  return invoke<void>("archive_prompt", { bucketId, promptId });
}

function restore(bucketId: string, promptId: string) {
  return invoke<void>("restore_prompt", { bucketId, promptId });
}

async function applyBucketName(bucketId: string, name: string) {
  await invoke("rename_bucket", { bucketId, name });
  await refreshBuckets();
}

async function renameBucket(bucket: Bucket, name: string): Promise<void> {
  const { id: bucketId, name: oldName } = bucket;
  await attempt("Could not rename the bucket", async () => {
    await applyBucketName(bucketId, name);
    history.record({
      label: `rename “${oldName}” to “${name}”`,
      bucketId,
      promptId: null,
      undo: () => applyBucketName(bucketId, oldName),
      redo: () => applyBucketName(bucketId, name),
    });
    notify(`Renamed “${oldName}” to “${name}”`);
  });
}

/** Archives a bucket. If it was open, the one that takes its place in the
 * list opens instead. */
async function archiveBucket(bucketId: string) {
  const index = buckets.value.findIndex((bucket) => bucket.id === bucketId);
  await invoke("archive_bucket", { bucketId });
  await refreshBuckets();
  if (selectedBucketId.value !== bucketId) return;

  const next = buckets.value[index] ?? buckets.value[index - 1];
  if (next) await selectBucket(next.id);
  else selectedBucketId.value = null;
}

async function restoreBucket(bucketId: string) {
  await invoke("restore_bucket", { bucketId });
  await refreshBuckets();
}

/** "Delete" for the user, with everything in it; the data is only
 * archived. */
async function deleteBucket(bucket: Bucket): Promise<void> {
  const prompts = promptsByBucket[bucket.id] ?? [];
  const saved = await Promise.all(prompts.map((prompt) => autosave.flush(prompt.id)));
  // The status bar already reports a failed save; keep the bucket then.
  if (saved.includes(false)) return;

  await attempt("Could not delete the bucket", async () => {
    await archiveBucket(bucket.id);
    history.record({
      label: `delete bucket “${bucket.name}”`,
      bucketId: bucket.id,
      promptId: null,
      undo: () => restoreBucket(bucket.id),
      redo: () => archiveBucket(bucket.id),
    });
    notify(`Deleted bucket “${bucket.name}”, u to undo`);
  });
}

/** Creates a prompt at the end of the bucket or, as a duplicate, right
 * below `original`. Resolves to its id, or null if that failed. */
async function createPrompt(original?: Prompt): Promise<string | null> {
  const bucketId = selectedBucketId.value;
  if (!bucketId) return null;
  const text = original ? autosave.currentText(original) : "";
  let created: Prompt | undefined;

  await attempt("Could not create the prompt", async () => {
    created = await invoke<Prompt>("create_prompt", { bucketId, text });
    const promptId = created.id;
    history.record({
      label: original ? `duplicate “${promptTitle(text)}”` : "new prompt",
      bucketId,
      promptId,
      undo: async () => {
        if (!(await autosave.flush(promptId))) throw "its text is not saved yet";
        await archive(bucketId, promptId);
      },
      redo: () => restore(bucketId, promptId),
    });
    if (original) {
      const prompts = promptsByBucket[bucketId];
      const below = prompts.findIndex((prompt) => prompt.id === original.id) + 1;
      const place = neighborsAt(prompts, promptId, below);
      await invoke("move_prompt", { bucketId, promptId, ...place });
      notify(`Duplicated “${promptTitle(text)}”`);
    }
  });
  await attempt("Could not reload the prompts", () => refreshPrompts(bucketId));
  return created?.id ?? null;
}

/** "Delete" for the user; the data is only archived. Resolves to whether
 * the prompt is gone. */
async function deletePrompt(prompt: Prompt): Promise<boolean> {
  const { id: promptId, bucket_id: bucketId } = prompt;
  const title = promptTitle(autosave.currentText(prompt));
  // The status bar already reports a failed save; keep the prompt then.
  if (!(await autosave.flush(promptId))) return false;
  return await attempt("Could not delete the prompt", async () => {
    await archive(bucketId, promptId);
    history.record({
      label: `delete “${title}”`,
      bucketId,
      promptId,
      undo: () => restore(bucketId, promptId),
      redo: () => archive(bucketId, promptId),
    });
    notify(`Deleted “${title}”, u to undo`);
    await refreshPrompts(bucketId);
  });
}

/** Removes a new prompt that was left empty, without a trace in the UI. */
async function discardPrompt(prompt: Prompt): Promise<void> {
  await attempt("Could not discard the empty prompt", async () => {
    if (!(await autosave.flush(prompt.id))) return;
    await archive(prompt.bucket_id, prompt.id);
    history.forget(prompt.id);
    await refreshPrompts(prompt.bucket_id);
  });
}

async function movePrompt(
  promptId: string,
  beforeId: string | null,
  afterId: string | null,
): Promise<void> {
  const bucketId = selectedBucketId.value;
  if (!bucketId) return;
  const oldList = promptsByBucket[bucketId];
  const oldIndex = oldList.findIndex((prompt) => prompt.id === promptId);
  const oldPlace = neighborsAt(oldList, promptId, oldIndex);
  const newPlace = { beforeId, afterId };

  await attempt("Could not move the prompt", async () => {
    await invoke("move_prompt", { bucketId, promptId, ...newPlace });
    history.record({
      label: `move “${promptTitle(autosave.currentText(oldList[oldIndex]))}”`,
      bucketId,
      promptId,
      undo: () => invoke("move_prompt", { bucketId, promptId, ...oldPlace }),
      redo: () => invoke("move_prompt", { bucketId, promptId, ...newPlace }),
    });
    await refreshPrompts(bucketId);
    const prompts = promptsByBucket[bucketId];
    const place = prompts.findIndex((prompt) => prompt.id === promptId) + 1;
    notify(`Moved to ${place} of ${prompts.length}`);
  });
}

/** Collapses or expands prompts of the open bucket. View state: it is not an
 * edit, so it stays out of the undo history and the status bar. */
async function setCollapsed(promptIds: string[], collapsed: boolean): Promise<void> {
  const bucketId = selectedBucketId.value;
  if (!bucketId) return;
  await attempt("Could not save the collapsed state", async () => {
    await invoke("set_prompts_collapsed", { bucketId, promptIds, collapsed });
    for (const prompt of promptsByBucket[bucketId] ?? []) {
      if (promptIds.includes(prompt.id)) prompt.collapsed = collapsed;
    }
  });
}

/** Undoes or redoes one step and shows the bucket it happened in. Resolves
 * to that step, or null if nothing was done. */
async function stepHistory(direction: "undo" | "redo"): Promise<UndoStep | null> {
  let step: UndoStep | null = null;
  await attempt(`Could not ${direction}`, async () => {
    step = await history[direction]();
  });
  // TypeScript does not see the assignment inside the callback.
  const finished = step as UndoStep | null;
  if (!finished) return null;
  notify(`${direction === "undo" ? "Undone" : "Redone"}: ${finished.label}`);
  // Redoing the delete of a bucket leaves nothing to show.
  const exists = buckets.value.some((bucket) => bucket.id === finished.bucketId);
  if (exists) await selectBucket(finished.bucketId);
  return finished;
}

/** Shows the workspace that the settings point to, if it is available. */
async function loadWorkspace(): Promise<void> {
  history.clear();
  selectedBucketId.value = null;
  buckets.value = [];
  for (const bucketId of Object.keys(promptsByBucket)) delete promptsByBucket[bucketId];

  let initial: string | null = null;
  await attempt("Could not open the workspace", async () => {
    await loadSettings();
    if (!settings.value || settings.value.workspaceProblem) return;
    await refreshBuckets();
    const remembered = await lastActiveBucket.get();
    initial = remembered ?? buckets.value[0]?.id ?? null;
  });
  if (initial) await selectBucket(initial);
}

/** Tries again to open a storage folder that was missing. */
async function reopenWorkspace(): Promise<void> {
  await attempt("Still not available", () => invoke("reopen_workspace"));
  // Also after a failure, since the reason may be another one now.
  await loadSettings();
  if (!settings.value?.workspaceProblem) await loadWorkspace();
}

/** Lets the user choose another storage folder. Resolves to what happened,
 * or null if they changed their mind. Throws if it failed. */
async function changeFolder(): Promise<string | null> {
  const path = await invoke<string | null>("pick_folder");
  if (!path) return null;
  if (!(await autosave.flushAll())) throw "some text is not saved yet";

  const oldPath = settings.value?.workspacePath;
  const arrival = await invoke<"copied" | "opened" | "empty">("change_workspace", { path });
  await loadWorkspace();
  return {
    copied: `Your data was copied to the new folder. The old one is still there as a backup. Once you have seen that everything arrived, you can delete it: ${oldPath}`,
    opened: `The new folder already contained promptpad data, which you see now. Nothing was copied. Your previous data is still in ${oldPath}`,
    empty: "promptpad now uses the new folder. It is still empty.",
  }[arrival];
}

/** Idempotent — safe to call from every component that mounts, only the
 * first call does anything. */
async function initWorkspace(): Promise<void> {
  if (initialized) return;
  initialized = true;

  await loadWorkspace();
  // A prompt captured via the global hotkey (or edited/moved/copied
  // elsewhere) lands here, so an already-open main window stays current
  // without the user manually reloading.
  await attempt("Could not watch for new prompts", async () => {
    await listen<string>("prompts-changed", (event) => {
      refreshPrompts(event.payload).catch((err) =>
        reportError("Could not reload the prompts", err),
      );
    });
  });
  if (!settings.value?.workspaceProblem) settings.value?.problems.forEach(warn);
}

export function useWorkspace() {
  return {
    buckets,
    promptsByBucket,
    selectedBucketId,
    canUndo: history.canUndo,
    canRedo: history.canRedo,
    saveError: autosave.saveError,
    currentText: autosave.currentText,
    setText: autosave.setText,
    saveNow: autosave.flush,
    saveAll: autosave.flushAll,
    initWorkspace,
    reopenWorkspace,
    changeFolder,
    selectBucket,
    loadAllPrompts,
    createBucket,
    renameBucket,
    deleteBucket,
    createPrompt,
    deletePrompt,
    discardPrompt,
    stepHistory,
    movePrompt,
    setCollapsed,
  };
}
