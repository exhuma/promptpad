<script setup lang="ts">
import { ref } from "vue";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { useSettings } from "../composables/useSettings";
import ShortcutField from "./ShortcutField.vue";

const props = defineProps<{
  /** Lets the user choose a folder and moves there. Resolves to what
   * happened, for the user to read, or null if they changed their mind.
   * Throws if it failed. */
  changeFolder: () => Promise<string | null>;
}>();

const { settings, loadSettings } = useSettings();

const dialogRef = ref<HTMLDialogElement | null>(null);
const note = ref("");
const problem = ref("");
const isBusy = ref(false);

async function onChangeFolder() {
  if (isBusy.value) return;
  isBusy.value = true;
  problem.value = "";
  try {
    note.value = (await props.changeFolder()) ?? note.value;
  } catch (err) {
    note.value = "";
    problem.value = `The folder was not changed: ${err}`;
  } finally {
    isBusy.value = false;
  }
}

async function copyPath() {
  problem.value = "";
  try {
    await writeText(settings.value?.workspacePath ?? "");
    note.value = "Copied the path.";
  } catch (err) {
    problem.value = `Could not copy the path: ${err}`;
  }
}

defineExpose({
  open: () => {
    if (dialogRef.value?.open) return;
    note.value = problem.value = "";
    dialogRef.value?.showModal();
  },
  isOpen: () => dialogRef.value?.open ?? false,
});
</script>

<template>
  <dialog ref="dialogRef" class="settings" aria-labelledby="settings-title">
    <h2 id="settings-title" class="settings__title">Settings</h2>
    <template v-if="settings">
      <section>
        <h3 class="settings__group">Shortcuts in all applications</h3>
        <ShortcutField
          label="Quick capture"
          action="capture"
          :keys="settings.captureShortcut"
          @changed="loadSettings"
        />
        <ShortcutField
          label="Show promptpad"
          action="mainWindow"
          :keys="settings.mainWindowShortcut"
          @changed="loadSettings"
        />
      </section>
      <section>
        <h3 class="settings__group">Storage folder</h3>
        <code class="settings__path">{{ settings.workspacePath }}</code>
        <div class="settings__buttons">
          <button class="settings__button" :aria-disabled="isBusy" @click="onChangeFolder">
            Choose another folder…
          </button>
          <button class="settings__button" @click="copyPath">Copy the path</button>
        </div>
        <p class="settings__note">
          An empty folder gets a copy of your data. A folder that already contains promptpad data
          is opened as it is.
        </p>
        <p role="status" class="settings__result">{{ note }}</p>
        <p role="alert" class="settings__result settings__result--problem">{{ problem }}</p>
      </section>
    </template>
    <form method="dialog" class="settings__close">
      <button class="settings__button">Close</button>
    </form>
  </dialog>
</template>

<style scoped>
.settings {
  width: 44rem;
  max-width: 94vw;
  padding: var(--space-6);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  background: var(--color-bg);
  color: var(--color-text);
}

.settings::backdrop {
  background: rgb(0 0 0 / 40%);
}

.settings__title {
  margin: 0 0 var(--space-4);
  font-size: var(--text-lg);
}

.settings__group {
  margin: 0 0 var(--space-2);
  font-size: var(--text-base);
}

.settings__path {
  display: block;
  padding: var(--space-2);
  border-radius: var(--radius-sm);
  background: var(--color-surface);
  font-family: var(--font-mono);
  font-size: var(--text-sm);
  overflow-wrap: anywhere;
}

.settings__buttons {
  display: flex;
  gap: var(--space-2);
  margin: var(--space-2) 0;
}

.settings__button {
  padding: var(--space-1) var(--space-3);
  background: transparent;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  cursor: pointer;
}

.settings__button:hover {
  background: var(--color-surface-hover);
}

.settings__note {
  margin: 0;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.settings__close {
  margin-top: var(--space-4);
}

.settings__result {
  margin: var(--space-2) 0 0;
  overflow-wrap: anywhere;
}

.settings__result:empty {
  margin: 0;
}

.settings__result--problem {
  color: var(--color-danger);
}
</style>
