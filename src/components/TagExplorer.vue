<script setup>
import { ref, nextTick } from "vue";

const props = defineProps({
  tags: { type: Array, default: () => [] }, // [{ id, name, count }]
  selectedTag: { type: [String, Number], required: true }, // "all" | "untagged" | number
  allSavedCount: { type: Number, default: 0 },
  untaggedCount: { type: Number, default: 0 },
});

const emit = defineEmits([
  "select",
  "create-tag",
  "rename-tag",
  "delete-tag",
  "drop-tag",
  "drop-untagged",
  "exit-saved",
]);

const isCreating = ref(false);
const newTagName = ref("");
const createInputEl = ref(null);

const renamingTagId = ref(null);
const renameText = ref("");
const renameInputEl = ref(null);

const dragOverTarget = ref(null); // "untagged" | tagId | null

async function startCreate() {
  renamingTagId.value = null;
  isCreating.value = true;
  newTagName.value = "";
  await nextTick();
  createInputEl.value?.focus();
}

function submitCreate() {
  const trimmed = newTagName.value.trim();
  isCreating.value = false;
  newTagName.value = "";
  if (!trimmed) return;
  emit("create-tag", trimmed);
}

function cancelCreate() {
  isCreating.value = false;
  newTagName.value = "";
}

async function startRename(tag) {
  isCreating.value = false;
  renamingTagId.value = tag.id;
  renameText.value = tag.name;
  await nextTick();
  const input = Array.isArray(renameInputEl.value)
    ? renameInputEl.value[0]
    : renameInputEl.value;
  input?.focus();
  input?.select();
}

function submitRename(tag) {
  const trimmed = renameText.value.trim();
  renamingTagId.value = null;
  if (!trimmed || trimmed === tag.name) return;
  emit("rename-tag", { id: tag.id, name: trimmed });
}

function cancelRename() {
  renamingTagId.value = null;
}

function onDragOver(e, target) {
  e.dataTransfer.dropEffect = "move";
  dragOverTarget.value = target;
}

function onDragLeave(e, target) {
  if (!e.currentTarget.contains(e.relatedTarget) && dragOverTarget.value === target) {
    dragOverTarget.value = null;
  }
}

function extractNewsId(e) {
  const raw =
    e.dataTransfer.getData("application/x-rflow-news-id") ||
    e.dataTransfer.getData("text/plain");
  const id = Number(raw);
  return Number.isFinite(id) && id > 0 ? id : null;
}

function onDropTag(e, tagId) {
  dragOverTarget.value = null;
  const newsId = extractNewsId(e);
  if (newsId != null) {
    emit("drop-tag", { newsId, tagId });
  }
}

function onDropUntagged(e) {
  dragOverTarget.value = null;
  const newsId = extractNewsId(e);
  if (newsId != null) {
    emit("drop-untagged", newsId);
  }
}
</script>

