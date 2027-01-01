<script setup lang="ts">
import { computed } from "vue";
import type { Area } from "../composables/useFocusAreas";
import { useStatus } from "../composables/useStatus";
import { useUpdateCheck } from "../composables/useUpdateCheck";

const props = defineProps<{
  /** Whether keys go into a text field rather than being commands. */
  isEditing: boolean;
  /** The part of the window that has the keyboard focus. */
  area: Area;
  /** Why the last autosave failed, while there is unsaved text. */
  saveError: string | null;
}>();

const emit = defineEmits<{
  /** User wants to try the failed autosave again. */
  retrySave: [];
}>();

const { message, error, reportError } = useStatus();
const { update, openReleasePage } = useUpdateCheck();

function onOpenRelease() {
  openReleasePage().catch((err) => reportError("Could not open the release page", err));
}

const hint = computed(() => {
  if (props.isEditing) {
    return props.area === "buckets" ? "Enter save · Esc cancel" : "Esc done";
  }
  return {
    buckets: "↑↓ choose · → prompts · n new · F2 rename · x delete",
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
    <span class="status-bar__mode ma-tag">{{ isEditing ? "Edit" : "Navigate" }}</span>
    <span class="status-bar__hint" :title="hint">{{ hint }}</span>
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
    <button
      v-if="update"
      class="status-bar__update ma-link"
      title="Opens the release page in your browser"
      @click="onOpenRelease"
    >
      promptpad {{ update.version }} is available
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
  border-top: 1px solid var(--line);
  background: var(--surface-200);
  font-size: 12px;
  color: var(--ink-muted);
  white-space: nowrap;
}

/* Navigate is where the app rests; Edit is switched on, in the support
   colour, with the same word width so nothing next to it moves. */
.status-bar__mode {
  flex-shrink: 0;
  justify-content: center;
  width: 6rem;
}

.status-bar--edit .status-bar__mode {
  color: var(--support);
  border-color: var(--support);
  background: var(--support-subtle);
}

.status-bar__hint,
.status-bar__error,
.status-bar__message {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

.status-bar__hint {
  /* Pushes everything after it to the right. */
  flex: 1 1 auto;
}

.status-bar__error {
  color: var(--critical);
  user-select: text;
}

.status-bar__message {
  color: var(--ink);
}

.status-bar__action {
  flex-shrink: 0;
  height: 24px;
  padding: 0 var(--space-2);
  background: transparent;
  border: 1px solid var(--line-strong);
  border-radius: var(--radius-md);
  color: var(--ink);
  font-weight: 600;
  cursor: pointer;
}

.status-bar__update {
  flex-shrink: 0;
  padding: 0;
  background: transparent;
  border: 0;
  font: inherit;
  cursor: pointer;
}

.status-bar__action:hover {
  background: var(--surface-300);
}
</style>
