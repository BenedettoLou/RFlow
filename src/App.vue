<script setup>
import { ref, computed, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import News from "./components/news.vue";
// https://www.youtube.com/feeds/videos.xml?channel_id=UCY99TnBJ8xyat2lpeN_hcEA
// pulp podcast

const rssUrl = ref("");
const newsItems = ref([]);
const channels = ref([]);
const selectedChannel = ref(null);
const showSavedOnly = ref(false);
const errorMsg = ref("");
const isLoading = ref(false);

const savedCount = computed(
  () => newsItems.value.filter((item) => item.isSaved).length
);

const filteredNews = computed(() => {
  let list = newsItems.value;
  if (showSavedOnly.value) {
    list = list.filter((item) => item.isSaved);
  } else if (selectedChannel.value) {
    list = list.filter((item) => item.channelUrl === selectedChannel.value);
  }
  return [...list].sort((a, b) => b.pubTimestamp - a.pubTimestamp);
});

const activeChannelName = computed(() => {
  if (showSavedOnly.value) return "Saved";
  if (!selectedChannel.value) return "All Feeds";
  return (
    channels.value.find((c) => c.url === selectedChannel.value)?.title || "Feed"
  );
});

function toNewsInputs(items) {
  return items.map((item) => ({
    link: item.link,
    channelFeed: item.channelUrl,
    title: item.title,
    preview: item.preview,
    image: item.image,
    pubDate: item.pubDate,
    pubTimestamp: item.pubTimestamp,
  }));
}

async function loadFromDb() {
  try {
    const [dbChannels, dbNews] = await Promise.all([
      invoke("get_channels"),
      invoke("get_news", { channelFeed: null }),
    ]);

    const titleByFeed = new Map(dbChannels.map((c) => [c.feedUrl, c.title]));

    newsItems.value = dbNews.map((item) => ({
      id: item.id,
      title: item.title,
      preview: item.preview,
      channel: titleByFeed.get(item.channelFeed) || item.channelFeed,
      channelUrl: item.channelFeed,
      link: item.link,
      image: item.image,
      pubDate: item.pubDate,
      pubTimestamp: item.pubTimestamp,
      isSaved: Boolean(item.isSaved),
    }));

    channels.value = dbChannels.map((c) => ({
      id: c.id,
      title: c.title,
      url: c.feedUrl,
      link: c.siteLink,
      count: newsItems.value.filter((item) => item.channelUrl === c.feedUrl).length,
    }));
  } catch (err) {
    errorMsg.value = `Failed to load saved feeds: ${err}`;
    console.error(err);
  }
}

onMounted(loadFromDb);

function stripHtml(text) {
  if (!text) return "";
  const doc = new DOMParser().parseFromString(text, "text/html");
  const clean = (doc.body.textContent || "").replace(/\s+/g, " ").trim();
  return clean.length > 160 ? clean.slice(0, 160) + "..." : clean;
}

function extractImage(node) {
  const mediaThumb = node.getElementsByTagName("media:thumbnail")[0];
  if (mediaThumb?.getAttribute("url")) return mediaThumb.getAttribute("url");

  const mediaContent = node.getElementsByTagName("media:content")[0];
  if (mediaContent?.getAttribute("url")) return mediaContent.getAttribute("url");

  const enclosure = node.querySelector('enclosure[type^="image"]');
  if (enclosure?.getAttribute("url")) return enclosure.getAttribute("url");

  return "";
}

function extractPubDate(node) {
  const raw =
    node.querySelector("pubDate, published, updated")?.textContent?.trim() ||
    node.getElementsByTagName("dc:date")[0]?.textContent?.trim() ||
    "";
  const ts = raw ? Date.parse(raw) : NaN;
  return {
    pubDate: raw,
    pubTimestamp: Number.isNaN(ts) ? 0 : ts,
  };
}

function parseFeed(xmlString, fallbackUrl) {
  const doc = new DOMParser().parseFromString(xmlString, "text/xml");
  if (doc.querySelector("parsererror")) {
    throw new Error("Invalid RSS/Atom XML received.");
  }

  const isAtom = doc.documentElement.nodeName.toLowerCase() === "feed";

  if (isAtom) {
    const channelTitle =
      doc.querySelector("feed > title")?.textContent?.trim() || fallbackUrl;
    const channelLink =
      doc.querySelector('feed > link[rel="alternate"]')?.getAttribute("href") ||
      fallbackUrl;
    const entries = Array.from(doc.querySelectorAll("entry"));
    const items = entries.map((entry) => {
      const mediaDesc =
        entry.getElementsByTagName("media:description")[0]?.textContent ||
        entry.querySelector("summary, content")?.textContent ||
        "";
      const { pubDate, pubTimestamp } = extractPubDate(entry);
      return {
        title: entry.querySelector("title")?.textContent?.trim() || "Untitled",
        preview: stripHtml(mediaDesc) || "No preview available.",
        channel: channelTitle,
        channelUrl: fallbackUrl,
        link: entry.querySelector("link")?.getAttribute("href") || "",
        image: extractImage(entry),
        pubDate,
        pubTimestamp,
      };
    });
    return { channelTitle, channelLink, items };
  }

  const channelTitle =
    doc.querySelector("channel > title")?.textContent?.trim() || fallbackUrl;
  const channelLink =
    doc.querySelector("channel > link")?.textContent?.trim() || fallbackUrl;
  const rssItems = Array.from(doc.querySelectorAll("item"));
  const items = rssItems.map((item) => {
    const { pubDate, pubTimestamp } = extractPubDate(item);
    return {
      title: item.querySelector("title")?.textContent?.trim() || "Untitled",
      preview:
        stripHtml(item.querySelector("description")?.textContent || "") ||
        "No preview available.",
      channel: channelTitle,
      channelUrl: fallbackUrl,
      link: item.querySelector("link")?.textContent?.trim() || "",
      image: extractImage(item),
      pubDate,
      pubTimestamp,
    };
  });

  return { channelTitle, channelLink, items };
}

async function addRss() {
  const url = rssUrl.value.trim();
  if (!url) return;

  errorMsg.value = "";
  isLoading.value = true;

  try {
    const xml = await invoke("fetch_rss", { url });
    const { channelTitle, channelLink, items } = parseFeed(xml, url);

    await invoke("save_channel_and_news", {
      title: channelTitle,
      feedUrl: url,
      siteLink: channelLink,
      items: toNewsInputs(items),
    });

    await loadFromDb();
    rssUrl.value = "";
  } catch (err) {
    errorMsg.value = `Failed to fetch RSS: ${err}`;
    console.error(err);
  } finally {
    isLoading.value = false;
  }
}

async function refreshFeeds() {
  if (channels.value.length === 0 || isLoading.value) return;

  errorMsg.value = "";
  isLoading.value = true;
  try {
    const targets =
      !showSavedOnly.value && selectedChannel.value
        ? channels.value.filter((c) => c.url === selectedChannel.value)
        : channels.value;

    for (const ch of targets) {
      const xml = await invoke("fetch_rss", { url: ch.url });
      const { channelTitle, channelLink, items } = parseFeed(xml, ch.url);
      await invoke("save_channel_and_news", {
        title: channelTitle,
        feedUrl: ch.url,
        siteLink: channelLink,
        items: toNewsInputs(items),
      });
    }

    await loadFromDb();
  } catch (err) {
    errorMsg.value = `Failed to refresh feeds: ${err}`;
    console.error(err);
  } finally {
    isLoading.value = false;
  }
}

async function toggleSave(item) {
  const nextSaved = !item.isSaved;
  try {
    await invoke("set_news_saved", { id: item.id, isSaved: nextSaved });
    item.isSaved = nextSaved;
  } catch (err) {
    errorMsg.value = `Failed to update saved state: ${err}`;
    console.error(err);
  }
}

function selectAllFeeds() {
  showSavedOnly.value = false;
  selectedChannel.value = null;
  refreshFeeds();
}

function selectChannel(url) {
  showSavedOnly.value = false;
  selectedChannel.value = url;
}

function toggleSavedView() {
  showSavedOnly.value = !showSavedOnly.value;
}

async function removeChannel(url) {
  try {
    await invoke("delete_channel", { feedUrl: url });
    channels.value = channels.value.filter((c) => c.url !== url);
    newsItems.value = newsItems.value.filter((item) => item.channelUrl !== url);
    if (selectedChannel.value === url) {
      selectedChannel.value = null;
    }
  } catch (err) {
    errorMsg.value = `Failed to remove channel: ${err}`;
    console.error(err);
  }
}
</script>

<template>
  <div class="shell">
    <!-- Platinum-inspired pinstriped title bar -->
    <header class="titlebar">
      <div class="titlebar-badge">
        <span class="titlebar-square" aria-hidden="true"></span>
        <h1>RFlow</h1>
      </div>
    </header>

    <!-- Solid toolbar for adding & refreshing feeds -->
    <section class="toolbar">
      <label class="toolbar-label" for="rss-url-input">Feed URL</label>
      <input
        id="rss-url-input"
        class="url-input"
        type="text"
        v-model="rssUrl"
        placeholder="https://example.com/feed.xml"
        @keyup.enter="addRss"
      />
      <button class="btn btn-primary" @click="addRss" :disabled="isLoading">
        {{ isLoading ? "Loading..." : "+" }}
      </button>
      <button
        class="btn btn-secondary"
        @click="refreshFeeds"
        :disabled="isLoading || channels.length === 0"
        :title="!showSavedOnly && selectedChannel ? `Refresh ${activeChannelName}` : 'Refresh all channels'"
      >
        Refresh
      </button>
    </section>

    <!-- Inline alert banner -->
    <div v-if="errorMsg" class="alert-bar" role="alert">
      <span class="alert-tag">ERROR</span>
      <span class="alert-text">{{ errorMsg }}</span>
      <button class="alert-close" @click="errorMsg = ''" aria-label="Dismiss">&times;</button>
    </div>

    <!-- Main 2-pane structured workspace -->
    <main class="workspace">
      <!-- Left pane: Channels -->
      <aside class="sidebar">
        <div class="pane-header">
          <span>Channels</span>
          <span class="pane-count">{{ channels.length }}</span>
        </div>

        <nav class="channel-list" aria-label="Subscribed channels">
          <button
            class="channel-item"
            :class="{ active: !showSavedOnly && selectedChannel === null }"
            @click="selectAllFeeds"
          >
            <span class="channel-name">All Feeds</span>
            <span class="channel-count">{{ newsItems.length }}</span>
          </button>

          <div
            v-for="channel in channels"
            :key="channel.url"
            class="channel-row"
            :class="{ active: !showSavedOnly && selectedChannel === channel.url }"
          >
            <button
              class="channel-select"
              @click="selectChannel(channel.url)"
              :title="channel.title"
            >
              <span class="channel-name">{{ channel.title }}</span>
              <span class="channel-count">{{ channel.count }}</span>
            </button>
            <a
              class="channel-action"
              :href="channel.link"
              @click.prevent="openUrl(channel.link)"
              title="Open channel website"
              aria-label="Open channel website"
            >&#8599;</a>
            <button
              class="channel-action"
              @click="removeChannel(channel.url)"
              title="Remove channel"
              aria-label="Remove channel"
            >&times;</button>
          </div>

          <p v-if="channels.length === 0" class="sidebar-empty">
            No channels added yet.
          </p>
        </nav>
      </aside>

      <!-- Right pane: Articles responsive grid (up to 4 columns) -->
      <section class="content-pane">
        <div class="pane-header">
          <span>{{ activeChannelName }}</span>
          <span class="pane-count">{{ filteredNews.length }} items</span>
        </div>

        <div class="feed-scroll">
          <div v-if="filteredNews.length > 0" class="box">
            <News
              v-for="(item, index) in filteredNews"
              :key="item.id || item.link || index"
              :title="item.title"
              :preview="item.preview"
              :channel="item.channel"
              :link="item.link"
              :image="item.image"
              :pub-date="item.pubDate"
              :is-saved="item.isSaved"
              @toggle-save="toggleSave(item)"
            />
          </div>

          <div v-else class="empty-state">
            <div class="empty-frame">
              <p class="empty-title">
                {{ showSavedOnly ? "No Saved Articles" : "No Articles Loaded" }}
              </p>
              <p class="empty-sub">
                <template v-if="showSavedOnly">
                  Press <strong>+</strong> on any article card to add it to your saved collection.
                </template>
                <template v-else>
                  Paste an RSS or Atom feed URL above and press <strong>+</strong>.
                </template>
              </p>
            </div>
          </div>
        </div>
      </section>
    </main>

    <!-- Classic hairline status bar -->
    <footer class="statusbar">
      <div class="status-cell">
        {{ newsItems.length }} {{ newsItems.length === 1 ? "article" : "articles" }}
      </div>
      <div class="status-cell">
        {{ channels.length }} {{ channels.length === 1 ? "channel" : "channels" }}
      </div>
      <button
        type="button"
        class="status-btn"
        :class="{ active: showSavedOnly }"
        @click="toggleSavedView"
        :aria-pressed="showSavedOnly"
        title="Show only saved articles"
      >
        Saved ({{ savedCount }})
      </button>
    </footer>
  </div>
</template>

<style scoped>
.shell {
  display: flex;
  flex-direction: column;
  height: 100vh;
  width: 100vw;
  background: var(--color-bg-app);
  color: var(--color-text-primary);
  overflow: hidden;
}

/* --- Platinum-inspired Pinstripe Title Bar --- */
.titlebar {
  display: flex;
  align-items: center;
  justify-content: center;
  font-family: var(--font-mono);
  gap: 10px;
  height: 30px;
  padding: 0 12px;
  background: var(--color-bg-chrome);
  border-bottom: 1px solid var(--color-border-default);
  box-shadow: inset 0 1px 0 var(--color-bg-highlight);
  user-select: none;
  flex-shrink: 0;
}

.titlebar-badge {
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 0 8px;
}

.titlebar-square {
  width: 9px;
  height: 9px;
  border: 1px solid var(--color-accent-border);
  background: var(--color-accent);
}

.titlebar h1 {
  margin: 0;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--color-text-primary);
}

