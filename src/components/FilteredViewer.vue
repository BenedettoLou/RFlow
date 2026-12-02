<script setup>
import { openUrl } from "@tauri-apps/plugin-opener";

const props = defineProps({
  items: { type: Array, default: () => [] },
  filters: { type: Array, default: () => [] },
  filterMode: { type: String, default: "or" },
  scopeName: { type: String, default: "All Feeds" },
  totalInScope: { type: Number, default: 0 },
  tags: { type: Array, default: () => [] },
  showTagControls: { type: Boolean, default: false },
});

const emit = defineEmits([
  "toggle-save",
  "add-tag",
  "remove-tag",
  "update:filterMode",
  "remove-filter",
  "reset-filters",
]);

function escapeRegex(str) {
  return str.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function highlightSegments(text, words) {
  if (!text) return [];
  if (!words || words.length === 0) return [{ text, match: false }];

  const sorted = [...words]
    .filter(Boolean)
    .sort((a, b) => b.length - a.length)
    .map(escapeRegex);

  if (sorted.length === 0) return [{ text, match: false }];

  const regex = new RegExp(`(${sorted.join("|")})`, "gi");
  const lowerSet = new Set(words.map((w) => w.toLowerCase()));

  return text
    .split(regex)
    .filter((part) => part.length > 0)
    .map((part) => ({
      text: part,
      match: lowerSet.has(part.toLowerCase()),
    }));
}

function formatDate(pubDate) {
  if (!pubDate) return "";
  const date = new Date(pubDate);
  if (Number.isNaN(date.getTime())) return "";
  return date.toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

function assignedTagsFor(item) {
  const idSet = new Set(item.tagIds || []);
  return props.tags.filter((t) => idSet.has(t.id));
}

function availableTagsFor(item) {
  const idSet = new Set(item.tagIds || []);
  return props.tags.filter((t) => !idSet.has(t.id));
}

function onDragStart(e, item) {
  if (!props.showTagControls || item.id == null) return;
  e.dataTransfer.effectAllowed = "move";
  e.dataTransfer.setData("application/x-rflow-news-id", String(item.id));
  e.dataTransfer.setData("text/plain", String(item.id));
}

function onAddTagSelect(e, item) {
  const raw = e.target.value;
  if (!raw) return;
  emit("add-tag", { newsId: item.id, tagId: Number(raw) });
  e.target.value = "";
}

async function openArticle(link) {
  if (link) {
    await openUrl(link);
  }
}
</script>

<template>
  <div class="filtered-viewer">
    <!-- Prototype Summary Header -->
    <header class="viewer-summary">
      <div class="summary-left">
        <span class="proto-badge">FILTERED</span>
        <span class="summary-stats">
          <strong>{{ items.length }}</strong> of {{ totalInScope }}
          {{ totalInScope === 1 ? "item" : "items" }} in {{ scopeName }}
        </span>
      </div>

      <div class="summary-controls">
        <div class="mode-toggle" role="group" aria-label="Filter match mode">
          <button
            type="button"
            class="mode-btn"
            :class="{ active: filterMode === 'or' }"
            @click="emit('update:filterMode', 'or')"
            title="Match articles containing any filter word"
          >
            ANY (OR)
          </button>
          <button
            type="button"
            class="mode-btn"
            :class="{ active: filterMode === 'and' }"
            @click="emit('update:filterMode', 'and')"
            title="Match articles containing all filter words"
          >
            ALL (AND)
          </button>
        </div>

        <button
          type="button"
          class="summary-reset"
          @click="emit('reset-filters')"
        >
          Reset
        </button>
      </div>
    </header>

    <!-- Active keyword strip inside viewer -->
    <div class="viewer-keywords">
      <span class="keywords-label">Keywords:</span>
      <span
        v-for="word in filters"
        :key="word"
        class="keyword-chip"
      >
        <span>{{ word }}</span>
        <button
          type="button"
          class="chip-remove"
          @click="emit('remove-filter', word)"
          :aria-label="`Remove filter ${word}`"
        >&times;</button>
      </span>
    </div>

    <!-- Filtered Results Prototype List -->
    <div v-if="items.length > 0" class="results-list">
      <article
        v-for="(item, index) in items"
        :key="item.id || item.link || index"
        class="result-row"
        :class="{ draggable: showTagControls }"
        :draggable="showTagControls"
        @dragstart="onDragStart($event, item)"
        @click="openArticle(item.link)"
        :title="item.link || item.title"
      >
        <div v-if="item.image" class="result-thumb">
          <img :src="item.image" :alt="item.title" loading="lazy" draggable="false" />
        </div>

        <div class="result-content">
          <div class="result-meta">
            <span class="result-channel">
              <template v-for="(seg, i) in highlightSegments(item.channel, filters)" :key="i">
                <mark v-if="seg.match" class="hl">{{ seg.text }}</mark>
                <template v-else>{{ seg.text }}</template>
              </template>
            </span>

            <time v-if="formatDate(item.pubDate)" class="result-date" :datetime="item.pubDate">
              {{ formatDate(item.pubDate) }}
            </time>

            <div class="result-actions">
              <select
                v-if="showTagControls && availableTagsFor(item).length > 0"
                class="tag-select"
                value=""
                @click.stop
                @change="onAddTagSelect($event, item)"
                aria-label="Add tag to article"
                title="Add a tag"
              >
                <option value="" disabled>+ Tag</option>
                <option
                  v-for="tag in availableTagsFor(item)"
                  :key="tag.id"
                  :value="tag.id"
                >
                  #{{ tag.name }}
                </option>
              </select>

              <button
                type="button"
                class="save-btn"
                :class="{ saved: item.isSaved }"
                @click.stop="emit('toggle-save', item)"
                :title="item.isSaved ? 'Remove from saved' : 'Save article'"
                :aria-label="item.isSaved ? 'Remove from saved' : 'Save article'"
              >
                {{ item.isSaved ? "-" : "+" }}
              </button>
              <span class="result-arrow" aria-hidden="true">&#8599;</span>
            </div>
          </div>

          <h3 class="result-title">
            <template v-for="(seg, i) in highlightSegments(item.title, filters)" :key="i">
              <mark v-if="seg.match" class="hl">{{ seg.text }}</mark>
              <template v-else>{{ seg.text }}</template>
            </template>
          </h3>

          <p class="result-preview">
            <template v-for="(seg, i) in highlightSegments(item.preview, filters)" :key="i">
              <mark v-if="seg.match" class="hl">{{ seg.text }}</mark>
              <template v-else>{{ seg.text }}</template>
            </template>
          </p>

          <div class="result-tags-bar">
            <div v-if="showTagControls && assignedTagsFor(item).length > 0" class="assigned-tags">
              <span
                v-for="tag in assignedTagsFor(item)"
                :key="tag.id"
                class="tag-pill"
                @click.stop
              >
                <span>#{{ tag.name }}</span>
                <button
                  type="button"
                  class="tag-pill-x"
                  @click.stop="emit('remove-tag', { newsId: item.id, tagId: tag.id })"
                  :aria-label="`Remove tag ${tag.name}`"
                >
                  &times;
                </button>
              </span>
            </div>

            <div v-if="item.matchedWords?.length" class="matched-tags">
              <span class="matched-label">Matched:</span>
              <span
                v-for="word in item.matchedWords"
                :key="word"
                class="matched-pill"
              >
                {{ word }}
              </span>
            </div>
          </div>
        </div>
      </article>
    </div>

    <!-- Empty Match State -->
    <div v-else class="viewer-empty">
      <div class="empty-frame">
        <p class="empty-title">No Matching Articles</p>
        <p class="empty-sub">
          No items in <strong>{{ scopeName }}</strong> match
          {{ filterMode === "and" ? "all" : "any" }} of your active filter words.
        </p>
        <div class="empty-actions">
          <button
            v-if="filterMode === 'and' && filters.length > 1"
            type="button"
            class="empty-btn"
            @click="emit('update:filterMode', 'or')"
          >
            Try ANY (OR)
          </button>
          <button
            type="button"
            class="empty-btn empty-btn-accent"
            @click="emit('reset-filters')"
          >
            Reset Filters
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.filtered-viewer {
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-width: 1120px;
  margin: 0 auto;
  min-height: 100%;
}

/* --- Summary Header --- */
.viewer-summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px;
  padding: 8px 12px;
  background: var(--color-bg-surface);
  border: 1px solid var(--color-border-default);
  box-shadow: 2px 2px 0 var(--color-shadow-offset);
}

.summary-left {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.proto-badge {
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.05em;
  padding: 2px 6px;
  background: var(--color-accent);
  color: var(--color-text-inverse);
  border: 1px solid var(--color-accent-border);
}

.summary-stats {
  font-size: 12px;
  color: var(--color-text-secondary);
}

.summary-stats strong {
  color: var(--color-text-primary);
}

.summary-controls {
  display: flex;
  align-items: center;
  gap: 8px;
}

.mode-toggle {
  display: inline-flex;
  border: 1px solid var(--color-border-strong);
  background: var(--color-bg-chrome);
}

.mode-btn {
  height: 24px;
  padding: 0 8px;
  border: none;
  border-radius: 0;
  background: transparent;
  color: var(--color-text-secondary);
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 600;
  cursor: pointer;
}

.mode-btn + .mode-btn {
  border-left: 1px solid var(--color-border-strong);
}

.mode-btn:hover:not(.active) {
  background: var(--color-bg-hover);
  color: var(--color-text-primary);
}

.mode-btn.active {
  background: var(--color-accent);
  color: var(--color-text-inverse);
}

.summary-reset {
  height: 26px;
  padding: 0 10px;
  background: var(--color-bg-chrome);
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

.summary-reset:hover {
  background: var(--color-bg-hover);
  border-color: var(--color-text-secondary);
}

/* --- Keyword Strip --- */
.viewer-keywords {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  padding: 6px 10px;
  background: var(--color-bg-surface-muted);
  border: 1px solid var(--color-border-subtle);
}

.keywords-label {
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--color-text-muted);
}

.keyword-chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 4px 2px 7px;
  background: var(--color-bg-surface);
  border: 1px solid var(--color-border-strong);
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--color-text-primary);
}

