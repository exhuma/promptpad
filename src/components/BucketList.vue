<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import type { Bucket } from "../types/domain";
import { focusSettled, isTextField } from "../composables/useFocusAreas";
import BucketCreateButton from "./BucketCreateButton.vue";
import BucketNameInput from "./BucketNameInput.vue";
import { moveMark } from "../design/components.mjs";

const props = defineProps<{
  /** All non-archived buckets, in creation order. */
  buckets: Bucket[];
  /** The currently selected bucket's id, if any. */
  selectedBucketId: string | null;
}>();

const emit = defineEmits<{
  /** User went to a different bucket; it opens at once. */
  select: [bucketId: string];
  /** User confirmed a new bucket's name. */
  create: [name: string];
  /** User gave a bucket another name. */
  rename: [bucket: Bucket, name: string];
  /** User wants the selected bucket gone, with everything in it. */
  delete: [bucket: Bucket];
  /** User wants to go on to the prompts of the selected bucket. */
  toPrompts: [];
}>();

const listRef = ref<HTMLUListElement | null>(null);
const markRef = ref<HTMLElement | null>(null);
/** The bucket that shows a text field in place of its name. */
const renamingId = ref<string | null>(null);
const createButton = ref<InstanceType<typeof BucketCreateButton> | null>(null);

function focusPane() {
  const selected = listRef.value?.querySelector<HTMLElement>("[aria-selected=true]");
  if (selected) selected.focus();
  else createButton.value?.focus();
}

function startCreating() {
  createButton.value?.startCreating();
}

function startRenaming() {
  renamingId.value = props.selectedBucketId;
}

/** Without a new name, the bucket keeps the one it has. */
async function finishRenaming(bucket: Bucket, name: string) {
  renamingId.value = null;
  if (name && name !== bucket.name) emit("rename", bucket, name);
  // A click may have ended it, and then the focus belongs elsewhere.
  await focusSettled();
  if (document.activeElement === document.body) focusPane();
}

defineExpose({ focusPane, startCreating, startRenaming });

/** Puts the tinted field on the selected bucket. It stretches there from
 * the one before, unless *animate* is false. */
function placeMark(animate: boolean) {
  const mark = markRef.value;
  const selected = listRef.value?.querySelector<HTMLElement>("[aria-selected=true]");
  if (!mark) return;
  if (selected) moveMark(mark, selected, animate);
  else mark.removeAttribute("style");
}

let isPlaced = false;
watch(
  () => [props.selectedBucketId, props.buckets],
  () => {
    placeMark(isPlaced);
    isPlaced = Boolean(props.selectedBucketId);
  },
  { flush: "post" },
);

const resize = new ResizeObserver(() => placeMark(false));
onMounted(() => {
  placeMark(false);
  isPlaced = Boolean(props.selectedBucketId);
  resize.observe(listRef.value!);
});
onUnmounted(() => resize.disconnect());

function deleteSelected() {
  const bucket = props.buckets.find((candidate) => candidate.id === props.selectedBucketId);
  if (bucket) emit("delete", bucket);
}

async function goTo(index: number) {
  const bucket = props.buckets[index];
  if (!bucket) return;
  emit("select", bucket.id);
  await nextTick();
  focusPane();
}

function actionFor(event: KeyboardEvent): (() => unknown) | null {
  if (isTextField(event.target)) return null;
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  const isOption = (event.target as HTMLElement).role === "option";
  if (event.shiftKey || (!isOption && event.key.toLowerCase() !== "n")) return null;
  const index = props.buckets.findIndex((bucket) => bucket.id === props.selectedBucketId);
  switch (event.key.toLowerCase()) {
    case "arrowdown":
    case "j":
      return () => goTo(index + 1);
    case "arrowup":
    case "k":
      return () => goTo(index - 1);
    case "home":
      return () => goTo(0);
    case "end":
      return () => goTo(props.buckets.length - 1);
    case "enter":
    case "arrowright":
    case "l":
      return () => emit("toPrompts");
    case "n":
      return startCreating;
    case "f2":
      return startRenaming;
    case "x":
    case "delete":
      return deleteSelected;
    default:
      return null;
  }
}

function onKeydown(event: KeyboardEvent) {
  const action = actionFor(event);
  if (!action) return;
  event.preventDefault();
  // A held key goes through the list, but must not delete it.
  if (!event.repeat || event.key.startsWith("Arrow") || "jk".includes(event.key)) void action();
}
</script>

<template>
  <nav class="bucket-list ma-card" aria-label="Buckets" data-area="buckets" @keydown="onKeydown">
    <div class="ma-card__head">
      <h2 class="ma-card__name">Buckets</h2>
      <span class="ma-card__count">{{ buckets.length }}</span>
    </div>
    <!-- One Tab stop; the arrow keys go through the buckets. -->
    <ul
      ref="listRef"
      class="bucket-list__items"
      role="listbox"
      aria-label="Buckets"
    >
      <li ref="markRef" class="ma-mark ma-mark--field" role="presentation" aria-hidden="true" />
      <li
        v-for="bucket in buckets"
        :key="bucket.id"
        role="option"
        class="bucket-list__item"
        :class="{
          'bucket-list__item--active': bucket.id === selectedBucketId,
          'bucket-list__item--renaming': bucket.id === renamingId,
        }"
        :aria-selected="bucket.id === selectedBucketId"
        :tabindex="bucket.id === selectedBucketId && bucket.id !== renamingId ? 0 : -1"
        @click="emit('select', bucket.id)"
      >
        <BucketNameInput
          v-if="bucket.id === renamingId"
          :initial-name="bucket.name"
          @confirm="(name) => finishRenaming(bucket, name)"
          @cancel="finishRenaming(bucket, '')"
        />
        <template v-else>{{ bucket.name }}</template>
      </li>
    </ul>
    <BucketCreateButton
      ref="createButton"
      :is-tab-stop="buckets.length === 0"
      @create="(name) => emit('create', name)"
      @cancel="focusPane"
    />
    <button
      class="bucket-list__delete"
      title="Delete the selected bucket (x in the bucket list)"
      tabindex="-1"
      :disabled="!selectedBucketId"
      @click="deleteSelected"
    >
      Delete bucket
    </button>
  </nav>
</template>

<style scoped>
.bucket-list {
  gap: var(--space-2);
  width: 240px;
  flex-shrink: 0;
  margin-bottom: var(--space-4);
}

.bucket-list__items {
  /* The field that marks the selection is placed relative to the list. */
  position: relative;
  list-style: none;
  margin: 0;
  padding: 0;
  /* Pushes the actions to the bottom of the card. */
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
}

.bucket-list__item {
  position: relative;
  flex-shrink: 0;
  padding: var(--space-2) var(--space-3);
  border-radius: var(--radius-md);
  cursor: pointer;
}

.bucket-list__item--renaming {
  padding: 0;
}

.bucket-list__item:focus {
  outline: 2px solid var(--accent);
  /* Inside, because the scrolling list would cut it off. */
  outline-offset: -2px;
}

.bucket-list__item:hover:not(.bucket-list__item--active) {
  background: var(--surface-300);
}

/* The selection: the travelling field behind it, and the name in weight
   600. */
.bucket-list__item--active {
  font-weight: 600;
}

.bucket-list__delete {
  padding: var(--space-1) var(--space-3);
  background: transparent;
  border: none;
  border-radius: var(--radius-md);
  color: var(--ink-muted);
  text-align: left;
  cursor: pointer;
}

.bucket-list__delete:hover:enabled {
  color: var(--critical);
}

.bucket-list__delete:disabled {
  opacity: 0.5;
  cursor: default;
}
</style>
