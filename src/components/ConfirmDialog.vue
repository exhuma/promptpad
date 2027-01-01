<script setup lang="ts">
import { ref } from "vue";

defineProps<{
  /** The question, e.g. `Delete “Inbox”?` */
  question: string;
  /** What happens on "yes", in one or two sentences. */
  consequence: string;
  /** The label of the button that goes ahead. */
  action: string;
}>();

const dialogRef = ref<HTMLDialogElement | null>(null);
let answer: ((isConfirmed: boolean) => void) | undefined;

/** Opens the dialog and resolves to the user's answer. Escape is a no. */
function ask(): Promise<boolean> {
  dialogRef.value!.returnValue = "";
  dialogRef.value!.showModal();
  return new Promise((resolve) => (answer = resolve));
}

function onClose() {
  answer?.(dialogRef.value?.returnValue === "confirm");
  answer = undefined;
}

defineExpose({ ask, isOpen: () => dialogRef.value?.open ?? false });
</script>

<template>
  <dialog
    ref="dialogRef"
    class="confirm ma-dialog"
    role="alertdialog"
    aria-labelledby="confirm-question"
    aria-describedby="confirm-consequence"
    @close="onClose"
  >
    <h2 id="confirm-question" class="confirm__question ma-dialog__title">{{ question }}</h2>
    <p id="confirm-consequence" class="ma-dialog__text">{{ consequence }}</p>
    <form method="dialog" class="ma-dialog__foot">
      <!-- The safe answer has the focus, so a stray Enter does no harm. -->
      <button value="cancel" class="ma-button ma-button--secondary" autofocus>Cancel</button>
      <button value="confirm" class="ma-button ma-button--danger">{{ action }}</button>
    </form>
  </dialog>
</template>

<style scoped>
.confirm__question {
  overflow-wrap: anywhere;
}
</style>
