<script setup lang="ts">
import { computed, ref } from "vue";
import { useSettings } from "../composables/useSettings";
import { useBackdropDialog } from "../composables/useBackdropDialog";

const { settings } = useSettings();
const dialogRef = ref<HTMLDialogElement | null>(null);
const dialog = useBackdropDialog(dialogRef);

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
      ["Ctrl+K", "Search the prompts of all buckets"],
      ["u or Ctrl+Z", "Undo deletes, moves, renames, duplicates and new prompts"],
      ["U or Ctrl+Shift+Z", "Redo"],
      ["? or F1", "Show this list"],
      ["Esc", "Close the window; promptpad keeps running"],
    ],
  },
  {
    title: "Prompts",
    shortcuts: [
      ["↑ ↓ or k j", "Previous / next prompt"],
      ["Home / End", "First / last prompt"],
      ["Enter", "Edit"],
      ["c, y or Ctrl+C", "Copy to the clipboard"],
      ["Space", "Collapse or expand the prompt"],
      ["Shift+Space", "Collapse all prompts, or expand all if all are collapsed"],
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
      ["Enter in a list", "Next item; on an empty item, end the list"],
      ["Tab / Shift+Tab in a list", "Move the item in / out"],
      ["Ctrl+Z", "Undo typing"],
      ["Ctrl+Shift+Z", "Redo typing"],
    ],
  },
]);

// The native modal dialog traps focus, closes on Escape and gives the
// focus back to where it was.
defineExpose({
  open: () => {
    if (!dialog.isOpen()) dialog.open();
  },
  isOpen: dialog.isOpen,
});
</script>

<template>
  <dialog ref="dialogRef" class="shortcuts ma-dialog" aria-labelledby="shortcuts-title">
    <!-- Takes the focus, so that a long list opens at its top. -->
    <h2 id="shortcuts-title" class="shortcuts__title ma-dialog__title" tabindex="-1" autofocus>Keyboard shortcuts</h2>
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
    <div class="ma-dialog__foot">
      <button class="ma-button ma-button--secondary" @click="dialog.close()">Close</button>
    </div>
  </dialog>
</template>

<style scoped>
.shortcuts {
  width: min(54rem, calc(100vw - 32px));
  font-size: 14px;
  line-height: 21px;
}

.shortcuts__title {
  margin-bottom: var(--space-4);
}

.shortcuts__title:focus {
  outline: none;
}

.shortcuts__groups {
  columns: 2 22rem;
  column-gap: var(--space-6);
}

.shortcuts__section {
  break-inside: avoid;
}

.shortcuts__group {
  margin: 0 0 var(--space-2);
  font: 600 12px/16px var(--font-sans);
  letter-spacing: 0.8px;
  text-transform: uppercase;
  color: var(--ink-muted);
}

.shortcuts__list {
  display: grid;
  grid-template-columns: 9.5rem 1fr;
  gap: var(--space-1) var(--space-3);
  margin: 0 0 var(--space-5);
}

.shortcuts__list dd {
  margin: 0;
}

.shortcuts__list kbd {
  font-family: var(--font-mono);
}
</style>
