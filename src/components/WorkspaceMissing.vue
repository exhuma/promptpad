<script setup lang="ts">
import { ref } from "vue";

defineProps<{ path: string }>();

const emit = defineEmits<{ retry: []; choose: [] }>();

const retryButton = ref<HTMLButtonElement | null>(null);
defineExpose({ focusPane: () => retryButton.value?.focus() });
</script>

<template>
  <section class="missing" data-area="prompts" aria-labelledby="missing-title">
    <h2 id="missing-title" class="missing__title">Your storage folder is not available</h2>
    <code class="missing__path">{{ path }}</code>
    <p>If it is on another disk or a network drive, connect that and try again.</p>
    <div class="missing__buttons">
      <button ref="retryButton" class="missing__button" @click="emit('retry')">Try again</button>
      <button class="missing__button" @click="emit('choose')">Choose another folder…</button>
    </div>
  </section>
</template>

<style scoped>
.missing {
  margin: auto;
  max-width: 36rem;
  padding: var(--space-6);
}

.missing__title {
  margin: 0 0 var(--space-3);
  font-size: var(--text-lg);
}

.missing__path {
  font-family: var(--font-mono);
  overflow-wrap: anywhere;
}

.missing__buttons {
  display: flex;
  gap: var(--space-2);
}

.missing__button {
  padding: var(--space-2) var(--space-3);
  background: transparent;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  cursor: pointer;
}
</style>
