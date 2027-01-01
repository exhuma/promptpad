import type { Ref } from "vue";
import { createDialog, type Dialog } from "../design/components.mjs";
import { BACKDROP } from "../backdrop";

/**
 * Opens and closes a `ma-dialog` so that it builds itself from the pieces
 * of promptpad's backdrop, starting at the button that opened it. Escape
 * closes it the same way. Close it through `close()`, not with a
 * `<form method="dialog">`, which would skip the closing.
 */
export function useBackdropDialog(dialogRef: Ref<HTMLDialogElement | null>) {
  let dialog: Dialog | undefined;

  function controller(): Dialog | undefined {
    if (!dialog && dialogRef.value) dialog = createDialog(dialogRef.value, BACKDROP);
    return dialog;
  }

  return {
    /** Opens the dialog. *from* is the element that was used, by default
     * the one with the focus. */
    open: (from?: Element | null) => controller()?.open(from ?? document.activeElement),
    /** Closes it. *value* becomes the dialog's returnValue. */
    close: (value?: string) => controller()?.close(value),
    isOpen: () => dialogRef.value?.open ?? false,
  };
}
