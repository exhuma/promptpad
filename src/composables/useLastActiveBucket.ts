import { invoke } from "@tauri-apps/api/core";

/**
 * Reads/writes `last_active_bucket_id` (persisted in `workspace.json`) —
 * the single signal the capture window's quick-capture flow relies on to
 * know which bucket a hotkey-captured prompt belongs in.
 */
export function useLastActiveBucket() {
  async function get(): Promise<string | null> {
    return await invoke<string | null>("get_last_active_bucket");
  }

  async function set(bucketId: string): Promise<void> {
    await invoke("set_last_active_bucket", { bucketId });
  }

  return { get, set };
}