/* --- Toolbar --- */
.toolbar {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 14px;
  background: var(--color-bg-toolbar);
  border-bottom: 1px solid var(--color-border-default);
  flex-shrink: 0;
}

.toolbar-label {
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--color-text-secondary);
  white-space: nowrap;
}

.url-input {
  flex: 1;
  min-width: 0;
  height: 30px;
  padding: 0 10px;
  font-size: 12.5px;
  font-family: inherit;
  color: var(--color-text-primary);
  background: var(--color-bg-surface);
  border: 1px solid var(--color-border-strong);
  box-shadow: inset 1px 1px 0 var(--color-bg-app);
  border-radius: 0;
  outline: none;
}

.url-input::placeholder {
  color: var(--color-text-muted);
}

.url-input:focus {
  border-color: var(--color-accent);
  box-shadow: inset 0 0 0 1px var(--color-accent);
}

.btn {
  height: 30px;
  padding: 0 14px;
  font-size: 12px;
  font-weight: 600;
  font-family: inherit;
  letter-spacing: 0.01em;
  border-radius: 0;
  cursor: pointer;
  white-space: nowrap;
  transition: background-color 0.1s ease, border-color 0.1s ease;
}

.btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.btn-primary {
  font-family: var(--font-mono);
  background: var(--color-accent);
  color: var(--color-text-inverse);
  border: 1px solid var(--color-accent-border);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.2);
}

