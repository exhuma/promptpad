import { ref, reactive } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Bucket, Prompt } from "../types/domain";
import { useLastActiveBucket } from "./useLastActiveBucket";

// Module-level singleton, per Quartermaster's Vue state-management rule
// (no Pinia/Vuex): a ref/reactive defined at module scope, returned from
// a use* function, shared by every component in the main window.
const buckets = ref<Bucket[]>([]);
const promptsByBucket = reactive<Record<string, Prompt[]>>({});
const selectedBucketId = ref<string | null>(null);
const workspacePath = ref<string | null>(null);
let initialized = false;

const lastActiveBucket = useLastActiveBucket();

async function refreshBuckets() {
  buckets.value = await invoke<Bucket[]>("list_buckets");
}

async function refreshPrompts(bucketId: string) {
  promptsByBucket[bucketId] = await invoke<Prompt[]>("list_prompts", { bucketId });
}

async function selectBucket(bucketId: string) {
  selectedBucketId.value = bucketId;
  await lastActiveBucket.set(bucketId);
  await refreshPrompts(bucketId);
}

async function createBucket(name: string): Promise<void> {
  const bucket = await invoke<Bucket>("create_bucket", { name });
  await refreshBuckets();
  await selectBucket(bucket.id);
}

async function createPrompt(text: string): Promise<void> {
  if (!selectedBucketId.value) return;
  await invoke<Prompt>("create_prompt", { bucketId: selectedBucketId.value, text });
  await refreshPrompts(selectedBucketId.value);
}

async function editPrompt(promptId: string, text: string): Promise<void> {
  if (!selectedBucketId.value) return;
  await invoke<Prompt>("edit_prompt", {
    bucketId: selectedBucketId.value,
    promptId,
    text,
  });
  await refreshPrompts(selectedBucketId.value);
}

async function archivePrompt(promptId: string): Promise<void> {
  if (!selectedBucketId.value) return;
  await invoke("archive_prompt", {
    bucketId: selectedBucketId.value,
    promptId,
  });
  await refreshPrompts(selectedBucketId.value);
}

async function movePrompt(
  promptId: string,
  beforeId: string | null,
  afterId: string | null,
): Promise<void> {
  if (!selectedBucketId.value) return;
  await invoke<Prompt>("move_prompt", {
    bucketId: selectedBucketId.value,
    promptId,
    beforeId,
    afterId,
  });
  await refreshPrompts(selectedBucketId.value);
}

/** Idempotent — safe to call from every component that mounts, only the
 * first call does anything. */
async function initWorkspace(): Promise<void> {
  if (initialized) return;
  initialized = true;

  workspacePath.value = await invoke<string>("get_workspace_path");
  await refreshBuckets();

  const remembered = await lastActiveBucket.get();
  const initial = remembered ?? buckets.value[0]?.id ?? null;
  if (initial) {
    await selectBucket(initial);
  }

  // A prompt captured via the global hotkey (or edited/moved/copied
  // elsewhere) lands here, so an already-open main window stays current
  // without the user manually reloading.
  await listen<string>("prompts-changed", (event) => {
    void refreshPrompts(event.payload);
  });
}

export function useWorkspace() {
  return {
    buckets,
    promptsByBucket,
    selectedBucketId,
    workspacePath,
    initWorkspace,
    selectBucket,
    createBucket,
    createPrompt,
    editPrompt,
    archivePrompt,
    movePrompt,
  };
}
