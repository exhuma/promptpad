<script setup lang="ts">
import { computed, onMounted, onUnmounted } from "vue";
import BucketList from "./components/BucketList.vue";
import PromptList from "./components/PromptList.vue";
import { useWorkspace } from "./composables/useWorkspace";
import type { Prompt } from "./types/domain";

const {
  buckets,
  promptsByBucket,
  selectedBucketId,
  initWorkspace,
  selectBucket,
  createBucket,
  createPrompt,
  editPrompt,
  archivePrompt,
  movePrompt,
} = useWorkspace();

const currentPrompts = computed<Prompt[]>(() =>
  selectedBucketId.value ? (promptsByBucket[selectedBucketId.value] ?? []) : [],
);

function onKeydown(event: KeyboardEvent) {
  const isNewPromptShortcut = (event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "n";
  if (isNewPromptShortcut && selectedBucketId.value) {
    event.preventDefault();
    void createPrompt("");
  }
}

onMounted(() => {
  void initWorkspace();
  window.addEventListener("keydown", onKeydown);
});
onUnmounted(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <div class="app">
    <BucketList
      :buckets="buckets"
      :selected-bucket-id="selectedBucketId"
      @select="selectBucket"
      @create="createBucket"
    />
    <PromptList
      v-if="selectedBucketId"
      :prompts="currentPrompts"
      @create="createPrompt('')"
      @edit="editPrompt"
      @archive="archivePrompt"
      @move="movePrompt"
    />
    <p v-else class="app__empty">Create a bucket to get started.</p>
  </div>
</template>

<style scoped>
.app {
  display: flex;
  height: 100vh;
}

.app__empty {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-text-muted);
}
</style>
