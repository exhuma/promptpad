import { ref } from "vue";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { invoke } from "@tauri-apps/api/core";
import type { Prompt } from "../types/domain";
import { promptTitle } from "../promptTitle";
import { useStatus } from "./useStatus";

// Module-level singleton: at most one prompt shows a "Copied" indicator at
// a time, shared across every PromptCard in the main window.
const copiedPromptId = ref<string | null>(null);
let clearTimer: ReturnType<typeof setTimeout> | undefined;

export function useClipboardCopy() {
  const { attempt, notify } = useStatus();

  /** `text` is what the user sees, which can be newer than `prompt.text`
   * while an autosave is pending. */
  async function copyPrompt(prompt: Prompt, text: string): Promise<void> {
    const copied = await attempt("Could not copy the prompt", () => writeText(text));
    if (!copied) return;
    notify(`Copied “${promptTitle(text)}”`);

    copiedPromptId.value = prompt.id;
    if (clearTimer) clearTimeout(clearTimer);
    clearTimer = setTimeout(() => {
      copiedPromptId.value = null;
    }, 1500);

    // Only records a PromptCopied event — does not mutate the prompt
    // itself. The "Copied" indicator above is purely transient UI state.
    await attempt("Could not record the copy", () =>
      invoke("copy_prompt", { bucketId: prompt.bucket_id, promptId: prompt.id }),
    );
  }

  return { copiedPromptId, copyPrompt };
}
