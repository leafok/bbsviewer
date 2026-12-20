<script setup lang="ts">
import { computed, ref } from "vue";
import {
  NAlert,
  NButton,
  NButtonGroup,
  NConfigProvider,
  NInput,
  NModal,
  NPagination,
  NRadioButton,
  NRadioGroup,
  NSelect,
  NSpace,
  NSpin,
  NTabs,
  NTabPane,
  NTag,
  dateZhCN,
  zhCN,
} from "naive-ui";
import { onMounted } from "vue";
import { useAppStore } from "./stores/app";
import { api } from "./api";
import packageInfo from "../package.json";
import type { OfflinePackage } from "./api";
import ArticleTab from "./components/ArticleTab.vue";
import OfflineTab from "./components/OfflineTab.vue";
import LoginDialog from "./components/LoginDialog.vue";
import SettingsDialog from "./components/SettingsDialog.vue";
import ComposeDialog from "./components/ComposeDialog.vue";

const store = useAppStore();
const aboutVisible = ref(false);

onMounted(() => {
  store.init();
});

const offlineMap = computed(() => {
  const map = new Map<number, OfflinePackage>();
  for (const pkg of store.offlinePackages) {
    map.set(pkg.sid, pkg);
  }
  return map;
});

const pageOptions = [10, 20, 30, 50].map((v) => ({ label: `${v} 篇/页`, value: v }));

function displayAuthor(item: { username: string; nickname: string }): string {
  if (store.listQuery.useNick) {
    return item.nickname || item.username;
  }
  return item.username;
}

function iconUrl(icon: string): string {
  return `${store.baseUrl}/images/expression/${icon}.gif`;
}

