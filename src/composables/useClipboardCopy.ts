import { ref } from "vue";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { invoke } from "@tauri-apps/api/core";
import type { Prompt } from "../types/domain";

// Module-level singleton: at most one prompt shows a "Copied" indicator at
// a time, shared across every PromptCard in the main window.
const copiedPromptId = ref<string | null>(null);
let clearTimer: ReturnType<typeof setTimeout> | undefined;

export function useClipboardCopy() {
  async function copyPrompt(prompt: Prompt): Promise<void> {
    await writeText(prompt.text);
    // Only records a PromptCopied event — does not mutate the prompt
    // itself. The "Copied" indicator below is purely transient UI state.
    await invoke("copy_prompt", { bucketId: prompt.bucket_id, promptId: prompt.id });

    copiedPromptId.value = prompt.id;
    if (clearTimer) clearTimeout(clearTimer);
    clearTimer = setTimeout(() => {
      copiedPromptId.value = null;
    }, 1500);
  }

  return { copiedPromptId, copyPrompt };
}
