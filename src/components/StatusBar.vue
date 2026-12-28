<script setup lang="ts">
import { computed } from "vue";
import { useStatus } from "../composables/useStatus";

const props = defineProps<{
  /** Absolute path of the on-disk workspace folder, or null while it's
   * still being fetched at startup. */
  workspacePath: string | null;
  /** Why the last autosave failed, while there is unsaved text. */
  saveError: string | null;
}>();

const emit = defineEmits<{
  /** User wants to try the failed autosave again. */
  retrySave: [];
}>();

const { message, error } = useStatus();

const shownError = computed(() =>
  props.saveError ? `Not saved, your text is still here: ${props.saveError}` : error.value,
);
</script>

<template>
  <footer class="status-bar">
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
  border-top: 1px solid var(--color-border);
  background: var(--color-surface);
  font-size: var(--text-sm);
  color: var(--color-text-muted);
  white-space: nowrap;
}

.status-bar__path,
.status-bar__error,
.status-bar__message {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.status-bar__path {
  /* The path gives way first when a message needs the room. */
  flex: 1 1000 auto;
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