.btn-primary:hover:not(:disabled) {
  background: var(--color-accent-hover);
}

.btn-primary:active:not(:disabled) {
  background: var(--color-accent-active);
}

.btn-secondary {
  background: var(--color-bg-chrome);
  color: var(--color-text-primary);
  border: 1px solid var(--color-border-strong);
  box-shadow: inset 0 1px 0 var(--color-inset-light);
}

.btn-secondary:hover:not(:disabled) {
  background: var(--color-bg-hover);
  border-color: var(--color-text-secondary);
}

.btn-secondary:active:not(:disabled) {
  background: var(--color-bg-pressed);
  box-shadow: inset 1px 1px 0 var(--color-inset-dark);
}

/* --- Error Banner --- */
.alert-bar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 7px 14px;
  background: var(--color-accent-soft);
  border-bottom: 1px solid var(--color-accent-shadow);
  font-size: 12px;
  color: var(--color-accent-border);
  flex-shrink: 0;
}

.alert-tag {
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 700;
  padding: 1px 5px;
  background: var(--color-accent);
  color: var(--color-text-inverse);
}

.alert-text {
  flex: 1;
  text-align: left;
  overflow-wrap: anywhere;
}

.alert-close {
  background: transparent;
  border: 1px solid transparent;
  color: var(--color-accent-border);
  font-size: 15px;
  line-height: 1;
  padding: 2px 6px;
  cursor: pointer;
}

