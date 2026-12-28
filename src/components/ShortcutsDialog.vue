<script setup lang="ts">
import { ref } from "vue";

const dialogRef = ref<HTMLDialogElement | null>(null);

const shortcuts: { keys: string; action: string }[] = [
  { keys: "Ctrl+N", action: "New prompt" },
  { keys: "Ctrl+Shift+N", action: "New bucket" },
  { keys: "Ctrl+↑ / Ctrl+↓", action: "Go to the previous / next prompt" },
  { keys: "Alt+↑ / Alt+↓", action: "Move the prompt up / down" },
  { keys: "Ctrl+Shift+C", action: "Copy the prompt" },
  { keys: "Ctrl+Shift+Backspace", action: "Delete the prompt" },
  { keys: "Ctrl+Z", action: "Undo the delete (outside a text field)" },
  { keys: "↑ / ↓", action: "Go through the buckets (in the bucket list)" },
  { keys: "F6 / Shift+F6", action: "Next / previous area: buckets, prompts, status bar" },
  { keys: "Ctrl+Shift+Space", action: "Quick capture, from any application" },
  { keys: "F1", action: "Show this list" },
];

// The native modal dialog traps focus, closes on Escape and gives the
// focus back to where it was.
defineExpose({
  open: () => {
    if (!dialogRef.value?.open) dialogRef.value?.showModal();
  },
  isOpen: () => dialogRef.value?.open ?? false,
});
</script>

<template>
  <dialog ref="dialogRef" class="shortcuts" aria-labelledby="shortcuts-title">
    <h2 id="shortcuts-title" class="shortcuts__title">Keyboard shortcuts</h2>
    <dl class="shortcuts__list">
      <template v-for="shortcut in shortcuts" :key="shortcut.keys">
        <dt>
          <kbd>{{ shortcut.keys }}</kbd>
        </dt>
        <dd>{{ shortcut.action }}</dd>
      </template>
    </dl>
    <form method="dialog">
      <button class="shortcuts__close" autofocus>Close</button>
    </form>
  </dialog>
</template>

<style scoped>
.shortcuts {
  padding: var(--space-6);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  background: var(--color-bg);
  color: var(--color-text);
}

.shortcuts::backdrop {
  background: rgb(0 0 0 / 40%);
}

.shortcuts__title {
  margin: 0 0 var(--space-4);
  font-size: var(--text-lg);
}

.shortcuts__list {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: var(--space-2) var(--space-6);
  margin: 0 0 var(--space-4);
}

.shortcuts__list dd {
  margin: 0;
}

.shortcuts__list kbd {
  font-family: var(--font-mono);
  font-size: var(--text-sm);
}

.shortcuts__close {
  padding: var(--space-2) var(--space-3);
  background: transparent;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  cursor: pointer;
}
</style>
