import { ref } from "vue";

// Module-level singleton: the status bar is the one place in the main
// window that reports what happened, good or bad.
const message = ref("");
const error = ref<string | null>(null);
const MESSAGE_VISIBLE_MS = 6000;
let clearTimer: ReturnType<typeof setTimeout> | undefined;

export function useStatus() {
  /** Reports the result of an action; screen readers announce it too. */
  function notify(text: string) {
    message.value = text;
    clearTimeout(clearTimer);
    clearTimer = setTimeout(() => (message.value = ""), MESSAGE_VISIBLE_MS);
  }

  function reportError(failure: string, err: unknown) {
    error.value = `${failure}: ${err}`;
  }

  /** Shows a problem that did not come from something the user just did. */
  function warn(problem: string) {
    error.value = problem;
  }

  /** Runs an action and shows its failure in the status bar. Resolves to
   * whether it succeeded. The next success clears an old failure. */
  async function attempt(failure: string, action: () => Promise<void>): Promise<boolean> {
    try {
      await action();
      error.value = null;
      return true;
    } catch (err) {
      reportError(failure, err);
      return false;
    }
  }

  return { message, error, notify, reportError, warn, attempt };
}