function formatSize(bytes?: number): string {
  if (!bytes) return "";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

function openWebsite() {
  api.openExternal("https://fenglin.info").catch((e) => {
    store.status = String(e);
  });
}

function openFromList(item: { aid: number; tid: number }) {
  const head = item.tid && item.tid > 0 ? item.tid : item.aid;
  store.openArticle(head, store.scope === "ex" ? 1 : 0, item.aid);
}
</script>

<template>
  <n-config-provider :locale="zhCN" :date-locale="dateZhCN">
    <div class="app-shell">
      <header class="app-toolbar">
        <div class="brand" title="关于 BBSViewer" @click="aboutVisible = true">
          BBSViewer
          <span class="site-name">{{ store.siteName }}</span>
        </div>
        <n-space size="small" align="center">
          <span v-if="store.loggedIn" class="user-name">{{ store.username }}</span>
          <n-button size="small" :loading="store.treeLoading" @click="store.loadTree()">
            刷新版块
          </n-button>
          <n-button size="small" @click="store.settingsVisible = true">设置</n-button>
          <n-button v-if="!store.loggedIn" size="small" type="primary" @click="store.loginVisible = true">
            登录
          </n-button>
          <n-button v-else size="small" @click="store.logoutAction()">退出</n-button>
        </n-space>
      </header>

      <div class="app-body">
        <aside class="sidebar">
          <div class="sidebar-tabs">
            <div class="sidebar-tab-nav" role="tablist">
              <button
                type="button"
                role="tab"
                class="sidebar-tab"
                :class="{ active: store.guideMode === 'online' }"
                :aria-selected="store.guideMode === 'online'"
                @click="store.guideMode = 'online'"
              >
                在线论坛
              </button>
              <button
                type="button"
                role="tab"
                class="sidebar-tab"
                :class="{ active: store.guideMode === 'offline' }"
                :aria-selected="store.guideMode === 'offline'"
                @click="store.guideMode = 'offline'"
              >
                精华下载
              </button>
            </div>
            <div v-show="store.guideMode === 'online'" class="sidebar-tab-pane">
              <div class="scope-switch">
                <n-radio-group
                  :value="store.scope"
                  size="small"
                  @update:value="(v: 'normal' | 'ex') => store.setScope(v)"
                >
                  <n-radio-button value="normal">讨论区</n-radio-button>
                  <n-radio-button value="ex">文摘区</n-radio-button>
                </n-radio-group>
              </div>
              <div class="tree-scroll">
                <div v-for="cls in store.classes" :key="cls.cid" class="tree-class">
                  <div class="class-title">{{ cls.title }}</div>
                  <div
                    v-for="section in cls.sections"
                    :key="section.sid"
                    class="tree-section"
                    :class="{ active: section.sid === store.currentSid && store.guideMode === 'online' }"
                    :title="section.comment"
                    @click="store.selectSection(section.sid)"
                  >
                    <span class="fav">{{ section.favorite ? "★" : "" }}</span>
                    <span class="section-title">{{ section.title }}</span>
                  </div>
                </div>
              </div>
            </div>

            <div v-show="store.guideMode === 'offline'" class="sidebar-tab-pane">
              <div class="offline-toolbar">
                <n-button
                  size="small"
                  type="primary"
                  :loading="store.offlineSyncing"
                  @click="store.syncOffline()"
                >
                  下载/更新
                </n-button>
                <span class="offline-tip">点击版块名称打开</span>
              </div>
              <div class="tree-scroll">
                <div v-for="cls in store.classes" :key="cls.cid" class="tree-class">
                  <div class="class-title">{{ cls.title }}</div>
                  <div v-for="section in cls.sections" :key="section.sid" class="offline-row">
                    <div
                      class="offline-name-link"
                      :title="section.title"
                      @click="store.openOffline(section.sid)"
                    >
                      <span class="offline-name-text">{{ section.title }}</span>
                      <span v-if="store.offlineBusy[section.sid]" class="offline-tag">下载中</span>
                      <span v-else-if="offlineMap.get(section.sid)" class="offline-tag ok">已下载</span>
                      <span v-else class="offline-tag">未下载</span>
                    </div>
                    <div v-if="offlineMap.get(section.sid)" class="offline-meta">
                      {{ offlineMap.get(section.sid)?.ex_gen_tm || "" }}
                      {{ formatSize(offlineMap.get(section.sid)?.zip_size) }}
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </aside>

        <section v-if="store.guideMode === 'online'" class="list-panel">
          <div class="list-head">
            <div class="list-title">
              <strong>{{ store.currentSectionTitle }}</strong>
              <span v-if="store.list" class="page-info">
                第 {{ store.list.page }}/{{ Math.max(1, store.list.page_total) }} 页
              </span>
            </div>
            <div class="list-controls">
              <n-input
                v-model:value="store.listQuery.searchText"
                size="small"
                placeholder="按标题查找"
                clearable
                @keyup.enter="store.search()"
              >
                <template #suffix>
                  <n-button size="tiny" quaternary @click="store.search()">查找</n-button>
                </template>
              </n-input>
              <n-space size="small" align="center" style="margin-top: 6px">
                <n-button-group size="tiny">
                  <n-button
                    :type="store.listQuery.sort === 'topic' ? 'primary' : 'default'"
                    title="按文章发表时间排序"
                    @click="store.sortBy('topic')"
                  >
                    发表时间
                  </n-button>
                  <n-button
                    :type="store.listQuery.sort === 'reply' ? 'primary' : 'default'"
                    title="按最后回复时间排序"
                    @click="store.sortBy('reply')"
                  >
                    最后回复
                  </n-button>
                  <n-button
                    :type="store.listQuery.sort === 'hot' ? 'primary' : 'default'"
                    title="按人气（浏览+回复）排序"
                    @click="store.sortBy('hot')"
                  >
                    人气
                  </n-button>
                </n-button-group>
                <n-button size="tiny" @click="store.toggleUseNick()">
                  {{ store.listQuery.useNick ? "昵称" : "用户名" }}
                </n-button>
                <n-button
                  size="tiny"
                  title="切换主题/普通文章显示模式"
                  @click="store.toggleReplyMode()"
                >
                  {{ store.listQuery.reply ? "主题" : "普通" }}
                </n-button>
                <n-select
                  :value="store.listQuery.rpp"
                  size="tiny"
                  style="width: 96px"
                  :options="pageOptions"
                  @update:value="(v: number) => store.setRpp(v)"
                />
                <n-button size="tiny" @click="store.loadList()">刷新</n-button>
              </n-space>
            </div>
          </div>

          <n-alert v-if="store.listError" type="error" :show-icon="false" style="margin: 8px">
            {{ store.listError }}
          </n-alert>

          <div class="list-table-wrap">
            <n-spin :show="store.listLoading">
              <table v-if="store.list" class="article-table">
                <thead>
                  <tr>
                    <th style="width: 58px">编号</th>
                    <th>标题</th>
                    <th style="width: 92px">作者</th>
                    <th style="width: 64px">回复/人气</th>
                    <th style="width: 130px">最后回复</th>
                  </tr>
                </thead>
                <tbody>
                  <tr
                    v-for="item in store.list.articles"
                    :key="item.aid"
                    class="article-row"
                    @click="openFromList(item)"
                  >
                    <td class="aid">{{ item.aid }}</td>
                    <td class="title-cell">
                      <img v-if="item.icon" class="expr-icon small" :src="iconUrl(item.icon)" alt="" />
                      <span v-if="item.transship" class="flag">转</span>
                      <span v-if="item.ontop" class="flag top">顶</span>
                      <span v-if="item.gen_ex" class="flag ex">精</span>
                      <span v-else-if="item.excerption" class="flag ex">摘</span>
                      <span v-if="item.lock" class="flag lock">锁</span>
                      {{ item.title }}
                    </td>
                    <td class="author-cell">{{ displayAuthor(item) }}</td>
                    <td class="count-cell">{{ item.reply_count }}/{{ item.view_count }}</td>
                    <td class="time-cell">
                      <div>{{ item.last_reply_dt }}</div>
                      <div v-if="item.reply_count > 0" class="reply-user">
                        {{ displayAuthor({ username: item.last_reply_username || "", nickname: item.last_reply_nickname || "" }) }}
                      </div>
                    </td>
                  </tr>
                  <tr v-if="store.list.articles.length === 0">
                    <td colspan="5" class="empty-row">没有文章</td>
                  </tr>
                </tbody>
              </table>
            </n-spin>
          </div>

          <div v-if="store.list" class="list-pager">
            <n-pagination
              size="small"
              :page="store.list.page"
              :page-count="Math.max(1, store.list.page_total)"
              @update:page="(p: number) => store.gotoPage(p)"
            />
          </div>
        </section>

        <main class="content-panel">
          <n-tabs
            v-if="store.tabs.length"
            v-model:value="store.activeTab"
            type="card"
            size="small"
            closable
            class="content-tabs"
            @close="(name: string) => store.closeTab(name)"
          >
            <n-tab-pane v-for="tab in store.tabs" :key="tab.id" :name="tab.id" :tab="tab.title">
              <ArticleTab v-if="tab.kind === 'article'" :tab="tab" />
              <OfflineTab v-else :tab="tab" />
            </n-tab-pane>
          </n-tabs>
          <div v-else class="welcome">
            <h3>{{ store.guideMode === "offline" ? "点击左侧版块名称打开精华区" : "选择左侧版块开始浏览" }}</h3>
            <p v-if="store.guideMode === 'offline'">
              未下载的版块会自动下载后在本地浏览器中打开。
            </p>
            <p v-else>点击文章标题会在右侧标签页中打开；精华区可下载离线包后在本地浏览。</p>
          </div>
        </main>
      </div>

      <footer class="statusbar">
        <span>{{ store.status }}</span>
        <span class="base-url">{{ store.baseUrl }}</span>
      </footer>

      <LoginDialog v-model:show="store.loginVisible" />
      <SettingsDialog v-model:show="store.settingsVisible" />
      <ComposeDialog v-model:show="store.composeVisible" />

      <n-modal
        :show="aboutVisible"
        preset="card"
        title="关于 BBSViewer"
        style="width: 460px; max-width: 92vw"
        @update:show="(v: boolean) => (aboutVisible = v)"
      >
        <div class="about-box">
          <div class="about-name">BBSViewer {{ packageInfo.version }}</div>
          <pre class="about-license">Copyright (C) 2003-2005, 2026 Ling YE &lt;leaflet@leafok.com&gt;

This software comes with ABSOLUTELY NO WARRANTY.

This program is free software; you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation; either version 3 of the License, or
(at your option) any later version.</pre>
          <n-space justify="end">
            <n-button size="small" type="primary" @click="aboutVisible = false">关闭</n-button>
          </n-space>
        </div>
      </n-modal>
    </div>
  </n-config-provider>
</template>
