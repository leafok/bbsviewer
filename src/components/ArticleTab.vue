<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import DOMPurify from "dompurify";
import { NAlert, NButton, NEmpty, NSpace, NSpin, NTag } from "naive-ui";
import type { ArticleTab } from "../stores/app";
import { useAppStore } from "../stores/app";
import { api } from "../api";

const props = defineProps<{ tab: ArticleTab }>();
const store = useAppStore();

const data = computed(() => props.tab.data);
const rootEl = ref<HTMLElement | null>(null);

async function scrollToFocus() {
  if (!props.tab.data) return;
  await nextTick();
  const selector = `.article-card[data-aid="${props.tab.focusAid}"]`;
  const target = rootEl.value?.querySelector(selector) as HTMLElement | null;
  if (target) {
    target.scrollIntoView({ block: "start" });
  }
}

watch(
  () => [props.tab.loading, props.tab.data, props.tab.focusAid, store.activeTab],
  () => {
    if (!props.tab.loading && store.activeTab === props.tab.id) {
      void scrollToFocus();
    }
  },
  { immediate: true },
);

function resolveUrl(raw: string): string {
  const value = raw.trim();
  if (!value) return value;
  if (/^(https?:|mailto:|data:|javascript:|#)/i.test(value)) return value;
  if (value.startsWith("//")) return `https:${value}`;
  if (value.startsWith("/")) return `${store.originUrl}${value}`;
  return `${store.baseUrl}/${value.replace(/^\.?\//, "")}`;
}

function safeContent(html: string): string {
  const cleaned = DOMPurify.sanitize(html || "", { ADD_ATTR: ["target"] });
  const holder = document.createElement("div");
  holder.innerHTML = cleaned;
  holder.querySelectorAll("a").forEach((anchor) => {
    const href = anchor.getAttribute("href");
    if (href) {
      anchor.setAttribute("href", resolveUrl(href));
      anchor.setAttribute("target", "_blank");
      anchor.setAttribute("rel", "noopener noreferrer");
    }
  });
  holder.querySelectorAll("img").forEach((img) => {
    const src = img.getAttribute("src");
    if (src) {
      img.setAttribute("src", resolveUrl(src));
      img.setAttribute("loading", "lazy");
    }
  });
  return holder.innerHTML;
}

function expressionIcon(icon: string): string {
  return `${store.baseUrl}/images/expression/${icon}.gif`;
}

function openUrl(url: string) {
  api
    .openExternal(url)
    .then(() => {
      store.status = "已在外部浏览器打开";
    })
    .catch((e) => {
      store.status = String(e);
    });
}

function openAttachment(url: string) {
  openUrl(resolveUrl(url));
}

function openTopic(id: number) {
  if (!id) return;
  store.openArticle(id, props.tab.ex);
}

function onContentClick(event: MouseEvent) {
  const target = event.target as HTMLElement | null;
  const anchor = target?.closest("a");
  if (!anchor) return;
  const href = anchor.getAttribute("href") || "";
  if (href.startsWith("#")) {
    event.preventDefault();
    return;
  }
  event.preventDefault();
  if (/^(https?:|mailto:)/i.test(href)) {
    openUrl(href);
  }
}

const browserUrl = computed(() =>
  data.value
    ? `${store.baseUrl}/view_article.php?id=${data.value.id}&ex=${props.tab.ex}&theme=default`
    : "",
);
</script>

<template>
  <div ref="rootEl" class="article-tab">
    <div v-if="tab.loading" class="center-box">
      <n-spin size="small" />
    </div>
    <n-alert v-else-if="tab.error" type="error">{{ tab.error }}</n-alert>
    <template v-else-if="data">
      <div class="article-toolbar">
        <div class="topic-meta">
          <n-tag size="small" :bordered="false">#{{ data.id }}</n-tag>
          <span class="section-name">{{ data.section_title }}</span>
          <n-tag v-if="data.ex" size="small" type="info">文摘</n-tag>
          <n-tag v-if="data.gen_ex" size="small" type="success">精华</n-tag>
          <n-tag v-if="data.lock" size="small" type="warning">锁定</n-tag>
          <span class="meta">回复 {{ data.reply_count }} · 点击 {{ data.view_count }}</span>
        </div>
        <n-space size="small">
          <n-button size="tiny" :disabled="!data.previous_id" @click="openTopic(data.previous_id)">
            上一主题
          </n-button>
          <n-button size="tiny" :disabled="!data.next_id" @click="openTopic(data.next_id)">
            下一主题
          </n-button>
          <n-button size="tiny" @click="store.openComposeNew(data.sid, tab.ex)">发新帖</n-button>
          <n-button size="tiny" @click="store.openComposeReply(data.id, data.title, data.sid, tab.ex)">回帖</n-button>
          <n-button size="tiny" @click="openUrl(browserUrl)">浏览器</n-button>
          <n-button size="tiny" @click="store.refreshTab(tab.id)">刷新</n-button>
        </n-space>
      </div>

      <div class="article-list">
        <div
          v-for="item in data.articles"
          :key="item.aid"
          class="article-card"
          :class="{ deleted: !item.visible, focused: tab.focusAid === item.aid }"
          :data-aid="item.aid"
        >
          <div class="article-head">
            <div class="author">
              <span class="name">{{ item.username }} ({{ item.nickname }})</span>
              <span class="rank">{{ item.rank }} · 经验 {{ item.exp }}</span>
            </div>
            <div class="time">{{ item.sub_dt }} · {{ item.sub_ip }}</div>
          </div>
          <div class="article-title">
            <img v-if="item.icon" class="expr-icon" :src="expressionIcon(item.icon)" alt="" />
            <span class="title-text">{{ item.title }}</span>
            <n-tag v-if="item.transship" size="tiny" type="warning">转载</n-tag>
            <n-tag v-if="!item.visible" size="tiny" type="error">已删除</n-tag>
            <n-tag v-if="item.m_del" size="tiny" type="error">管理删除</n-tag>
          </div>
          <pre class="article-pre" v-html="safeContent(item.content_html)" @click="onContentClick"></pre>
          <div v-if="item.attachments.length" class="attachments">
            <div class="att-label">附件</div>
            <div v-for="att in item.attachments" :key="att.aid" class="attachment">
              <a href="#" @click.prevent="openAttachment(att.url)">{{ att.filename }}</a>
              <span class="att-size">({{ att.size }} 字节)</span>
              <n-tag v-if="!att.check" size="tiny" type="warning">未审核</n-tag>
            </div>
          </div>
          <div class="article-foot">
            长度 {{ item.length }} 字 ·
            <a href="#" @click.prevent="openUrl(`${store.baseUrl}/view_article.php?id=${item.aid}&ex=${tab.ex}&theme=default`)">
              #{{ item.aid }}
            </a>
          </div>
        </div>
      </div>
    </template>
    <n-empty v-else description="没有内容" />
  </div>
</template>
