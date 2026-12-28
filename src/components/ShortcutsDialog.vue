<script setup lang="ts">
import { computed, ref } from "vue";
import { useSettings } from "../composables/useSettings";

const { settings } = useSettings();
const dialogRef = ref<HTMLDialogElement | null>(null);

const groups = computed<{ title: string; shortcuts: [keys: string, action: string][] }[]>(() => [
  {
    title: "Everywhere",
    shortcuts: [
      [settings.value?.captureShortcut ?? "Off", "Quick capture, from any application"],
      [settings.value?.mainWindowShortcut ?? "Off", "Show promptpad, from any application"],
      ["Tab", "Switch between buckets and prompts"],
      ["F10", "Open the menu"],
      ["Ctrl+,", "Settings"],
      ["Ctrl+N", "New prompt, also while editing"],
      ["u or Ctrl+Z", "Undo deletes, moves, renames, duplicates and new prompts"],
      ["U or Ctrl+Shift+Z", "Redo"],
      ["? or F1", "Show this list"],
    ],
  },
  {
    title: "Prompts",
    shortcuts: [
      ["↑ ↓ or k j", "Previous / next prompt"],
      ["Home / End", "First / last prompt"],
      ["Enter", "Edit"],
      ["c, y or Ctrl+C", "Copy to the clipboard"],
      ["d", "Duplicate, and edit the copy"],
      ["n", "New prompt"],
      ["x or Del", "Delete"],
      ["Alt+↑ Alt+↓ or K J", "Move the prompt up / down"],
      ["← or h", "Go to the buckets"],
    ],
  },
  {
    title: "Buckets",
    shortcuts: [
      ["↑ ↓ or k j", "Open the previous / next bucket"],
      ["Enter, → or l", "Go to the prompts"],
      ["n", "New bucket"],
      ["F2", "Rename the bucket"],
      ["x or Del", "Delete the bucket and its prompts"],
    ],
  },
  {
    title: "While editing",
    shortcuts: [
      ["Esc or Ctrl+Enter", "Stop editing; the text is saved"],
      ["Ctrl+Z", "Undo typing"],
    ],
  },
]);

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
    <!-- Takes the focus, so that a long list opens at its top. -->
    <h2 id="shortcuts-title" class="shortcuts__title" tabindex="-1" autofocus>Keyboard shortcuts</h2>
    <div class="shortcuts__groups">
      <section v-for="group in groups" :key="group.title" class="shortcuts__section">
        <h3 class="shortcuts__group">{{ group.title }}</h3>
        <dl class="shortcuts__list">
          <template v-for="[keys, action] in group.shortcuts" :key="action">
            <dt>
              <kbd>{{ keys }}</kbd>
            </dt>
            <dd>{{ action }}</dd>
          </template>
        </dl>
      </section>
    </div>
    <form method="dialog">
      <button class="shortcuts__close">Close</button>
    </form>
  </dialog>
</template>

<style scoped>
.shortcuts {
  max-width: 54rem;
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

.shortcuts__title:focus {
  outline: none;
}

.shortcuts__groups {
  columns: 2 22rem;
  column-gap: var(--space-8);
}

.shortcuts__section {
  break-inside: avoid;
}

.shortcuts__group {
  margin: 0 0 var(--space-1);
  font-size: var(--text-base);
}

.shortcuts__list {
  display: grid;
  grid-template-columns: 9.5rem 1fr;
  gap: 0 var(--space-3);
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
