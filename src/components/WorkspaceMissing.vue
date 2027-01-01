<script setup lang="ts">
import { ref } from "vue";

defineProps<{ path: string; /** Why the folder can't be used. */ problem: string }>();

const emit = defineEmits<{ retry: []; choose: [] }>();

const retryButton = ref<HTMLButtonElement | null>(null);
defineExpose({ focusPane: () => retryButton.value?.focus() });
</script>

<template>
  <section class="missing ma-card" data-area="prompts" aria-labelledby="missing-title">
    <h2 id="missing-title" class="missing__title ma-card__name">Your storage folder can't be opened</h2>
    <code class="missing__path">{{ path }}</code>
    <p>{{ problem }}</p>
    <div class="missing__buttons">
      <button ref="retryButton" class="ma-button ma-button--primary" @click="emit('retry')">Try again</button>
      <button class="ma-button ma-button--secondary" @click="emit('choose')">Choose another folder…</button>
    </div>
  </section>
</template>

<style scoped>
/* A blocked panel stays readable: the reason, then the ways out. */
.missing {
  margin: auto;
  max-width: 36rem;
}

.missing__title {
  margin-bottom: var(--space-3);
  color: var(--critical);
}

.missing__path {
  font-family: var(--font-mono);
  overflow-wrap: anywhere;
}

.missing__buttons {
  display: flex;
  gap: var(--space-3);
}
</style>