.alert-close:hover {
  border-color: var(--color-accent-shadow);
  background: var(--color-bg-surface);
}

/* --- Main Split Workspace --- */
.workspace {
  display: flex;
  flex: 1;
  min-height: 0;
  background: var(--color-bg-pane);
}

.pane-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 28px;
  padding: 0 12px;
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

.pane-count {
  color: var(--color-text-muted);
}

/* --- Sidebar (Channels) --- */
.sidebar {
  width: 215px;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  background: var(--color-bg-sidebar);
  border-right: 1px solid var(--color-border-default);
  min-height: 0;
}

.channel-list {
  flex: 1;
  overflow-y: auto;
  padding: 6px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.channel-item,
.channel-row {
  display: flex;
  align-items: center;
  border: 1px solid transparent;
  background: transparent;
  color: var(--color-text-primary);
  font-size: 12.5px;
  text-align: left;
}

.channel-item {
  width: 100%;
  justify-content: space-between;
  padding: 6px 8px;
  cursor: pointer;
  font-family: inherit;
  font-weight: 600;
}

.channel-select {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  padding: 6px 6px 6px 8px;
  background: transparent;
  border: none;
  color: inherit;
  font-family: inherit;
  font-size: 12.5px;
  text-align: left;
  cursor: pointer;
}

.channel-item:hover,
.channel-row:hover {
  background: var(--color-bg-hover);
  border-color: var(--color-border-default);
}

.channel-item.active,
.channel-row.active {
  background: var(--color-accent);
  border-color: var(--color-accent-border);
  color: var(--color-text-inverse);
}

.channel-name {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.channel-count {
  font-family: var(--font-mono);
  font-size: 10.5px;
  opacity: 0.75;
  flex-shrink: 0;
}

.channel-action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  margin-right: 2px;
  background: transparent;
  border: 1px solid transparent;
  color: inherit;
  font-size: 12px;
  text-decoration: none;
  cursor: pointer;
  opacity: 0.7;
  flex-shrink: 0;
}

.channel-action:hover {
  opacity: 1;
  border-color: currentColor;
}

.sidebar-empty {
  margin: 12px 8px;
  font-size: 11.5px;
  color: var(--color-text-muted);
  text-align: left;
}

/* --- Right Pane (Feed Grid) --- */
.content-pane {
  flex: 1;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: var(--color-bg-pane);
}

.feed-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 14px;
  container-type: inline-size;
  container-name: feed;
}

