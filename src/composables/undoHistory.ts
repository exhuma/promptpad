import { computed, shallowRef } from "vue";

export interface UndoStep {
  /** What was done, for the status bar, e.g. `delete “Fix the login”`. */
  label: string;
  bucketId: string;
  /** Null if the step is about the bucket itself. */
  promptId: string | null;
  undo: () => Promise<void>;
  redo: () => Promise<void>;
}

/** Undo and redo over any number of steps, until the app quits. Text
 * changes are not in here: the text field has its own undo. */
export function createUndoHistory() {
  const done = shallowRef<UndoStep[]>([]);
  const undone = shallowRef<UndoStep[]>([]);
  let isBusy = false;

  function record(step: UndoStep) {
    done.value = [...done.value, step];
    undone.value = [];
  }

  /** Drops the steps of a prompt that should leave no trace. */
  function forget(promptId: string) {
    done.value = done.value.filter((step) => step.promptId !== promptId);
  }

  function clear() {
    done.value = [];
    undone.value = [];
  }

  /** Moves the last step of one stack to the other. A step that fails
   * stays where it is, so the user can try again. */
  async function shift(from: typeof done, to: typeof done, run: (step: UndoStep) => Promise<void>) {
    const step = from.value[from.value.length - 1];
    if (!step || isBusy) return null;
    isBusy = true;
    try {
      await run(step);
      from.value = from.value.slice(0, -1);
      to.value = [...to.value, step];
      return step;
    } finally {
      isBusy = false;
    }
  }

  return {
    canUndo: computed(() => done.value.length > 0),
    canRedo: computed(() => undone.value.length > 0),
    record,
    forget,
    clear,
    undo: () => shift(done, undone, (step) => step.undo()),
    redo: () => shift(undone, done, (step) => step.redo()),
  };
}
