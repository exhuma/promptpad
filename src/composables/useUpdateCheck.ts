import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";

/** A release on GitHub that is newer than the running promptpad. */
export interface Update {
  version: string;
  /** The release page. */
  url: string;
}

// Includes pre-releases, which /releases/latest would skip. GitHub allows
// this request from any origin, so the webview can make it itself.
const RELEASES_URL = "https://api.github.com/repos/exhuma/promptpad/releases";

const update = ref<Update | null>(null);
let checked = false;

/** Asks GitHub once whether a newer release is out. A failure is no news
 * for the user: they did not ask for the check. */
async function checkForUpdate() {
  if (checked) return;
  checked = true;
  try {
    const response = await fetch(RELEASES_URL, {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!response.ok) throw new Error(`GitHub answered ${response.status}`);
    update.value = await invoke<Update | null>("newer_release", {
      releases: await response.text(),
    });
  } catch (err) {
    console.warn("Could not check for a newer promptpad:", err);
  }
}

async function openReleasePage() {
  if (update.value) await openUrl(update.value.url);
}

export function useUpdateCheck() {
  return { update, checkForUpdate, openReleasePage };
}
