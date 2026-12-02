<script setup>
import { computed } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";

const props = defineProps({
  newsId: { type: Number, default: null },
  title: { type: String, default: "Name of the news" },
  preview: { type: String, default: "Little preview..." },
  channel: { type: String, default: "Which channel" },
  link: { type: String, default: "" },
  image: { type: String, default: "" },
  pubDate: { type: String, default: "" },
  isSaved: { type: Boolean, default: false },
  tagIds: { type: Array, default: () => [] },
  tags: { type: Array, default: () => [] },
  showTagControls: { type: Boolean, default: false },
});

const emit = defineEmits(["toggle-save", "add-tag", "remove-tag"]);

const formattedDate = computed(() => {
  if (!props.pubDate) return "";
  const date = new Date(props.pubDate);
  if (Number.isNaN(date.getTime())) return "";
  return date.toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
});

const assignedTags = computed(() => {
  const idSet = new Set(props.tagIds);
  return props.tags.filter((t) => idSet.has(t.id));
});

const availableTags = computed(() => {
  const idSet = new Set(props.tagIds);
  return props.tags.filter((t) => !idSet.has(t.id));
});

function onDragStart(e) {
  if (!props.showTagControls || props.newsId == null) return;
  e.dataTransfer.effectAllowed = "move";
  e.dataTransfer.setData("application/x-rflow-news-id", String(props.newsId));
  e.dataTransfer.setData("text/plain", String(props.newsId));
}

function onAddTagSelect(e) {
  const raw = e.target.value;
  if (!raw) return;
  emit("add-tag", Number(raw));
  e.target.value = "";
}

async function openArticle() {
  if (props.link) {
    await openUrl(props.link);
  }
}
</script>

<template>
  <article
    class="news-card"
    :class="{ draggable: showTagControls }"
    :draggable="showTagControls"
    @dragstart="onDragStart"
    @click="openArticle"
    :title="link || title"
  >
    <header class="card-header">
      <span class="card-channel">{{ channel }}</span>
      <div class="card-actions">
        <button
          type="button"
          class="save-btn"
          :class="{ saved: isSaved }"
          @click.stop="emit('toggle-save')"
          :title="isSaved ? 'Remove from saved' : 'Save article'"
          :aria-label="isSaved ? 'Remove from saved' : 'Save article'"
        >
          {{ isSaved ? "-" : "+" }}
        </button>
        <span class="card-arrow" aria-hidden="true">&#8599;</span>
      </div>
    </header>

    <div v-if="image" class="card-thumb">
      <img :src="image" :alt="title" loading="lazy" draggable="false" />
    </div>

    <div class="card-body">
      <h3 class="card-title">{{ title }}</h3>
      <p class="card-preview">{{ preview }}</p>

      <!-- Multi-tag pills (shown in Saved mode) -->
      <div v-if="showTagControls && assignedTags.length > 0" class="card-tags">
        <span
          v-for="tag in assignedTags"
          :key="tag.id"
          class="tag-pill"
          @click.stop
        >
          <span>#{{ tag.name }}</span>
          <button
            type="button"
            class="tag-pill-x"
            @click.stop="emit('remove-tag', tag.id)"
            :aria-label="`Remove tag ${tag.name}`"
            :title="`Remove #${tag.name}`"
          >
            &times;
          </button>
        </span>
      </div>

      <div class="card-footer">
        <time v-if="formattedDate" class="card-date" :datetime="pubDate">
          {{ formattedDate }}
        </time>

        <select
          v-if="showTagControls && availableTags.length > 0"
          class="tag-select"
          value=""
          @click.stop
          @change="onAddTagSelect"
          aria-label="Add tag to article"
          title="Add a tag"
        >
          <option value="" disabled>+ Tag</option>
          <option
            v-for="tag in availableTags"
            :key="tag.id"
            :value="tag.id"
          >
            #{{ tag.name }}
          </option>
        </select>
      </div>
    </div>
  </article>
</template>

