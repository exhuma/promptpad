<script setup lang="ts">
defineProps<{
  /** Absolute path of the on-disk workspace folder, or null while it's
   * still being fetched at startup. */
  workspacePath: string | null;
}>();
</script>

<template>
  <footer class="status-bar">
    <span class="status-bar__label">Data stored at:</span>
    <span class="status-bar__path">{{ workspacePath ?? "…" }}</span>
  </footer>
</template>

<style scoped>
.status-bar {
  display: flex;
  gap: var(--space-2);
  align-items: baseline;
  padding: var(--space-1) var(--space-3);
  border-top: 1px solid var(--color-border);
  background: var(--color-surface);
  font-size: var(--text-sm);
  color: var(--color-text-muted);
  /* Long paths shouldn't wrap the whole bar to multiple lines; let the
     path itself scroll/truncate instead. */
  overflow: hidden;
}

.status-bar__label {
  flex-shrink: 0;
}

.status-bar__path {
  font-family: var(--font-mono);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  /* Plain text, not an input -- but still user-selectable so it can be
     copied, which is all this needs (no dedicated copy button/feature
     was asked for). */
  user-select: text;
}
</style>
