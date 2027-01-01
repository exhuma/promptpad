<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { useSettings } from "../composables/useSettings";
import ShortcutField from "./ShortcutField.vue";
import { useBackdropDialog } from "../composables/useBackdropDialog";
import { useUpdateCheck } from "../composables/useUpdateCheck";

const props = defineProps<{
  /** Lets the user choose a folder and moves there. Resolves to what
   * happened, for the user to read, or null if they changed their mind.
   * Throws if it failed. */
  changeFolder: () => Promise<string | null>;
}>();

const { settings, loadSettings } = useSettings();
const { update, openReleasePage } = useUpdateCheck();

const dialogRef = ref<HTMLDialogElement | null>(null);
const dialog = useBackdropDialog(dialogRef);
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

async function setCheckForUpdates(event: Event) {
  const enabled = (event.target as HTMLInputElement).checked;
  problem.value = "";
  try {
    await invoke("set_check_for_updates", { enabled });
  } catch (err) {
    problem.value = `The setting was not saved: ${err}`;
  }
  await loadSettings();
}

async function onOpenRelease() {
  problem.value = "";
  try {
    await openReleasePage();
  } catch (err) {
    problem.value = `Could not open the release page: ${err}`;
  }
}

defineExpose({
  open: () => {
    if (dialog.isOpen()) return;
    note.value = problem.value = "";
    dialog.open();
  },
  isOpen: dialog.isOpen,
});
</script>

<template>
  <dialog ref="dialogRef" class="settings ma-dialog" aria-labelledby="settings-title">
    <h2 id="settings-title" class="settings__title ma-dialog__title">Settings</h2>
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
          <button class="ma-button ma-button--secondary" :aria-disabled="isBusy" @click="onChangeFolder">
            Choose another folder…
          </button>
          <button class="ma-button ma-button--secondary" @click="copyPath">Copy the path</button>
        </div>
        <p class="settings__note">
          An empty folder gets a copy of your data. A folder that already contains promptpad data
          is opened as it is.
        </p>
      </section>
      <section>
        <h3 class="settings__group">New versions</h3>
        <label class="settings__check">
          <input type="checkbox" :checked="settings.checkForUpdates" @change="setCheckForUpdates" />
          Check for new versions on start (asks GitHub)
        </label>
        <div v-if="update" class="settings__buttons">
          <button class="ma-button ma-button--secondary" @click="onOpenRelease">
            Open the page of promptpad {{ update.version }}
          </button>
        </div>
      </section>
      <p role="status" class="settings__result">{{ note }}</p>
      <p role="alert" class="settings__result settings__result--problem">{{ problem }}</p>
    </template>
    <div class="ma-dialog__foot">
      <button class="ma-button ma-button--secondary" @click="dialog.close()">Close</button>
    </div>
  </dialog>
</template>

<style scoped>
.settings {
  width: min(44rem, calc(100vw - 32px));
  font-size: 14px;
  line-height: 21px;
}

.settings__title {
  margin-bottom: var(--space-4);
}

.settings__group {
  margin: var(--space-4) 0 var(--space-2);
  font: 600 12px/16px var(--font-sans);
  letter-spacing: 0.8px;
  text-transform: uppercase;
  color: var(--ink-muted);
}

.settings__path {
  display: block;
  padding: var(--space-2) var(--space-3);
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  background: var(--surface-200);
  font-family: var(--font-mono);
  overflow-wrap: anywhere;
}

.settings__buttons {
  display: flex;
  gap: var(--space-3);
  margin: var(--space-3) 0;
}

.settings__check {
  display: flex;
  gap: var(--space-2);
  align-items: center;
  cursor: pointer;
}

.settings__note {
  margin: 0;
  color: var(--ink-muted);
}

.settings__result {
  margin: var(--space-2) 0 0;
  overflow-wrap: anywhere;
}

.settings__result:empty {
  margin: 0;
}

.settings__result--problem {
  color: var(--critical);
}
</style>