<template>
  <aside class="sidebar">
    <div class="pane-header">
      <span>Saved Tags</span>
      <div class="header-actions">
        <button
          type="button"
          class="header-btn"
          @click="startCreate"
          title="New tag"
          aria-label="New tag"
        >
          + Tag
        </button>
      </div>
    </div>

    <nav class="explorer-list" aria-label="Saved tags">
      <!-- Built-in Saved Views -->
      <button
        type="button"
        class="explorer-item"
        :class="{ active: selectedTag === 'all' }"
        @click="emit('select', 'all')"
      >
        <span class="item-name">All Saved</span>
        <span class="item-count">{{ allSavedCount }}</span>
      </button>

      <button
        type="button"
        class="explorer-item"
        :class="{
          active: selectedTag === 'untagged',
          'drag-over': dragOverTarget === 'untagged',
        }"
        @click="emit('select', 'untagged')"
        @dragover.prevent="onDragOver($event, 'untagged')"
        @dragleave="onDragLeave($event, 'untagged')"
        @drop.prevent="onDropUntagged"
        title="Saved articles with no tags (drop here to clear all tags)"
      >
        <span class="item-name">Untagged</span>
        <span class="item-count">{{ untaggedCount }}</span>
      </button>

      <div class="section-divider">
        <span>Tags</span>
      </div>

      <!-- Inline New Tag Input -->
      <div v-if="isCreating" class="create-row">
        <input
          ref="createInputEl"
          v-model="newTagName"
          type="text"
          class="inline-input"
          placeholder="Tag name..."
          @keyup.enter="submitCreate"
          @keyup.esc="cancelCreate"
          @blur="submitCreate"
        />
      </div>

      <!-- Tag Rows -->
      <div
        v-for="tag in tags"
        :key="tag.id"
        class="tag-row"
        :class="{
          active: selectedTag === tag.id,
          'drag-over': dragOverTarget === tag.id,
        }"
        @dragover.prevent="onDragOver($event, tag.id)"
        @dragleave="onDragLeave($event, tag.id)"
        @drop.prevent="onDropTag($event, tag.id)"
      >
        <input
          v-if="renamingTagId === tag.id"
          ref="renameInputEl"
          v-model="renameText"
          type="text"
          class="inline-input"
          @keyup.enter="submitRename(tag)"
          @keyup.esc="cancelRename"
          @blur="submitRename(tag)"
        />

        <template v-else>
          <button
            type="button"
            class="tag-select"
            @click="emit('select', tag.id)"
            @dblclick.stop="startRename(tag)"
            :title="`#${tag.name} (double-click to rename, drop saved news here to add tag)`"
          >
            <span class="tag-hash" aria-hidden="true">#</span>
            <span class="tag-name">{{ tag.name }}</span>
            <span class="tag-count">{{ tag.count }}</span>
          </button>

          <button
            type="button"
            class="tag-action"
            @click.stop="emit('delete-tag', tag.id)"
            title="Delete tag"
            aria-label="Delete tag"
          >
            &times;
          </button>
        </template>
      </div>

      <p v-if="tags.length === 0 && !isCreating" class="explorer-empty">
        No tags yet. Click <strong>+ Tag</strong> to organize saved articles.
      </p>
    </nav>

    <div class="explorer-footer">
      <button
        type="button"
        class="back-btn"
        @click="emit('exit-saved')"
      >
        &larr; Back to Channels
      </button>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: 215px;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  background: var(--color-bg-sidebar);
  border-right: 1px solid var(--color-border-default);
  min-height: 0;
}

.pane-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 28px;
  padding: 0 8px 0 12px;
  background: var(--color-bg-chrome);
  border-bottom: 1px solid var(--color-border-default);
  box-shadow: inset 0 1px 0 var(--color-bg-highlight);
  font-family: var(--font-mono);
  font-size: 10.5px;
  font-weight: 600;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  color: var(--color-text-secondary);
  flex-shrink: 0;
}

.header-actions {
  display: flex;
  align-items: center;
}

.header-btn {
  height: 20px;
  padding: 0 6px;
  background: var(--color-bg-surface);
  color: var(--color-text-primary);
  border: 1px solid var(--color-border-strong);
  border-radius: 0;
  font-family: var(--font-mono);
  font-size: 9.5px;
  font-weight: 600;
  text-transform: uppercase;
  cursor: pointer;
}

.header-btn:hover {
  background: var(--color-accent);
  border-color: var(--color-accent-border);
  color: var(--color-text-inverse);
}

.explorer-list {
  flex: 1;
  overflow-y: auto;
  padding: 6px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.explorer-item {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  padding: 6px 8px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--color-text-primary);
  font-family: inherit;
  font-size: 12.5px;
  font-weight: 600;
  text-align: left;
  cursor: pointer;
}

.explorer-item:hover {
  background: var(--color-bg-hover);
  border-color: var(--color-border-default);
}