.chip-remove {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--color-text-muted);
  font-size: 12px;
  line-height: 1;
  cursor: pointer;
}

.chip-remove:hover {
  color: var(--color-accent);
}

/* --- Prototype Results List --- */
.results-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.result-row {
  cursor: pointer;
  display: flex;
  background: var(--color-bg-surface);
  border: 1px solid var(--color-border-default);
  box-shadow: 2px 2px 0 var(--color-shadow-offset);
  text-align: left;
  min-width: 0;
  transition: border-color 0.12s ease, box-shadow 0.12s ease, transform 0.08s ease;
}

.result-row.draggable {
  cursor: grab;
}

.result-row.draggable:active {
  cursor: grabbing;
}

.result-row:hover {
  border-color: var(--color-accent);
  box-shadow: 2px 2px 0 var(--color-accent-shadow);
}

.result-row:active {
  transform: translate(1px, 1px);
  box-shadow: 1px 1px 0 var(--color-accent-shadow);
}

.result-thumb {
  width: 148px;
  flex-shrink: 0;
  border-right: 1px solid var(--color-border-subtle);
  background: var(--color-bg-app);
  overflow: hidden;
}

.result-thumb img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.result-content {
  flex: 1;
  min-width: 0;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.result-meta {
  display: flex;
  align-items: center;
  gap: 8px;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--color-border-subtle);
}

