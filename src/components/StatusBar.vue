<script setup lang="ts">
import { computed } from "vue";
import type { Area } from "../composables/useFocusAreas";
import { useStatus } from "../composables/useStatus";

const props = defineProps<{
  /** Whether keys go into a text field rather than being commands. */
  isEditing: boolean;
  /** The part of the window that has the keyboard focus. */
  area: Area;
  /** Absolute path of the on-disk workspace folder, or null while it's
   * still being fetched at startup. */
  workspacePath: string | null;
  /** Why the last autosave failed, while there is unsaved text. */
  saveError: string | null;
  /** Whether there is something to undo. */
  canUndo: boolean;
}>();

const emit = defineEmits<{
  /** User wants to try the failed autosave again. */
  retrySave: [];
  /** User wants the last step undone. */
  undo: [];
  showShortcuts: [];
}>();

const { message, error } = useStatus();

const hint = computed(() => {
  if (props.isEditing) {
    return props.area === "buckets" ? "Enter create · Esc cancel" : "Esc done";
  }
  return {
    buckets: "↑↓ choose · → prompts · n new",
    prompts: "↑↓ choose · Enter edit · c copy · d duplicate · n new · x delete",
    status: "Tab next area",
  }[props.area];
});

const shownError = computed(() =>
  props.saveError ? `Not saved, your text is still here: ${props.saveError}` : error.value,
);
</script>

<template>
  <footer class="status-bar" :class="{ 'status-bar--edit': isEditing }" data-area="status">
    <span class="status-bar__mode">{{ isEditing ? "Edit" : "Navigate" }}</span>
    <span class="status-bar__hint" :title="hint">{{ hint }}</span>
    <span class="status-bar__path" :title="workspacePath ?? undefined">
      Data stored at: <code>{{ workspacePath ?? "…" }}</code>
    </span>
    <!-- Both regions always exist: screen readers only announce changes
         inside a live region that was there before the change. -->
    <span role="alert" class="status-bar__error" :title="shownError ?? undefined">{{
      shownError
    }}</span>
    <button v-if="saveError" class="status-bar__action" @click="emit('retrySave')">
      Retry save
    </button>
    <span role="status" class="status-bar__message" :title="message">{{
      shownError ? "" : message
    }}</span>
    <button v-if="canUndo" class="status-bar__action" title="Undo (u)" @click="emit('undo')">
      Undo
    </button>
    <button
      class="status-bar__action"
      aria-keyshortcuts="? F1"
      aria-haspopup="dialog"
      @click="emit('showShortcuts')"
    >
      Shortcuts (?)
    </button>
  </footer>
</template>

<style scoped>
.status-bar {
  display: flex;
  gap: var(--space-3);
  align-items: center;
  /* Fixed, so a message or button appearing never moves the content. */
  height: 2rem;
  flex-shrink: 0;
  padding: 0 var(--space-3);
  border-top: 2px solid var(--color-accent);
  background: var(--color-surface);
  font-size: var(--text-sm);
  color: var(--color-text-muted);
  white-space: nowrap;
}

.status-bar--edit {
  border-top-color: var(--color-edit);
}

.status-bar__mode {
  flex-shrink: 0;
  /* The same width for both words, so nothing next to it moves. */
  width: 5rem;
  border-radius: var(--radius-sm);
  background: var(--color-accent);
  color: var(--color-accent-contrast);
  font-weight: 600;
  text-align: center;
}

.status-bar--edit .status-bar__mode {
  background: var(--color-edit);
  color: var(--color-edit-contrast);
}

.status-bar__hint,
.status-bar__path,
.status-bar__error,
.status-bar__message {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.status-bar__hint {
  flex: 0 1 auto;
}

.status-bar__path {
  /* The path only gets the room that the others leave. */
  flex: 1 1 0;
  text-align: right;
  user-select: text;
}

.status-bar__path code {
  font-family: var(--font-mono);
}

.status-bar__error {
  color: var(--color-danger);
  user-select: text;
}

.status-bar__message {
  color: var(--color-text);
}

.status-bar__action {
  flex-shrink: 0;
  padding: 0 var(--space-2);
  background: transparent;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  color: var(--color-text);
  cursor: pointer;
}

.status-bar__action:hover {
  background: var(--color-surface-hover);
}
</style>
