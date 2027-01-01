import { onMounted, onUnmounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useStatus } from "./useStatus";

/** The ids of the menu entries, see `src-tauri/src/menu.rs`. */
export type MenuCommand =
  | "new-prompt"
  | "new-bucket"
  | "settings"
  | "quit-app"
  | "undo"
  | "redo"
  | "copy-prompt"
  | "duplicate-prompt"
  | "delete-prompt"
  | "rename-bucket"
  | "delete-bucket"
  | "shortcuts"
  | "search";

/** Runs `onCommand` for each menu entry the user chooses, and greys out the
 * ones that `enabled` says would do nothing. */
export function useMenu(
  onCommand: (command: MenuCommand) => void,
  enabled: () => Partial<Record<MenuCommand, boolean>>,
) {
  const { reportError } = useStatus();
  let stopListening: Promise<UnlistenFn> | undefined;

  onMounted(() => {
    stopListening = listen<MenuCommand>("menu-command", (event) => onCommand(event.payload));
    stopListening.catch((err) => reportError("The menu does not work", err));
  });
  onUnmounted(() => void stopListening?.then((stop) => stop()));

  // As text, since a new object with the same content is no change.
  watch(
    () => JSON.stringify(enabled()),
    (state) =>
      invoke("set_menu_state", { enabled: JSON.parse(state) }).catch((err) =>
        reportError("Could not update the menu", err),
      ),
    { immediate: true },
  );
}