.result-channel {
  font-family: var(--font-mono);
  font-size: 10.5px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--color-text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.result-date {
  font-family: var(--font-mono);
  font-size: 10px;
  color: var(--color-text-muted);
  white-space: nowrap;
}

.result-actions {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.tag-select {
  max-width: 115px;
  height: 20px;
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

.result-arrow {
  font-size: 11px;
  color: var(--color-text-muted);
}

.result-title {
  margin: 0;
  font-size: 14px;
  line-height: 1.38;
  font-weight: 600;
  color: var(--color-text-primary);
  overflow-wrap: anywhere;
}

.result-preview {
  margin: 0;
  font-size: 12.5px;
  line-height: 1.5;
  color: var(--color-text-secondary);
  overflow-wrap: anywhere;
}

.hl {
  background: var(--color-accent-soft);
  color: var(--color-accent-border);
  border-bottom: 1px solid var(--color-accent);
  padding: 0 2px;
  font-weight: 600;
}

.result-tags-bar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  padding-top: 4px;
}

.assigned-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.tag-pill {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  padding: 1px 3px 1px 5px;
  background: var(--color-bg-surface-muted);
  border: 1px solid var(--color-border-strong);
  color: var(--color-text-primary);
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 600;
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
  color: var(--color-text-muted);
  font-size: 11px;
  line-height: 1;
  cursor: pointer;
}

.tag-pill-x:hover {
  color: var(--color-accent);
}

.matched-tags {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 5px;
}

.matched-label {
  font-family: var(--font-mono);
  font-size: 10px;
  color: var(--color-text-muted);
  text-transform: uppercase;
}

.matched-pill {
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 600;
  padding: 1px 6px;
  background: var(--color-accent-soft);
  color: var(--color-accent-border);
  border: 1px solid var(--color-accent-shadow);
}

/* --- Empty State --- */
.viewer-empty {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 28px 0;
}

.empty-frame {
  max-width: 380px;
  padding: 22px 24px;
  background: var(--color-bg-surface);
  border: 1px solid var(--color-border-default);
  box-shadow: 3px 3px 0 var(--color-shadow-offset);
  text-align: center;
}

.empty-title {
  margin: 0 0 6px;
  font-size: 13px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--color-text-primary);
}

.empty-sub {
  margin: 0 0 14px;
  font-size: 12px;
  line-height: 1.5;
  color: var(--color-text-secondary);
}

.empty-actions {
  display: flex;
  justify-content: center;
  gap: 8px;
}

.empty-btn {
  height: 28px;
  padding: 0 12px;
  background: var(--color-bg-chrome);
  color: var(--color-text-primary);
  border: 1px solid var(--color-border-strong);
  border-radius: 0;
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 600;
  cursor: pointer;
}

.empty-btn:hover {
  background: var(--color-bg-hover);
}

.empty-btn-accent {
  background: var(--color-accent);
  color: var(--color-text-inverse);
  border-color: var(--color-accent-border);
}

.empty-btn-accent:hover {
  background: var(--color-accent-hover);
}

@media (max-width: 560px) {
  .result-row {
    flex-direction: column;
  }

  .result-thumb {
    width: 100%;
    height: 110px;
    border-right: none;
    border-bottom: 1px solid var(--color-border-subtle);
  }
}
</style>
