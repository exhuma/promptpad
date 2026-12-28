import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

export type ShortcutAction = "capture" | "mainWindow";

export interface Settings {
  /** Null if the shortcut is switched off. */
  captureShortcut: string | null;
  mainWindowShortcut: string | null;
  workspacePath: string;
  /** False if the storage folder can't be found. */
  isWorkspaceOpen: boolean;
  /** What went wrong at startup. */
  problems: string[];
}

const settings = ref<Settings | null>(null);

async function loadSettings() {
  settings.value = await invoke<Settings>("get_settings");
}

export function useSettings() {
  return { settings, loadSettings };
}
