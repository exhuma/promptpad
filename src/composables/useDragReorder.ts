import { ref } from "vue";
import type { Prompt } from "../types/domain";

interface DragState {
  draggingId: string | null;
  overId: string | null;
  overPosition: "before" | "after" | null;
}

/**
 * Headless HTML5 drag-and-drop for a single ordered list of prompts —
 * borrowed native browser behaviour, no DnD library, consistent with Reka
 * UI's "borrowed behaviour, own markup" philosophy.
 *
 * Only ever reports which two neighboring prompt ids a drop landed
 * between; the actual fractional-index math stays server-side in
 * `promptpad_core::position`, so it has exactly one implementation.
 */
export function useDragReorder(
  prompts: () => Prompt[],
  onDrop: (promptId: string, beforeId: string | null, afterId: string | null) => void,
) {
  const state = ref<DragState>({ draggingId: null, overId: null, overPosition: null });

  function onDragStart(promptId: string, event: DragEvent) {
    state.value.draggingId = promptId;
    event.dataTransfer?.setData("text/plain", promptId);
    if (event.dataTransfer) event.dataTransfer.effectAllowed = "move";
  }

  function onDragOver(promptId: string, event: DragEvent) {
    event.preventDefault();
    const target = event.currentTarget as HTMLElement;
    const rect = target.getBoundingClientRect();
    const isAbove = event.clientY - rect.top < rect.height / 2;
    state.value.overId = promptId;
    state.value.overPosition = isAbove ? "before" : "after";
  }

  function onDragLeave(promptId: string) {
    if (state.value.overId === promptId) {
      state.value.overId = null;
      state.value.overPosition = null;
    }
  }

  function handleDrop(promptId: string, event: DragEvent) {
    event.preventDefault();
    const draggingId = state.value.draggingId;
    const overPosition = state.value.overPosition;
    state.value.draggingId = null;
    state.value.overId = null;
    state.value.overPosition = null;

    if (!draggingId || draggingId === promptId) return;

    const list = prompts().filter((p) => p.id !== draggingId);
    const targetIndex = list.findIndex((p) => p.id === promptId);
    if (targetIndex === -1) return;

    const insertIndex = overPosition === "before" ? targetIndex : targetIndex + 1;
    const beforeId = list[insertIndex - 1]?.id ?? null;
    const afterId = list[insertIndex]?.id ?? null;

    onDrop(draggingId, beforeId, afterId);
  }

  function onDragEnd() {
    state.value.draggingId = null;
    state.value.overId = null;
    state.value.overPosition = null;
  }

  return { state, onDragStart, onDragOver, onDragLeave, onDrop: handleDrop, onDragEnd };
}
