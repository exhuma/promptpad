<script setup lang="ts">
import { ref } from "vue";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { useStatus } from "../composables/useStatus";

const props = defineProps<{
  /** Absolute path of the on-disk workspace folder. */
  path: string;
}>();

const { attempt, notify } = useStatus();
const isTipOpen = ref(false);

async function copyPath() {
  if (await attempt("Could not copy the path", () => writeText(props.path))) {
    notify("Copied the data path");
  }
}
</script>

<template>
  <span
    class="data-path"
    @mouseenter="isTipOpen = true"
    @mouseleave="isTipOpen = false"
    @focusin="isTipOpen = true"
    @focusout="isTipOpen = false"
    @keydown.esc="isTipOpen = false"
  >
    <button
      class="data-path__button"
      aria-label="Copy the data path"
      aria-describedby="data-path-tip"
      @click="copyPath"
    >
      <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
        <g fill="none" stroke="currentColor" stroke-width="1.4">
          <ellipse cx="8" cy="3.5" rx="5.5" ry="2" />
          <path d="M2.5 3.5v9c0 1.1 2.5 2 5.5 2s5.5-.9 5.5-2v-9M2.5 8c0 1.1 2.5 2 5.5 2s5.5-.9 5.5-2" />
        </g>
      </svg>
    </button>
    <span v-show="isTipOpen" id="data-path-tip" role="tooltip" class="data-path__tip">
      Data stored at: <code>{{ path }}</code
      ><br />Press to copy the path
    </span>
  </span>
</template>

<style scoped>
.data-path {
  position: relative;
  flex-shrink: 0;
  display: flex;
}

.data-path__button {
  display: flex;
  padding: var(--space-1);
  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--color-text-muted);
  cursor: pointer;
}

.data-path__button:hover {
  background: var(--color-surface-hover);
  color: var(--color-text);
}

.data-path__tip {
  position: absolute;
  right: 0;
  /* Touches the button, so the mouse can move onto the text. */
  bottom: 100%;
  z-index: 1;
  width: max-content;
  max-width: 80vw;
  padding: var(--space-2) var(--space-3);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  background: var(--color-bg);
  color: var(--color-text);
  box-shadow: 0 2px 8px rgb(0 0 0 / 20%);
  white-space: normal;
  overflow-wrap: anywhere;
}

.data-path__tip code {
  font-family: var(--font-mono);
}
</style>
