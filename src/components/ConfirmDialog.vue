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
    class="confirm"
    role="alertdialog"
    aria-labelledby="confirm-question"
    aria-describedby="confirm-consequence"
    @close="onClose"
  >
    <h2 id="confirm-question" class="confirm__question">{{ question }}</h2>
    <p id="confirm-consequence">{{ consequence }}</p>
    <form method="dialog" class="confirm__buttons">
      <!-- The safe answer has the focus, so a stray Enter does no harm. -->
      <button value="cancel" class="confirm__button" autofocus>Cancel</button>
      <button value="confirm" class="confirm__button confirm__button--danger">{{ action }}</button>
    </form>
  </dialog>
</template>

<style scoped>
.confirm {
  max-width: 26rem;
  padding: var(--space-6);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  background: var(--color-bg);
  color: var(--color-text);
}

.confirm::backdrop {
  background: rgb(0 0 0 / 40%);
}

.confirm__question {
  margin: 0 0 var(--space-2);
  font-size: var(--text-lg);
  overflow-wrap: anywhere;
}

.confirm__buttons {
  display: flex;
  justify-content: flex-end;
  gap: var(--space-2);
}

.confirm__button {
  padding: var(--space-2) var(--space-3);
  background: transparent;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  cursor: pointer;
}

.confirm__button--danger {
  background: var(--color-danger);
  border-color: var(--color-danger);
  color: var(--color-accent-contrast);
}
</style>