.explorer-item.active {
  background: var(--color-accent);
  border-color: var(--color-accent-border);
  color: var(--color-text-inverse);
}

.explorer-item.drag-over {
  background: var(--color-accent-soft);
  border-color: var(--color-accent);
  color: var(--color-accent-border);
  box-shadow: inset 0 0 0 1px var(--color-accent);
}

.item-name {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.item-count {
  font-family: var(--font-mono);
  font-size: 10.5px;
  opacity: 0.75;
  flex-shrink: 0;
}

.section-divider {
  margin: 8px 4px 4px;
  padding-top: 6px;
  border-top: 1px solid var(--color-border-subtle);
  font-family: var(--font-mono);
  font-size: 9.5px;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--color-text-muted);
  text-align: left;
}

.create-row {
  padding: 2px 2px 4px;
}

.tag-row {
  display: flex;
  align-items: center;
  min-height: 28px;
  padding: 0 3px 0 6px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--color-text-primary);
  font-size: 12.5px;
  transition: background-color 0.08s ease, border-color 0.08s ease;
}

.tag-row:hover {
  background: var(--color-bg-hover);
  border-color: var(--color-border-default);
}

.tag-row.active {
  background: var(--color-accent);
  border-color: var(--color-accent-border);
  color: var(--color-text-inverse);
}

.tag-row.drag-over {
  background: var(--color-accent-soft);
  border-color: var(--color-accent);
  color: var(--color-accent-border);
  box-shadow: inset 0 0 0 1px var(--color-accent);
}

.tag-select {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 5px;
  padding: 5px 4px 5px 2px;
  background: transparent;
  border: none;
  color: inherit;
  font-family: inherit;
  font-size: 12.5px;
  text-align: left;
  cursor: pointer;
}

.tag-hash {
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 700;
  opacity: 0.7;
  flex-shrink: 0;
}

.tag-name {
  flex: 1;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.tag-count {
  font-family: var(--font-mono);
  font-size: 10.5px;
  opacity: 0.75;
  flex-shrink: 0;
}

.tag-action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 20px;
  height: 20px;
  padding: 0;
  background: transparent;
  border: 1px solid transparent;
  color: inherit;
  font-family: var(--font-mono);
  font-size: 12px;
  line-height: 1;
  cursor: pointer;
  opacity: 0.65;
  flex-shrink: 0;
}

.tag-action:hover {
  opacity: 1;
  border-color: currentColor;
}

.inline-input {
  width: 100%;
  min-width: 0;
  height: 24px;
  padding: 0 6px;
  font-family: var(--font-sans);
  font-size: 12px;
  color: var(--color-text-primary);
  background: var(--color-bg-surface);
  border: 1px solid var(--color-accent);
  border-radius: 0;
  outline: none;
}

.explorer-empty {
  margin: 8px 6px;
  font-size: 11px;
  line-height: 1.45;
  color: var(--color-text-muted);
  text-align: left;
}

.explorer-footer {
  padding: 6px;
  border-top: 1px solid var(--color-border-default);
  background: var(--color-bg-chrome);
  flex-shrink: 0;
}

.back-btn {
  width: 100%;
  height: 26px;
  padding: 0 8px;
  background: var(--color-bg-surface);
  color: var(--color-text-primary);
  border: 1px solid var(--color-border-strong);
  box-shadow: inset 0 1px 0 var(--color-inset-light);
  border-radius: 0;
  font-family: var(--font-mono);
  font-size: 10.5px;
  font-weight: 600;
  text-transform: uppercase;
  cursor: pointer;
}

.back-btn:hover {
  background: var(--color-bg-hover);
  border-color: var(--color-text-secondary);
}

@media (max-width: 640px) {
  .sidebar {
    width: 100%;
    max-height: 170px;
    border-right: none;
    border-bottom: 1px solid var(--color-border-default);
  }
}
</style>
