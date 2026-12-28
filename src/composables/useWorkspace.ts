import { ref, reactive } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Bucket, Prompt } from "../types/domain";
import { createAutosave } from "./autosave";
import { useLastActiveBucket } from "./useLastActiveBucket";
import { useStatus } from "./useStatus";

// Module-level singleton, per Quartermaster's Vue state-management rule
// (no Pinia/Vuex): a ref/reactive defined at module scope, returned from
// a use* function, shared by every component in the main window.
const buckets = ref<Bucket[]>([]);
const promptsByBucket = reactive<Record<string, Prompt[]>>({});
const selectedBucketId = ref<string | null>(null);
const workspacePath = ref<string | null>(null);
let initialized = false;

const lastActiveBucket = useLastActiveBucket();
const { attempt, reportError } = useStatus();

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
    await lastActiveBucket.set(bucketId);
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

async function createPrompt(text: string): Promise<void> {
  const bucketId = selectedBucketId.value;
  if (!bucketId) return;
  await attempt("Could not create the prompt", async () => {
    await invoke<Prompt>("create_prompt", { bucketId, text });
    await refreshPrompts(bucketId);
  });
}

async function archivePrompt(prompt: Prompt): Promise<void> {
  // The status bar already reports a failed save; keep the prompt then.
  if (!(await autosave.flush(prompt.id))) return;
  await attempt("Could not delete the prompt", async () => {
    await invoke("archive_prompt", { bucketId: prompt.bucket_id, promptId: prompt.id });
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
  await attempt("Could not move the prompt", async () => {
    await invoke<Prompt>("move_prompt", { bucketId, promptId, beforeId, afterId });
    await refreshPrompts(bucketId);
  });
}

/** Idempotent — safe to call from every component that mounts, only the
 * first call does anything. */
async function initWorkspace(): Promise<void> {
  if (initialized) return;
  initialized = true;

  let initial: string | null = null;
  await attempt("Could not open the workspace", async () => {
    workspacePath.value = await invoke<string>("get_workspace_path");
    await refreshBuckets();

    // A prompt captured via the global hotkey (or edited/moved/copied
    // elsewhere) lands here, so an already-open main window stays current
    // without the user manually reloading.
    await listen<string>("prompts-changed", (event) => {
      refreshPrompts(event.payload).catch((err) =>
        reportError("Could not reload the prompts", err),
      );
    });

    const remembered = await lastActiveBucket.get();
    initial = remembered ?? buckets.value[0]?.id ?? null;
  });
  if (initial) await selectBucket(initial);
}

export function useWorkspace() {
  return {
    buckets,
    promptsByBucket,
    selectedBucketId,
    workspacePath,
    saveError: autosave.saveError,
    currentText: autosave.currentText,
    setText: autosave.setText,
    saveNow: autosave.flush,
    retrySaves: autosave.retryAll,
    initWorkspace,
    selectBucket,
    createBucket,
    createPrompt,
    archivePrompt,
    movePrompt,
  };
}
