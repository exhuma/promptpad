import { computed, reactive } from "vue";
import type { Prompt } from "../types/domain";

const SAVE_DELAY_MS = 600;

interface UnsavedText {
  bucketId: string;
  text: string;
  /** Why the last attempt to save this text failed, if it did. */
  error: string | null;
}

/**
 * Owns prompt text from the first keystroke until it is on disk. Because
 * the text lives here and not in a component, a reload of the list, a
 * bucket switch or a failed save can never drop what the user typed.
 *
 * `save` must store the text and update the in-memory prompt before it
 * resolves, since the text is forgotten here right after.
 */
export function createAutosave(
  save: (bucketId: string, promptId: string, text: string) => Promise<void>,
) {
  const unsaved = reactive<Record<string, UnsavedText>>({});
  const timers = new Map<string, ReturnType<typeof setTimeout>>();
  const running = new Map<string, Promise<void>>();

  const saveError = computed(
    () => Object.values(unsaved).find((entry) => entry.error)?.error ?? null,
  );

  /** What the user sees: the unsaved text if there is one. */
  function currentText(prompt: Prompt): string {
    return unsaved[prompt.id]?.text ?? prompt.text;
  }

  function setText(prompt: Prompt, text: string) {
    const error = unsaved[prompt.id]?.error ?? null;
    unsaved[prompt.id] = { bucketId: prompt.bucket_id, text, error };
    clearTimeout(timers.get(prompt.id));
    timers.set(
      prompt.id,
      setTimeout(() => void flush(prompt.id), SAVE_DELAY_MS),
    );
  }

  /** Saves now instead of after the delay. Resolves to whether the prompt
   * has no unsaved text left. */
  async function flush(promptId: string): Promise<boolean> {
    clearTimeout(timers.get(promptId));
    timers.delete(promptId);
    // One save at a time per prompt, so an older text can't land last.
    if (!running.has(promptId)) {
      running.set(
        promptId,
        saveUntilCurrent(promptId).finally(() => running.delete(promptId)),
      );
    }
    await running.get(promptId);
    return !(promptId in unsaved);
  }

  async function saveUntilCurrent(promptId: string) {
    while (unsaved[promptId]) {
      const { bucketId, text } = unsaved[promptId];
      try {
        await save(bucketId, promptId, text);
      } catch (err) {
        unsaved[promptId].error = String(err);
        return;
      }
      // Typed on during the save? Then go round again.
      if (unsaved[promptId].text === text) delete unsaved[promptId];
    }
  }

  /** Saves everything now, also what failed before. Resolves to whether no
   * unsaved text is left. */
  async function flushAll(): Promise<boolean> {
    await Promise.all(Object.keys(unsaved).map(flush));
    return Object.keys(unsaved).length === 0;
  }

  return { saveError, currentText, setText, flush, flushAll };
}