<style scoped>
.news-card {
  cursor: pointer;
  display: flex;
  flex-direction: column;
  background: var(--color-bg-surface);
  border: 1px solid var(--color-border-default);
  box-shadow: 2px 2px 0 var(--color-shadow-offset);
  text-align: left;
  min-width: 0;
  overflow-wrap: anywhere;
  transition: border-color 0.12s ease, box-shadow 0.12s ease, transform 0.08s ease;
}

.news-card.draggable {
  cursor: grab;
}

.news-card.draggable:active {
  cursor: grabbing;
}

.news-card:hover {
  border-color: var(--color-accent);
  box-shadow: 2px 2px 0 var(--color-accent-shadow);
}

.news-card:hover .card-header {
  background: var(--color-accent);
  border-bottom-color: var(--color-accent);
  color: var(--color-text-inverse);
}

.news-card:hover .card-arrow {
  color: var(--color-text-inverse);
}

.news-card:hover .save-btn {
  border-color: var(--color-text-inverse);
  color: var(--color-text-inverse);
  background: transparent;
}

.news-card:hover .save-btn:hover {
  background: var(--color-text-inverse);
  color: var(--color-accent);
}

.news-card:active {
  transform: translate(1px, 1px);
  box-shadow: 1px 1px 0 var(--color-accent-shadow);
}

.card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 5px 8px 5px 10px;
  background: var(--color-bg-surface-muted);
  border-bottom: 1px solid var(--color-border-subtle);
  color: var(--color-text-secondary);
  transition: background-color 0.12s ease, color 0.12s ease;
}

.card-channel {
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.card-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.save-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  padding: 0;
  font-family: var(--font-mono);
  font-size: 12px;
  font-weight: 700;
  line-height: 1;
  background: var(--color-bg-surface);
  color: var(--color-text-primary);
  border: 1px solid var(--color-border-strong);
  border-radius: 0;
  cursor: pointer;
  transition: background-color 0.1s ease, color 0.1s ease, border-color 0.1s ease;
}

.save-btn:hover {
  background: var(--color-bg-hover);
  border-color: var(--color-text-primary);
}

.save-btn.saved {
  background: var(--color-accent);
  color: var(--color-text-inverse);
  border-color: var(--color-accent-border);
}

.card-arrow {
  font-size: 11px;
  line-height: 1;
  color: var(--color-text-muted);
  flex-shrink: 0;
}

.card-thumb {
  border-bottom: 1px solid var(--color-border-subtle);
  background: var(--color-bg-app);
  overflow: hidden;
  height: 104px;
}

.card-thumb img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.card-body {
  padding: 12px 12px 12px;
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.card-title {
  margin: 0;
  font-size: 13.5px;
  line-height: 1.38;
  font-weight: 600;
  color: var(--color-text-primary);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.card-preview {
  margin: 0;
  font-size: 12px;
  line-height: 1.5;
  color: var(--color-text-secondary);
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.card-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  padding-top: 4px;
}

.tag-pill {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  padding: 1px 3px 1px 5px;
  background: var(--color-accent-soft);
  border: 1px solid var(--color-accent-shadow);
  color: var(--color-accent-border);
  font-family: var(--font-mono);
  font-size: 9.5px;
  font-weight: 600;
  line-height: 1.2;
}

.tag-pill-x {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 13px;
  height: 13px;
  padding: 0;
  border: none;
  background: transparent;
  color: inherit;
  font-size: 11px;
  line-height: 1;
  cursor: pointer;
  opacity: 0.75;
}

.tag-pill-x:hover {
  opacity: 1;
  color: var(--color-text-primary);
}

.card-footer {
  margin-top: auto;
  padding-top: 8px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.card-date {
  font-family: var(--font-mono);
  font-size: 10px;
  color: var(--color-text-muted);
  white-space: nowrap;
}

.tag-select {
  margin-left: auto;
  max-width: 110px;
  height: 21px;
  padding: 0 4px;
  font-family: var(--font-mono);
  font-size: 10px;
  color: var(--color-text-primary);
  background: var(--color-bg-surface-muted);
  border: 1px solid var(--color-border-strong);
  border-radius: 0;
  outline: none;
  cursor: pointer;
}

.tag-select:focus {
  border-color: var(--color-accent);
}
</style>
