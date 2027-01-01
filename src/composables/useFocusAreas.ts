import { onMounted, onUnmounted, ref } from "vue";

/** The parts of the main window, marked with `data-area` in the markup. */
export type Area = "buckets" | "prompts" | "status";

/** Whether the keys go to a text: a field, or the Markdown editor, which
 * edits an element that is content-editable. */
export function isTextField(target: EventTarget | null): boolean {
  if (target instanceof HTMLTextAreaElement || target instanceof HTMLInputElement) return true;
  return target instanceof HTMLElement && target.isContentEditable;
}

/** Resolves once a change of focus is complete. On a click, the browser
 * runs promise callbacks between "blur" and "focus", so nextTick() would be
 * too early. */
export function focusSettled(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve));
}

/**
 * Knows where the keyboard focus is and never lets it get lost.
 *
 * The app is in edit mode exactly while a text field has the focus; there
 * is no separate flag that could disagree with what the keys do.
 *
 * `refocus` is called when the focused element disappeared or the user
 * clicked on nothing, since single-key commands need a focus.
 */
export function useFocusAreas(refocus: (area: Area) => void, isDialogOpen: () => boolean) {
  const area = ref<Area>("prompts");
  const isEditing = ref(false);

  function onFocusIn(event: FocusEvent) {
    const target = event.target as HTMLElement;
    isEditing.value = isTextField(target);
    const name = target.closest<HTMLElement>("[data-area]")?.dataset.area;
    if (name) area.value = name as Area;
  }

  async function onFocusOut() {
    await focusSettled();
    // Something else has the focus by now, or only the window lost it.
    if (document.activeElement !== document.body) return;
    isEditing.value = false;
    if (document.hasFocus() && !isDialogOpen()) refocus(area.value);
  }

  /** Tab: go to the next stop, and from the last one back to the first.
   * Done by hand because the engines differ at the end of the page. */
  function focusNextStop(step: 1 | -1) {
    const stops = [
      ...document.querySelectorAll<HTMLElement>(
        '[data-area] :is([tabindex="0"], button:not([tabindex]), input)',
      ),
    ];
    const current = stops.findIndex((stop) => stop.contains(document.activeElement));
    const start = current === -1 && step === -1 ? 0 : current;
    stops[(start + step + stops.length) % stops.length]?.focus();
  }

  onMounted(() => {
    document.addEventListener("focusin", onFocusIn);
    document.addEventListener("focusout", onFocusOut);
  });
  onUnmounted(() => {
    document.removeEventListener("focusin", onFocusIn);
    document.removeEventListener("focusout", onFocusOut);
  });

  return { area, isEditing, focusNextStop };
}
