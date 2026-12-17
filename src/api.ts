import { invoke } from "@tauri-apps/api/core";

export interface Settings {
  base_url: string;
  proxy_enabled: boolean;
  proxy_server: string;
  proxy_port: string;
  proxy_username: string;
  proxy_password: string;
}

export interface ReturnInfo {
  code: number;
  message: string;
  errorFields: { id: string; errMsg: string }[];
}

export interface Envelope<T = unknown> {
  return: ReturnInfo;
  data?: T;
}

export interface Section {
  sid: number;
  title: string;
  comment: string;
  favorite: boolean;
}

export interface SectionClass {
  cid: number;
  title: string;
  sections: Section[];
}

export interface TreeData {
  site_name: string;
  logged_in: boolean;
  uid: number;
  username: string;
  classes: SectionClass[];
}

export interface ListArticle {
  aid: number;
  tid: number;
  title: string;
  sub_dt: string;
  length: number;
  icon: string;
  uid: number;
  username: string;
  nickname: string;
  reply_count: number;
  view_count: number;
  transship: number;
  lock: number;
  ontop: number;
  excerption: number;
  gen_ex: number;
  last_reply_dt: string;
  last_reply_uid: number;
  last_reply_username: string | null;
  last_reply_nickname: string | null;
  visited: number;
  author_visible: boolean;
  last_reply_author_visible: boolean;
}

export interface ListData {
  site_name: string;
  sid: number;
  ex: number;
  reply: number;
  use_nick: number;
  sort: string;
  search_text: string;
  page: number;
  rpp: number;
  page_total: number;
  class_title: string;
  class_name: string;
  section_name: string;
  section_title: string;
  announcement_html: string;
  section_masters: { uid: number; username: string; major: number }[];
  articles: ListArticle[];
}

export interface Attachment {
  aid: number;
  filename: string;
  size: number;
  check: number;
  url: string;
}

export interface ArticleItem {
  tid: number;
  aid: number;
  uid: number;
  icon: string;
  visible: number;
  exp: number;
  rank: string;
  m_del: number;
  excerption: number;
  transship: number;
  title: string;
  content_html: string;
  length: number;
  username: string;
  nickname: string;
  photo_path: string;
  sub_dt: string;
  sub_ip: string;
  attachments: Attachment[];
}

export interface ArticleData {
  site_name: string;
  id: number;
  ex: number;
  trash: number;
  tid: number;
  uid: number;
  sid: number;
  title: string;
  section_title: string;
  excerption: number;
  ontop: number;
  lock: number;
  gen_ex: number;
  visible: number;
  view_count: number;
  reply_count: number;
  page: number;
  rpp: number;
  page_total: number;
  fid: number;
  ex_dir: string;
  ex_name: string;
  topic_favorite: boolean;
  previous_id: number;
  next_id: number;
  articles: ArticleItem[];
}

export interface ListParams {
  sid: number;
  ex?: number;
  reply?: number;
  sort?: string;
  searchText?: string;
  page?: number;
  rpp?: number;
  useNick?: number;
}

export interface PostParams {
  id?: number;
  replyId?: number;
  sid?: number;
  title: string;
  content: string;
  transship?: boolean;
  emoji?: number;
  replyNote?: boolean;
  signId?: number;
}

export interface PostResult extends ReturnInfo {
  aid: number;
}

export interface LoginParams {
  username: string;
  password: string;
  passwordNew?: string;
  chPasswd?: boolean;
  mfa?: boolean;
  vnStr?: string;
  agreement?: boolean;
}

export interface OfflinePackage {
  sid: number;
  section_title?: string;
  ex_gen_tm?: string;
  generated_at?: string;
  zip_size?: number;
  entry_path: string;
  entry_url: string;
  files?: number;
}

export interface OfflineSyncResult {
  downloaded: number;
  updated: number;
  skipped: number;
  failed: { sid: number; message: string }[];
  global_index_error: string | null;
}

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<Settings>("save_settings", { settings }),
  login: (params: LoginParams) => invoke<Envelope>("login", { params }),
  logout: () => invoke<void>("logout"),
  postArticle: (params: PostParams) =>
    invoke<{ return: PostResult }>("post_article", { params }),
  fetchCaptcha: () => invoke<string>("fetch_captcha"),
  getSectionTree: () => invoke<Envelope<TreeData>>("get_section_tree"),
  getArticleList: (params: ListParams) => invoke<Envelope<ListData>>("get_article_list", { params }),
  getArticle: (id: number, ex: number) => invoke<Envelope<ArticleData>>("get_article", { id, ex }),
  downloadExPackage: (sid: number) => invoke<OfflinePackage>("download_ex_package", { sid }),
  syncExPackages: (sids: number[]) => invoke<OfflineSyncResult>("sync_ex_packages", { sids }),
  listOfflinePackages: () => invoke<OfflinePackage[]>("list_offline_packages"),
  openExternal: (url: string) => invoke<void>("open_external", { url }),
};
