import { defineStore } from "pinia";
import type {
  ArticleData,
  Envelope,
  ListData,
  ListParams,
  LoginParams,
  OfflinePackage,
  Section,
  SectionClass,
  Settings,
} from "../api";
import { api } from "../api";

export interface ArticleTab {
  id: string;
  kind: "article";
  title: string;
  aid: number;
  ex: number;
  focusAid: number;
  loading: boolean;
  error: string;
  data?: ArticleData;
}

export interface OfflineTab {
  id: string;
  kind: "offline";
  title: string;
  sid: number;
  entryPath: string;
  entryUrl: string;
  version?: string;
}

export type Tab = ArticleTab | OfflineTab;

export interface FlattenedSection extends Section {
  classTitle: string;
  className: string;
}

const defaultSettings: Settings = {
  base_url: "https://www.fenglin.info/bbs",
  proxy_enabled: false,
  proxy_server: "",
  proxy_port: "",
  proxy_username: "",
  proxy_password: "",
};

export const useAppStore = defineStore("app", {
  state: () => ({
    settings: { ...defaultSettings } as Settings,
    siteName: "",
    loggedIn: false,
    uid: 0,
    username: "",
    classes: [] as SectionClass[],
    guideMode: "online" as "online" | "offline",
    scope: "normal" as "normal" | "ex",
    currentSid: 0,
    listQuery: {
      sort: "topic",
      searchText: "",
      page: 1,
      rpp: 20,
      useNick: 1,
      reply: 0,
    },
    list: null as ListData | null,
    listLoading: false,
    listError: "",
    treeLoading: false,
    tabs: [] as Tab[],
    activeTab: "",
    offlinePackages: [] as OfflinePackage[],
    offlineBusy: {} as Record<number, boolean>,
    offlineSyncing: false,
    status: "就绪",
    loginVisible: false,
    settingsVisible: false,
    composeVisible: false,
    composeContext: {
      mode: "new" as "new" | "reply",
      sid: 0,
      replyId: 0,
      topicId: 0,
      ex: 0,
      defaultTitle: "",
    },
  }),

  getters: {
    allSections(state): FlattenedSection[] {
      const result: FlattenedSection[] = [];
      for (const cls of state.classes) {
        for (const section of cls.sections) {
          result.push({ ...section, classTitle: cls.title, className: "" });
        }
      }
      return result;
    },
    currentSection(state): Section | undefined {
      return this.allSections.find((s) => s.sid === state.currentSid);
    },
    currentSectionTitle(state): string {
      return this.currentSection?.title || (state.currentSid ? `版块 ${state.currentSid}` : "请选择版块");
    },
    baseUrl(state): string {
      return state.settings.base_url.trim().replace(/\/+$/, "");
    },
    originUrl(state): string {
      try {
        return new URL(this.baseUrl).origin;
      } catch {
        return "";
      }
    },
  },

  actions: {
    async init() {
      try {
        this.settings = await api.getSettings();
      } catch (e) {
        this.status = String(e);
      }
      await this.loadOfflinePackages();
      await this.loadTree();
    },

    checkEnv<T>(env: Envelope<T>, action: string): T {
      if (env.return.code !== 0) {
        const message = env.return.message || `${action}失败 (${env.return.code})`;
        throw new Error(message);
      }
      return env.data as T;
    },

    async loadTree() {
      this.treeLoading = true;
      try {
        const env = await api.getSectionTree();
        if (env.return.code !== 0) {
          this.loggedIn = false;
          this.status = env.return.message || "获取版块列表失败";
          if (env.return.code === -1) {
            this.loginVisible = true;
          }
          return;
        }
        const data = env.data!;
        this.siteName = data.site_name || this.siteName;
        this.loggedIn = data.logged_in;
        this.uid = data.uid;
        this.username = data.username;
        this.classes = data.classes;
        if (this.currentSid && !this.allSections.some((s) => s.sid === this.currentSid)) {
          this.currentSid = 0;
          this.list = null;
        }
        this.status = `版块已更新${this.siteName ? "：" + this.siteName : ""}`;
      } catch (e) {
        this.status = `版块加载失败：${String(e)}`;
      } finally {
        this.treeLoading = false;
      }
    },

    async selectSection(sid: number) {
      this.guideMode = "online";
      this.currentSid = sid;
      this.listQuery.page = 1;
      await this.loadList();
    },

    async setScope(scope: "normal" | "ex") {
      this.scope = scope;
      this.listQuery.page = 1;
      if (this.currentSid) {
        await this.loadList();
      }
    },

    async loadList() {
      if (!this.currentSid) return;
      this.listLoading = true;
      this.listError = "";
      try {
        const params: ListParams = {
          sid: this.currentSid,
          ex: this.scope === "ex" ? 1 : 0,
          sort: this.listQuery.sort,
          searchText: this.listQuery.searchText,
          page: this.listQuery.page,
          rpp: this.listQuery.rpp,
          useNick: this.listQuery.useNick,
          reply: this.listQuery.reply,
        };
        const env = await api.getArticleList(params);
        if (env.return.code !== 0) {
          this.listError = env.return.message || "加载列表失败";
          this.status = this.listError;
          if (env.return.code === -1) this.loginVisible = true;
          return;
        }
        this.list = env.data!;
        this.listQuery.page = this.list.page;
        this.status = `${this.list.section_title}：第 ${this.list.page}/${Math.max(1, this.list.page_total)} 页，共 ${this.list.page_total} 页`;
      } catch (e) {
        this.listError = String(e);
        this.status = `列表加载失败：${this.listError}`;
      } finally {
        this.listLoading = false;
      }
    },

    async search() {
      this.listQuery.page = 1;
      await this.loadList();
    },

    async sortBy(sort: string) {
      this.listQuery.sort = sort;
      this.listQuery.page = 1;
      await this.loadList();
    },

    async gotoPage(page: number) {
      this.listQuery.page = Math.max(1, page);
      await this.loadList();
    },

    async setRpp(rpp: number) {
      this.listQuery.rpp = rpp;
      this.listQuery.page = 1;
      await this.loadList();
    },

    async toggleUseNick() {
      this.listQuery.useNick = this.listQuery.useNick ? 0 : 1;
      await this.loadList();
    },

    async toggleReplyMode() {
      this.listQuery.reply = this.listQuery.reply ? 0 : 1;
      this.listQuery.page = 1;
      await this.loadList();
    },

    async openArticle(aid: number, ex?: number, focusAid?: number) {
      const useEx = ex ?? (this.scope === "ex" ? 1 : 0);
      const id = `article-${useEx}-${aid}`;
      const targetAid = focusAid && focusAid > 0 ? focusAid : aid;
      const existing = this.tabs.find((t) => t.id === id);
      if (existing) {
        this.activeTab = id;
        if (existing.kind === "article") {
          existing.focusAid = targetAid;
          if (existing.loading || (!existing.data && !existing.error)) {
            await this.loadArticle(existing);
          }
        }
        return;
      }
      const tab: ArticleTab = {
        id,
        kind: "article",
        title: `文章 ${aid}`,
        aid,
        ex: useEx,
        focusAid: targetAid,
        loading: true,
        error: "",
      };
      this.tabs.push(tab);
      this.activeTab = id;
      await this.loadArticle(tab);
    },

    async loadArticle(tab: ArticleTab) {
      const target = this.tabs.find((t) => t.id === tab.id);
      if (!target || target.kind !== "article") return;
      target.loading = true;
      target.error = "";
      try {
        const env = await api.getArticle(target.aid, target.ex);
        if (env.return.code !== 0) {
          target.error = env.return.message || "加载文章失败";
          if (env.return.code === -1) this.loginVisible = true;
          return;
        }
        target.data = env.data!;
        target.title = target.data.title;
        this.status = `已加载文章 ${target.aid}`;
      } catch (e) {
        target.error = String(e);
      } finally {
        target.loading = false;
      }
    },

    openComposeNew(sid: number, ex: number) {
      this.composeContext = {
        mode: "new",
        sid,
        replyId: 0,
        topicId: 0,
        ex,
        defaultTitle: "",
      };
      this.composeVisible = true;
    },

    openComposeReply(topicId: number, title: string, sid: number, ex: number) {
      this.composeContext = {
        mode: "reply",
        sid,
        replyId: topicId,
        topicId,
        ex,
        defaultTitle: title.startsWith("Re: ") ? title : `Re: ${title}`,
      };
      this.composeVisible = true;
    },

    async finishPost(mode: "new" | "reply", aid: number, topicId: number, ex: number) {
      this.status = "发表成功";
      if (this.currentSid) {
        await this.loadList();
      }
      if (mode === "reply") {
        const openId = topicId || aid;
        const focusAid = aid > 0 ? aid : openId;
        const key = `article-${ex}-${openId}`;
        const existing = this.tabs.find((t) => t.id === key);
        if (existing && existing.kind === "article") {
          this.activeTab = key;
          existing.focusAid = focusAid;
          await this.loadArticle(existing);
          return;
        }
        if (openId > 0) {
          await this.openArticle(openId, ex, focusAid);
        }
        return;
      }
      if (aid > 0) {
        await this.openArticle(aid, 0, aid);
      }
    },

    async refreshTab(id: string) {
      const tab = this.tabs.find((t) => t.id === id);
      if (tab && tab.kind === "article") {
        await this.loadArticle(tab);
      }
    },

    closeTab(id: string) {
      const index = this.tabs.findIndex((t) => t.id === id);
      if (index < 0) return;
      this.tabs.splice(index, 1);
      if (this.activeTab === id) {
        this.activeTab = this.tabs.length ? this.tabs[Math.max(0, index - 1)].id : "";
      }
    },

    async loadOfflinePackages() {
      try {
        this.offlinePackages = await api.listOfflinePackages();
      } catch (e) {
        this.status = `读取离线包失败：${String(e)}`;
      }
    },

    offlinePackageFor(sid: number): OfflinePackage | undefined {
      return this.offlinePackages.find((p) => p.sid === sid);
    },

    async downloadOffline(sid: number) {
      if (this.offlineBusy[sid]) return;
      this.offlineBusy = { ...this.offlineBusy, [sid]: true };
      this.status = `正在下载版块 ${sid} 精华区...`;
      try {
        const pkg = await api.downloadExPackage(sid);
        this.status = `精华区 ${sid} 下载完成（${pkg.files ?? 0} 个文件）`;
        await this.loadOfflinePackages();
      } catch (e) {
        this.status = `精华区下载失败：${String(e)}`;
      } finally {
        this.offlineBusy = { ...this.offlineBusy, [sid]: false };
      }
    },

    async syncOffline() {
      if (this.offlineSyncing) return;
      const sids = this.allSections.map((s) => s.sid);
      if (!sids.length) return;
      this.offlineSyncing = true;
      this.status = "正在检查/同步精华区下载包...";
      try {
        const result = await api.syncExPackages(sids);
        await this.loadOfflinePackages();
        const failed = result.failed.length ? `，失败 ${result.failed.length}` : "";
        const globalError = result.global_index_error
          ? `，全局索引更新失败：${result.global_index_error}`
          : "";
        this.status =
          `精华区同步完成：下载 ${result.downloaded}，更新 ${result.updated}，` +
          `无需更新 ${result.skipped}${failed}${globalError}`;
      } catch (e) {
        this.status = `精华区同步失败：${String(e)}`;
      } finally {
        this.offlineSyncing = false;
      }
    },

    async openOffline(sid: number) {
      let pkg = this.offlinePackageFor(sid);
      if (!pkg) {
        await this.downloadOffline(sid);
        pkg = this.offlinePackageFor(sid);
      }
      if (!pkg) return;
      const id = `offline-${sid}`;
      const existing = this.tabs.find((t) => t.id === id);
      if (existing) {
        this.activeTab = id;
        return;
      }
      const section = this.allSections.find((s) => s.sid === sid);
      const tab: OfflineTab = {
        id,
        kind: "offline",
        title: `精华：${pkg.section_title || section?.title || sid}`,
        sid,
        entryPath: pkg.entry_path,
        entryUrl: pkg.entry_url,
        version: pkg.ex_gen_tm || pkg.generated_at,
      };
      this.tabs.push(tab);
      this.activeTab = id;
    },

    async loginAction(params: LoginParams) {
      return await api.login(params);
    },

    async logoutAction() {
      try {
        await api.logout();
      } finally {
        this.loggedIn = false;
        this.username = "";
        this.uid = 0;
        this.status = "已退出登录";
        await this.loadTree();
      }
    },

    async saveSettingsAction(settings: Settings) {
      this.settings = await api.saveSettings(settings);
      this.status = "设置已保存";
      await this.loadTree();
    },
  },
});