.box {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 12px;
  max-width: 1440px;
  margin: 0 auto;
}

@container feed (max-width: 960px) {
  .box {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}

@container feed (max-width: 700px) {
  .box {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@container feed (max-width: 440px) {
  .box {
    grid-template-columns: 1fr;
  }
}

.empty-state {
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.empty-frame {
  max-width: 340px;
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
  margin: 0;
  font-size: 12px;
  line-height: 1.5;
  color: var(--color-text-secondary);
}

/* --- Bottom Status Bar --- */
.statusbar {
  display: flex;
  align-items: center;
  height: 24px;
  background: var(--color-bg-chrome);
  border-top: 1px solid var(--color-border-default);
  box-shadow: inset 0 1px 0 var(--color-bg-highlight);
  font-family: var(--font-mono);
  font-size: 10.5px;
  color: var(--color-text-secondary);
  user-select: none;
  flex-shrink: 0;
}

.status-cell {
  padding: 0 12px;
  height: 100%;
  display: flex;
  align-items: center;
  border-right: 1px solid var(--color-border-default);
}

.status-btn {
  margin-left: auto;
  height: 100%;
  padding: 0 12px;
  display: inline-flex;
  align-items: center;
  background: transparent;
  color: var(--color-text-primary);
  border: none;
  border-left: 1px solid var(--color-border-default);
  border-radius: 0;
  font-family: var(--font-mono);
  font-size: 10.5px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  cursor: pointer;
  transition: background-color 0.1s ease, color 0.1s ease;
}

.status-btn:hover {
  background: var(--color-bg-hover);
}

.status-btn.active {
  background: var(--color-accent);
  color: var(--color-text-inverse);
  border-left-color: var(--color-accent-border);
}

.status-btn.active:hover {
  background: var(--color-accent-hover);
}

@media (max-width: 640px) {
  .workspace {
    flex-direction: column;
  }

  .sidebar {
    width: 100%;
    max-height: 140px;
    border-right: none;
    border-bottom: 1px solid var(--color-border-default);
  }
}
</style>

<style>
*,
*::before,
*::after {
  box-sizing: border-box;
}

html,
body,
#app {
  margin: 0;
  padding: 0;
  height: 100%;
  width: 100%;
  background-color: var(--color-bg-app);
  color: var(--color-text-primary);
  font-family: var(--font-sans);
  font-size: 14px;
  line-height: 1.4;
  -webkit-font-smoothing: antialiased;
}

/* Straight, clean Platinum-inspired scrollbars */
::-webkit-scrollbar {
  width: 12px;
  height: 12px;
}

::-webkit-scrollbar-track {
  background: var(--color-scroll-track);
  border-left: 1px solid var(--color-border-subtle);
}

::-webkit-scrollbar-thumb {
  background: var(--color-scroll-thumb);
  border: 1px solid var(--color-scroll-thumb-border);
  box-shadow: inset 1px 1px 0 var(--color-bg-app);
}

::-webkit-scrollbar-thumb:hover {
  background: var(--color-scroll-thumb-hover);
}
</style>
