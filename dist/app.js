import { icon } from './icons.js';
import { applyTheme, parseHex, rgbToHsl } from './theme.js';
import {
  SPRING_SNAPPY, SPRING_BOUNCY, EASE_OUT, EASE_IN, EASE_SIDEBAR, EASE_OVERSHOOT,
  installSpringCssVars, animateNavSlider, rememberSegPositions, syncSegmentedThumbs,
  playHostDip, playPageEnter, playContentCrossfade, playStagger,
  playPopupIn, playPopupOut, animateRemoveCard, pulseIn,
  initLiquidSpecular, initLiquidSmoothScroll,
} from './motion.js';
import {
  esc, trunc, maskPath, sliderPct, RES_KINDS, renderGlassDropdown,
  renderHome, renderHomeInner, renderHomeFloatCapsule, renderHomeEditDrawer,
  renderVersionSelector, renderVersionSelectorList, renderVersionDirsDrawer,
  renderResources, renderResourcesResults, renderResourceFilterDrawer,
  renderResourceDetail, renderResourceDetailTabBody, renderResourceDetailDrawer,
  renderDownload, renderDownloadList, renderLoaderSelection, renderLoaderVersionChips, renderDownloadManager,
} from './pages-main.js';
import {
  renderSkin, renderSkinGalleryInner, renderVersionSettings, renderVsTabBody,
  renderLaunchLog, renderLaunchLogLines, renderDefaultRightDrawer,
} from './pages-extra.js';
import {
  renderLab, renderLabList, renderLabGridCards, renderLabToolDetail,
  renderCrashResultsHtml, computeLabJvmArgs, renderNbtTreeNode, renderSettings,
  renderCoordsReadoutHtml, renderCircleBlueprintHtml,
} from './pages-lab-settings.js';

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const appWindow = window.__TAURI__.window.getCurrentWindow();

const NAV_ITEMS = [
  { page: 'home',      key: 'home',      ic: 'home',      zh: '首页',   en: 'Home' },
  { page: 'resources', key: 'resources', ic: 'resources', zh: '资源',   en: 'Mods' },
  { page: 'download',  key: 'download',  ic: 'download',  zh: '下载',   en: 'Play' },
  { page: 'skin',      key: 'skin',      ic: 'skin',      zh: '皮肤',   en: 'Skin' },
  { page: 'lab',       key: 'lab',       ic: 'lab',       zh: '实验室', en: 'Lab' },
  { page: 'settings',  key: 'settings',  ic: 'settings',  zh: '设置',   en: 'Prefs' },
];

const PAGE_META = {
  home:               { zh: '首页',         en: 'Home',              ic: 'home',      nav: 0 },
  versions:           { zh: '选择版本',     en: 'Select Version',    ic: 'home',      nav: 0 },
  'version-settings': { zh: '版本设置',     en: 'Instance Settings', ic: 'settings',  nav: 0 },
  logs:               { zh: '实时启动日志', en: 'Launch Log',        ic: 'terminal',  nav: 0 },
  resources:          { zh: '资源',         en: 'Resources',         ic: 'resources', nav: 1 },
  'res-detail':       { zh: '资源详情',     en: 'Project Detail',    ic: 'resources', nav: 1 },
  download:           { zh: '下载',         en: 'Instances',         ic: 'download',  nav: 2 },
  'loader-sel':       { zh: '选择加载器',   en: 'Install Loader',    ic: 'download',  nav: 2 },
  downloads:          { zh: '下载管理',     en: 'Downloads',         ic: 'download',  nav: 2 },
  skin:               { zh: '皮肤选择器',   en: 'Skin Selector',     ic: 'skin',      nav: 3 },
  lab:                { zh: '实验室',       en: 'Lab Tools',         ic: 'lab',       nav: 4 },
  settings:           { zh: '设置',         en: 'Settings',          ic: 'settings',  nav: 5 },
};

const RES_KIND_INFO = Object.fromEntries(RES_KINDS.map(([k, lbl, ic, title]) => [k, { lbl, ic, title }]));
const LOADER_NAMES = { fabric: 'Fabric', forge: 'Forge', neoforge: 'NeoForge', quilt: 'Quilt', optifine: 'OptiFine' };

// ── Global Reactive State Hub ────────────────────────────────────────────────
const S = {
  cfg: {
    theme_mode: 'dark', accent_color: 'green', custom_accent_hex: '#10B981',
    glass_transparency: 0.5, enable_specular_highlight: true, background_opacity: 0.4, background_blur: 0,
    game_path: '', version_isolation: true, max_ram_mb: 4096, download_source: 'bmclapi',
    prefer_mcim_mirror: true, language: 'zh-CN', home_minimal: true, home_widgets: [], accounts: [],
  },
  osAccentHex: null,
  totalRamMb: 16384,
  usedRamMb: 4096,
  allGameDirs: [],
  pythonExe: null,
  wallpaperDataUrl: null,
  cacheBytes: 0,

  page: 'home',
  navDir: 1,
  navHistory: ['home'],
  navCursor: 0,
  rightDrawerOpen: true,
  homeEditMode: false,
  homeUndoStack: [],
  statusText: '准备就绪',
  launching: false,
  runningPid: null,
  livePerf: null,
  launchLogs: [],
  logSearch: '',
  logErrorOnly: false,
  logAutoScroll: true,

  accountDropdownOpen: false,
  notifOpen: false,
  notifications: ['Tsuru Launcher v2.0.4 (Rust + Tauri v2) 引擎已就绪 — 真实 iOS 26 毛玻璃与 120fps GPU 弹簧动效同步开启'],
  unreadNotifs: true,
  paletteOpen: false,
  paletteQuery: '',
  paletteIdx: 0,

  // Local Environment
  instances: [],
  javas: [],
  skins: [],
  worlds: [],
  mods: [],
  news: [],
  instProfile: {},
  instIconDataUrl: null,
  vsTab: 'general',
  vsContentSub: 'mods',
  vsModSearch: '',
  vsContentCounts: {},
  vsGenericContent: [],
  vsModAudit: null,
  vsModAuditing: false,
  vsBisect: null,
  vsGameOptions: null,
  vsRichWorlds: [],
  vsWorldBackups: [],
  vsWorldBackingUp: null,
  vsScreenshots: [],
  vsRichPacks: [],
  vsConfigFiles: [],
  vsCfgSearch: '',
  vsActiveCfgPath: '',
  vsActiveCfgText: '',
  vsSelectorSearch: '',
  vsSelectorFilter: 'all',
  modUpdating: false,
  adoptiumInstalling: null,
  adoptiumDlId: null,
  pendingLaunchMeta: {},

  // Server Ping & Multi-Server Monitor
  serverStatus: null,
  pingingServer: false,
  serverBatchMap: {},
  serverBatchLoading: false,

  // Resources & Detail
  resourceSidebarCollapsed: false,
  resourceSource: 'modrinth',
  resourceKind: 'mod',
  resourceQuery: '',
  resourceCat: '',
  resourceCatSearch: '',
  resourceCatCollapsed: false,
  resourceEnv: 'all',
  resourceVer: '',
  resourceSort: 'downloads',
  resourcePage: 0,
  resourcePageSize: 20,
  resourceGridView: true,
  resourceExpandedAll: false,
  modrinthHits: [],
  modrinthNewestHits: [],
  modrinthTotalHits: 0,
  modrinthSourceLabel: 'Modrinth',
  modrinthLoading: false,
  detailLoading: false,
  detailTab: 'description',
  detailProject: null,
  detailAuthor: '',
  detailVersions: [],
  detailTranslated: null,
  detailTranslating: false,
  detailVerFilter: '',
  detailLoaderFilter: '',
  detailShowAllVers: false,
  resCart: [],
  cartInstalling: false,

  // Download / Wizard / Queue
  instanceFilter: 'all',
  instanceSearch: '',
  manifestVersions: [],
  manifestLoading: false,
  manifestKind: 'release',
  wizardMc: null,
  wizardLoaderKind: 'vanilla',
  wizardLoaderVersions: [],
  wizardLoaderLoading: false,
  wizardLoaderSelected: '',
  wizardCustomName: '',
  wizardDirMode: 1, // 0=默认目录, 1=版本隔离, 2=版本共享
  loaderTargetInstance: '',
  installingVanilla: false,
  downloadTasks: [],
  nextDlId: 1,

  // Skin
  skinTab: 'saved',
  selectedSkinIdx: 0,
  skinUploading: false,
  skinMotion: 'idle',
  coordsDir: 'ow2n',
  coordsX: '1280',
  coordsZ: '-640',
  circleRadius: 12,
  circleFilled: false,

  // Lab & 620-Q NCRE
  activeLabTool: '',
  labSearch: '',
  labCategory: '全部分类',
  labFavOnly: false,
  crashInput: '',
  crashReport: null,
  labRamMb: 4096,
  labUseAikar: true,
  labUseZgc: false,
  gradText: 'Tsuru Launcher',
  gradStart: '#10B981',
  gradEnd: '#3B82F6',
  gradAngle: 90,
  colorHex: '#10B981',
  seedInput: 'Player',
  computedUuid: '',
  textEncIn: '',
  textEncOut: '',
  aiTools: [],
  aiToolsBusy: false,
  nbtResult: null,
  nbtFilter: '',
  nbtViewMode: 'tree',
  p2pStatus: null,
  p2pTab: 'host',
  p2pHostPort: '25565',
  p2pGuestPort: '25565',
  p2pRelayUrl: 'tcp://public.easytier.top:11010',
  p2pBackupRelay: '',
  p2pRelayProbes: [],
  p2pBenching: false,
  p2pInviteInput: '',
  p2pInvitePreview: null,
  p2pLanWorlds: [],
  p2pScanningLan: false,
  p2pDownloading: false,
  p2pDlId: null,
  p2pDlProgress: null,
  diffLeftId: '',
  diffRightId: '',
  diffReport: null,
  challengeOffset: 0,
  challengeDone: false,
  telemetryReport: null,
  fpsDoctorReport: null,
  fpsInstallingMods: false,
  storageReport: null,
  storageBusy: false,
  modUpdateApplying: false,
  starterRecipes: [],
  recipeBusy: false,
  batchProgress: null,
  shareTab: 'export',
  shareExportResult: null,
  shareExportBusy: false,
  shareImportInput: '',
  shareImportPreview: null,
  shareTargetInst: '',
  shareApplying: false,
  extProfiles: [],
  extScanning: false,
  extImporting: false,
  impTargetInst: '',
  impMods: true,
  impWorlds: true,
  impPacks: true,
  impConfigs: true,
  flightPending: null,
  quizBank: null,
  quizProgress: null,
  quizMode: 'home',
  quizChoiceCat: '全部',
  quizCodeCat: '全部',
  quizRealOnly: false,
  quizShuffle: false,
  quizShuffleOrder: [],
  quizWrongOnly: false,
  quizIndex: 0,
  quizSelectedOpt: null,
  quizShowRef: false,
  quizCodeInput: '',
  quizStdinInput: '',
  quizPyRunning: false,
  quizPyResult: null,
  examPaper: null,

  // Modals & Updates
  modal: null,
  updateChecking: false,
  updateResult: null,
  updateDownloading: false,
  updateProgress: null,
  nextToastId: 1,
  splashDone: false,
  splashHold: false,

  selectedInstance() {
    return this.instances.find((i) => !i.is_broken && i.id === this.cfg.selected_version)
      || this.instances.find((i) => !i.is_broken)
      || null;
  },
  activeAccountTag() {
    const list = this.cfg.accounts || [];
    if (!list.length) return '未登录';
    const a = list.find((x) => {
      const k = x.uuid ? x.uuid : `${x.username}|${x.kind}`;
      return k.toLowerCase() === (this.cfg.current_account_key || '').toLowerCase();
    }) || list.find((x) => x.username === this.cfg.username) || list[0];
    if (!a) return '未登录';
    return a.kind === 'Microsoft' ? '正版' : a.kind === 'Yggdrasil' ? '外置' : '离线';
  },
  filteredQuizChoices() {
    if (!this.quizBank) return [];
    const wrong = this.quizProgress?.wrong_ids || [];
    const isReal = (q) => q.id?.startsWith('real') || (String(q.source || '').includes('真题') && !String(q.source || '').includes('非真题'));
    return this.quizBank.choices.filter((q) => {
      if (this.quizRealOnly && !isReal(q)) return false;
      if (this.quizWrongOnly && !wrong.includes(q.id)) return false;
      return !this.quizChoiceCat || this.quizChoiceCat.startsWith('全部') || q.category === this.quizChoiceCat;
    });
  },
  rebuildQuizShuffle(len) {
    const arr = Array.from({ length: len }, (_, i) => i);
    for (let i = arr.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [arr[i], arr[j]] = [arr[j], arr[i]];
    }
    this.quizShuffleOrder = arr;
  },
  currentChoiceQuestion(filtered) {
    if (!filtered || !filtered.length) return null;
    if (this.quizShuffle) {
      if (this.quizShuffleOrder.length !== filtered.length) this.rebuildQuizShuffle(filtered.length);
      return filtered[this.quizShuffleOrder[this.quizIndex % filtered.length]] || filtered[0];
    }
    return filtered[this.quizIndex % filtered.length];
  },
  filteredQuizCodes() {
    if (!this.quizBank) return [];
    const isReal = (q) => q.id?.startsWith('real') || (String(q.source || '').includes('真题') && !String(q.source || '').includes('非真题'));
    return this.quizBank.codes.filter((q) => {
      if (this.quizRealOnly && !isReal(q)) return false;
      return !this.quizCodeCat || this.quizCodeCat.startsWith('全部') || q.category === this.quizCodeCat;
    });
  },
};

let resSeq = 0;
let detailSeq = 0;
let crashSeq = 0;
let seedSeq = 0;
let p2pPrevSeq = 0;
let sharePrevSeq = 0;
const exitedPids = new Set();

// 0ms In-Memory LRU Cache (5 min TTL) for Resource Search & Detail Pages!
const RES_CACHE_TTL_MS = 5 * 60 * 1000;
const resSearchCache = new Map();
const resDetailCache = new Map();
function lruGet(map, key) {
  const hit = map.get(key);
  if (!hit) return null;
  if (Date.now() - hit.ts > RES_CACHE_TTL_MS) { map.delete(key); return null; }
  map.delete(key);
  map.set(key, hit);
  return hit.val;
}
function lruSet(map, key, val, maxSize) {
  if (map.has(key)) map.delete(key);
  map.set(key, { val, ts: Date.now() });
  if (map.size > maxSize) {
    const first = map.keys().next().value;
    if (first !== undefined) map.delete(first);
  }
}

// Guard so background data refreshes NEVER stomp an in-flight 260ms page transition!
let pageAnimUntil = 0;
function afterPageAnim(fn) {
  const wait = pageAnimUntil - performance.now();
  if (wait > 12) setTimeout(fn, Math.ceil(wait));
  else fn();
}

// ── Splash Preload Controller ────────────────────────────────────────────────
function setSplash(pct, stage) {
  const fill = document.getElementById('splash-fill');
  const pctEl = document.getElementById('splash-pct');
  const stageEl = document.getElementById('splash-stage');
  if (fill) fill.style.width = `${Math.round(pct)}%`;
  if (pctEl) pctEl.textContent = `${Math.round(pct)}%`;
  if (stageEl && stage) stageEl.textContent = stage;
}

function finishSplash() {
  if (S.splashHold || S.splashDone) return;
  S.splashDone = true;
  setSplash(100, '一切就绪，欢迎回来');
  setTimeout(() => {
    const ov = document.getElementById('splash-overlay');
    if (!ov) return;
    ov.classList.add('exit');
    setTimeout(() => ov.classList.add('gone'), 360);
  }, 180);
}

// ── Independent Animated Toasts (Exact NotificationToast.xaml.cs!) ───────────
function toast(kind, title, detail = '') {
  const id = S.nextToastId++;
  S.notifications.unshift(detail ? `${title} — ${detail}` : title);
  if (S.notifications.length > 30) S.notifications.pop();
  S.unreadNotifs = true;
  renderTopbar();

  const stack = document.getElementById('toast-stack');
  if (!stack) return;
  // Filter non-exiting nodes only — dismissToastNode removes asynchronously after 190ms,
  // so looping on `stack.children.length` caused an infinite main-thread freeze under toast bursts!
  const activeToasts = Array.from(stack.children).filter((el) => el.dataset.exiting !== '1');
  while (activeToasts.length >= 4) {
    const oldest = activeToasts.shift();
    if (oldest) dismissToastNode(oldest);
  }
  while (stack.children.length >= 8) stack.firstElementChild.remove();

  const dotMap = { success: 'var(--success)', error: 'var(--danger)', warn: 'var(--warning)', info: 'var(--accent)' };
  const node = document.createElement('div');
  node.className = 'toast-item';
  node.dataset.toastId = String(id);
  node.innerHTML = `
    <span class="toast-dot" style="background:${dotMap[kind] || 'var(--accent)'}"></span>
    <div class="flex-1">
      <div style="font-size:13px;font-weight:700;color:var(--t1)">${esc(title)}</div>
      ${detail ? `<div style="font-size:11.5px;color:var(--t3);margin-top:2px">${esc(trunc(detail, 70))}</div>` : ''}
    </div>
    <button class="chrome-btn" style="width:24px;height:24px" data-act="dismiss-toast" data-id="${id}">${icon('close', 12)}</button>
  `;
  stack.appendChild(node);
  // Real harmonic spring-bouncy entrance ONLY on the newly appended toast
  node.animate(
    [
      { opacity: 0, transform: 'translateY(-14px) scale(0.94)' },
      { opacity: 1, transform: 'translateY(0px) scale(1)' },
    ],
    { duration: 260, easing: SPRING_BOUNCY, fill: 'both' }
  );

  setTimeout(() => dismissToastNode(node), 4000);
}

function dismissToastNode(node) {
  if (!node || !node.isConnected || node.dataset.exiting === '1') return;
  node.dataset.exiting = '1';
  const a = node.animate(
    [
      { opacity: 1, transform: 'translateY(0px) scale(1)' },
      { opacity: 0, transform: 'translateY(-10px) scale(0.95)' },
    ],
    { duration: 190, easing: EASE_IN, fill: 'forwards' }
  );
  a.onfinish = () => node.remove();
  setTimeout(() => { if (node.isConnected) node.remove(); }, 240);
}

// ── Topbar & Non-Destructive LiquidSpring Left Nav Rail ──────────────────────
function renderTopbar() {
  const en = S.cfg.language === 'en-US';
  const meta = PAGE_META[S.page] || PAGE_META.home;
  const canBack = S.navCursor > 0;
  const canFwd = S.navCursor + 1 < S.navHistory.length;
  const activeDls = S.downloadTasks.filter((t) => !t.done).length;
  const runDot = S.runningPid ? 'var(--success)' : 'var(--t4)';
  let runLabel = en ? 'No Running Instances' : '没有运行中的实例';
  if (S.runningPid) {
    const p = S.livePerf;
    if (p && p.pid === S.runningPid) {
      const gb = (p.rss_mb / 1024).toFixed(1);
      const mins = Math.floor((p.uptime_secs || 0) / 60);
      runLabel = `${trunc(p.instance_id, 14)} · ${gb} GB · ${Math.round(p.cpu_pct || 0)}% CPU · ${mins}m`;
    } else {
      runLabel = en ? `Running (PID ${S.runningPid})` : `正在运行 (PID ${S.runningPid})`;
    }
  }

  document.getElementById('topbar').innerHTML = `
    <div class="brand-group" data-tauri-drag-region>
      <span style="color:var(--accent);display:flex">${icon('logo', 19)}</span>
      <span class="brand-name">Tsuru Launcher</span>
      <span class="badge-accent">v2.0.4</span>
      <div class="history-pill">
        <button class="chrome-btn ${canBack ? '' : 'disabled'}" style="width:26px;height:24px" data-act="nav-back" title="后退 (Alt+←)">${icon('arrowLeft', 13)}</button>
        <button class="chrome-btn ${canFwd ? '' : 'disabled'}" style="width:26px;height:24px" data-act="nav-fwd" title="前进 (Alt+→)">${icon('arrowRight', 13)}</button>
      </div>
      <div class="page-crumb" data-tauri-drag-region>
        <span style="color:var(--accent);display:flex">${icon(meta.ic, 15)}</span>
        <span>${en ? meta.en : meta.zh}</span>
      </div>
    </div>
    <div class="topbar-status" data-tauri-drag-region>${esc(S.statusText)}</div>
    <div class="topbar-right">
      ${activeDls ? `<button class="btn-ghost topbar-pill active" data-act="nav" data-page="downloads">${icon('download', 13)} 下载中 ${activeDls}</button>` : ''}
      <button class="btn-ghost topbar-pill" data-act="toggle-palette">${icon('search', 12)} ${en ? 'Command' : '快捷命令'} <span class="badge-neutral" style="padding:0 5px;font-size:10px">Ctrl+K</span></button>
      <div class="bell-wrap">
        <button class="chrome-btn" data-act="toggle-notifs" title="通知中心">${icon('bell', 15)}</button>
        ${S.unreadNotifs ? '<span class="bell-dot"></span>' : ''}
      </div>
      <button class="btn-ghost topbar-pill ${S.runningPid ? 'active' : ''}" data-act="nav" data-page="logs" title="点击查看实时启动日志">
        <span style="width:7px;height:7px;border-radius:50%;background:${runDot};display:inline-block;${S.runningPid ? 'box-shadow:0 0 8px var(--success)' : ''}"></span>
        <span>${esc(runLabel)}</span>
      </button>
      ${S.runningPid ? `<button class="btn-danger topbar-pill" style="padding:0 9px;min-height:28px;font-size:11.5px;border-radius:999px" data-act="kill-live-proc" title="强制结束卡死的游戏进程">${icon('stopCircle', 12)} 强杀</button>` : ''}
      <button class="chrome-btn" data-act="win-min" title="最小化">${icon('minimize', 13)}</button>
      <button class="chrome-btn" data-act="win-max" title="最大化 / 还原">${icon('maximize', 12)}</button>
      <button class="chrome-btn close-btn" data-act="win-close" title="关闭">${icon('close', 13)}</button>
    </div>
  `;
}

let navRailSignature = '';
function renderNavRail(animate = true) {
  const en = S.cfg.language === 'en-US';
  const hidden = S.cfg.hidden_pages || [];
  const meta = PAGE_META[S.page] || PAGE_META.home;
  const visible = NAV_ITEMS.filter((n) => n.page === 'home' || n.page === 'settings' || !hidden.includes(n.key));
  const activePos = Math.max(0, visible.findIndex((n) => (PAGE_META[n.page]?.nav ?? -1) === meta.nav));
  const sig = `${en}|${visible.map((v) => v.page).join(',')}`;

  const itemsEl = document.getElementById('nav-items');
  if (sig !== navRailSignature || !itemsEl.children.length) {
    itemsEl.innerHTML = visible.map((n, idx) => `
      <button class="nav-btn ${idx === activePos ? 'active' : ''}" data-act="nav" data-page="${n.page}">
        ${icon(n.ic, 19)}
        <span>${en ? n.en : n.zh}</span>
      </button>`).join('');
    navRailSignature = sig;
  } else {
    Array.from(itemsEl.children).forEach((btn, idx) => btn.classList.toggle('active', idx === activePos));
  }

  const slider = document.getElementById('nav-slider');
  const activeBtn = itemsEl.children[activePos];
  if (slider && activeBtn) {
    requestAnimationFrame(() => animateNavSlider(slider, activeBtn, animate));
  }
}

// ── Right Drawer Contextual Host + Seamless Canvas Corner Morph ──────────────
let lastRightDrawerOpen = true;
function syncRightDrawerFrame(playExpandStagger = false) {
  const drawer = document.getElementById('right-drawer');
  const frame = document.getElementById('canvas-frame');
  const wrap = document.getElementById('canvas-wrap');
  const ear = document.getElementById('drawer-ear');
  const collapsed = !S.rightDrawerOpen;

  if (drawer) drawer.classList.toggle('collapsed', collapsed);
  if (frame) frame.classList.toggle('right-collapsed', collapsed);
  if (wrap) wrap.classList.toggle('right-collapsed', collapsed);
  if (ear) ear.innerHTML = icon(S.rightDrawerOpen ? 'chevronRight' : 'chevronLeft', 13);

  if (playExpandStagger && S.rightDrawerOpen && !lastRightDrawerOpen) {
    const inner = document.getElementById('right-drawer-inner');
    if (inner) playStagger(inner, { maxItems: 6, stepMs: 40, capMs: 180, itemMs: 220, offsetY: -8 });
  }
  lastRightDrawerOpen = S.rightDrawerOpen;
}

function renderRightDrawer(playStaggerItems = false) {
  syncRightDrawerFrame(playStaggerItems);
  const inner = document.getElementById('right-drawer-inner');
  if (!inner) return;

  let html = '';
  if (S.page === 'home' && S.homeEditMode) html = renderHomeEditDrawer(S);
  else if (S.page === 'resources') html = renderResourceFilterDrawer(S);
  else if (S.page === 'res-detail') html = renderResourceDetailDrawer(S);
  else if (S.page === 'versions') html = renderVersionDirsDrawer(S);
  else html = renderDefaultRightDrawer(S);

  inner.innerHTML = html;
  requestAnimationFrame(() => syncSegmentedThumbs(false, inner));
  if (playStaggerItems && S.rightDrawerOpen) {
    playStagger(inner, { maxItems: 6, stepMs: 36, capMs: 160, itemMs: 210, offsetY: -8 });
  }
}

// ── Custom iOS 26 Liquid Glass Dropdown Popover Controller ───────────────────
let activeGlassDd = null;

function closeGlassDd(immediate = false) {
  if (!activeGlassDd) return;
  const { ddEl, menuEl } = activeGlassDd;
  activeGlassDd = null;
  ddEl?.classList?.remove('open');
  if (!menuEl || !menuEl.isConnected) return;
  if (immediate) { menuEl.remove(); return; }
  const a = menuEl.animate(
    [
      { opacity: 1, transform: 'translateY(0px) scale(1)' },
      { opacity: 0, transform: 'translateY(-4px) scale(0.96)' },
    ],
    { duration: 130, easing: EASE_IN, fill: 'forwards' }
  );
  a.onfinish = () => menuEl.remove();
  setTimeout(() => { if (menuEl.isConnected) menuEl.remove(); }, 180);
}

function setGlassDdDisplay(ddId, val, label) {
  const dd = document.querySelector(`.glass-dd[data-dd-id="${ddId}"]`);
  if (!dd) return;
  dd.dataset.ddVal = String(val);
  const lbl = dd.querySelector('[data-dd-label]');
  if (lbl) lbl.textContent = label;
}

function openGlassDd(ddEl) {
  if (!ddEl) return;
  if (activeGlassDd?.ddEl === ddEl) { closeGlassDd(); return; }
  closeGlassDd(true);

  let opts = [];
  try { opts = JSON.parse(ddEl.dataset.ddOpts || '[]'); } catch (_) {}
  if (!opts.length) return;

  const curVal = ddEl.dataset.ddVal ?? '';
  const menuEl = document.createElement('div');
  menuEl.className = 'glass-dd-menu';
  menuEl.innerHTML = opts.map((o) => {
    const active = String(o.val) === String(curVal);
    return `<button type="button" class="glass-dd-item ${active ? 'active' : ''}" data-act="pick-glass-dd" data-val="${esc(o.val)}" data-label="${esc(o.label)}">
      <span class="truncate">${esc(o.label)}</span>
      ${active ? `<span style="color:var(--accent);display:flex;flex-shrink:0">${icon('check', 13)}</span>` : ''}
    </button>`;
  }).join('');
  document.body.appendChild(menuEl);

  const rect = ddEl.getBoundingClientRect();
  const minW = Math.max(146, Math.round(rect.width));
  menuEl.style.minWidth = `${minW}px`;
  const menuW = Math.max(minW, menuEl.offsetWidth);
  const left = Math.min(window.innerWidth - menuW - 10, Math.max(10, Math.round(rect.left)));
  menuEl.style.left = `${left}px`;

  const estH = Math.min(290, opts.length * 35 + 14);
  const spaceBelow = window.innerHeight - rect.bottom - 12;
  const spaceAbove = rect.top - 12;
  const openUp = spaceBelow < estH && spaceAbove > spaceBelow;
  if (openUp) {
    menuEl.style.bottom = `${Math.round(window.innerHeight - rect.top + 6)}px`;
    menuEl.style.maxHeight = `${Math.max(120, Math.min(290, Math.floor(spaceAbove - 8)))}px`;
  } else {
    menuEl.style.top = `${Math.round(rect.bottom + 6)}px`;
    menuEl.style.maxHeight = `${Math.max(120, Math.min(290, Math.floor(spaceBelow - 8)))}px`;
  }

  ddEl.classList.add('open');
  activeGlassDd = { ddEl, menuEl };
  menuEl.animate(
    [
      { opacity: 0, transform: `translateY(${openUp ? 6 : -6}px) scale(0.96)` },
      { opacity: 1, transform: 'translateY(0px) scale(1)' },
    ],
    { duration: 190, easing: SPRING_SNAPPY, fill: 'both' }
  );
}

function updateResSourceSub() {
  const sub = document.getElementById('res-src-sub');
  if (!sub) return;
  const mirrorTxt = S.cfg.prefer_mcim_mirror ? 'MCIM 镜像' : '官方源';
  sub.textContent = `当前内容源：${S.resourceSource === 'curseforge' ? 'CurseForge' : `Modrinth (${mirrorTxt})`}`;
}

// ── Three.js WebGL 3D Skin Bridge (Exact WPF SkinPreview/index.html!) ────────
function syncSkin3dIframe() {
  const frame = document.getElementById('skin3d-iframe');
  if (!frame) return;
  const sk = S.skins[S.selectedSkinIdx] || S.skins[0];
  if (!sk || !sk.texture_data_url) return;
  const pushSkin = () => {
    try {
      const api = frame.contentWindow?.skinPreview;
      if (api) {
        api.setSkin(sk.texture_data_url, !!S.cfg.skin_slim);
        api.setMotion?.(S.skinMotion || 'idle');
        return true;
      }
    } catch (_) {}
    return false;
  };
  if (!pushSkin()) {
    frame.addEventListener('load', () => {
      pushSkin();
      setTimeout(pushSkin, 180);
    }, { once: true });
  }
}

// ── Helper: Update Slider Progress Fill (--pct) Live ─────────────────────────
function updateSliderPct(el) {
  if (!el) return;
  el.style.setProperty('--pct', sliderPct(el.value, el.min || 0, el.max || 100));
}

// ── Main Page Render (Two-Beat Overlapped Host Dip + Page Enter!) ────────────
let lastRenderedPage = null;
function renderPage(animate = false) {
  const host = document.getElementById('page-host');
  if (!host) return;

  rememberSegPositions(host);

  let html = '';
  switch (S.page) {
    case 'home': html = renderHome(S); break;
    case 'versions': html = renderVersionSelector(S); break;
    case 'resources': html = renderResources(S); break;
    case 'res-detail': html = renderResourceDetail(S); break;
    case 'download': html = renderDownload(S); break;
    case 'loader-sel': html = renderLoaderSelection(S); break;
    case 'downloads': html = renderDownloadManager(S); break;
    case 'skin': html = renderSkin(S); break;
    case 'version-settings': html = renderVersionSettings(S); break;
    case 'logs': html = renderLaunchLog(S); break;
    case 'lab': html = renderLab(S); break;
    case 'settings': html = renderSettings(S); break;
    default: html = renderHome(S);
  }

  const prevView = host.querySelector('.page-view');
  const prevScroll = !animate && lastRenderedPage === S.page && prevView ? prevView.scrollTop : 0;

  host.innerHTML = `<div class="page-view">${html}</div>`;
  lastRenderedPage = S.page;

  const pageEl = host.firstElementChild;
  if (prevScroll > 0 && pageEl) pageEl.scrollTop = prevScroll;

  if (animate && pageEl) {
    pageAnimUntil = performance.now() + 290;
    playHostDip(document.getElementById('canvas-frame'));
    playPageEnter(pageEl, S.navDir >= 0);
  }

  requestAnimationFrame(() => {
    syncSegmentedThumbs(!animate, host);
    if (animate) {
      host.querySelectorAll('[data-stagger-host]').forEach((sh) => playStagger(sh));
    }
    if (S.page === 'skin') syncSkin3dIframe();
    if (S.page === 'logs') {
      const box = document.getElementById('live-log-box');
      if (box) box.scrollTop = box.scrollHeight;
    }
  });
}

function renderAll(animatePage = false) {
  renderTopbar();
  renderNavRail(animatePage);
  renderPage(animatePage);
  renderRightDrawer(false);
}

// ── Overlays: Notifications, Dynamic Ctrl+K Palette & Modals (Real Exit!) ────
function buildPaletteItems() {
  const base = [
    { label: '首页（主页 / 小组件）', tag: '页面', run: () => navigate('home') },
    { label: '资源中心（Modrinth / CurseForge）', tag: '页面', run: () => navigate('resources') },
    { label: '下载与实例库（创建实例 / 加载器）', tag: '页面', run: () => navigate('download') },
    { label: '下载队列与进度管理', tag: '页面', run: () => navigate('downloads') },
    { label: '版本选择器（目录与实例切换）', tag: '页面', run: () => navigate('versions') },
    { label: '皮肤选择器（3D Three.js 预览与上传）', tag: '页面', run: () => navigate('skin') },
    { label: '版本设置（6 标签页实例配置）', tag: '页面', run: () => navigate('version-settings') },
    { label: '实时启动日志控制台', tag: '页面', run: () => navigate('logs') },
    { label: '实验室（12 大离线工具 + NCRE + NBT + P2P 联机 + 坐标蓝图）', tag: '页面', run: () => navigate('lab') },
    { label: '坐标换算与像素圆环建筑蓝图（1:8 下界换算 + 像素圆规划）', tag: '建筑', run: () => { S.activeLabTool = 'coords'; navigate('lab', true, true); } },
    { label: '帧率体检与硬件智能优化（自动评分 + 一键补齐优化全家桶）', tag: '优化', run: () => openFpsDoctorModal() },
    { label: '游玩热力图与 10 项成就洞察（近 30 周游玩曲线）', tag: '洞察', run: () => openTelemetryModal() },
    { label: '磁盘空间透视镜（Storage Lens · 实例/日志/缓存一键瘦身）', tag: '存储', run: () => openStorageLensModal() },
    { label: '一键配方中心（高帧电竞 / 电影光影 / 生电红石 / QoL 精选包）', tag: '配方', run: () => openRecipesModal() },
    { label: '实例 Mod 分享码（TSURU-MODS 导出 / 同步好友整合包）', tag: '联机', run: () => openShareModal() },
    { label: '跨启动器迁移导入（Prism / MultiMC / Modrinth App / 目录）', tag: '迁移', run: () => openImporterModal() },
    { label: '快捷键与手势速查表 (?)', tag: '帮助', run: () => openModal({ type: 'shortcuts', width: '540px' }) },
    { label: '按正版玩家名获取 3D 皮肤', tag: '皮肤', run: () => openModal({ type: 'skin-fetch', width: '440px', username: '', busy: false, err: '' }) },
    { label: '实例 Mod 对比与同步器（左右对比 + 一键复制缺失 Mod）', tag: '工具', run: () => openDiffTool() },
    { label: 'P2P 联机房间（EasyTier 免管理员直连 + 公益中继测速）', tag: '联机', run: () => openP2pTool() },
    { label: '多服监控台（收藏服务器与导入 servers.dat）', tag: '联机', run: () => openServersModal() },
    { label: '游戏设置可视化调优（options.txt / Sodium / 超限夜视）', tag: '优化', run: () => { S.vsTab = 'options'; navigate('version-settings', true, true); loadVersionSettingsData(true); } },
    { label: 'Mod 二分排查助手（快速定位崩溃 Mod）', tag: '排障', run: () => { S.vsTab = 'mods'; S.vsContentSub = 'mods'; navigate('version-settings', true, true); loadVersionSettingsData(true); } },
    { label: 'NBT 结构浏览器（查看 level.dat / servers.dat）', tag: '世界', run: () => { S.activeLabTool = 'nbt'; navigate('lab', true, true); } },
    { label: '设置中心（外观 / Java / 下载 / 账号）', tag: '页面', run: () => navigate('settings') },
    { label: '启动当前选中实例', tag: '操作', run: () => launchSelected() },
    { label: '切换浅色外观', tag: '外观', run: () => setThemeMode('light') },
    { label: '切换深色外观', tag: '外观', run: () => setThemeMode('dark') },
    { label: '切换 OLED 纯黑外观', tag: '外观', run: () => setThemeMode('oled') },
    { label: '开关镜面追光高光', tag: '外观', run: () => toggleCfgBool('enable_specular_highlight') },
    { label: '开关 MCIM 国内资源加速镜像', tag: '网络', run: () => toggleCfgBool('prefer_mcim_mirror') },
    { label: '展开 / 收起右侧栏 (Ctrl+B)', tag: '视图', run: () => toggleRightDrawer() },
    { label: '开始 NCRE Python 100 分全真模拟考', tag: '考试', run: () => startExam() },
    { label: '上传实时启动日志到 mclo.gs', tag: '排障', run: () => uploadLiveLogs() },
    { label: '刷新本地实例、Java 与皮肤', tag: '操作', run: () => refreshLocal() },
  ];
  for (const inst of S.instances.filter((i) => !i.is_broken)) {
    base.push({ label: `启动实例：${inst.id}`, tag: inst.loader || 'Vanilla', run: () => launchById(inst.id) });
  }
  const q = (S.paletteQuery || '').trim().toLowerCase();
  return q ? base.filter((x) => x.label.toLowerCase().includes(q) || x.tag.toLowerCase().includes(q)) : base;
}

function renderPaletteRowsHtml() {
  const items = buildPaletteItems().slice(0, 14);
  if (S.paletteIdx >= items.length) S.paletteIdx = 0;
  return items.map((it, i) => `<button class="palette-row ${i === S.paletteIdx ? 'selected' : ''}" data-act="palette-run" data-idx="${i}">
    <span style="font-weight:${i === S.paletteIdx ? 700 : 500}">${esc(it.label)}</span>
    <span class="badge-neutral">${esc(it.tag)}</span>
  </button>`).join('') || '<div style="padding:18px;text-align:center;color:var(--t3)">无匹配命令</div>';
}

function openPalette() {
  S.paletteOpen = true;
  S.paletteQuery = '';
  S.paletteIdx = 0;
  const pEl = document.getElementById('palette-overlay');
  pEl.className = 'overlay-layer top-align';
  pEl.innerHTML = `<div class="modal-card palette-card" data-stop-close>
    <div class="palette-head">
      <span style="color:var(--accent);display:flex">${icon('search', 17)}</span>
      <input id="palette-input" placeholder="搜索命令、页面或实例名…" value="" />
      <span class="badge-neutral">Esc</span>
    </div>
    <div class="palette-list" id="palette-list-slot">${renderPaletteRowsHtml()}</div>
    <div class="palette-foot">
      <span>↑ / ↓ 选择命令 · Enter 立即执行</span>
      <span class="mono">Ctrl+K</span>
    </div>
  </div>`;
  playPopupIn(pEl, pEl.firstElementChild, 'palette');
  requestAnimationFrame(() => document.getElementById('palette-input')?.focus());
}

function closePalette() {
  if (!S.paletteOpen) return;
  S.paletteOpen = false;
  const pEl = document.getElementById('palette-overlay');
  playPopupOut(pEl, pEl.firstElementChild, 'palette', () => {
    if (!S.paletteOpen) pEl.innerHTML = '';
  });
}

function updatePaletteListOnly() {
  const slot = document.getElementById('palette-list-slot');
  if (slot) {
    slot.innerHTML = renderPaletteRowsHtml();
    slot.querySelector('.palette-row.selected')?.scrollIntoView({ block: 'nearest' });
  }
}

function openNotifs() {
  S.notifOpen = true;
  S.unreadNotifs = false;
  renderTopbar();
  const nEl = document.getElementById('notif-overlay');
  const bellRect = document.querySelector('[data-act="toggle-notifs"]')?.getBoundingClientRect();
  const rightPad = bellRect ? Math.max(14, Math.round(window.innerWidth - bellRect.right - 24)) : 18;
  nEl.className = 'overlay-layer notif-align';
  nEl.style.paddingRight = `${rightPad}px`;
  nEl.innerHTML = `<div class="modal-card col" style="width:360px;padding:14px;gap:8px" data-stop-close>
    <div class="row-between"><b>通知中心</b><button class="btn-ghost btn-sm" data-act="toggle-notifs">关闭</button></div>
    <div class="col" style="gap:6px;max-height:360px;overflow-y:auto">
      ${S.notifications.map((n) => `<div class="inset-card" style="padding:9px 11px;font-size:12px;color:var(--t2);line-height:1.45">${esc(n)}</div>`).join('')}
    </div>
  </div>`;
  playPopupIn(nEl, nEl.firstElementChild, 'notif');
}

function closeNotifs() {
  if (!S.notifOpen) return;
  S.notifOpen = false;
  const nEl = document.getElementById('notif-overlay');
  playPopupOut(nEl, nEl.firstElementChild, 'notif', () => {
    if (!S.notifOpen) nEl.innerHTML = '';
  });
}

function openModal(modalObj) {
  const alreadyOpen = !!S.modal;
  S.modal = modalObj;
  const mEl = document.getElementById('modal-overlay');
  if (alreadyOpen && mEl.firstElementChild) {
    updateModalBody();
    return;
  }
  mEl.className = 'overlay-layer';
  mEl.innerHTML = `<div class="modal-card" style="width:${modalObj.width || '470px'};max-width:92vw" data-stop-close>${renderModalBody(modalObj)}</div>`;
  playPopupIn(mEl, mEl.firstElementChild, 'modal');
  requestAnimationFrame(() => syncSegmentedThumbs(false, mEl));
}

function updateModalBody() {
  const mEl = document.getElementById('modal-overlay');
  if (!S.modal || !mEl?.firstElementChild) return;
  rememberSegPositions(mEl);
  mEl.firstElementChild.style.width = S.modal.width || '470px';
  mEl.firstElementChild.innerHTML = renderModalBody(S.modal);
  requestAnimationFrame(() => syncSegmentedThumbs(true, mEl));
}

function closeModal() {
  if (!S.modal) return;
  S.modal = null;
  const mEl = document.getElementById('modal-overlay');
  playPopupOut(mEl, mEl.firstElementChild, 'modal', () => {
    if (!S.modal) mEl.innerHTML = '';
  });
}

function renderModalBody(m) {
  if (m.type === 'login') {
    const title = m.kind === 'microsoft' ? '添加 Microsoft 正版账户' : m.kind === 'yggdrasil' ? '添加第三方外置登录账号 (Yggdrasil)' : '添加离线账户';
    return `<div class="col" style="gap:12px">
      <div class="row-between"><b style="font-size:17px">${title}</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
      ${m.kind === 'microsoft' ? `
        <div style="font-size:12.5px;color:var(--t2);line-height:1.6">1. 点击下方按钮打开微软官方授权页并登录。<br/>2. 跳转到空白页后，复制浏览器地址栏完整 URL（或 <code>code=</code> 参数）粘贴到下方。</div>
        <button class="btn-ghost" data-act="open-ms-browser">${icon('external', 14)} 在浏览器打开微软登录页</button>
        <input class="glass-input" placeholder="粘贴回调 URL 或授权码 (code=...)" value="${esc(m.in1 || '')}" data-mbind="in1" />
      ` : m.kind === 'yggdrasil' ? `
        <div class="row">
          <input class="glass-input flex-1" placeholder="皮肤站 API Root (如 https://littleskin.cn/api/yggdrasil)" value="${esc(m.in1 || '')}" data-mbind="in1" />
          <button class="btn-ghost" data-act="test-ygg">测试连接</button>
        </div>
        ${m.yggStatus ? `<div style="font-size:12px;color:var(--accent)">${esc(m.yggStatus)}</div>` : ''}
        <input class="glass-input" placeholder="邮箱 / 用户名" value="${esc(m.in2 || '')}" data-mbind="in2" />
        <input class="glass-input" type="password" placeholder="密码" value="${esc(m.in3 || '')}" data-mbind="in3" />
      ` : `
        <input class="glass-input" placeholder="输入离线角色名 (3~16 位字母/数字/下划线)" value="${esc(m.in1 || '')}" data-mbind="in1" />
      `}
      ${m.err ? `<div style="font-size:12.5px;color:var(--danger)">${esc(m.err)}</div>` : ''}
      <div class="row" style="justify-content:flex-end;margin-top:4px">
        <button class="btn-ghost" data-act="close-modal">取消</button>
        <button class="btn-primary" data-act="submit-login" ${m.busy ? 'disabled' : ''}>${m.busy ? '登录验证中...' : '确认登录'}</button>
      </div>
    </div>`;
  }

  if (m.type === 'create-wizard') {
    const mk = S.manifestKind || 'release';
    const isApril = (id) => /^(2\.0|15w14a|1\.rv-pre1|3d shareware)/i.test(id)
      || /potato|infinite|craftmine|shareware|oneblock|23w13a_or_b|20w14|22w13|24w14|25w14/i.test(id);
    const vers = (S.manifestVersions || []).filter((v) => {
      const k = v.kind || v.type || '';
      if (mk === 'release') return k === 'release';
      if (mk === 'snapshot') return k === 'snapshot' && !isApril(v.id);
      if (mk === 'april') return isApril(v.id);
      return k === 'old_beta' || k === 'old_alpha';
    }).slice(0, 150);
    const curObj = vers.find((v) => v.id === S.wizardMc?.id) || vers[0] || null;
    if (curObj && S.wizardMc?.id !== curObj.id) S.wizardMc = curObj;
    const curMc = curObj?.id || '';
    const baseDir = S.cfg.game_path || '.minecraft';
    const targetPreview = maskPath(
      S.wizardDirMode === 1
        ? `${baseDir}\\versions\\${S.wizardCustomName?.trim() || curMc || '<版本名>'}`
        : baseDir,
      S.cfg.privacy_mode
    );

    return `<div class="col" style="gap:14px">
      <div class="row-between">
        <div class="row" style="gap:10px"><div class="news-icon">${icon('cube', 17)}</div><b style="font-size:17px">创建新实例</b></div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>

      <!-- Exact r4b-dark-wizard.png top name + icon square -->
      <div class="row" style="gap:14px;align-items:flex-end">
        <div class="flex-1">
          <div style="font-size:12.5px;font-weight:700;margin-bottom:5px">实例名称</div>
          <input class="glass-input" style="width:100%" placeholder="例如：1.21 生存整合包（留空自动命名）" value="${esc(S.wizardCustomName)}" data-bind="wizardCustomName" />
        </div>
        <div class="col" style="align-items:center;gap:4px">
          <div style="font-size:11px;color:var(--t3)">图标</div>
          <div class="hero-inst-icon" style="width:44px;height:44px;border-radius:12px">${icon('cube', 20)}</div>
        </div>
      </div>

      <!-- Directory Isolation Mode (3-seg pill matching r4b-dark-wizard.png) -->
      <div>
        <div style="font-size:12.5px;font-weight:700;margin-bottom:6px">目录模式</div>
        <div class="seg-control" data-seg="wiz-dir">
          <div class="seg-thumb"></div>
          ${[[0, '默认目录'], [1, '版本隔离'], [2, '版本共享']].map(([k, l]) =>
            `<button class="seg-btn ${S.wizardDirMode === k ? 'active' : ''}" data-act="wiz-dir-mode" data-val="${k}">${l}</button>`).join('')}
        </div>
        <div id="wiz-path-preview" class="truncate" style="margin-top:6px;padding:6px 10px;border-radius:9px;background:var(--surface-pill);font-size:11.5px;color:var(--t3)" title="${esc(targetPreview)}">安装路径：${esc(targetPreview)}</div>
      </div>

      <!-- Game Version (4-seg pill + dropdown + source + refresh) -->
      <div>
        <div class="row-between" style="margin-bottom:6px">
          <span style="font-size:12.5px;font-weight:700">游戏版本</span>
          <span class="badge-neutral">${S.cfg.download_source === 'bmclapi' ? 'BMCLAPI 镜像' : 'Mojang 官方'}</span>
        </div>
        <div class="seg-control" data-seg="mkind" style="margin-bottom:8px">
          <div class="seg-thumb"></div>
          ${[['release', '正式版'], ['snapshot', '快照'], ['april', '愚人节版'], ['old', '远古版']].map(([k, l]) =>
            `<button class="seg-btn ${mk === k ? 'active' : ''}" data-act="wiz-mkind" data-val="${k}">${l}</button>`).join('')}
        </div>
        <div class="row" style="gap:8px">
          ${S.manifestLoading
            ? '<div class="flex-1" style="font-size:12px;color:var(--t3);padding:8px 0">正在从镜像获取 Minecraft 版本列表...</div>'
            : vers.length
              ? `<div class="flex-1">${renderGlassDropdown({
                  id: 'wiz-mc-dd',
                  bindKey: 'wizMc',
                  value: curMc,
                  variant: 'tall',
                  width: '100%',
                  options: vers.map((v) => ({ val: v.id, label: `${v.id} (${(v.release_time || v.releaseTime || '').slice(0, 10)})` })),
                })}</div>`
              : '<div class="flex-1" style="font-size:12px;color:var(--t3);padding:8px 0">暂无可用版本，请点击右侧「刷新」重试</div>'}
          <button class="btn-ghost" style="min-height:40px;padding:0 14px" data-act="wiz-refresh-manifest">${icon('refresh', 13)} 刷新</button>
        </div>
      </div>

      <!-- Mod Loader (clean wrapping chip group with 2-axis spring thumb!) -->
      <div>
        <div style="font-size:12.5px;font-weight:700;margin-bottom:7px">模组加载器</div>
        <div class="filter-chip-group" data-seg="wiz-loader">
          <div class="seg-thumb chip-thumb"></div>
          ${[['vanilla', '原版'], ['fabric', 'Fabric'], ['forge', 'Forge'], ['neoforge', 'NeoForge'], ['quilt', 'Quilt'], ['optifine', 'OptiFine']].map(([k, l]) =>
            `<button class="filter-chip ${S.wizardLoaderKind === k ? 'active' : ''}" data-act="wiz-loader-kind" data-val="${k}">${l}</button>`).join('')}
        </div>
        ${S.wizardLoaderKind !== 'vanilla' ? `<div style="margin-top:8px">
          ${S.wizardLoaderLoading ? '<span style="font-size:12px;color:var(--t3)">正在获取加载器版本...</span>' : renderGlassDropdown({
              id: 'wiz-loader-dd',
              bindKey: 'wizLoaderVer',
              value: S.wizardLoaderSelected,
              variant: 'tall',
              width: '100%',
              options: S.wizardLoaderVersions.length
                ? S.wizardLoaderVersions.slice(0, 30).map((lv) => ({ val: lv.version, label: `${lv.version}${lv.stable ? ' (稳定)' : ''}` }))
                : [{ val: '', label: '该版本暂无构建' }],
            })}
        </div>` : ''}
      </div>

      <div class="row" style="justify-content:flex-end;margin-top:6px">
        <button class="btn-ghost" data-act="close-modal">取消</button>
        <button class="btn-primary" data-act="wiz-install-confirm" ${S.installingVanilla ? 'disabled' : ''}>${icon('plus', 14)} ${S.installingVanilla ? '正在下载安装...' : '创建并安装实例'}</button>
      </div>
    </div>`;
  }

  if (m.type === 'install-picker') {
    const valid = S.instances.filter((i) => !i.is_broken);
    const isModpack = m.kind === 'modpack';
    const gvs = Array.isArray(m.gameVersions) ? m.gameVersions : [];
    const lds = Array.isArray(m.loaders) ? m.loaders : [];
    const gvSummary = formatSupportedMcRange(gvs);
    const modLoaders = lds.filter((l) => ['fabric', 'forge', 'neoforge', 'quilt'].includes(String(l).toLowerCase()));
    const ranked = valid
      .map((i) => ({ inst: i, compat: checkResourceCompat(i, m.kind, gvs, lds) }))
      .sort((a, b) => (a.compat.rank - b.compat.rank));
    const selEntry = ranked.find((x) => x.inst.id === m.instanceId) || ranked[0] || null;
    const selCompat = selEntry?.compat || { ok: true, severity: 'ok', badge: '', reason: '' };
    return `<div class="col" style="gap:12px">
      <div class="row-between"><b style="font-size:16px">安装资源：${esc(trunc(m.title, 26))}</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
      <div class="col" style="gap:5px">
        <div style="font-size:12px;color:var(--t3)">文件：${esc(m.filename)}</div>
        ${!isModpack && (gvSummary || modLoaders.length) ? `<div class="row" style="flex-wrap:wrap;gap:5px">
          ${gvSummary ? `<span class="badge-neutral">支持版本：${esc(gvSummary)}</span>` : ''}
          ${m.kind === 'mod' && modLoaders.length ? modLoaders.map((l) => `<span class="badge-accent">${esc(l)}</span>`).join('') : ''}
        </div>` : ''}
      </div>
      ${isModpack ? `<div class="inset-card" style="padding:10px 12px;font-size:12px;color:var(--t2)">点击「导入为新实例」将自动下载 .mrpack 并创建独立整合包实例与对应加载器。</div>` : `
        <div class="col" style="gap:6px;max-height:220px;overflow-y:auto">
          ${ranked.length ? ranked.map(({ inst: i, compat }) => {
            const active = m.instanceId === i.id;
            const badgeCls = compat.severity === 'mismatch' ? 'badge-danger' : compat.severity === 'warn' ? 'badge-warn' : 'badge-accent';
            return `<button class="java-row-card ${active ? 'active' : ''}" data-act="picker-sel-inst" data-id="${esc(i.id)}">
              <div class="row flex-1 truncate" style="gap:7px">
                <b class="truncate" style="color:${active ? 'var(--accent)' : 'var(--t1)'}">${esc(i.id)}</b>
                ${compat.badge ? `<span class="${badgeCls}">${esc(compat.badge)}</span>` : ''}
              </div>
              <span class="badge-neutral">${esc(i.loader)} · ${esc(i.mc_version)}</span>
            </button>`;
          }).join('') : '<div class="inset-card" style="padding:14px;font-size:12px;color:var(--t3)">暂无可用本地实例，可选择仅下载文件或先在下载页创建实例。</div>'}
        </div>
        ${selEntry && selCompat.severity !== 'ok' ? `<div class="inset-card row" style="padding:10px 12px;gap:9px;align-items:flex-start;border-color:${selCompat.severity === 'mismatch' ? 'color-mix(in srgb, var(--danger) 48%, transparent)' : 'color-mix(in srgb, var(--warning) 48%, transparent)'};background:${selCompat.severity === 'mismatch' ? 'color-mix(in srgb, var(--danger) 10%, transparent)' : 'var(--warning-bg)'}">
          <span style="color:${selCompat.severity === 'mismatch' ? 'var(--danger)' : 'var(--warning)'};display:flex;margin-top:1px">${icon('alert', 16)}</span>
          <div style="font-size:12px;line-height:1.5;color:var(--t1)"><b>${selCompat.severity === 'mismatch' ? '版本/平台不匹配警告' : '版本近似提醒'}</b>：${esc(selCompat.reason)}</div>
        </div>` : ''}`}
      ${!isModpack && (m.deps || []).length ? `
        <div class="col" style="gap:7px">
          <div class="row-between">
            <span style="font-size:12.5px;font-weight:700">必需前置依赖 (${m.deps.length})${m.depsLoading ? ' · 解析中...' : ''}</span>
            <button class="ios-switch ${m.downloadDeps ? 'on' : ''}" data-act="picker-toggle-deps"></button>
          </div>
          ${m.downloadDeps && (m.resolvedDeps || []).length ? `<div class="col" style="gap:5px;max-height:140px;overflow-y:auto">
            ${m.resolvedDeps.map((dep) => {
              const checked = (m.selectedDepRefs || []).includes(dep.dep_ref);
              return `<button class="dep-check-row ${checked ? 'checked' : ''}" data-act="picker-toggle-dep-item" data-val="${esc(dep.dep_ref)}">
                <span class="ios-check-box" style="${checked ? 'background:var(--accent);border-color:var(--accent);color:#fff' : ''}">${checked ? icon('check', 11) : ''}</span>
                ${dep.icon_url ? `<img src="${esc(dep.icon_url)}" alt="" style="width:20px;height:20px;border-radius:5px;flex-shrink:0" />` : `<span style="color:var(--accent);display:flex">${icon('cube', 15)}</span>`}
                <span class="flex-1 truncate" style="font-size:12px;font-weight:600;color:var(--t1)">${esc(dep.title)}</span>
                ${dep.already_installed ? '<span class="badge-neutral">已安装</span>' : '<span class="badge-accent">待安装</span>'}
              </button>`;
            }).join('')}
          </div>` : ''}
        </div>` : ''}
      <div class="row" style="justify-content:flex-end">
        <button class="btn-ghost" data-act="confirm-mod-install" data-to-inst="0">仅下载文件</button>
        <button class="${!isModpack && selCompat.severity === 'mismatch' ? 'btn-danger' : 'btn-primary'}" data-act="confirm-mod-install" data-to-inst="1" ${!isModpack && !valid.length ? 'disabled' : ''}>${isModpack ? '导入为新实例' : selCompat.severity === 'mismatch' ? '仍要安装（版本不匹配）' : '安装到所选实例'}</button>
      </div>
    </div>`;
  }

  if (m.type === 'skin-upload') {
    return `<div class="col" style="gap:12px">
      <div class="row-between"><b style="font-size:16px">确认将皮肤应用到当前账号？</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
      <div style="font-size:13px;color:var(--t2);line-height:1.6">皮肤：<b>${esc(m.skinName)}</b><br/>模型：<b>${S.cfg.skin_slim ? 'Slim 纤细手臂' : 'Classic 经典手臂'}</b><br/>微软正版账号将直接通过 Mojang Services API 实时上传同步。</div>
      <div class="row" style="justify-content:flex-end">
        <button class="btn-ghost" data-act="close-modal">取消</button>
        <button class="btn-primary" data-act="confirm-upload-skin">确认上传并应用</button>
      </div>
    </div>`;
  }

  if (m.type === 'skin-del') {
    return `<div class="col" style="gap:12px">
      <div class="row-between"><b style="font-size:16px">将本地皮肤移入回收站？</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
      <div style="font-size:12.5px;color:var(--t3);word-break:break-all">${esc(m.path)}</div>
      <div class="row" style="justify-content:flex-end">
        <button class="btn-ghost" data-act="close-modal">取消</button>
        <button class="btn-danger" data-act="confirm-del-skin">移入回收站</button>
      </div>
    </div>`;
  }

  if (m.type === 'clone') {
    return `<div class="col" style="gap:12px">
      <div class="row-between"><b style="font-size:16px">克隆实例：${esc(m.srcId)}</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
      <input class="glass-input" value="${esc(m.newName || '')}" data-mbind="newName" placeholder="输入新实例名称" />
      <div class="row" style="justify-content:flex-end">
        <button class="btn-ghost" data-act="close-modal">取消</button>
        <button class="btn-primary" data-act="confirm-clone">确认克隆</button>
      </div>
    </div>`;
  }

  if (m.type === 'delete') {
    return `<div class="col" style="gap:12px">
      <div class="row-between"><b style="font-size:16px;color:var(--danger)">永久删除实例「${esc(m.id)}」？</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
      <div style="font-size:12.5px;color:var(--t2)">该操作将删除此实例的独立版本文件夹及配置文件，请确保重要存档已备份。</div>
      <div class="row" style="justify-content:flex-end">
        <button class="btn-ghost" data-act="close-modal">取消</button>
        <button class="btn-danger" data-act="confirm-delete">确认删除</button>
      </div>
    </div>`;
  }

  if (m.type === 'crash') {
    return `<div class="col" style="gap:12px">
      <div class="row-between"><b style="font-size:17px;color:var(--danger)">游戏异常退出 (Exit Code ${m.code})</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
      <pre class="inset-card mono" style="padding:12px;max-height:240px;overflow:auto;font-size:11.5px;white-space:pre-wrap;user-select:text">${esc(m.tail)}</pre>
      <div class="row" style="justify-content:flex-end;flex-wrap:wrap">
        <button class="btn-ghost" data-act="close-modal">关闭</button>
        <button class="btn-ghost active" data-act="copy-ai-crash-prompt">${icon('sparkles', 13)} 复制 AI 诊断提问包</button>
        <button class="btn-primary" data-act="open-crash-lab">前往实验室离线诊断</button>
      </div>
    </div>`;
  }

  if (m.type === 'servers') {
    const favs = S.cfg.favorite_servers || [];
    return `<div class="col" style="gap:13px">
      <div class="row-between">
        <div class="row" style="gap:9px"><div class="news-icon">${icon('server', 17)}</div><div><b style="font-size:16.5px">多服务器监控台</b><div style="font-size:11.5px;color:var(--t3)">并发探测 MOTD / 延迟 / 图标，一键直连进服</div></div></div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>
      <div class="row" style="gap:7px;flex-wrap:wrap">
        <input class="glass-input" style="width:140px;font-size:12.5px" placeholder="服务器名称" value="${esc(m.newSrvName || '')}" data-mbind="newSrvName" />
        <input class="glass-input flex-1 mono" style="min-width:170px;font-size:12.5px" placeholder="地址，如 mc.hypixel.net" value="${esc(m.newSrvAddr || '')}" data-mbind="newSrvAddr" />
        <button class="btn-primary btn-sm" style="min-height:36px;padding:0 14px;border-radius:11px" data-act="srv-add-fav">${icon('plus', 13)} 添加</button>
      </div>
      <div class="row-between" style="flex-wrap:wrap;gap:6px">
        <span style="font-size:12px;color:var(--t3)">已收藏 ${favs.length} 个服务器</span>
        <div class="row" style="gap:6px">
          <button class="btn-ghost btn-sm" data-act="srv-import-dat">${icon('download', 12)} 导入游戏 servers.dat</button>
          <button class="btn-ghost btn-sm" data-act="srv-ping-all" ${S.serverBatchLoading ? 'disabled' : ''}>${icon('refresh', 12)} ${S.serverBatchLoading ? '并发探测中...' : '一键全部探测'}</button>
        </div>
      </div>
      <div class="col" style="gap:7px;max-height:320px;overflow-y:auto">
        ${favs.length ? favs.map((fs, idx) => {
          const st = S.serverBatchMap[fs.address.toLowerCase()];
          const pingCls = !st ? '' : (!st.online ? 'bad' : (st.latency_ms <= 80 ? 'good' : 'mid'));
          const pingTxt = !st ? '未探测' : (st.online ? `${st.latency_ms} ms` : '离线');
          return `<div class="server-fav-row">
            <div class="server-icon-box">${st?.favicon_data_url ? `<img src="${esc(st.favicon_data_url)}" alt="" />` : icon('server', 18)}</div>
            <div class="flex-1 truncate">
              <div class="row" style="gap:6px">
                <b class="truncate" style="font-size:13.5px">${esc(fs.name)}</b>
                ${st ? `<span class="ping-pill ${pingCls}">${esc(pingTxt)}</span>` : ''}
                ${st?.online ? `<span class="badge-neutral">${st.players_online}/${st.players_max}</span>` : ''}
              </div>
              <div class="truncate" style="font-size:11px;color:var(--t3);margin-top:2px">${esc(fs.address)}${st?.online && st.motd ? ` · ${esc(st.motd)}` : (st?.error ? ` · ${esc(st.error)}` : '')}</div>
            </div>
            <button class="btn-primary btn-sm" style="min-height:30px;padding:0 12px;border-radius:999px;font-size:11.5px" data-act="srv-launch-one" data-val="${esc(fs.address)}">${icon('play', 11)} 直连</button>
            <button class="chrome-btn" style="width:26px;height:26px;color:var(--danger)" data-act="srv-rm-fav" data-idx="${idx}" title="移除">${icon('trash', 12)}</button>
          </div>`;
        }).join('') : `<div class="inset-card col" style="padding:28px;align-items:center;text-align:center;gap:6px;color:var(--t3)">
          <div style="font-size:13.5px;font-weight:700;color:var(--t1)">还没有收藏服务器</div>
          <div style="font-size:12px">在上方添加常用服，或点「导入游戏 servers.dat」自动同步游戏内多人列表。</div>
        </div>`}
      </div>
    </div>`;
  }

  if (m.type === 'screenshot-preview') {
    return `<div class="col" style="gap:12px">
      <div class="row-between">
        <div class="truncate"><b style="font-size:15.5px">${esc(m.name || '游戏截图')}</b><div style="font-size:11.5px;color:var(--t3)">${esc(m.meta || '')}</div></div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>
      <div style="border-radius:14px;overflow:hidden;background:rgba(8,12,20,0.65);border:1px solid var(--glass-border);display:flex;align-items:center;justify-content:center;max-height:62vh">
        ${m.fullUrl ? `<img src="${m.fullUrl}" alt="${esc(m.name || '')}" style="max-width:100%;max-height:62vh;object-fit:contain;display:block" />` : '<div style="padding:48px;color:var(--t3)">正在加载原图...</div>'}
      </div>
      <div class="row" style="justify-content:flex-end">
        <button class="btn-ghost" data-act="open-path" data-path="${esc(m.path)}">${icon('external', 13)} 系统打开</button>
        <button class="btn-primary" data-act="copy-screenshot" data-path="${esc(m.path)}">${icon('copy', 13)} 复制图片到剪贴板</button>
      </div>
    </div>`;
  }

  if (m.type === 'gallery-lightbox') {
    const list = m.items || [];
    const idx = Math.max(0, Math.min(list.length - 1, m.idx || 0));
    const cur = list[idx] || {};
    return `<div class="col" style="gap:12px">
      <div class="row-between">
        <div class="truncate">
          <b style="font-size:15.5px">${esc(cur.title || `图库截图 ${idx + 1}`)}</b>
          <div style="font-size:11.5px;color:var(--t3)">${idx + 1} / ${list.length}${cur.description ? ` · ${esc(trunc(cur.description, 80))}` : ''}</div>
        </div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>
      <div style="border-radius:14px;overflow:hidden;background:rgba(8,12,20,0.68);border:1px solid var(--glass-border);display:flex;align-items:center;justify-content:center;max-height:62vh">
        ${cur.url ? `<img src="${esc(cur.url)}" alt="${esc(cur.title || '')}" style="max-width:100%;max-height:62vh;object-fit:contain;display:block" />` : '<div style="padding:48px;color:var(--t3)">暂无图片</div>'}
      </div>
      <div class="row-between">
        <div class="row" style="gap:6px">
          <button class="btn-ghost btn-sm" data-act="gal-prev" ${list.length <= 1 ? 'disabled' : ''}>${icon('arrowLeft', 13)} 上一张</button>
          <button class="btn-ghost btn-sm" data-act="gal-next" ${list.length <= 1 ? 'disabled' : ''}>下一张 ${icon('arrowRight', 13)}</button>
        </div>
        ${cur.url ? `<button class="btn-ghost btn-sm" data-act="open-url" data-url="${esc(cur.url)}">${icon('external', 12)} 浏览器看原图</button>` : ''}
      </div>
    </div>`;
  }

  if (m.type === 'telemetry') {
    const r = S.telemetryReport;
    if (!r) {
      return `<div class="col" style="gap:12px;padding:12px 0;align-items:center">
        <div class="row-between" style="width:100%"><b style="font-size:16.5px">游玩热力图与成就洞察</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
        <div style="padding:36px;color:var(--t3);font-size:13px">正在聚合近 30 周游玩轨迹与成就数据...</div>
      </div>`;
    }
    const fmtDur = (sec) => {
      const s = Number(sec) || 0;
      if (s < 60) return `${s}s`;
      const h = Math.floor(s / 3600);
      const mn = Math.floor((s % 3600) / 60);
      return h > 0 ? `${h}h ${mn}m` : `${mn} min`;
    };
    const cells = (r.heatmap || []).map((d) =>
      `<div class="hm-cell lv-${d.level || 0}" title="${esc(d.date)} · ${d.minutes} 分钟 (${d.sessions} 次启动)"></div>`
    ).join('');
    return `<div class="col" style="gap:14px;max-height:78vh;overflow-y:auto;padding-right:2px">
      <div class="row-between">
        <div class="row" style="gap:10px">
          <div class="news-icon">${icon('award', 18)}</div>
          <div>
            <b style="font-size:16.5px">游玩热力图与成就洞察</b>
            <div style="font-size:11.5px;color:var(--t3)">近 30 周真实游玩活跃度 · 已解锁 ${r.unlocked_achievements} / ${r.total_achievements} 项成就</div>
          </div>
        </div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>

      <div style="display:grid;grid-template-columns:repeat(4,1fr);gap:8px">
        <div class="inset-card" style="padding:10px 12px"><div style="font-size:11px;color:var(--t3)">累计游玩</div><div style="font-size:16px;font-weight:800;margin-top:2px">${fmtDur(r.total_play_seconds)}</div></div>
        <div class="inset-card" style="padding:10px 12px"><div style="font-size:11px;color:var(--t3)">连续打卡</div><div style="font-size:16px;font-weight:800;margin-top:2px;color:var(--accent)">${r.current_streak_days} 天 <span style="font-size:10.5px;font-weight:500;color:var(--t3)">最高 ${r.longest_streak_days}</span></div></div>
        <div class="inset-card" style="padding:10px 12px"><div style="font-size:11px;color:var(--t3)">最长单次</div><div style="font-size:16px;font-weight:800;margin-top:2px">${fmtDur(r.longest_session_secs)}</div></div>
        <div class="inset-card" style="padding:10px 12px"><div style="font-size:11px;color:var(--t3)">峰值内存 / 崩溃</div><div style="font-size:16px;font-weight:800;margin-top:2px">${r.peak_ram_mb ? `${(r.peak_ram_mb / 1024).toFixed(1)}G` : '--'} <span style="font-size:11px;color:${r.crash_count ? 'var(--danger)' : 'var(--t3)'}">/ ${r.crash_count}次</span></div></div>
      </div>

      <div class="col" style="gap:6px">
        <div class="row-between">
          <span style="font-size:12.5px;font-weight:700">近 30 周游玩热力图</span>
          <div class="row" style="gap:4px;font-size:10.5px;color:var(--t3)"><span>少</span><span class="hm-cell"></span><span class="hm-cell lv-1"></span><span class="hm-cell lv-2"></span><span class="hm-cell lv-3"></span><span class="hm-cell lv-4"></span><span>多</span></div>
        </div>
        <div class="heatmap-wrap"><div class="heatmap-grid">${cells}</div></div>
      </div>

      ${(r.instance_stats || []).length ? `<div class="col" style="gap:6px">
        <span style="font-size:12.5px;font-weight:700">实例时长占比</span>
        <div class="inset-card col" style="padding:10px 12px;gap:8px">
          ${r.instance_stats.slice(0, 5).map((st) => `<div class="col" style="gap:4px">
            <div class="row-between" style="font-size:12px">
              <div class="row truncate" style="gap:6px"><b class="truncate">${esc(st.instance_id)}</b><span class="badge-neutral">${esc(st.loader)}</span></div>
              <span class="mono" style="font-size:11.5px;color:var(--t2)">${fmtDur(st.total_secs)} (${Math.round(st.share_pct)}%)</span>
            </div>
            <div style="height:6px;border-radius:999px;background:var(--surface-pill);overflow:hidden"><div style="height:100%;width:${Math.max(4, Math.min(100, st.share_pct))}%;background:var(--accent);border-radius:999px"></div></div>
          </div>`).join('')}
        </div>
      </div>` : ''}

      <div class="col" style="gap:7px">
        <div class="row-between"><span style="font-size:12.5px;font-weight:700">启动器成就墙 (${r.unlocked_achievements}/${r.total_achievements})</span></div>
        <div class="ach-grid">
          ${(r.achievements || []).map((a) => `<div class="ach-card ${a.unlocked ? 'unlocked' : ''}">
            <div class="ach-ico">${icon(a.icon || 'award', 17)}</div>
            <div class="flex-1" style="min-width:0">
              <div class="row-between" style="gap:4px">
                <b class="truncate" style="font-size:12.5px">${esc(a.title)}</b>
                <span class="${a.unlocked ? 'badge-accent' : 'badge-neutral'}" style="font-size:9.5px;padding:1px 6px;flex-shrink:0">${esc(a.progress_label)}</span>
              </div>
              <div style="font-size:11px;color:var(--t3);margin-top:3px;line-height:1.4;word-break:break-word">${esc(a.desc)}</div>
            </div>
          </div>`).join('')}
        </div>
      </div>
    </div>`;
  }

  if (m.type === 'fps-doctor') {
    const r = S.fpsDoctorReport;
    if (!r) {
      return `<div class="col" style="gap:12px;padding:12px 0;align-items:center">
        <div class="row-between" style="width:100%"><b style="font-size:16.5px">帧率体检与硬件智能优化</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
        <div style="padding:36px;color:var(--t3);font-size:13px">正在检测 CPU / 显卡 / 物理内存与当前实例优化配置...</div>
      </div>`;
    }
    const radius = 42;
    const circ = 2 * Math.PI * radius;
    const offset = circ * (1 - Math.max(0, Math.min(100, r.score)) / 100);
    const ringColor = r.score >= 85 ? 'var(--success)' : r.score >= 65 ? 'var(--accent)' : r.score >= 45 ? 'var(--warning)' : 'var(--danger)';
    return `<div class="col" style="gap:14px;max-height:78vh;overflow-y:auto;padding-right:2px">
      <div class="row-between">
        <div class="row" style="gap:10px">
          <div class="news-icon">${icon('activity', 18)}</div>
          <div>
            <b style="font-size:16.5px">帧率体检与硬件智能优化</b>
            <div style="font-size:11.5px;color:var(--t3)">当前诊断实例：${esc(r.instance_id)} (${esc(r.loader)} · ${esc(r.mc_version)})</div>
          </div>
        </div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>

      <div class="inset-card row" style="padding:14px 16px;gap:16px">
        <div class="fps-ring-box">
          <svg width="104" height="104" viewBox="0 0 104 104">
            <circle cx="52" cy="52" r="${radius}" fill="none" stroke="var(--surface-pill)" stroke-width="8" />
            <circle cx="52" cy="52" r="${radius}" fill="none" stroke="${ringColor}" stroke-width="8" stroke-linecap="round"
              stroke-dasharray="${circ.toFixed(1)}" stroke-dashoffset="${offset.toFixed(1)}" />
          </svg>
          <div class="fps-ring-center">
            <div style="font-size:26px;font-weight:800;line-height:1;color:${ringColor}">${r.score}</div>
            <div style="font-size:11px;font-weight:700;color:var(--t3);margin-top:2px">评级 ${esc(r.grade)}</div>
          </div>
        </div>
        <div class="flex-1 col" style="gap:8px;min-width:0">
          <div class="fps-hw-strip">
            <div class="fps-hw-chip"><div style="font-size:10.5px;color:var(--t3)">显卡 GPU</div><div style="font-size:11.5px;font-weight:700;margin-top:2px;line-height:1.35;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden" title="${esc(r.hardware.gpu_name)}">${esc(r.hardware.gpu_name)}</div></div>
            <div class="fps-hw-chip"><div style="font-size:10.5px;color:var(--t3)">处理器 (${r.hardware.cpu_cores} 线程)</div><div style="font-size:11.5px;font-weight:700;margin-top:2px;line-height:1.35;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden" title="${esc(r.hardware.cpu_brand)}">${esc(r.hardware.cpu_brand)}</div></div>
            <div class="fps-hw-chip"><div style="font-size:10.5px;color:var(--t3)">物理内存 / 推荐堆</div><div class="mono" style="font-size:12.5px;font-weight:700;margin-top:3px">${r.hardware.total_ram_gb.toFixed(0)} GB / ${(r.hardware.recommended_ram_mb / 1024).toFixed(0)} GB</div></div>
          </div>
        </div>
      </div>

      <div class="col" style="gap:7px">
        <div style="font-size:12.5px;font-weight:700">诊断项与一键修复</div>
        ${(r.checks || []).map((c) => {
          const badgeCls = c.status === 'good' ? 'badge-accent' : c.status === 'warn' ? 'badge-neutral' : 'badge-danger';
          const badgeTxt = c.status === 'good' ? '健康' : c.status === 'warn' ? `-${c.points_lost}分` : `严重 -${c.points_lost}分`;
          return `<div class="inset-card row-between" style="padding:10px 13px;gap:10px;${c.status === 'critical' ? 'border-color:color-mix(in srgb,var(--danger) 40%,transparent)' : ''}">
            <div class="flex-1" style="min-width:0">
              <div class="row" style="gap:6px"><b style="font-size:13px">${esc(c.title)}</b><span class="${badgeCls}" style="font-size:10px">${badgeTxt}</span></div>
              <div style="font-size:11.5px;color:var(--t3);margin-top:3px;line-height:1.45">${esc(c.detail)}</div>
            </div>
            ${c.fix_action ? `<button class="btn-primary btn-sm" style="min-height:30px;padding:0 12px;border-radius:999px;flex-shrink:0" data-act="${esc(c.fix_action)}" ${S.fpsInstallingMods && c.fix_action === 'fps-install-all-mods' ? 'disabled' : ''}>${esc(S.fpsInstallingMods && c.fix_action === 'fps-install-all-mods' ? '安装中...' : (c.fix_label || '一键修复'))}</button>` : ''}
          </div>`;
        }).join('')}
      </div>

      ${(r.opt_mods || []).length ? `<div class="col" style="gap:7px">
        <div class="row-between">
          <span style="font-size:12.5px;font-weight:700">黄金性能优化全家桶 (${r.opt_mods.filter((x) => x.installed).length}/${r.opt_mods.length})</span>
          ${(r.missing_opt_mod_ids || []).length ? `<button class="btn-ghost btn-sm active" data-act="fps-install-all-mods" ${S.fpsInstallingMods ? 'disabled' : ''}>${icon('download', 12)} ${S.fpsInstallingMods ? '正在批量安装...' : `一键补齐缺失 (${r.missing_opt_mod_ids.length})`}</button>` : '<span class="badge-accent">全部就位 ✓</span>'}
        </div>
        <div style="display:grid;grid-template-columns:repeat(auto-fill,minmax(200px,1fr));gap:7px">
          ${r.opt_mods.map((om) => `<div class="inset-card col" style="padding:9px 11px;gap:3px;${om.installed ? 'border-color:color-mix(in srgb,var(--accent) 40%,transparent)' : ''}">
            <div class="row-between"><b style="font-size:12.5px">${esc(om.name)}</b><span class="${om.installed ? 'badge-accent' : 'badge-neutral'}" style="font-size:10px">${om.installed ? '已装 ✓' : '未装'}</span></div>
            <div style="font-size:11px;color:var(--t3);line-height:1.35">${esc(om.desc)}</div>
          </div>`).join('')}
        </div>
      </div>` : ''}
    </div>`;
  }

  if (m.type === 'storage-lens') {
    const r = S.storageReport;
    const fmtSize = (b) => {
      const n = Number(b) || 0;
      if (n >= 1024 * 1024 * 1024) return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
      if (n >= 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
      if (n >= 1024) return `${(n / 1024).toFixed(0)} KB`;
      return `${n} B`;
    };
    if (!r) {
      return `<div class="col" style="gap:12px;padding:12px 0;align-items:center">
        <div class="row-between" style="width:100%"><b style="font-size:16.5px">磁盘空间透视镜（Storage Lens）</b><button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button></div>
        <div style="padding:36px;color:var(--t3);font-size:13px">正在并发扫描 .minecraft、各实例目录、备份与缓存空间...</div>
      </div>`;
    }
    const tot = Math.max(1, r.total_bytes || 0);
    const nonZeroCats = (r.categories || []).filter((c) => c.bytes > 0);
    return `<div class="col" style="gap:14px;max-height:78vh;overflow-y:auto;padding-right:2px">
      <div class="row-between">
        <div class="row" style="gap:10px">
          <div class="news-icon">${icon('hardDrive', 18)}</div>
          <div>
            <b style="font-size:16.5px">磁盘空间透视镜（Storage Lens）</b>
            <div style="font-size:11.5px;color:var(--t3)">${esc(maskPath(r.mc_dir, S.cfg.privacy_mode))}</div>
          </div>
        </div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>

      <div class="inset-card col" style="padding:14px 16px;gap:10px">
        <div class="row-between" style="flex-wrap:wrap;gap:8px">
          <div>
            <div style="font-size:11.5px;color:var(--t3)">总计占用空间</div>
            <div style="font-size:24px;font-weight:800;line-height:1.15;margin-top:2px">${fmtSize(r.total_bytes)}</div>
          </div>
          <div class="row" style="gap:7px;flex-wrap:wrap">
            <span class="badge-neutral">可释放 ${fmtSize(r.cleanable_bytes)}</span>
            <button class="btn-ghost btn-sm" data-act="clean-old-logs" ${S.storageBusy ? 'disabled' : ''}>${icon('trash', 12)} 清理日志/崩溃</button>
            <button class="btn-primary btn-sm" style="min-height:30px;padding:0 13px;border-radius:999px" data-act="storage-clear-cache" ${S.storageBusy ? 'disabled' : ''}>清理缓存</button>
          </div>
        </div>
        <div class="storage-bar">
          ${nonZeroCats.map((c) => `<div class="storage-seg" style="width:${Math.max(1.8, (c.bytes / tot) * 100).toFixed(2)}%;background:${c.color}" title="${esc(c.label)}: ${fmtSize(c.bytes)}"></div>`).join('')}
        </div>
        <div class="storage-legend">
          ${(r.categories || []).map((c) => `<div class="storage-legend-item">
            <span class="storage-dot" style="background:${c.color}"></span>
            <div class="flex-1 truncate"><div class="truncate" style="font-weight:600;color:var(--t1)">${esc(c.label)}</div><div style="font-size:10.5px;color:var(--t3)">${c.item_count} 文件</div></div>
            <b class="mono" style="font-size:11.5px;color:var(--t1)">${fmtSize(c.bytes)}</b>
          </div>`).join('')}
        </div>
      </div>

      <div class="col" style="gap:7px">
        <div class="row-between"><span style="font-size:12.5px;font-weight:700">各游戏实例体积排行 (${(r.instances || []).length})</span></div>
        <div class="col" style="gap:6px">
          ${(r.instances || []).length ? r.instances.map((it) => `<div class="inset-card row-between" style="padding:10px 12px;gap:10px">
            <div class="flex-1" style="min-width:0">
              <div class="row" style="gap:6px"><b class="truncate" style="font-size:13px">${esc(it.id)}</b><span class="badge-neutral" style="font-size:10px">${esc(it.loader)} · ${esc(it.mc_version)}</span></div>
              <div style="font-size:11px;color:var(--t3);margin-top:2px">模组 ${fmtSize(it.mods_bytes)} · 存档 ${fmtSize(it.saves_bytes)} · 日志 ${fmtSize(it.logs_bytes)}</div>
            </div>
            <div class="row" style="gap:8px;flex-shrink:0">
              <b class="mono" style="font-size:12.5px">${fmtSize(it.total_bytes)}</b>
              <button class="btn-ghost btn-sm" data-act="open-path" data-path="${esc(it.path)}">${icon('folder', 12)} 打开</button>
            </div>
          </div>`).join('') : '<div class="inset-card" style="padding:20px;text-align:center;color:var(--t3);font-size:12px">暂无本地游戏实例目录</div>'}
        </div>
      </div>
    </div>`;
  }

  if (m.type === 'mod-updates') {
    const items = m.items || [];
    const sel = new Set(m.selected || []);
    const allSel = items.length > 0 && sel.size === items.length;
    return `<div class="col" style="gap:13px;max-height:78vh;overflow-y:auto;padding-right:2px">
      <div class="row-between">
        <div class="row" style="gap:10px">
          <div class="news-icon">${icon('refresh', 17)}</div>
          <div>
            <b style="font-size:16.5px">发现 ${items.length} 个可更新模组</b>
            <div style="font-size:11.5px;color:var(--t3)">已通过 Modrinth SHA-1 扫描 ${m.checkedCount || items.length} 个 Mod · 更新前自动备份旧文件到 mods/.backup/</div>
          </div>
        </div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>
      <div class="row-between">
        <button class="btn-ghost btn-sm" data-act="mod-upd-select-all">${allSel ? '取消全选' : '全选全部'}</button>
        <span style="font-size:12px;color:var(--t3)">已勾选 ${sel.size} / ${items.length} 个</span>
      </div>
      <div class="col" style="gap:7px">
        ${items.map((it, idx) => {
          const isChk = sel.has(it.old_path);
          return `<button class="mod-upd-row ${isChk ? 'checked' : ''}" data-act="mod-upd-toggle" data-idx="${idx}">
            <span class="ios-check-box" style="margin-top:2px;${isChk ? 'background:var(--accent);border-color:var(--accent);color:#fff' : ''}">${isChk ? icon('check', 11) : ''}</span>
            <div class="flex-1" style="min-width:0">
              <div class="row" style="gap:6px;flex-wrap:wrap">
                <b style="font-size:13px;color:var(--t1)">${esc(it.display_name)}</b>
                <span class="badge-neutral mono" style="font-size:10px">${esc(it.current_version || '旧版')} → ${esc(it.new_version)}</span>
                <span style="font-size:10.5px;color:var(--t3)">${it.file_size_kb} KB</span>
              </div>
              <div class="truncate mono" style="font-size:10.5px;color:var(--t3);margin-top:2px">${esc(it.new_filename)}</div>
              ${it.changelog ? `<div style="font-size:11px;color:var(--t2);margin-top:4px;line-height:1.45;white-space:pre-wrap">${esc(it.changelog)}</div>` : ''}
            </div>
          </button>`;
        }).join('')}
      </div>
      <div class="row" style="justify-content:flex-end;gap:8px;margin-top:4px">
        <button class="btn-ghost" data-act="close-modal">稍后再说</button>
        <button class="btn-primary" data-act="apply-mod-updates" ${!sel.size || S.modUpdateApplying ? 'disabled' : ''}>${icon('download', 13)} ${S.modUpdateApplying ? '正在校验并更新...' : `更新所选 ${sel.size} 个模组`}</button>
      </div>
    </div>`;
  }

  if (m.type === 'recipes') {
    const inst = S.selectedInstance();
    const list = S.starterRecipes || [];
    const bp = S.batchProgress;
    return `<div class="col" style="gap:13px;max-height:80vh;overflow-y:auto;padding-right:2px">
      <div class="row-between">
        <div class="row" style="gap:10px">
          <div class="news-icon">${icon('sparkles', 18)}</div>
          <div>
            <b style="font-size:16.5px">一键精选配方中心</b>
            <div style="font-size:11.5px;color:var(--t3)">${inst ? `当前目标实例：${esc(inst.id)} (${esc(inst.loader)} · ${esc(inst.mc_version)}) · 4 线程并行极速装入` : '请先在下载页安装一个游戏实例'}</div>
          </div>
        </div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>

      ${bp && S.recipeBusy ? `<div class="inset-card col" style="padding:10px 13px;gap:6px;border-color:color-mix(in srgb,var(--accent) 45%,transparent)">
        <div class="row-between" style="font-size:12px">
          <span>正在 4 线程并行安装配方：<b>${esc(bp.current || '...')}</b></span>
          <span class="mono" style="color:var(--accent);font-weight:700">${bp.done} / ${bp.total} (成功 ${bp.ok})</span>
        </div>
        <div class="update-prog-track"><div class="update-prog-fill" style="width:${Math.round((bp.done / Math.max(1, bp.total)) * 100)}%"></div></div>
      </div>` : ''}

      ${list.length && !list[0].supported ? `<div class="inset-card row-between" style="padding:10px 13px;gap:10px;border-color:color-mix(in srgb,var(--warning) 45%,transparent)">
        <span style="font-size:12px;color:var(--t2)">${esc(list[0].unsupported_hint)}</span>
        <button class="btn-primary btn-sm" style="min-height:30px;padding:0 12px;border-radius:999px;flex-shrink:0" data-act="fps-open-loader">去装 Fabric</button>
      </div>` : ''}

      <div class="recipe-grid">
        ${list.map((b) => {
          const missing = (b.items || []).filter((x) => !x.installed);
          const doneAll = b.supported && missing.length === 0;
          return `<div class="recipe-card">
            <div class="row-between">
              <div class="row" style="gap:8px">
                <div class="news-icon" style="width:32px;height:32px;border-radius:9px">${icon(b.icon || 'sparkles', 16)}</div>
                <div>
                  <b style="font-size:14px">${esc(b.title)}</b>
                  <div style="font-size:10.5px;color:var(--t3)">${b.items.length - missing.length}/${b.items.length} 已就绪</div>
                </div>
              </div>
              <span class="badge-accent" style="font-size:10px">${esc(b.badge)}</span>
            </div>
            <div style="font-size:11.5px;color:var(--t2);line-height:1.45">${esc(b.subtitle)}</div>
            <div class="recipe-pill-list">
              ${b.items.map((it) => `<span class="recipe-mod-chip ${it.installed ? 'installed' : ''}" title="${esc(it.desc)}">${it.installed ? '✓ ' : ''}${esc(it.name)}${it.kind === 'shader' ? ' (光影)' : ''}</span>`).join('')}
            </div>
            <div style="margin-top:auto;padding-top:4px">
              <button class="${doneAll ? 'btn-ghost' : 'btn-primary'} btn-sm" style="width:100%;justify-content:center;min-height:32px;border-radius:999px" data-act="install-recipe-bundle" data-id="${esc(b.id)}" ${!b.supported || doneAll || S.recipeBusy ? 'disabled' : ''}>
                ${doneAll ? '已全部装齐 ✓' : S.recipeBusy ? '安装中...' : `一键安装缺失 (${missing.length} 项)`}
              </button>
            </div>
          </div>`;
        }).join('')}
      </div>
    </div>`;
  }

  if (m.type === 'share-code') {
    const inst = S.selectedInstance();
    const valid = (S.instances || []).filter((i) => !i.is_broken);
    const targetId = S.shareTargetInst || inst?.id || valid[0]?.id || '';
    const tab = S.shareTab || 'export';
    const exp = S.shareExportResult;
    const prev = S.shareImportPreview;
    const bp = S.batchProgress;

    return `<div class="col" style="gap:13px;max-height:80vh;overflow-y:auto;padding-right:2px">
      <div class="row-between">
        <div class="row" style="gap:10px">
          <div class="news-icon">${icon('share2', 17)}</div>
          <div>
            <b style="font-size:16.5px">实例 Mod 分享码（TSURU-MODS）</b>
            <div style="font-size:11.5px;color:var(--t3)">无需打包上传几百 MB 整合包，发一段文字码给好友即可 4 线程并行同步全部 Mod</div>
          </div>
        </div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>

      <div class="seg-control" data-seg="share-tab" style="width:fit-content">
        <div class="seg-thumb"></div>
        <button class="seg-btn ${tab === 'export' ? 'active' : ''}" data-act="set-share-tab" data-val="export">导出当前实例分享码</button>
        <button class="seg-btn ${tab === 'import' ? 'active' : ''}" data-act="set-share-tab" data-val="import">粘贴好友分享码同步</button>
      </div>

      ${tab === 'export' ? `
        <div class="inset-card col" style="padding:14px;gap:10px">
          <div class="row-between" style="flex-wrap:wrap;gap:8px">
            <div>
              <b style="font-size:13.5px">${inst ? `源实例：${esc(inst.id)}` : '暂无可用实例'}</b>
              <div style="font-size:11.5px;color:var(--t3)">${inst ? `${esc(inst.loader)} · ${esc(inst.mc_version)} · ${inst.mod_count} 个模组` : '请先安装实例'}</div>
            </div>
            <button class="btn-primary btn-sm" style="min-height:34px;padding:0 16px;border-radius:999px" data-act="gen-share-code" ${!inst || S.shareExportBusy ? 'disabled' : ''}>
              ${icon('share2', 13)} ${S.shareExportBusy ? '正在识别 Modrinth 指纹...' : '生成分享码'}
            </button>
          </div>
          ${exp ? `
            <div style="font-size:12px;color:var(--success);font-weight:600">✓ 已识别 ${exp.resolved_count} / ${exp.total_jars} 个 Modrinth 模组${exp.skipped_names.length ? `（跳过 ${exp.skipped_names.length} 个未收录本地 Mod）` : ''}</div>
            <textarea class="glass-input mono" rows="4" readonly style="font-size:11.5px;word-break:break-all;user-select:all">${esc(exp.code)}</textarea>
            <div class="row-between" style="flex-wrap:wrap;gap:6px">
              <span style="font-size:11px;color:var(--t3)">提示：配合实验室「P2P 联机房间」发给好友，两步秒开黑！</span>
              <button class="btn-primary btn-sm" style="min-height:32px;padding:0 14px;border-radius:999px" data-act="copy-text" data-text="${esc(exp.code)}" data-label="已复制实例 Mod 分享码">${icon('copy', 13)} 复制分享码</button>
            </div>
          ` : `<div style="font-size:12px;color:var(--t3);line-height:1.55">点击「生成分享码」将批量计算已启用模组的 SHA-1 指纹并压缩成极简 <code>TSURU-MODS-...</code> 文本码，方便直接发微信 / QQ / Discord。</div>`}
        </div>
      ` : `
        <div class="inset-card col" style="padding:14px;gap:10px">
          <div style="font-size:12px;font-weight:600;color:var(--t2)">粘贴好友发来的 <code>TSURU-MODS-...</code> 分享码</div>
          <textarea class="glass-input mono" rows="3" placeholder="TSURU-MODS-eJw..." data-bind="shareImportInput" style="font-size:11.5px">${esc(S.shareImportInput || '')}</textarea>
          ${prev ? (prev.valid ? `
            <div class="inset-card col" style="padding:11px 13px;gap:7px;border-color:color-mix(in srgb,var(--success) 42%,transparent)">
              <div class="row-between">
                <b style="font-size:13.5px;color:var(--success)">✓ 解析成功：${esc(prev.name)}</b>
                <span class="badge-accent">${esc(prev.loader)} · ${esc(prev.mc_version)} · ${prev.mod_count} 个 Mod</span>
              </div>
              <div class="recipe-pill-list" style="max-height:110px;overflow-y:auto">
                ${(prev.mods || []).map((x) => `<span class="recipe-mod-chip">${esc(x.name)}</span>`).join('') || '<span style="font-size:11.5px;color:var(--t3)">该分享码不含模组（纯配置）</span>'}
              </div>
            </div>
            <div class="row" style="gap:8px;flex-wrap:wrap;align-items:center">
              <span style="font-size:12px;font-weight:600">装入目标实例：</span>
              <div class="flex-1" style="min-width:190px">
                ${renderGlassDropdown({ id: 'share-target-dd', bindKey: 'shareTargetInst', value: targetId, variant: 'pill', width: '100%', options: valid.map((i) => ({ val: i.id, label: `${i.id} (${i.loader} ${i.mc_version})` })) })}
              </div>
              <button class="btn-primary btn-sm" style="min-height:34px;padding:0 16px;border-radius:999px" data-act="apply-share-code" ${!targetId || !prev.mods?.length || S.shareApplying ? 'disabled' : ''}>
                ${icon('download', 13)} ${S.shareApplying ? '4 线程同步中...' : `同步全部 ${prev.mod_count} 个 Mod`}
              </button>
            </div>
          ` : `<div style="font-size:12px;color:var(--danger)">✗ ${esc(prev.error || '分享码格式无效')}</div>`) : ''}
          ${bp && S.shareApplying ? `<div class="col" style="gap:5px">
            <div class="row-between" style="font-size:11.5px"><span>正在同步：${esc(bp.current || '...')}</span><span class="mono" style="color:var(--accent)">${bp.done}/${bp.total}</span></div>
            <div class="update-prog-track"><div class="update-prog-fill" style="width:${Math.round((bp.done / Math.max(1, bp.total)) * 100)}%"></div></div>
          </div>` : ''}
        </div>
      `}
    </div>`;
  }

  if (m.type === 'skin-fetch') {
    return `<div class="col" style="gap:12px">
      <div class="row-between">
        <div class="row" style="gap:9px"><div class="news-icon">${icon('skin', 16)}</div><b style="font-size:16px">按正版玩家名获取 3D 皮肤</b></div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>
      <div style="font-size:12px;color:var(--t3);line-height:1.5">输入任意 Minecraft Java 正版用户名（如 <code>Notch</code>、<code>Dream</code> 或好友 ID），将直接从 Mojang 官方服务器拉取皮肤并保存到本地皮肤库。</div>
      <input class="glass-input" placeholder="输入正版用户名（3~16 位字母/数字/下划线）" value="${esc(m.username || '')}" data-mbind="username" />
      ${m.err ? `<div style="font-size:12px;color:var(--danger)">${esc(m.err)}</div>` : ''}
      <div class="row" style="justify-content:flex-end;margin-top:4px">
        <button class="btn-ghost" data-act="close-modal">取消</button>
        <button class="btn-primary" data-act="submit-skin-fetch" ${m.busy ? 'disabled' : ''}>${icon('download', 13)} ${m.busy ? '正在拉取...' : '获取并导入'}</button>
      </div>
    </div>`;
  }

  if (m.type === 'flight-check') {
    const rep = m.report || { issues: [] };
    return `<div class="col" style="gap:13px">
      <div class="row-between">
        <div class="row" style="gap:10px">
          <div class="news-icon" style="color:var(--danger)">${icon('shield', 18)}</div>
          <div>
            <b style="font-size:16.5px">启动前健康预检拦截</b>
            <div style="font-size:11.5px;color:var(--t3)">在拉起游戏前检测到阻断性异常，一键修复可避免启动后直接崩溃</div>
          </div>
        </div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>
      <div class="col" style="gap:7px">
        ${(rep.issues || []).map((iss) => `<div class="inset-card row-between" style="padding:11px 13px;gap:10px;border-color:${iss.severity === 'critical' ? 'color-mix(in srgb,var(--danger) 42%,transparent)' : 'var(--glass-border)'}">
          <div class="flex-1" style="min-width:0">
            <div class="row" style="gap:6px"><span class="${iss.severity === 'critical' ? 'badge-danger' : 'badge-warn'}" style="font-size:10px">${iss.severity === 'critical' ? '阻断' : '提醒'}</span><b style="font-size:13px">${esc(iss.title)}</b></div>
            <div style="font-size:11.5px;color:var(--t3);margin-top:3px;line-height:1.45">${esc(iss.detail)}</div>
          </div>
          ${iss.fix_action ? `<button class="btn-primary btn-sm" style="min-height:30px;padding:0 12px;border-radius:999px;flex-shrink:0" data-act="${esc(iss.fix_action)}" data-val="${esc(iss.fix_payload || '')}">${esc(iss.fix_label || '修复')}</button>` : ''}
        </div>`).join('')}
      </div>
      <div class="row" style="justify-content:flex-end;gap:8px;margin-top:2px">
        <button class="btn-ghost" data-act="close-modal">取消启动</button>
        <button class="btn-danger" data-act="flight-force-launch">忽略风险，强制启动</button>
      </div>
    </div>`;
  }

  if (m.type === 'importer') {
    const valid = (S.instances || []).filter((i) => !i.is_broken);
    const targetId = S.impTargetInst || S.selectedInstance()?.id || valid[0]?.id || '';
    const profs = S.extProfiles || [];
    const chk = (k, lbl) => `<button class="btn-ghost btn-sm ${S[k] ? 'active' : ''}" data-act="imp-toggle-opt" data-key="${k}">${S[k] ? '✓ ' : ''}${lbl}</button>`;
    return `<div class="col" style="gap:13px;max-height:80vh;overflow-y:auto;padding-right:2px">
      <div class="row-between">
        <div class="row" style="gap:10px">
          <div class="news-icon">${icon('upload', 17)}</div>
          <div>
            <b style="font-size:16.5px">跨启动器一键迁移导入</b>
            <div style="font-size:11.5px;color:var(--t3)">自动扫描 Prism Launcher / MultiMC / Modrinth App，或手动选择 PCL2 / HMCL 实例目录安全迁入</div>
          </div>
        </div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>

      <div class="inset-card col" style="padding:12px 14px;gap:9px">
        <div class="row" style="gap:8px;flex-wrap:wrap;align-items:center">
          <span style="font-size:12px;font-weight:700">导入目标实例：</span>
          <div class="flex-1" style="min-width:190px">
            ${valid.length ? renderGlassDropdown({ id: 'imp-target-dd', bindKey: 'impTargetInst', value: targetId, variant: 'pill', width: '100%', options: valid.map((i) => ({ val: i.id, label: `${i.id} (${i.loader} ${i.mc_version})` })) }) : '<span style="font-size:12px;color:var(--t3)">请先在实例库创建一个目标实例</span>'}
          </div>
          <button class="btn-ghost btn-sm active" data-act="imp-pick-custom-dir" ${!targetId || S.extImporting ? 'disabled' : ''}>${icon('folder', 12)} 选择任意实例文件夹导入</button>
        </div>
        <div class="row" style="gap:6px;flex-wrap:wrap">
          <span style="font-size:11.5px;color:var(--t3)">迁移内容：</span>
          ${chk('impMods', '模组 (mods)')}
          ${chk('impWorlds', '存档 (防覆盖重命名)')}
          ${chk('impPacks', '资源包 & 光影')}
          ${chk('impConfigs', '配置 & options.txt')}
        </div>
      </div>

      <div class="col" style="gap:7px">
        <div class="row-between">
          <span style="font-size:12.5px;font-weight:700">自动发现的第三方启动器实例 (${profs.length})</span>
          <button class="btn-ghost btn-sm" data-act="imp-rescan" ${S.extScanning ? 'disabled' : ''}>${icon('refresh', 12)} ${S.extScanning ? '扫描中...' : '重新扫描'}</button>
        </div>
        ${profs.length ? profs.map((p) => `<div class="inset-card row-between" style="padding:10px 13px;gap:10px">
          <div class="flex-1" style="min-width:0">
            <div class="row" style="gap:6px;flex-wrap:wrap"><span class="badge-accent" style="font-size:10px">${esc(p.source)}</span><b class="truncate" style="font-size:13px">${esc(p.name)}</b><span class="badge-neutral" style="font-size:10px">${esc(p.loader)} · ${esc(p.mc_version)}</span></div>
            <div style="font-size:11px;color:var(--t3);margin-top:2px">${p.mod_count} 模组 · ${p.world_count} 存档 · ${p.size_mb.toFixed(1)} MB</div>
          </div>
          <button class="btn-primary btn-sm" style="min-height:30px;padding:0 13px;border-radius:999px;flex-shrink:0" data-act="imp-run-profile" data-path="${esc(p.game_dir)}" ${!targetId || S.extImporting ? 'disabled' : ''}>${S.extImporting ? '导入中...' : '一键导入'}</button>
        </div>`).join('') : `<div class="inset-card col" style="padding:24px;align-items:center;text-align:center;gap:6px;color:var(--t3)">
          <div style="font-size:13px;font-weight:700;color:var(--t1)">未在默认路径检测到 Prism / MultiMC / Modrinth App 实例</div>
          <div style="font-size:11.5px">如果你使用的是 PCL2、HMCL 或自定义安装目录，点上方「选择任意实例文件夹导入」选中其 <code>.minecraft</code> 或版本文件夹即可无损迁移！</div>
        </div>`}
      </div>
    </div>`;
  }

  if (m.type === 'shortcuts') {
    const rows = [
      ['Ctrl + K', '打开 Apple Spotlight 全局快捷命令面板（搜页面/实例/工具）'],
      ['Ctrl + B', '展开 / 收起右侧上下文信息栏'],
      ['Ctrl + 1 ~ 6', '极速切换 首页 / 资源 / 实例库 / 皮肤 / 实验室 / 设置'],
      ['Alt + ← / →', '历史页面后退 / 前进'],
      ['F12', '直达设置中心'],
      ['? 或 Ctrl + /', '打开 / 关闭本快捷键速查表'],
      ['← / → (图库灯箱)', '全屏灯箱模式下切换上一张 / 下一张高清图'],
      ['Esc', '依次关闭下拉菜单 / 弹窗 / 通知面板 / 账号抽屉'],
      ['窗口拖放文件', '拖入 .mrpack 整合包、.jar 模组或 64×64 皮肤 PNG 自动识别安装'],
    ];
    return `<div class="col" style="gap:12px">
      <div class="row-between">
        <div class="row" style="gap:9px"><div class="news-icon">${icon('terminal', 16)}</div><b style="font-size:16.5px">键盘快捷键与拖放手势</b></div>
        <button class="chrome-btn" data-act="close-modal">${icon('close', 14)}</button>
      </div>
      <div class="col" style="gap:6px">
        ${rows.map(([k, d]) => `<div class="inset-card row-between" style="padding:8px 12px;gap:12px">
          <span style="font-size:12.5px;color:var(--t2)">${d}</span>
          <span class="badge-neutral mono" style="flex-shrink:0;font-size:11px;font-weight:700">${k}</span>
        </div>`).join('')}
      </div>
    </div>`;
  }
  return '';
}

// ── Navigation & Core Async Actions ──────────────────────────────────────────
function toggleRightDrawer() {
  S.rightDrawerOpen = !S.rightDrawerOpen;
  syncRightDrawerFrame(true);
}

async function navigate(page, record = true, forceRender = false) {
  closeGlassDd(true);
  if (S.page === page) {
    if (forceRender) {
      renderPage(false);
      renderRightDrawer(false);
    }
    return;
  }
  const oldNav = PAGE_META[S.page]?.nav ?? 0;
  const newNav = PAGE_META[page]?.nav ?? 0;
  S.navDir = newNav >= oldNav ? 1 : -1;
  S.page = page;
  if (page !== 'home') S.homeEditMode = false;
  S.accountDropdownOpen = false;
  if (record) {
    S.navHistory = S.navHistory.slice(0, S.navCursor + 1);
    S.navHistory.push(page);
    S.navCursor = S.navHistory.length - 1;
  }
  renderAll(true);

  if (page === 'resources' && !S.modrinthHits.length && !S.modrinthLoading) searchResources();
  if (page === 'version-settings') loadVersionSettingsData();
  if (page === 'download' && !S.manifestVersions.length) loadManifest();
}

async function saveCfg() {
  applyTheme(S.cfg, S.osAccentHex);
  S.cfg = await invoke('save_config', { cfg: S.cfg });
}

async function saveInstanceProfileOnly() {
  const inst = S.selectedInstance();
  if (!inst) return;
  const p = {
    custom_icon_path: S.instProfile?.custom_icon_path || '',
    update_channel: S.instProfile?.update_channel || S.cfg.update_channel || 'release',
    custom_window: !!S.instProfile?.custom_window,
    fullscreen: !!S.instProfile?.fullscreen,
    maximize: !!S.instProfile?.maximize,
    width: Number(S.instProfile?.width) || 854,
    height: Number(S.instProfile?.height) || 480,
    window_title: S.instProfile?.window_title || '',
    custom_java: !!S.instProfile?.custom_java,
    java_path: S.instProfile?.java_path || '',
    custom_memory: !!S.instProfile?.custom_memory,
    max_ram_mb: Math.max(512, Number(S.instProfile?.max_ram_mb) || Number(S.cfg.max_ram_mb) || 4096),
    custom_jvm_args: !!(S.instProfile?.jvm_args || '').trim(),
    jvm_args: S.instProfile?.jvm_args || '',
    custom_env_vars: !!(S.instProfile?.env_vars || '').trim(),
    env_vars: S.instProfile?.env_vars || '',
    custom_hooks: !!((S.instProfile?.pre_launch_cmd || '').trim() || (S.instProfile?.post_exit_cmd || '').trim()),
    pre_launch_cmd: S.instProfile?.pre_launch_cmd || '',
    post_exit_cmd: S.instProfile?.post_exit_cmd || '',
    hook_timeout_secs: Math.max(10, Number(S.instProfile?.hook_timeout_secs) || 60),
    extra_game_args: S.instProfile?.extra_game_args || '',
    ignore_java_warning: !!S.instProfile?.ignore_java_warning,
    skip_integrity_check: !!S.instProfile?.skip_integrity_check,
    disable_mod_update_check: !!S.instProfile?.disable_mod_update_check,
  };
  S.instProfile = p;
  await invoke('save_instance_profile', { instanceId: inst.id, profile: p }).catch(() => {});
}

// Non-destructive boolean toggle: toggles .on IN-PLACE so iOS switch spring animation plays!
function toggleCfgBool(key, btnEl = null, after = null) {
  S.cfg[key] = !S.cfg[key];
  if (btnEl?.classList?.contains('ios-switch')) {
    btnEl.classList.toggle('on', !!S.cfg[key]);
  }
  applyTheme(S.cfg, S.osAccentHex);
  saveCfg().then(() => {
    if (key === 'privacy_mode') renderRightDrawer(false);
    if (key === 'home_compact' && S.page === 'home') {
      document.getElementById('home-widgets-grid')?.classList.toggle('compact', !!S.cfg.home_compact);
      const cap = document.getElementById('home-capsule-slot');
      if (cap) cap.innerHTML = renderHomeFloatCapsule(S);
    }
    if (key === 'follow_system_accent' && S.page === 'settings') {
      document.querySelectorAll('.accent-chip').forEach((ch) => {
        const act = !S.cfg.follow_system_accent && (S.cfg.accent_color || 'green').toLowerCase() === ch.dataset.val;
        ch.classList.toggle('active', act);
      });
    }
    after?.();
  });
}

// Instant zero-flash theme mode switch (glides seg-thumb in-place!)
function setThemeMode(mode) {
  S.cfg.theme_mode = mode;
  applyTheme(S.cfg, S.osAccentHex);
  const seg = document.querySelector('[data-seg="theme-mode"]');
  if (seg) {
    seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === mode));
    syncSegmentedThumbs(true, seg.parentElement);
  }
  saveCfg();
}

function applyWallpaperUrl(url) {
  const el = document.getElementById('wallpaper-img');
  if (!el) return;
  const src = url || 'assets/cirno_bg.png';
  el.style.backgroundImage = `url("${src}")`;
}

async function refreshLocal() {
  S.statusText = '正在扫描本地实例与环境...';
  renderTopbar();
  try {
    const env = await invoke('scan_local_env');
    S.instances = env.instances || [];
    S.javas = env.javas || [];
    S.skins = env.skins || [];
    S.worlds = env.worlds || [];
    S.mods = env.mods || [];
    S.cacheBytes = env.cache_bytes || 0;
    S.allGameDirs = env.all_game_dirs || [];
    if (env.selected_version) S.cfg.selected_version = env.selected_version;
    S.wallpaperDataUrl = env.wallpaper_data_url;
    applyWallpaperUrl(S.wallpaperDataUrl);
    if (S.selectedSkinIdx >= S.skins.length) S.selectedSkinIdx = 0;
    if (S.skins.length && !S.cfg.active_skin_name && S.skins[S.selectedSkinIdx]) {
      S.cfg.skin_slim = !!S.skins[S.selectedSkinIdx].default_slim;
    }
    const validCount = S.instances.filter((i) => !i.is_broken).length;
    S.statusText = `已就绪 · ${validCount} 个本地实例`;
    afterPageAnim(() => renderAll(false));
  } catch (e) {
    toast('error', '本地扫描失败', String(e));
  }
}

async function searchResources(animateResults = true, forceRefresh = false) {
  const seq = ++resSeq;
  const isFeatured = !S.resourceExpandedAll && !S.resourceQuery?.trim() && !S.resourceCat && S.resourceEnv === 'all' && !S.resourceVer && S.resourcePage === 0;
  const cacheKey = [
    S.resourceSource, S.resourceKind, S.resourceQuery || '', S.resourceCat || '',
    S.resourceEnv, S.resourceVer || '', S.resourceSort, S.resourcePage,
    S.resourcePageSize, S.cfg.prefer_mcim_mirror ? 1 : 0, isFeatured ? 1 : 0,
  ].join('|');

  if (!forceRefresh) {
    const cached = lruGet(resSearchCache, cacheKey);
    if (cached) {
      S.modrinthLoading = false;
      S.modrinthHits = cached.hits;
      S.modrinthTotalHits = cached.totalHits;
      S.modrinthSourceLabel = cached.sourceLabel;
      if (cached.newestHits) S.modrinthNewestHits = cached.newestHits;
      if (S.page === 'resources') {
        afterPageAnim(() => {
          const slot = document.getElementById('res-results-slot');
          if (slot) {
            if (animateResults) {
              playContentCrossfade(slot, renderResourcesResults(S), { offsetY: 10, fromScale: 0.988, enterMs: 210, leaveMs: 100 });
              slot.querySelectorAll('[data-stagger-host]').forEach((st) => playStagger(st));
            } else {
              slot.innerHTML = renderResourcesResults(S);
            }
          }
        });
      }
      return;
    }
  }

  S.modrinthLoading = true;
  if (S.page === 'resources') {
    const slot = document.getElementById('res-results-slot');
    if (slot) slot.innerHTML = renderResourcesResults(S);
  }
  try {
    const primaryReq = invoke('search_resources', {
      source: S.resourceSource,
      kind: S.resourceKind,
      query: S.resourceQuery,
      category: S.resourceCat,
      env: S.resourceEnv,
      gameVersion: S.resourceVer,
      sort: S.resourceSort,
      offset: S.resourcePage * S.resourcePageSize,
      limit: S.resourcePageSize,
    });
    const newestReq = isFeatured
      ? invoke('search_resources', {
          source: S.resourceSource,
          kind: S.resourceKind,
          query: '',
          category: '',
          env: 'all',
          gameVersion: '',
          sort: 'updated',
          offset: 0,
          limit: 6,
        }).catch(() => ({ hits: [] }))
      : Promise.resolve(null);

    const [res, newestRes] = await Promise.all([primaryReq, newestReq]);
    if (seq !== resSeq) return;
    S.modrinthHits = res.hits || [];
    S.modrinthTotalHits = res.total_hits || 0;
    S.modrinthSourceLabel = res.source_label || 'Modrinth';
    if (newestRes) S.modrinthNewestHits = newestRes.hits || [];
    if (S.modrinthHits.length) {
      lruSet(resSearchCache, cacheKey, {
        hits: S.modrinthHits,
        totalHits: S.modrinthTotalHits,
        sourceLabel: S.modrinthSourceLabel,
        newestHits: newestRes ? S.modrinthNewestHits : null,
      }, 48);
    }
  } catch (e) {
    if (seq !== resSeq) return;
    toast('error', '资源加载失败', String(e));
  } finally {
    if (seq !== resSeq) return;
    S.modrinthLoading = false;
    if (S.page === 'resources') {
      afterPageAnim(() => {
        const slot = document.getElementById('res-results-slot');
        if (slot) {
          if (animateResults) {
            playContentCrossfade(slot, renderResourcesResults(S), { offsetY: 12, fromScale: 0.985, enterMs: 240, leaveMs: 120 });
            slot.querySelectorAll('[data-stagger-host]').forEach((st) => playStagger(st));
          } else {
            slot.innerHTML = renderResourcesResults(S);
          }
        }
      });
    }
  }
}

async function openResourceDetail(pid, author = '') {
  const seq = ++detailSeq;
  S.detailTab = 'description';
  S.detailTranslated = null;
  S.detailVerFilter = '';
  S.detailLoaderFilter = '';
  S.detailShowAllVers = false;
  S.detailAuthor = author || '';
  const dKey = `${pid}|${S.cfg.prefer_mcim_mirror ? 1 : 0}`;
  const cached = lruGet(resDetailCache, dKey);
  if (cached) {
    S.detailLoading = false;
    S.detailProject = cached.project;
    S.detailVersions = cached.versions;
    await navigate('res-detail');
    return;
  }
  S.detailLoading = true;
  S.detailProject = null;
  S.detailVersions = [];
  await navigate('res-detail');
  try {
    const res = await invoke('get_resource_detail', { projectId: pid });
    if (seq !== detailSeq) return;
    S.detailProject = res.project;
    S.detailVersions = res.versions || [];
    if (S.detailProject) lruSet(resDetailCache, dKey, { project: S.detailProject, versions: S.detailVersions }, 24);
  } catch (e) {
    if (seq !== detailSeq) return;
    toast('error', '读取资源详情失败', String(e));
  } finally {
    if (seq !== detailSeq) return;
    S.detailLoading = false;
    afterPageAnim(() => {
      if (S.page === 'res-detail') {
        renderPage(false);
        renderRightDrawer(true);
      }
    });
  }
}

async function loadVersionSettingsData(updateSlotOnly = false) {
  const inst = S.selectedInstance();
  if (!inst) return;
  try {
    S.instProfile = await invoke('load_instance_profile', { instanceId: inst.id });
    if (S.instProfile?.custom_icon_path) {
      S.instIconDataUrl = await invoke('read_wallpaper_data_url', { path: S.instProfile.custom_icon_path }).catch(() => null);
    } else {
      S.instIconDataUrl = null;
    }
    const scan = await invoke('scan_instance_content', { instanceId: inst.id, subTab: S.vsContentSub });
    if (S.vsContentSub === 'mods') {
      S.mods = scan.mods || [];
      S.vsBisect = await invoke('bisect_status_cmd', { instanceId: inst.id }).catch(() => null);
    } else if (S.vsContentSub === 'worlds') {
      S.vsGenericContent = scan.generic || [];
      const [rw, bk] = await Promise.all([
        invoke('list_worlds_rich_cmd', { instanceId: inst.id }).catch(() => []),
        invoke('list_world_backups_cmd', { instanceId: inst.id }).catch(() => []),
      ]);
      S.vsRichWorlds = rw || [];
      S.vsWorldBackups = bk || [];
    } else if (S.vsContentSub === 'screenshots') {
      S.vsGenericContent = scan.generic || [];
      S.vsScreenshots = await invoke('list_screenshots_cmd', { instanceId: inst.id }).catch(() => []);
    } else if (S.vsContentSub === 'resourcepacks') {
      S.vsGenericContent = scan.generic || [];
      S.vsRichPacks = await invoke('list_resource_packs_rich_cmd', { instanceId: inst.id }).catch(() => []);
    } else if (S.vsContentSub === 'configs') {
      S.vsGenericContent = [];
      S.vsConfigFiles = await invoke('list_config_files_cmd', { instanceId: inst.id }).catch(() => []);
      if (S.vsActiveCfgPath && !S.vsConfigFiles.some((f) => f.path === S.vsActiveCfgPath)) {
        S.vsActiveCfgPath = '';
        S.vsActiveCfgText = '';
      }
      if (!S.vsActiveCfgPath && S.vsConfigFiles.length) {
        S.vsActiveCfgPath = S.vsConfigFiles[0].path;
        S.vsActiveCfgText = await invoke('read_config_file_cmd', { instanceId: inst.id, path: S.vsActiveCfgPath }).catch(() => '');
      }
    } else {
      S.vsGenericContent = scan.generic || [];
    }
    if (S.vsTab === 'options') {
      S.vsGameOptions = await invoke('load_game_options_cmd', { instanceId: inst.id }).catch(() => null);
    }

    // Probe counts for all 6 content tabs + configs in parallel!
    const subKeys = ['resourcepacks', 'shaderpacks', 'worlds', 'screenshots', 'logs'];
    const [scans, cfgList] = await Promise.all([
      Promise.all(subKeys.map((k) =>
        invoke('scan_instance_content', { instanceId: inst.id, subTab: k }).catch(() => ({ generic: [] }))
      )),
      S.vsContentSub === 'configs'
        ? Promise.resolve(S.vsConfigFiles)
        : invoke('list_config_files_cmd', { instanceId: inst.id }).catch(() => []),
    ]);
    const counts = { configs: (cfgList || []).length };
    subKeys.forEach((k, idx) => { counts[k] = (scans[idx]?.generic || []).length; });
    S.vsContentCounts = counts;

    afterPageAnim(() => {
      if (S.page !== 'version-settings') return;
      const slot = document.getElementById('vs-content-slot');
      if (updateSlotOnly && slot) {
        rememberSegPositions(slot);
        slot.innerHTML = renderVsTabBody(S);
        requestAnimationFrame(() => syncSegmentedThumbs(true, slot));
      } else if (slot) {
        rememberSegPositions(slot);
        slot.innerHTML = renderVsTabBody(S);
        requestAnimationFrame(() => syncSegmentedThumbs(false, slot));
      }
    });
  } catch (_) {}
}

async function loadManifest() {
  S.manifestLoading = true;
  if (S.modal?.type === 'create-wizard') updateModalBody();
  try {
    S.manifestVersions = await invoke('fetch_version_manifest');
    const latestRel = S.manifestVersions.find((v) => (v.kind || v.type) === 'release') || S.manifestVersions[0] || null;
    if (!S.wizardMc || !S.manifestVersions.some((v) => v.id === S.wizardMc.id)) S.wizardMc = latestRel;
  } catch (e) {
    toast('error', '获取版本清单失败', String(e));
  } finally {
    S.manifestLoading = false;
    if (S.modal?.type === 'create-wizard') updateModalBody();
  }
}

async function fetchWizardLoaders(mcVer, kind) {
  S.wizardLoaderKind = kind;
  S.wizardLoaderVersions = [];
  S.wizardLoaderSelected = '';

  const updateLoaderUi = () => {
    if (S.modal?.type === 'create-wizard') updateModalBody();
    if (S.page === 'loader-sel') {
      document.querySelectorAll('[data-loader-card]').forEach((card) => {
        const k = card.dataset.loaderCard;
        const active = S.wizardLoaderKind === k;
        card.style.borderColor = active ? 'var(--accent)' : '';
        card.querySelector('.acc-chevron')?.classList.toggle('open', active);
        card.querySelector(`[data-loader-acc="${k}"]`)?.classList.toggle('open', active);
        const body = card.querySelector(`[data-loader-body="${k}"]`);
        if (body && active) body.innerHTML = renderLoaderVersionChips(S, k, LOADER_NAMES[k] || k);
      });
      const badge = document.getElementById('loader-selected-badge');
      if (badge) {
        badge.textContent = S.wizardLoaderKind === 'vanilla'
          ? '纯原版 Vanilla（未附加加载器）'
          : `${S.wizardLoaderKind.toUpperCase()} ${S.wizardLoaderSelected || ''}`;
      }
    }
  };

  if (kind === 'vanilla') { updateLoaderUi(); return; }
  S.wizardLoaderLoading = true;
  updateLoaderUi();
  try {
    const list = await invoke('fetch_loader_versions', { mcVersion: mcVer, kind });
    S.wizardLoaderVersions = list || [];
    S.wizardLoaderSelected = S.wizardLoaderVersions[0]?.version || '';
  } catch (e) {
    toast('error', '获取加载器版本失败', String(e));
  } finally {
    S.wizardLoaderLoading = false;
    updateLoaderUi();
  }
}

async function launchById(id, quickPlayServer = null, quickPlayWorld = null, skipFlightCheck = false) {
  if (S.launching) return;
  if (S.runningPid) {
    toast('warn', `已有实例正在运行 (PID ${S.runningPid})`, '请先退出或点击顶栏「强杀」后再启动新实例');
    await navigate('logs');
    return;
  }
  S.launching = true;
  S.statusText = `正在预检 ${id}...`;
  renderTopbar();
  try {
    if (!skipFlightCheck) {
      try {
        const check = await invoke('pre_launch_flight_check_cmd', { instanceId: id });
        if (check && !check.can_launch_clean) {
          S.flightPending = { id, quickPlayServer, quickPlayWorld };
          S.statusText = '启动前预检拦截';
          openModal({ type: 'flight-check', width: '560px', report: check });
          return;
        }
        const warn = check?.issues?.find((x) => x.severity === 'warn');
        if (warn) toast('warn', warn.title, warn.detail);
      } catch (_) {}
    }
    S.statusText = quickPlayWorld ? `正在直进世界 ${quickPlayWorld}...` : `正在启动 ${id}...`;
    renderTopbar();
    toast('info', quickPlayWorld ? `正在直进存档「${quickPlayWorld}」` : `正在启动 ${id}`, '正在校验账户令牌、Java 版本、缺失依赖库与原生 DLL...');
    if (S.cfg.show_launch_log_on_start) await navigate('logs');
    const repairDlId = S.nextDlId++;
    S.pendingLaunchMeta[repairDlId] = { id, quickPlayServer, quickPlayWorld };
    try {
      const [pid] = await invoke('launch_instance', { versionId: id, quickPlayServer, quickPlayWorld, dlId: repairDlId });
      const rt = S.downloadTasks.find((x) => x.id === repairDlId);
      if (rt && !rt.done) {
        rt.done = true; rt.progress = 1; rt.speedLabel = ''; rt.statusLabel = '已完成';
      }
      if (!exitedPids.has(pid)) {
        S.runningPid = pid;
        S.statusText = `正在运行 (PID ${pid})`;
        toast('success', `游戏已启动 (PID ${pid})`, id);
      }
      renderTopbar();
      if (S.page === 'downloads') renderPage(false);
      if (S.page === 'logs') {
        const pidEl = document.getElementById('log-pid-badge');
        if (pidEl) pidEl.textContent = S.runningPid ? `PID ${S.runningPid}` : 'IDLE';
      }
    } catch (e) {
      const cancelled = isCancelError(e);
      const rt = S.downloadTasks.find((x) => x.id === repairDlId);
      if (rt && !rt.done) {
        rt.done = true;
        rt.cancelling = false;
        rt.speedLabel = '';
        if (cancelled) {
          rt.cancelled = true; rt.failed = false; rt.statusLabel = '已取消'; rt.detail = '已取消核心补全与本次启动';
        } else {
          rt.failed = true; rt.statusLabel = '失败'; rt.detail = String(e);
        }
      }
      S.statusText = cancelled ? '准备就绪' : '启动失败';
      S.launchLogs.push(cancelled ? '[STATUS] 用户已取消核心补全，启动中止' : `[ERROR] ${e}`);
      if (cancelled) toast('info', '已取消核心补全', '本次游戏启动已中止，可随时重试');
      else toast('error', '启动失败', String(e));
      renderTopbar();
      if (S.page === 'downloads') renderPage(false);
      if (S.page === 'logs') {
        const box = document.getElementById('live-log-box');
        if (box) { box.innerHTML = renderLaunchLogLines(S); box.scrollTop = box.scrollHeight; }
        const pidEl = document.getElementById('log-pid-badge');
        if (pidEl) pidEl.textContent = 'IDLE';
      }
    } finally {
      delete S.pendingLaunchMeta[repairDlId];
    }
  } finally {
    S.launching = false;
    if (!S.runningPid && S.statusText.startsWith('正在')) S.statusText = '准备就绪';
    renderTopbar();
  }
}

function launchSelected() {
  const inst = S.selectedInstance();
  if (!inst) return toast('warn', '尚未安装游戏实例', '请前往下载页创建实例');
  launchById(inst.id);
}

async function uploadLiveLogs() {
  toast('info', '正在上传日志到 mclo.gs...', '已自动脱敏 accessToken');
  try {
    const url = await invoke('upload_logs_mclogs', { lines: S.launchLogs });
    await navigator.clipboard.writeText(url).catch(() => {});
    toast('success', 'mclo.gs 上传成功（链接已复制）', url);
  } catch (e) {
    toast('error', '上传失败', String(e));
  }
}

async function ensureQuizBankLoaded() {
  if (S.quizBank) return;
  const res = await invoke('get_quiz_bank_cmd');
  S.quizBank = res.bank;
  S.quizProgress = res.progress;
  const firstCode = S.quizBank.codes[0];
  if (firstCode && !S.quizCodeInput) S.quizCodeInput = firstCode.template || '';
}

let examTimer = null;
async function startExam() {
  await ensureQuizBankLoaded();
  S.activeLabTool = 'quiz';
  S.quizMode = 'exam';
  S.examPaper = await invoke('generate_exam_paper_cmd');
  if (examTimer) clearInterval(examTimer);
  examTimer = setInterval(async () => {
    if (!S.examPaper || S.examPaper.submitted) { clearInterval(examTimer); return; }
    if (S.examPaper.remaining_secs > 0) {
      S.examPaper.remaining_secs -= 1;
      if (S.page === 'lab' && S.activeLabTool === 'quiz' && S.quizMode === 'exam') {
        const el = document.querySelector('.exam-layout .mono');
        if (el) {
          const m = String(Math.floor(S.examPaper.remaining_secs / 60)).padStart(2, '0');
          const s = String(S.examPaper.remaining_secs % 60).padStart(2, '0');
          el.textContent = `剩余时间 ${m}:${s}`;
        }
      }
    } else {
      clearInterval(examTimer);
      const [paper, prog] = await invoke('submit_exam_paper_cmd', { paper: S.examPaper });
      S.examPaper = paper;
      S.quizProgress = prog;
      toast('warn', '时间到，已自动交卷', `总分 ${(paper.choice_score + paper.code_score).toFixed(1)} / 100`);
      renderPage(false);
    }
  }, 1000);
  if (S.page !== 'lab') await navigate('lab');
  else renderPage(false);
}

// ── Global Delegated Click, Select, Input & Shortcut Handlers ────────────────
document.addEventListener('dblclick', (ev) => {
  if (ev.target?.closest?.('[data-tauri-drag-region]') && !ev.target?.closest?.('button, input, a, .history-pill')) {
    appWindow.toggleMaximize();
  }
});

document.addEventListener('click', async (ev) => {
  // Dismiss custom iOS 26 glass dropdown on outside click
  if (activeGlassDd && !ev.target.closest('.glass-dd') && !ev.target.closest('.glass-dd-menu')) {
    closeGlassDd();
  }

  // Overlay backdrop dismiss (with real reverse exit animation!)
  const ov = ev.target.closest('.overlay-layer');
  if (ov && !ev.target.closest('[data-stop-close]') && !ev.target.closest('[data-act]')) {
    if (ov.id === 'notif-overlay') closeNotifs();
    if (ov.id === 'palette-overlay') closePalette();
    if (ov.id === 'modal-overlay') closeModal();
    return;
  }

  const btn = ev.target.closest('[data-act]');
  if (!btn) return;
  const act = btn.dataset.act;
  const val = btn.dataset.val;
  const id = btn.dataset.id;

  if (btn.tagName === 'A') ev.preventDefault();

  switch (act) {
    case 'win-min': appWindow.minimize(); break;
    case 'win-max': appWindow.toggleMaximize(); break;
    case 'win-close': appWindow.close(); break;
    case 'nav': navigate(btn.dataset.page); break;
    case 'nav-back': if (S.navCursor > 0) { S.navCursor--; navigate(S.navHistory[S.navCursor], false); } break;
    case 'nav-fwd': if (S.navCursor + 1 < S.navHistory.length) { S.navCursor++; navigate(S.navHistory[S.navCursor], false); } break;
    case 'dismiss-toast': dismissToastNode(btn.closest('.toast-item')); break;
    case 'copy-text':
      await navigator.clipboard.writeText(btn.dataset.text || '').catch(() => {});
      toast('success', '已复制到剪贴板', btn.dataset.label || '');
      break;
    case 'open-url': invoke('open_external', { target: btn.dataset.url }); break;
    case 'open-path': invoke('open_external', { target: btn.dataset.path }); break;
    case 'open-logs-dir': invoke('open_logs_dir'); break;
    case 'open-active-folder': {
      const inst = S.selectedInstance();
      invoke('open_external', { target: inst ? inst.version_dir : S.cfg.game_path });
      break;
    }
    case 'open-inst-folder': {
      const inst = S.instances.find((i) => i.id === id);
      invoke('open_external', { target: inst ? inst.version_dir : S.cfg.game_path });
      break;
    }
    case 'toggle-notifs': S.notifOpen ? closeNotifs() : openNotifs(); break;
    case 'toggle-palette': S.paletteOpen ? closePalette() : openPalette(); break;
    case 'palette-run': {
      const item = buildPaletteItems()[Number(btn.dataset.idx)];
      closePalette();
      if (item) item.run();
      break;
    }
    case 'close-modal': closeModal(); break;

    // ── Home Minimal <-> Grid Overlapped Crossfade & Animated Widget Edit ──
    case 'set-home-minimal': {
      const nextMin = val === '1';
      if (S.cfg.home_minimal === nextMin) break;
      S.cfg.home_minimal = nextMin;
      if (nextMin) S.homeEditMode = false;
      saveCfg();
      const cap = document.getElementById('home-capsule-slot');
      const slot = document.getElementById('home-content-slot');
      if (cap && slot) {
        rememberSegPositions(cap);
        cap.innerHTML = renderHomeFloatCapsule(S);
        requestAnimationFrame(() => syncSegmentedThumbs(true, cap));
        playContentCrossfade(slot, renderHomeInner(S), { offsetY: nextMin ? -16 : 16, fromScale: 0.95, enterMs: 250, leaveMs: 150, easing: EASE_OVERSHOOT });
        if (!nextMin) {
          const grid = document.getElementById('home-widgets-grid');
          if (grid) playStagger(grid);
        }
        renderRightDrawer(false);
      } else {
        renderPage(true); renderRightDrawer(false);
      }
      break;
    }
    case 'toggle-home-edit': {
      S.homeEditMode = !S.homeEditMode;
      if (S.homeEditMode) S.rightDrawerOpen = true;
      const cap = document.getElementById('home-capsule-slot');
      const slot = document.getElementById('home-content-slot');
      if (cap && slot) {
        cap.innerHTML = renderHomeFloatCapsule(S);
        requestAnimationFrame(() => syncSegmentedThumbs(false, cap));
        playContentCrossfade(slot, renderHomeInner(S), { offsetY: 8, fromScale: 0.985, enterMs: 210, leaveMs: 120, easing: EASE_OUT });
      } else {
        renderPage(false);
      }
      renderRightDrawer(true);
      break;
    }
    case 'toggle-home-compact': toggleCfgBool('home_compact', btn); break;
    case 'toggle-widget': {
      const i = Number(btn.dataset.idx);
      const wasVisible = !!S.cfg.home_widgets[i]?.visible;
      S.homeUndoStack.push(JSON.parse(JSON.stringify(S.cfg.home_widgets)));
      const applyToggle = () => {
        S.cfg.home_widgets[i].visible = !wasVisible;
        saveCfg();
        const slot = document.getElementById('home-content-slot');
        if (slot) {
          slot.innerHTML = renderHomeInner(S);
          if (!wasVisible) {
            const added = slot.querySelector(`[data-widget-idx="${i}"]`);
            if (added) {
              added.animate(
                [{ opacity: 0, transform: 'scale(0.92)' }, { opacity: 1, transform: 'scale(1)' }],
                { duration: 260, easing: EASE_OVERSHOOT }
              );
            }
          }
        }
        const cap = document.getElementById('home-capsule-slot');
        if (cap) cap.innerHTML = renderHomeFloatCapsule(S);
        renderRightDrawer(false);
      };
      if (wasVisible) {
        const cardEl = document.querySelector(`#home-widgets-grid [data-widget-idx="${i}"]`);
        if (cardEl) animateRemoveCard(cardEl, applyToggle);
        else applyToggle();
      } else {
        applyToggle();
      }
      break;
    }
    case 'span-widget': {
      const i = Number(btn.dataset.idx);
      S.homeUndoStack.push(JSON.parse(JSON.stringify(S.cfg.home_widgets)));
      S.cfg.home_widgets[i].span = S.cfg.home_widgets[i].span >= 2 ? 1 : 2;
      saveCfg();
      const slot = document.getElementById('home-content-slot');
      if (slot) slot.innerHTML = renderHomeInner(S);
      const cap = document.getElementById('home-capsule-slot');
      if (cap) cap.innerHTML = renderHomeFloatCapsule(S);
      renderRightDrawer(false);
      break;
    }
    case 'move-widget': {
      const i = Number(btn.dataset.idx), d = Number(btn.dataset.dir);
      // Skip hidden widgets so ↑/↓ always swaps with the adjacent VISIBLE card!
      let j = i + d;
      while (j >= 0 && j < S.cfg.home_widgets.length && !S.cfg.home_widgets[j]?.visible) j += d;
      if (j >= 0 && j < S.cfg.home_widgets.length) {
        S.homeUndoStack.push(JSON.parse(JSON.stringify(S.cfg.home_widgets)));
        [S.cfg.home_widgets[i], S.cfg.home_widgets[j]] = [S.cfg.home_widgets[j], S.cfg.home_widgets[i]];
        saveCfg();
        const slot = document.getElementById('home-content-slot');
        if (slot) slot.innerHTML = renderHomeInner(S);
        const cap = document.getElementById('home-capsule-slot');
        if (cap) cap.innerHTML = renderHomeFloatCapsule(S);
        renderRightDrawer(false);
      }
      break;
    }
    case 'undo-home-widgets':
      if (S.homeUndoStack.length) {
        S.cfg.home_widgets = S.homeUndoStack.pop();
        saveCfg();
        const slot = document.getElementById('home-content-slot');
        if (slot) slot.innerHTML = renderHomeInner(S);
        const cap = document.getElementById('home-capsule-slot');
        if (cap) cap.innerHTML = renderHomeFloatCapsule(S);
        renderRightDrawer(false);
      }
      break;
    case 'reset-home-widgets':
      S.cfg.home_widgets.forEach((w) => {
        w.visible = ['pinned', 'launch', 'account', 'stats', 'worlds', 'news'].includes(w.key);
        w.span = (w.key === 'pinned' || w.key === 'launch') ? 2 : 1;
      });
      S.cfg.home_compact = false;
      S.homeUndoStack = [];
      saveCfg();
      const homeSlot = document.getElementById('home-content-slot');
      if (homeSlot) playContentCrossfade(homeSlot, renderHomeInner(S), { offsetY: 12, fromScale: 0.97 });
      const capSlot = document.getElementById('home-capsule-slot');
      if (capSlot) capSlot.innerHTML = renderHomeFloatCapsule(S);
      renderRightDrawer(false);
      break;

    // ── Accounts & Login (In-place 200ms SidebarEase accordion!) ───────────
    case 'toggle-acc-drop': {
      S.accountDropdownOpen = !S.accountDropdownOpen;
      const wrap = document.querySelector('#right-drawer-inner .acc-dropdown-wrap');
      const chev = document.querySelector('#right-drawer-inner .acc-chevron');
      if (wrap && chev) {
        wrap.classList.toggle('open', S.accountDropdownOpen);
        chev.classList.toggle('open', S.accountDropdownOpen);
      } else {
        renderRightDrawer(false);
      }
      break;
    }
    case 'switch-account':
      S.cfg = await invoke('switch_account', { key: btn.dataset.key });
      S.accountDropdownOpen = false;
      toast('success', '已切换账号', S.cfg.username);
      await refreshLocal();
      break;
    case 'delete-account': {
      ev.stopPropagation();
      S.cfg = await invoke('delete_account', { key: btn.dataset.key });
      toast('info', '已移除账号');
      renderRightDrawer(false);
      if (S.page === 'home' || S.page === 'settings') renderPage(false);
      await refreshLocal();
      break;
    }
    case 'open-login':
      S.accountDropdownOpen = false;
      document.querySelector('#right-drawer-inner .acc-dropdown-wrap')?.classList.remove('open');
      document.querySelector('#right-drawer-inner .acc-chevron')?.classList.remove('open');
      openModal({ type: 'login', kind: btn.dataset.kind, in1: '', in2: '', in3: '', busy: false, err: '', yggStatus: '' });
      break;
    case 'open-ms-browser':
      await invoke('open_microsoft_auth_browser');
      toast('info', '已打开微软登录页', '请复制跳转后的回调 URL 粘贴回来');
      break;
    case 'test-ygg':
      if (S.modal) {
        S.modal.yggStatus = '正在测试连接...'; updateModalBody();
        try { S.modal.yggStatus = await invoke('test_yggdrasil_server', { url: S.modal.in1 }); }
        catch (e) { S.modal.yggStatus = '失败：' + e; }
        updateModalBody();
      }
      break;
    case 'submit-login':
      if (S.modal) {
        S.modal.busy = true; S.modal.err = ''; updateModalBody();
        try {
          if (S.modal.kind === 'microsoft') S.cfg = await invoke('login_microsoft', { rawCodeOrUrl: S.modal.in1 });
          else if (S.modal.kind === 'yggdrasil') S.cfg = await invoke('login_yggdrasil', { server: S.modal.in1, username: S.modal.in2, password: S.modal.in3 });
          else S.cfg = await invoke('create_offline_account', { username: S.modal.in1 });
          closeModal();
          toast('success', `登录成功：${S.cfg.username}`, S.cfg.account_type_label);
          await refreshLocal();
        } catch (e) {
          S.modal.busy = false; S.modal.err = String(e); updateModalBody();
        }
      }
      break;
    case 'export-accounts':
      try { const n = await invoke('export_accounts_dialog'); if (n) toast('success', `已导出 ${n} 个账号`, 'DPAPI 加密备份'); }
      catch (e) { toast('error', '导出失败', String(e)); }
      break;
    case 'import-accounts':
      try { const [cfg, n] = await invoke('import_accounts_dialog'); if (n) { S.cfg = cfg; toast('success', `已合入 ${n} 个账号`); await refreshLocal(); } }
      catch (e) { toast('error', '导入失败', String(e)); }
      break;

    // ── Launch, Ping & Versions ────────────────────────────────────────────
    case 'launch-selected': launchSelected(); break;
    case 'launch-id': launchById(id); break;
    case 'launch-world': {
      const inst = S.selectedInstance();
      if (!inst) return toast('warn', '请先选择或安装一个游戏实例');
      launchById(inst.id, null, val || null);
      break;
    }
    case 'launch-server':
      if (!S.cfg.server_address?.trim()) toast('warn', '请输入服务器地址');
      else { const inst = S.selectedInstance(); if (inst) launchById(inst.id, S.cfg.server_address.trim()); }
      break;
    case 'ping-server':
      S.pingingServer = true; renderRightDrawer(false);
      S.serverStatus = await invoke('ping_server', { address: S.cfg.server_address || '' });
      S.pingingServer = false; renderRightDrawer(false);
      if (S.page === 'home' && !S.cfg.home_minimal) {
        const slot = document.getElementById('home-content-slot');
        if (slot) slot.innerHTML = renderHomeInner(S);
      }
      break;
    case 'toggle-fav-server': {
      const addr = (S.cfg.server_address || '').trim();
      if (!addr) return toast('warn', '请先输入服务器地址');
      const favs = S.cfg.favorite_servers || [];
      const idx = favs.findIndex((s) => s.address.toLowerCase() === addr.toLowerCase());
      if (idx >= 0) {
        favs.splice(idx, 1);
        toast('info', '已取消收藏服务器', addr);
      } else {
        favs.unshift({ name: S.serverStatus?.online && S.serverStatus.version_name ? addr.split(':')[0] : addr, address: addr });
        toast('success', '已收藏服务器', addr);
      }
      S.cfg.favorite_servers = favs;
      await saveCfg();
      renderRightDrawer(false);
      break;
    }
    case 'pick-fav-server': {
      S.cfg.server_address = val;
      await saveCfg();
      S.pingingServer = true; renderRightDrawer(false);
      S.serverStatus = await invoke('ping_server', { address: val });
      S.pingingServer = false; renderRightDrawer(false);
      break;
    }
    case 'open-servers-modal': openServersModal(); break;
    case 'srv-add-fav': {
      const addr = (S.modal?.newSrvAddr || '').trim();
      const name = (S.modal?.newSrvName || '').trim() || addr;
      if (!addr) return toast('warn', '请输入服务器地址');
      const favs = S.cfg.favorite_servers || [];
      if (!favs.some((s) => s.address.toLowerCase() === addr.toLowerCase())) {
        favs.unshift({ name, address: addr });
        S.cfg.favorite_servers = favs;
        await saveCfg();
      }
      if (S.modal) { S.modal.newSrvName = ''; S.modal.newSrvAddr = ''; updateModalBody(); }
      renderRightDrawer(false);
      pingAllFavoriteServers();
      break;
    }
    case 'srv-rm-fav': {
      const idx = Number(btn.dataset.idx);
      const favs = S.cfg.favorite_servers || [];
      if (idx >= 0 && idx < favs.length) {
        favs.splice(idx, 1);
        S.cfg.favorite_servers = favs;
        await saveCfg();
        updateModalBody();
        renderRightDrawer(false);
      }
      break;
    }
    case 'srv-ping-all': pingAllFavoriteServers(); break;
    case 'srv-import-dat': {
      const inst = S.selectedInstance();
      try {
        const list = await invoke('import_servers_dat_cmd', { instanceId: inst ? inst.id : '' });
        if (!list.length) return toast('info', 'servers.dat 里暂无服务器记录');
        const favs = S.cfg.favorite_servers || [];
        let added = 0;
        for (const srv of list) {
          if (!favs.some((x) => x.address.toLowerCase() === srv.address.toLowerCase())) {
            favs.push(srv);
            added++;
          }
        }
        S.cfg.favorite_servers = favs;
        await saveCfg();
        toast('success', `已从 servers.dat 导入 ${added} 个新服务器`, `当前共 ${favs.length} 个收藏`);
        updateModalBody();
        renderRightDrawer(false);
        pingAllFavoriteServers();
      } catch (e) { toast('warn', '读取 servers.dat 失败', String(e)); }
      break;
    }
    case 'srv-launch-one': {
      const addr = val;
      closeModal();
      S.cfg.server_address = addr;
      await saveCfg();
      const inst = S.selectedInstance();
      if (inst) launchById(inst.id, addr);
      else toast('warn', '请先选择或安装一个游戏实例');
      break;
    }
    case 'refresh-local': await refreshLocal(); break;
    case 'select-inst-back':
      S.cfg.selected_version = id; await saveCfg(); toast('success', '已切换启动版本', id); await navigate('home'); await refreshLocal(); break;
    case 'open-inst-settings':
      S.cfg.selected_version = id; await saveCfg(); await navigate('version-settings'); break;
    case 'vs-sel-filter': {
      S.vsSelectorFilter = val;
      const seg = document.querySelector('[data-seg="vs-filter"]');
      if (seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, seg.parentElement);
      }
      const listSlot = document.getElementById('vs-selector-list-slot');
      if (listSlot) playContentCrossfade(listSlot, renderVersionSelectorList(S), { offsetY: 10, fromScale: 0.985, enterMs: 220, leaveMs: 120 });
      break;
    }
    case 'switch-game-dir': S.cfg.game_path = btn.dataset.path; await saveCfg(); await refreshLocal(); break;
    case 'add-game-dir': {
      const p = await invoke('pick_folder_dialog', { description: '选择自定义 Minecraft 目录 (.minecraft)' });
      if (p) {
        if (!S.cfg.custom_game_dirs.includes(p)) S.cfg.custom_game_dirs.push(p);
        S.cfg.game_path = p; await saveCfg(); await refreshLocal();
      }
      break;
    }

    // ── Custom iOS 26 Liquid Glass Dropdown Actions ────────────────────────
    case 'open-glass-dd':
      ev.stopPropagation();
      openGlassDd(btn.closest('.glass-dd'));
      break;
    case 'pick-glass-dd': {
      ev.stopPropagation();
      const dd = activeGlassDd?.ddEl;
      const key = dd?.dataset.ddKey;
      const lbl = btn.dataset.label || btn.textContent.trim();
      if (dd) {
        dd.dataset.ddVal = val;
        const lblEl = dd.querySelector('[data-dd-label]');
        if (lblEl) lblEl.textContent = lbl;
      }
      closeGlassDd();
      if (key === 'resourceSource') {
        S.resourceSource = val; S.resourcePage = 0; updateResSourceSub(); searchResources(true);
      } else if (key === 'resourceSort') {
        S.resourceSort = val; S.resourcePage = 0;
        if (val !== 'downloads') S.resourceExpandedAll = true;
        searchResources(true);
      } else if (key === 'resourcePageSize') {
        S.resourcePageSize = Number(val); S.resourcePage = 0; S.resourceExpandedAll = true; searchResources(true);
      } else if (key === 'labCategory') {
        S.labCategory = val;
        const gs = document.getElementById('lab-grid-slot');
        if (gs) playContentCrossfade(gs, renderLabGridCards(S), { offsetY: 10, fromScale: 0.985, enterMs: 220, leaveMs: 120 });
      } else if (key === 'labFavOnly') {
        S.labFavOnly = val === '1';
        const gs = document.getElementById('lab-grid-slot');
        if (gs) playContentCrossfade(gs, renderLabGridCards(S), { offsetY: 10, fromScale: 0.985, enterMs: 220, leaveMs: 120 });
      } else if (key === 'wizMc') {
        const found = S.manifestVersions.find((v) => v.id === val);
        if (found) {
          S.wizardMc = found;
          const prevEl = document.getElementById('wiz-path-preview');
          if (prevEl) {
            const baseDir = S.cfg.game_path || '.minecraft';
            const tp = S.wizardDirMode === 1
              ? `${baseDir}\\versions\\${S.wizardCustomName?.trim() || found.id}`
              : baseDir;
            prevEl.textContent = `安装路径：${tp}`;
            prevEl.title = tp;
          }
          if (S.wizardLoaderKind !== 'vanilla') fetchWizardLoaders(found.id, S.wizardLoaderKind);
        }
      } else if (key === 'detailLoaderFilter') {
        S.detailLoaderFilter = val;
        const slot = document.getElementById('detail-tab-slot');
        if (slot) slot.innerHTML = renderResourceDetailTabBody(S);
      } else if (key === 'wizLoaderVer') {
        S.wizardLoaderSelected = val;
      } else if (key === 'diffLeftId') {
        S.diffLeftId = val;
      } else if (key === 'diffRightId') {
        S.diffRightId = val;
      } else if (key === 'shareTargetInst') {
        S.shareTargetInst = val;
      } else if (key === 'impTargetInst') {
        S.impTargetInst = val;
      }
      break;
    }

    // ── Resources & Detail (In-Place Sidebar Collapse + 2-Axis Diagonal Chip Glide!) ───
    case 'toggle-res-sidebar': {
      S.resourceSidebarCollapsed = !S.resourceSidebarCollapsed;
      const sb = document.getElementById('res-sidebar');
      const tbtn = document.getElementById('res-sidebar-toggle-btn');
      if (sb) {
        sb.classList.toggle('collapsed', S.resourceSidebarCollapsed);
        if (tbtn) tbtn.innerHTML = icon(S.resourceSidebarCollapsed ? 'chevronRight' : 'chevronLeft', 13);
        setTimeout(() => syncSegmentedThumbs(true, sb), 215);
      } else {
        renderPage(false);
      }
      break;
    }
    case 'res-kind': {
      if (S.resourceKind === val) break;
      S.resourceKind = val;
      S.resourcePage = 0;
      S.resourceExpandedAll = false;
      // Slide BOTH vertical sidebar indicator & horizontal category pill IN-PLACE!
      document.querySelectorAll('[data-seg="res-side"] .res-nav-btn, [data-seg="res-kind"] .seg-btn').forEach((b) => {
        b.classList.toggle('active', b.dataset.val === val);
      });
      syncSegmentedThumbs(true, document.getElementById('page-host'));
      const heading = document.getElementById('res-kind-heading');
      const info = RES_KIND_INFO[val] || RES_KIND_INFO.mod;
      if (heading) {
        heading.innerHTML = `<span style="display:flex;color:var(--t1)">${icon(info.ic, 20)}</span><span>${info.title}</span>`;
        pulseIn(heading, 180);
      }
      searchResources(true);
      break;
    }
    case 'res-expand-all':
      S.resourceExpandedAll = true;
      S.resourcePage = 0;
      searchResources(true);
      break;
    case 'res-back-featured': {
      const hadCatSearch = !!S.resourceCatSearch;
      S.resourceExpandedAll = false;
      S.resourceQuery = ''; S.resourceCat = ''; S.resourceCatSearch = '';
      S.resourceEnv = 'all'; S.resourceVer = ''; S.resourceSort = 'downloads'; S.resourcePage = 0;
      const qInp = document.querySelector('[data-bind="resourceQuery"]');
      if (qInp) qInp.value = '';
      const cqInp = document.querySelector('[data-bind="resourceCatSearch"]');
      if (cqInp) cqInp.value = '';
      setGlassDdDisplay('res-sort-dd', 'downloads', '下载量');
      if (hadCatSearch) {
        renderRightDrawer(false);
      } else {
        const rd = document.getElementById('right-drawer-inner');
        rd?.querySelectorAll('#res-cat-group .filter-chip, #res-ver-group .filter-chip').forEach((b) => b.classList.remove('active'));
        rd?.querySelectorAll('#res-env-group .filter-chip').forEach((b) => b.classList.toggle('active', b.dataset.val === 'all'));
        if (rd) syncSegmentedThumbs(true, rd);
      }
      searchResources(true);
      break;
    }
    case 'res-page-prev': if (S.resourcePage > 0) { S.resourcePage--; searchResources(true); } break;
    case 'res-page-next': S.resourcePage++; searchResources(true); break;
    case 'toggle-res-grid': {
      S.resourceGridView = !S.resourceGridView;
      const vbtn = document.getElementById('res-view-toggle-btn');
      if (vbtn) vbtn.innerHTML = `${icon(S.resourceGridView ? 'grid' : 'list', 14)} <span>${S.resourceGridView ? '网格' : '列表'}</span>`;
      const slot = document.getElementById('res-results-slot');
      if (slot) {
        playContentCrossfade(slot, renderResourcesResults(S), { offsetY: 10, fromScale: 0.985, enterMs: 220, leaveMs: 120 });
        slot.querySelectorAll('[data-stagger-host]').forEach((st) => playStagger(st));
      }
      break;
    }
    case 'toggle-res-cat-collapse': {
      S.resourceCatCollapsed = !S.resourceCatCollapsed;
      const acc = document.getElementById('res-cat-acc');
      const chev = document.getElementById('res-cat-chev');
      if (acc && chev) {
        acc.classList.toggle('open', !S.resourceCatCollapsed);
        chev.classList.toggle('open', !S.resourceCatCollapsed);
        if (!S.resourceCatCollapsed) setTimeout(() => syncSegmentedThumbs(false, acc), 210);
      } else {
        renderRightDrawer(false);
      }
      break;
    }
    case 'res-cat': {
      S.resourceCat = S.resourceCat === val ? '' : val;
      S.resourcePage = 0;
      const grp = document.getElementById('res-cat-group');
      if (grp) {
        grp.querySelectorAll('.filter-chip').forEach((b) => b.classList.toggle('active', b.dataset.val === S.resourceCat));
        syncSegmentedThumbs(true, grp.parentElement);
      }
      searchResources(true);
      break;
    }
    case 'res-env': {
      if (S.resourceEnv === val) break;
      S.resourceEnv = val;
      S.resourcePage = 0;
      const grp = document.getElementById('res-env-group');
      if (grp) {
        grp.querySelectorAll('.filter-chip').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, grp.parentElement);
      }
      searchResources(true);
      break;
    }
    case 'res-ver': {
      S.resourceVer = S.resourceVer === val ? '' : val;
      S.resourcePage = 0;
      const grp = document.getElementById('res-ver-group');
      if (grp) {
        grp.querySelectorAll('.filter-chip').forEach((b) => b.classList.toggle('active', b.dataset.val === S.resourceVer));
        syncSegmentedThumbs(true, grp.parentElement);
      }
      searchResources(true);
      break;
    }
    case 'clear-res-filters': {
      const hadCatSearch = !!S.resourceCatSearch;
      S.resourceQuery = ''; S.resourceCat = ''; S.resourceCatSearch = '';
      S.resourceEnv = 'all'; S.resourceVer = ''; S.resourceSort = 'downloads';
      S.resourcePage = 0; S.resourceExpandedAll = false;
      const qInp = document.querySelector('[data-bind="resourceQuery"]');
      if (qInp) qInp.value = '';
      const cqInp = document.querySelector('[data-bind="resourceCatSearch"]');
      if (cqInp) cqInp.value = '';
      setGlassDdDisplay('res-sort-dd', 'downloads', '下载量');
      if (hadCatSearch) {
        renderRightDrawer(false);
      } else {
        const rd = document.getElementById('right-drawer-inner');
        rd?.querySelectorAll('#res-cat-group .filter-chip, #res-ver-group .filter-chip').forEach((b) => b.classList.remove('active'));
        rd?.querySelectorAll('#res-env-group .filter-chip').forEach((b) => b.classList.toggle('active', b.dataset.val === 'all'));
        if (rd) syncSegmentedThumbs(true, rd);
      }
      searchResources(true);
      break;
    }
    case 'search-resources':
      S.resourcePage = 0;
      if (S.resourceQuery?.trim()) S.resourceExpandedAll = true;
      searchResources(true, btn.dataset.force === '1');
      break;
    case 'open-res-detail': openResourceDetail(id, btn.dataset.author || ''); break;
    case 'cart-toggle': {
      ev.stopPropagation();
      const pid = id;
      const idx = S.resCart.findIndex((x) => x.project_id === pid);
      if (idx >= 0) {
        S.resCart.splice(idx, 1);
      } else {
        S.resCart.push({ project_id: pid, title: btn.dataset.title || pid, kind: btn.dataset.kind || S.resourceKind || 'mod' });
      }
      const slot = document.getElementById('res-results-slot');
      if (slot) slot.innerHTML = renderResourcesResults(S);
      break;
    }
    case 'cart-clear': {
      S.resCart = [];
      const slot = document.getElementById('res-results-slot');
      if (slot) slot.innerHTML = renderResourcesResults(S);
      break;
    }
    case 'cart-install-all': {
      const inst = S.selectedInstance();
      if (!inst) return toast('warn', '请先选择或安装一个游戏实例');
      if (!S.resCart.length || S.cartInstalling) break;
      S.cartInstalling = true;
      const slot0 = document.getElementById('res-results-slot');
      if (slot0) slot0.innerHTML = renderResourcesResults(S);
      toast('info', `正在批量安装 ${S.resCart.length} 个资源`, `目标实例：${inst.id} (${inst.loader} ${inst.mc_version})`);
      let okTotal = 0;
      const reqTotal = S.resCart.length;
      try {
        const grouped = {};
        for (const it of S.resCart) {
          const k = it.kind || 'mod';
          (grouped[k] = grouped[k] || []).push(it.project_id);
        }
        for (const [k, pids] of Object.entries(grouped)) {
          const [ok] = await invoke('install_opt_mods_batch_cmd', { instanceId: inst.id, projectIds: pids, kind: k });
          okTotal += ok;
        }
        S.resCart = [];
        toast(okTotal === reqTotal ? 'success' : 'warn', `批量安装完成：成功 ${okTotal} / ${reqTotal}`, `已写入实例 ${inst.id}`);
        await refreshLocal();
      } catch (e) {
        toast('error', '批量安装失败', String(e));
      } finally {
        S.cartInstalling = false;
        const slot = document.getElementById('res-results-slot');
        if (slot) slot.innerHTML = renderResourcesResults(S);
      }
      break;
    }
    case 'open-gallery-lightbox': {
      const gal = S.detailProject?.gallery || [];
      if (!gal.length) break;
      openModal({ type: 'gallery-lightbox', width: '820px', items: gal, idx: Number(btn.dataset.idx) || 0 });
      break;
    }
    case 'gal-prev':
      if (S.modal?.type === 'gallery-lightbox' && S.modal.items?.length) {
        S.modal.idx = (S.modal.idx - 1 + S.modal.items.length) % S.modal.items.length;
        updateModalBody();
      }
      break;
    case 'gal-next':
      if (S.modal?.type === 'gallery-lightbox' && S.modal.items?.length) {
        S.modal.idx = (S.modal.idx + 1) % S.modal.items.length;
        updateModalBody();
      }
      break;
    case 'kill-live-proc':
      try {
        await invoke('kill_live_process_cmd');
        S.runningPid = null;
        S.livePerf = null;
        S.statusText = '已强制终止游戏进程';
        toast('warn', '已强制结束卡死的游戏进程');
        renderTopbar();
      } catch (e) { toast('error', '终止进程失败', String(e)); }
      break;
    case 'open-telemetry': openTelemetryModal(); break;
    case 'open-fps-doctor': openFpsDoctorModal(); break;
    case 'fps-fix-ram': {
      const rep = S.fpsDoctorReport;
      const inst = S.selectedInstance();
      if (!rep || !inst) break;
      const rec = rep.hardware?.recommended_ram_mb || 4096;
      S.cfg.max_ram_mb = rec;
      S.cfg.auto_memory = false;
      await saveCfg();
      S.instProfile = await invoke('load_instance_profile', { instanceId: inst.id }).catch(() => ({}));
      S.instProfile.custom_memory = true;
      S.instProfile.max_ram_mb = rec;
      await saveInstanceProfileOnly();
      toast('success', `已将内存调整为 ${rec} MB`, '正在重新体检...');
      await refreshFpsDoctor();
      break;
    }
    case 'fps-fix-zgc': {
      S.cfg.use_generational_zgc = true;
      await saveCfg();
      toast('success', '已开启 Java 21+ 分代 ZGC 低延迟回收', '正在重新体检...');
      await refreshFpsDoctor();
      break;
    }
    case 'fps-fix-options': {
      const inst = S.selectedInstance();
      if (!inst) break;
      try {
        const cur = await invoke('load_game_options_cmd', { instanceId: inst.id });
        cur.render_distance = Math.min(cur.render_distance || 12, 12);
        cur.simulation_distance = Math.min(cur.simulation_distance || 8, 8);
        cur.enable_vsync = false;
        if ((cur.max_fps || 0) < 120) cur.max_fps = 140;
        await invoke('save_game_options_cmd', { instanceId: inst.id, options: cur, writeSodium: cur.has_sodium });
        toast('success', '已一键优化 options.txt 视频设置', '正在重新体检...');
        await refreshFpsDoctor();
      } catch (e) { toast('error', '优化失败', String(e)); }
      break;
    }
    case 'fps-open-loader': {
      const inst = S.selectedInstance();
      closeModal();
      if (inst) {
        S.loaderTargetInstance = inst.id;
        const mc = inst.mc_version || inst.id;
        S.wizardMc = S.manifestVersions.find((v) => v.id === mc) || { id: mc, kind: 'release', url: `https://bmclapi2.bangbang93.com/version/${mc}/json`, release_time: '', sha1: '' };
        await navigate('loader-sel');
        fetchWizardLoaders(mc, 'fabric');
      }
      break;
    }
    case 'fps-install-all-mods': {
      const rep = S.fpsDoctorReport;
      if (!rep || !(rep.missing_opt_mod_ids || []).length || S.fpsInstallingMods) break;
      S.fpsInstallingMods = true;
      updateModalBody();
      toast('info', `正在一键安装 ${rep.missing_opt_mod_ids.length} 个黄金优化 Mod...`, rep.instance_id);
      try {
        const [ok, total] = await invoke('install_opt_mods_batch_cmd', {
          instanceId: rep.instance_id,
          projectIds: rep.missing_opt_mod_ids,
          kind: 'mod',
        });
        toast(ok > 0 ? 'success' : 'warn', `优化全家桶安装完成：${ok} / ${total}`, '已自动匹配当前加载器与 MC 版本');
        await refreshLocal();
        await refreshFpsDoctor();
      } catch (e) {
        toast('error', '批量安装优化 Mod 失败', String(e));
      } finally {
        S.fpsInstallingMods = false;
        if (S.modal?.type === 'fps-doctor') updateModalBody();
      }
      break;
    }
    case 'next-challenge':
      S.challengeOffset = ((S.challengeOffset || 0) + 1) % 10;
      S.challengeDone = false;
      renderRightDrawer(false);
      break;
    case 'toggle-challenge-done':
      S.challengeDone = !S.challengeDone;
      if (S.challengeDone) toast('success', '每日小挑战已打卡！', '明天继续解锁新挑战');
      renderRightDrawer(false);
      break;
    case 'detail-tab': {
      if (S.detailTab === val) break;
      S.detailTab = val;
      const seg = document.querySelector('[data-seg="detail-tab"]');
      if (seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, seg.parentElement);
      }
      const slot = document.getElementById('detail-tab-slot');
      if (slot) {
        playContentCrossfade(slot, renderResourceDetailTabBody(S), { offsetY: 14, fromScale: 0.985, enterMs: 240, leaveMs: 130, easing: EASE_OUT });
        const st = slot.querySelector('[data-stagger-host]');
        if (st) playStagger(st);
      }
      break;
    }
    case 'detail-translate':
      if (S.detailTranslated) {
        S.detailTranslated = null;
        const slot = document.getElementById('detail-tab-slot');
        if (slot) playContentCrossfade(slot, renderResourceDetailTabBody(S), { offsetY: 8, fromScale: 0.99 });
        btn.innerHTML = `${icon('translate', 14)} 翻译`;
      } else if (S.detailProject) {
        S.detailTranslating = true; btn.innerHTML = `${icon('translate', 14)} 翻译中...`;
        try { S.detailTranslated = await invoke('translate_text', { text: S.detailProject.body || S.detailProject.description }); }
        catch (e) { toast('error', '翻译失败', String(e)); }
        S.detailTranslating = false;
        btn.innerHTML = `${icon('translate', 14)} ${S.detailTranslated ? '看原文' : '翻译'}`;
        const slot = document.getElementById('detail-tab-slot');
        if (slot) playContentCrossfade(slot, renderResourceDetailTabBody(S), { offsetY: 8, fromScale: 0.99 });
      }
      break;
    case 'clear-detail-filters': {
      S.detailVerFilter = ''; S.detailLoaderFilter = ''; S.detailShowAllVers = false;
      const slot = document.getElementById('detail-tab-slot');
      if (slot) slot.innerHTML = renderResourceDetailTabBody(S);
      break;
    }
    case 'show-all-detail-vers': {
      S.detailShowAllVers = true;
      const slot = document.getElementById('detail-tab-slot');
      if (slot) slot.innerHTML = renderResourceDetailTabBody(S);
      break;
    }
    case 'open-install-picker': {
      const ver = S.detailVersions[Number(btn.dataset.verIdx)];
      const dlUrl = ver?.primary_file_url || ver?.primary_url || '';
      if (!ver || !dlUrl) return toast('warn', '该版本缺少可下载文件');
      const deps = ver.required_dep_ids || [];
      const gameVersions = Array.isArray(ver.game_versions) ? ver.game_versions : [];
      const loaders = Array.isArray(ver.loaders) ? ver.loaders : [];
      const validInsts = S.instances.filter((i) => !i.is_broken);
      const curSel = validInsts.find((i) => i.id === S.cfg.selected_version);
      let instId = curSel?.id || validInsts[0]?.id || '';
      // Prefer a compatible local instance by default if the currently selected instance mismatches!
      if (S.resourceKind !== 'modpack' && validInsts.length) {
        const curOk = curSel && checkResourceCompat(curSel, S.resourceKind, gameVersions, loaders).ok;
        if (!curOk) {
          const best = validInsts.find((i) => checkResourceCompat(i, S.resourceKind, gameVersions, loaders).ok);
          if (best) instId = best.id;
        }
      }
      openModal({
        type: 'install-picker',
        title: S.detailProject?.title || ver.name,
        fileUrl: dlUrl,
        filename: ver.primary_filename || 'mod.jar',
        kind: S.resourceKind,
        gameVersions,
        loaders,
        deps,
        resolvedDeps: [],
        selectedDepRefs: [...deps],
        depsLoading: deps.length > 0 && S.resourceKind !== 'modpack',
        instanceId: instId,
        downloadDeps: true,
      });
      if (deps.length > 0 && S.resourceKind !== 'modpack') resolvePickerDeps(S.modal);
      break;
    }
    case 'picker-sel-inst':
      if (S.modal) {
        S.modal.instanceId = id;
        updateModalBody();
        if ((S.modal.deps || []).length > 0 && S.modal.kind !== 'modpack') resolvePickerDeps(S.modal);
      }
      break;
    case 'picker-toggle-deps':
      if (S.modal) {
        S.modal.downloadDeps = !S.modal.downloadDeps;
        updateModalBody();
      }
      break;
    case 'picker-toggle-dep-item':
      if (S.modal) {
        const set = new Set(S.modal.selectedDepRefs || []);
        if (set.has(val)) set.delete(val); else set.add(val);
        S.modal.selectedDepRefs = Array.from(set);
        updateModalBody();
      }
      break;
    case 'confirm-mod-install': {
      const m = S.modal; closeModal();
      if (!m) break;
      const toInst = btn.dataset.toInst === '1';
      const chosenDeps = (m.resolvedDeps && m.resolvedDeps.length) ? (m.selectedDepRefs || []) : (m.deps || []);
      await runModDownloadTask({
        title: m.title, filename: m.filename, fileUrl: m.fileUrl, kind: m.kind,
        instanceId: m.instanceId, toInstance: toInst, requiredDepIds: chosenDeps, downloadDeps: m.downloadDeps && chosenDeps.length > 0,
      });
      break;
    }
    case 'import-mrpack':
      toast('info', '请选择 .mrpack 整合包文件');
      try {
        const [pack, n] = await invoke('import_mrpack_cmd', { path: null });
        toast('success', `整合包 ${pack} 导入完成`, `共拉取 ${n} 个文件`);
        await refreshLocal();
      } catch (e) { if (!String(e).includes('取消')) toast('error', '导入失败', String(e)); }
      break;

    // ── Download / Wizard / Loader / Instance Actions ──────────────────────
    case 'inst-filter': {
      S.instanceFilter = val;
      const seg = document.querySelector('[data-seg="inst-filter"]');
      if (seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, seg.parentElement);
      }
      const listSlot = document.getElementById('download-list-slot');
      if (listSlot) {
        playContentCrossfade(listSlot, renderDownloadList(S), { offsetY: 10, fromScale: 0.985, enterMs: 220, leaveMs: 120 });
        playStagger(listSlot);
      }
      break;
    }
    case 'open-create-wizard':
      S.manifestKind = 'release';
      S.wizardCustomName = '';
      S.wizardLoaderKind = 'vanilla';
      S.wizardLoaderVersions = [];
      S.wizardLoaderSelected = '';
      S.wizardDirMode = S.cfg.version_isolation ? 1 : 0;
      if (S.manifestVersions.length) {
        S.wizardMc = S.manifestVersions.find((v) => (v.kind || v.type) === 'release') || S.manifestVersions[0];
      }
      openModal({ type: 'create-wizard', width: '560px' });
      if (!S.manifestVersions.length) loadManifest();
      break;
    case 'wiz-dir-mode':
      S.wizardDirMode = Number(val);
      updateModalBody();
      break;
    case 'wiz-mkind': {
      S.manifestKind = val;
      const isApril = (id) => /^(2\.0|15w14a|1\.rv-pre1|3d shareware)/i.test(id)
        || /potato|infinite|craftmine|shareware|oneblock|23w13a_or_b|20w14|22w13|24w14|25w14/i.test(id);
      const firstMatch = (S.manifestVersions || []).find((v) => {
        const k = v.kind || v.type || '';
        if (val === 'release') return k === 'release';
        if (val === 'snapshot') return k === 'snapshot' && !isApril(v.id);
        if (val === 'april') return isApril(v.id);
        return k === 'old_beta' || k === 'old_alpha';
      });
      if (firstMatch) S.wizardMc = firstMatch;
      updateModalBody();
      break;
    }
    case 'wiz-refresh-manifest': loadManifest(); break;
    case 'wiz-loader-kind': {
      const mcVer = S.wizardMc?.id || S.loaderTargetInstance || '1.21.4';
      const nextKind = (S.page === 'loader-sel' && S.wizardLoaderKind === val) ? 'vanilla' : val;
      fetchWizardLoaders(mcVer, nextKind);
      break;
    }
    case 'wiz-loader-ver': {
      S.wizardLoaderSelected = val;
      const body = btn.closest('[data-loader-body]');
      if (body) body.querySelectorAll('.btn-ghost').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
      const badge = document.getElementById('loader-selected-badge');
      if (badge) { badge.textContent = `${S.wizardLoaderKind.toUpperCase()} ${val}`; pulseIn(badge, 180); }
      break;
    }
    case 'open-loader-sel': {
      const inst = S.instances.find((i) => i.id === id);
      S.loaderTargetInstance = id;
      const mc = inst?.mc_version || id;
      S.wizardMc = S.manifestVersions.find((v) => v.id === mc) || { id: mc, kind: 'release', url: `https://bmclapi2.bangbang93.com/version/${mc}/json`, release_time: '', sha1: '' };
      await navigate('loader-sel');
      fetchWizardLoaders(mc, 'fabric');
      break;
    }
    case 'wiz-install-confirm': {
      const ddMcVal = document.querySelector('.glass-dd[data-dd-id="wiz-mc-dd"]')?.dataset.ddVal;
      if (ddMcVal) {
        const found = S.manifestVersions.find((v) => v.id === ddMcVal);
        if (found) S.wizardMc = found;
      }
      const ddLoaderVal = document.querySelector('.glass-dd[data-dd-id="wiz-loader-dd"]')?.dataset.ddVal;
      if (ddLoaderVal) S.wizardLoaderSelected = ddLoaderVal;
      if (!S.wizardMc) return toast('warn', '请先选择 Minecraft 版本');
      if (S.wizardLoaderKind !== 'vanilla' && !S.wizardLoaderSelected) {
        return toast('warn', `请等待或选择一个可用的 ${S.wizardLoaderKind.toUpperCase()} 版本`, '该 MC 版本若暂无构建请切回原版');
      }
      if (S.modal?.type === 'create-wizard') {
        const wantIso = S.wizardDirMode === 1;
        if (S.cfg.version_isolation !== wantIso) { S.cfg.version_isolation = wantIso; saveCfg(); }
      }
      closeModal();
      await runInstanceInstallTask({
        mv: S.wizardMc,
        kind: S.wizardLoaderKind,
        loaderVersion: S.wizardLoaderSelected,
        customName: S.wizardCustomName,
      });
      break;
    }
    case 'clear-done-dls': S.downloadTasks = S.downloadTasks.filter((t) => !t.done); renderPage(false); break;
    case 'clear-all-dls':
      if (S.downloadTasks.some((t) => !t.done)) {
        await invoke('cancel_all_downloads_cmd').catch(() => {});
      }
      S.downloadTasks = [];
      renderTopbar(); renderPage(false); break;
    case 'cancel-dl': {
      const dlId = Number(val);
      const t = S.downloadTasks.find((x) => x.id === dlId && !x.done);
      if (t) {
        t.cancelling = true;
        t.statusLabel = '取消中';
        t.detail = '正在中止网络流并清理临时文件...';
        const stEl = document.getElementById(`dl-status-${dlId}`);
        const detEl = document.getElementById(`dl-detail-${dlId}`);
        if (stEl) stEl.textContent = '取消中';
        if (detEl) detEl.textContent = t.detail;
      }
      await invoke('cancel_download_task_cmd', { dlId }).catch(() => {});
      if (S.page === 'downloads' || S.page === 'settings' || (S.page === 'lab' && S.activeLabTool === 'p2p')) renderPage(false);
      else if (S.page === 'version-settings') {
        const slot = document.getElementById('vs-content-slot');
        if (slot) slot.innerHTML = renderVsTabBody(S);
      }
      break;
    }
    case 'retry-one-dl': {
      const dlId = Number(val);
      const f = S.downloadTasks.find((t) => t.id === dlId && (t.failed || t.cancelled) && t.retryPayload);
      if (!f) break;
      S.downloadTasks = S.downloadTasks.filter((t) => t.id !== dlId);
      renderPage(false);
      dispatchRetryDownloadTask(f);
      break;
    }
    case 'retry-failed-dls': {
      const failed = S.downloadTasks.filter((t) => (t.failed || t.cancelled) && t.retryPayload);
      if (!failed.length) { toast('info', '没有可重试的任务'); break; }
      S.downloadTasks = S.downloadTasks.filter((t) => !(t.failed || t.cancelled));
      renderPage(false);
      for (const f of failed) dispatchRetryDownloadTask(f);
      break;
    }
    case 'create-shortcut':
      try { const p = await invoke('create_desktop_shortcut_cmd', { instanceId: id }); toast('success', '已创建桌面快捷方式', p); }
      catch (e) { toast('error', '创建失败', String(e)); }
      break;
    case 'open-clone': openModal({ type: 'clone', srcId: id, newName: `${id}-copy` }); break;
    case 'confirm-clone':
      if (S.modal) {
        try { const nid = await invoke('clone_instance_cmd', { srcId: S.modal.srcId, newId: S.modal.newName }); closeModal(); toast('success', '实例克隆完成', nid); await refreshLocal(); }
        catch (e) { toast('error', '克隆失败', String(e)); }
      }
      break;
    case 'open-delete': openModal({ type: 'delete', id }); break;
    case 'confirm-delete':
      if (S.modal) {
        try { await invoke('delete_instance_cmd', { instanceId: S.modal.id }); closeModal(); toast('info', '实例已删除'); await refreshLocal(); }
        catch (e) { toast('error', '删除失败', String(e)); }
      }
      break;

    // ── Skin Page (Keep Three.js iframe alive + Overlapped 220ms Crossfade!) ──
    case 'skin-tab': {
      if (S.skinTab === val) break;
      S.skinTab = val;
      const firstMatch = S.skins.findIndex((s) => s.is_official === (val === 'official'));
      if (firstMatch >= 0) {
        S.selectedSkinIdx = firstMatch;
        S.cfg.skin_slim = !!S.skins[firstMatch].default_slim;
      }
      const gallery = document.getElementById('skin-gallery-slot');
      const seg = document.querySelector('[data-seg="skin-tab"]');
      if (gallery && seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, seg.parentElement);
        playContentCrossfade(gallery, renderSkinGalleryInner(S), { offsetY: 10, fromScale: 0.985, enterMs: 220, leaveMs: 140, easing: EASE_OUT });
        const activeSk = S.skins[S.selectedSkinIdx];
        const badge = document.getElementById('skin-active-badge');
        if (badge && activeSk) { badge.textContent = activeSk.name; pulseIn(badge, 200); }
        const slimBtn = document.querySelector('[data-act="toggle-skin-slim"]');
        if (slimBtn) { slimBtn.classList.toggle('active', S.cfg.skin_slim); slimBtn.textContent = S.cfg.skin_slim ? 'Slim 纤细' : 'Classic 经典'; }
        syncSkin3dIframe();
      } else {
        renderPage(false);
      }
      break;
    }
    case 'select-skin': {
      const idx = Number(btn.dataset.idx);
      if (S.skins[idx]) {
        S.selectedSkinIdx = idx;
        S.cfg.skin_slim = !!S.skins[idx].default_slim;
        S.cfg.active_skin_name = S.skins[idx].name;
        saveCfg();
        document.querySelectorAll('.skin-card').forEach((c) => c.classList.toggle('selected', Number(c.dataset.idx) === idx));
        const badge = document.getElementById('skin-active-badge');
        if (badge) { badge.textContent = S.skins[idx].name; pulseIn(badge, 180); }
        const slimBtn = document.querySelector('[data-act="toggle-skin-slim"]');
        if (slimBtn) { slimBtn.classList.toggle('active', S.cfg.skin_slim); slimBtn.textContent = S.cfg.skin_slim ? 'Slim 纤细' : 'Classic 经典'; }
        syncSkin3dIframe();
      }
      break;
    }
    case 'skin-yaw': {
      document.getElementById('skin3d-iframe')?.contentWindow?.skinPreview?.setYaw?.(Number(val));
      break;
    }
    case 'skin-motion': {
      S.skinMotion = val || 'idle';
      document.getElementById('skin3d-iframe')?.contentWindow?.skinPreview?.setMotion?.(S.skinMotion);
      document.querySelectorAll('[data-act="skin-motion"]').forEach((b) => b.classList.toggle('active', b.dataset.val === S.skinMotion));
      break;
    }
    case 'export-skin-render': {
      const api = document.getElementById('skin3d-iframe')?.contentWindow?.skinPreview;
      if (!api?.capturePng) return toast('warn', '3D 渲染舞台尚未就绪');
      try {
        const dataUrl = api.capturePng();
        const sk = S.skins[S.selectedSkinIdx] || S.skins[0];
        const out = await invoke('save_skin_render_png_cmd', { dataUrl, defaultName: sk?.name || 'skin' });
        if (out) toast('success', '已导出透明 3D 皮肤立绘 PNG', out);
      } catch (e) { toast('error', '导出立绘失败', String(e)); }
      break;
    }
    case 'coords-dir': {
      S.coordsDir = val;
      const seg = document.querySelector('[data-seg="coords-dir"]');
      if (seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, seg.parentElement);
      }
      const slot = document.getElementById('lab-coords-slot');
      if (slot) slot.innerHTML = renderCoordsReadoutHtml(S);
      break;
    }
    case 'circle-filled': {
      S.circleFilled = val === '1';
      const seg = document.querySelector('[data-seg="circle-fill"]');
      if (seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, seg.parentElement);
      }
      const slot = document.getElementById('lab-circle-slot');
      if (slot) slot.innerHTML = renderCircleBlueprintHtml(S);
      break;
    }
    case 'toggle-skin-slim': {
      S.cfg.skin_slim = !S.cfg.skin_slim;
      saveCfg();
      btn.classList.toggle('active', S.cfg.skin_slim);
      btn.textContent = S.cfg.skin_slim ? 'Slim 纤细' : 'Classic 经典';
      syncSkin3dIframe();
      break;
    }
    case 'edit-skin-ext': {
      const sk = S.skins[S.selectedSkinIdx];
      if (sk?.path) { invoke('edit_skin_external_cmd', { path: sk.path }); toast('info', '已调用系统默认编辑器打开皮肤', sk.name); }
      else toast('warn', '官方内置皮肤为只读资源', '请导入本地 PNG 皮肤后编辑');
      break;
    }
    case 'import-skin':
      try { const name = await invoke('import_skin_cmd', { path: null }); toast('success', '皮肤导入成功', name); await refreshLocal(); }
      catch (e) { if (!String(e).includes('取消')) toast('error', '导入失败', String(e)); }
      break;
    case 'sync-skin':
      toast('info', '正在同步在线皮肤...', S.cfg.username);
      try {
        const slim = await invoke('sync_account_skin_cmd');
        S.cfg.skin_slim = slim;
        toast('success', '在线皮肤同步完成', slim ? 'Slim 纤细模型' : 'Classic 经典模型');
        await refreshLocal();
      } catch (e) { toast('error', '同步失败', String(e)); }
      break;
    case 'req-upload-skin': {
      const sk = S.skins[S.selectedSkinIdx];
      if (sk) openModal({ type: 'skin-upload', skinName: sk.name });
      break;
    }
    case 'confirm-upload-skin': {
      const skName = S.modal?.skinName; closeModal(); S.skinUploading = true; renderPage(false);
      try {
        const msg = await invoke('upload_skin_to_account_cmd', { skinName: skName, slim: !!S.cfg.skin_slim });
        toast('success', '皮肤应用成功', msg);
        await refreshLocal();
      } catch (e) { toast('error', '上传失败', String(e)); }
      finally { S.skinUploading = false; if (S.page === 'skin') renderPage(false); }
      break;
    }
    case 'req-del-skin': ev.stopPropagation(); openModal({ type: 'skin-del', path: btn.dataset.path }); break;
    case 'confirm-del-skin':
      if (S.modal?.path) {
        try { await invoke('delete_skin_cmd', { path: S.modal.path }); closeModal(); toast('info', '已移入回收站'); await refreshLocal(); }
        catch (e) { toast('error', '删除失败', String(e)); }
      }
      break;

    // ── Version Settings (Vertical Sliding Indicator + Content Crossfade!) ──
    case 'vs-tab': {
      if (S.vsTab === val) break;
      S.vsTab = val;
      const nav = document.querySelector('[data-seg="vs-tab"]');
      if (nav) {
        nav.querySelectorAll('.vs-tab-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, nav.parentElement);
      }
      const slot = document.getElementById('vs-content-slot');
      if (slot) {
        playContentCrossfade(slot, renderVsTabBody(S), { offsetY: 14, fromScale: 0.988, enterMs: 240, leaveMs: 130, easing: EASE_OUT });
        requestAnimationFrame(() => syncSegmentedThumbs(false, slot));
      }
      if (val === 'mods' || val === 'options') loadVersionSettingsData(true);
      break;
    }
    case 'vs-sub': {
      if (S.vsContentSub === val) break;
      S.vsContentSub = val;
      const seg = document.querySelector('[data-seg="vs-sub"]');
      if (seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, seg.parentElement);
      }
      loadVersionSettingsData(true);
      break;
    }
    case 'refresh-vs-content': loadVersionSettingsData(true); break;
    case 'toggle-content': await invoke('toggle_content_file', { path: btn.dataset.path }); loadVersionSettingsData(true); break;
    case 'del-content':
      await invoke('delete_content_file', { path: btn.dataset.path });
      toast('info', '已移入回收站');
      if (S.page === 'version-settings') loadVersionSettingsData(true);
      else await refreshLocal();
      break;
    case 'bisect-start': {
      const inst = S.selectedInstance(); if (!inst) break;
      try {
        S.vsBisect = await invoke('bisect_start_cmd', { instanceId: inst.id });
        toast('success', 'Mod 二分排查已启动', `已自动启用一半模组，点击「启动本轮测试」开始排查`);
        await loadVersionSettingsData(true);
      } catch (e) { toast('warn', '无法启动二分排查', String(e)); }
      break;
    }
    case 'bisect-step': {
      const inst = S.selectedInstance(); if (!inst) break;
      const crashed = val === '1';
      try {
        S.vsBisect = await invoke('bisect_step_cmd', { instanceId: inst.id, crashed });
        if (S.vsBisect?.status === 'found') {
          toast('success', '精准定位崩溃 Mod！', S.vsBisect.culprit || '');
        } else {
          toast('info', `已进入第 ${S.vsBisect?.round || 1} 轮`, `剩余怀疑范围 ${S.vsBisect?.suspects?.length || 0} 个`);
        }
        await loadVersionSettingsData(true);
      } catch (e) { toast('error', '切换下一轮失败', String(e)); }
      break;
    }
    case 'bisect-abort': {
      const inst = S.selectedInstance(); if (!inst) break;
      try {
        const restored = await invoke('bisect_abort_cmd', { instanceId: inst.id });
        S.vsBisect = null;
        toast('info', '已中止排查并恢复原状', `共恢复 ${restored} 个模组`);
        await loadVersionSettingsData(true);
      } catch (e) { toast('error', '恢复失败', String(e)); }
      break;
    }
    case 'bisect-finish': {
      const inst = S.selectedInstance(); if (!inst) break;
      try {
        const culprit = await invoke('bisect_finish_cmd', { instanceId: inst.id });
        S.vsBisect = null;
        toast('success', '排查完成', culprit ? `问题模组 ${culprit} 已保持禁用` : '已结束会话');
        await loadVersionSettingsData(true);
      } catch (e) { toast('error', '完成失败', String(e)); }
      break;
    }
    case 'reload-game-options': {
      const inst = S.selectedInstance(); if (!inst) break;
      S.vsGameOptions = await invoke('load_game_options_cmd', { instanceId: inst.id }).catch(() => null);
      const slot = document.getElementById('vs-content-slot');
      if (slot) { slot.innerHTML = renderVsTabBody(S); requestAnimationFrame(() => syncSegmentedThumbs(false, slot)); }
      toast('info', '已重新读取游戏配置文件');
      break;
    }
    case 'save-game-options': {
      const inst = S.selectedInstance(); if (!inst || !S.vsGameOptions) break;
      const writeSodium = val === 'sodium';
      try {
        await invoke('save_game_options_cmd', { instanceId: inst.id, options: S.vsGameOptions, writeSodium });
        S.vsGameOptions.options_exists = true;
        if (writeSodium) S.vsGameOptions.has_sodium = true;
        toast('success', writeSodium ? '已保存游戏设置并写入 Sodium 配置' : '游戏设置已写入 options.txt');
        const slot = document.getElementById('vs-content-slot');
        if (slot) { slot.innerHTML = renderVsTabBody(S); requestAnimationFrame(() => syncSegmentedThumbs(false, slot)); }
      } catch (e) { toast('error', '保存游戏设置失败', String(e)); }
      break;
    }
    case 'apply-opt-preset': {
      if (!S.vsGameOptions) break;
      const o = S.vsGameOptions;
      if (val === 'esports') {
        o.render_distance = 8; o.simulation_distance = 6; o.max_fps = 260; o.enable_vsync = false;
        o.graphics_mode = 0; o.particles = 2; o.render_clouds = 'false'; o.entity_shadows = false;
        o.sodium_block_face_culling = true; o.sodium_fog_occlusion = true; o.sodium_entity_culling = true; o.sodium_animate_visible_only = true; o.sodium_always_defer_chunk = true;
        toast('success', '已套用「极致高帧电竞」预设', '点击右上角「保存到游戏配置」生效');
      } else if (val === 'balanced') {
        o.render_distance = 12; o.simulation_distance = 10; o.max_fps = 140; o.enable_vsync = false;
        o.graphics_mode = 1; o.particles = 1; o.render_clouds = 'fast'; o.entity_shadows = true; o.lang = 'zh_cn';
        toast('success', '已套用「均衡推荐」预设', '点击右上角「保存到游戏配置」生效');
      } else if (val === 'ultra') {
        o.render_distance = 20; o.simulation_distance = 12; o.max_fps = 120; o.enable_vsync = false;
        o.graphics_mode = 2; o.particles = 0; o.render_clouds = 'true'; o.entity_shadows = true;
        toast('success', '已套用「高清视距画质」预设', '点击右上角「保存到游戏配置」生效');
      } else if (val === 'fullbright') {
        o.gamma = (o.gamma || 0) >= 5.0 ? 1.0 : 10.0;
        toast('success', o.gamma >= 5.0 ? '已开启超限夜视 (Gamma 1000%)' : '已恢复标准亮度 (Gamma 100%)', '记得点击保存');
      }
      const slot = document.getElementById('vs-content-slot');
      if (slot) { slot.innerHTML = renderVsTabBody(S); requestAnimationFrame(() => syncSegmentedThumbs(false, slot)); }
      break;
    }
    case 'toggle-opt-bool': {
      const k = btn.dataset.key;
      if (!S.vsGameOptions || !(k in S.vsGameOptions)) break;
      S.vsGameOptions[k] = !S.vsGameOptions[k];
      btn.classList.toggle('on', !!S.vsGameOptions[k]);
      break;
    }
    case 'set-opt-val': {
      const k = btn.dataset.key;
      if (!S.vsGameOptions) break;
      S.vsGameOptions[k] = ['graphics_mode', 'particles', 'gui_scale', 'of_dynamic_lights'].includes(k) ? Number(val) : val;
      const seg = btn.closest('.seg-control');
      if (seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b === btn));
        syncSegmentedThumbs(true, seg.parentElement);
      }
      break;
    }
    case 'open-p2p-lab': openP2pTool(); break;
    case 'set-p2p-tab': {
      S.p2pTab = val;
      const slot = document.getElementById('lab-root-slot');
      if (slot) {
        rememberSegPositions(slot);
        slot.innerHTML = renderLabToolDetail(S);
        requestAnimationFrame(() => syncSegmentedThumbs(true, slot));
      }
      break;
    }
    case 'p2p-download-core': {
      runP2pDownloadTask();
      break;
    }
    case 'p2p-scan-lan': {
      S.p2pScanningLan = true; renderPage(false);
      try {
        S.p2pLanWorlds = await invoke('p2p_scan_lan_cmd');
        if (S.p2pLanWorlds.length) {
          S.p2pHostPort = String(S.p2pLanWorlds[0].port);
          toast('success', `捕获到 ${S.p2pLanWorlds.length} 个局域网世界`, `已自动填入端口 ${S.p2pHostPort}`);
        } else {
          toast('info', '暂未检测到局域网世界', '请先进入单人存档点击「对局域网开放」，或直接手动填端口');
        }
      } catch (e) { toast('error', '扫描失败', String(e)); }
      S.p2pScanningLan = false; renderPage(false);
      break;
    }
    case 'p2p-pick-lan-port': S.p2pHostPort = String(val); renderPage(false); break;
    case 'p2p-set-relay': S.p2pRelayUrl = val; renderPage(false); break;
    case 'p2p-bench-relays': {
      if (S.p2pBenching) break;
      S.p2pBenching = true; renderPage(false);
      toast('info', '正在并发测试公益中继节点延迟...', '包含 TCP / WS / WSS 多协议防封端口');
      try {
        const probes = await invoke('p2p_benchmark_relays_cmd');
        S.p2pRelayProbes = probes || [];
        const online = S.p2pRelayProbes.filter((p) => p.online);
        if (online.length) {
          S.p2pRelayUrl = online[0].url;
          if (online.length >= 2) S.p2pBackupRelay = online[1].url;
          toast('success', `已自动优选最快节点 (${online[0].latency_ms} ms)`, `${online[0].label}${online[1] ? ` + 备选 ${online[1].label}` : ''}`);
        } else {
          toast('warn', '所有内置节点均响应超时', '可手动填写自建节点或切换网络后重试');
        }
      } catch (e) { toast('error', '中继测速失败', String(e)); }
      S.p2pBenching = false; renderPage(false);
      break;
    }
    case 'p2p-start-host': {
      const port = parseInt(S.p2pHostPort, 10) || 25565;
      try {
        S.p2pStatus = await invoke('p2p_start_host_cmd', {
          hostPort: port,
          relayUrl: S.p2pRelayUrl || '',
          backupRelayUrl: (S.p2pBackupRelay || '').trim() || null,
        });
        toast('success', 'P2P 联机房间已创建', '点击「复制邀请码」发给好友加入');
        renderPage(false); renderRightDrawer(false);
        startP2pPeerPoller();
      } catch (e) { toast('error', '创建房间失败', String(e)); }
      break;
    }
    case 'run-inst-diff': {
      const valid = (S.instances || []).filter((i) => !i.is_broken);
      const lId = S.diffLeftId || valid[0]?.id || '';
      const rId = S.diffRightId || valid[1]?.id || valid[0]?.id || '';
      if (!lId || !rId) return toast('warn', '请先选择两个有效实例');
      if (lId === rId) return toast('warn', '请选择两个不同的实例进行对比');
      try {
        S.diffLeftId = lId;
        S.diffRightId = rId;
        S.diffReport = await invoke('diff_instances_cmd', { leftId: lId, rightId: rId });
        renderPage(false);
        toast('success', '实例 Mod 对比完成', `共同 ${S.diffReport.common_count} · 差异 ${S.diffReport.only_left.length + S.diffReport.only_right.length}`);
      } catch (e) { toast('error', '实例对比失败', String(e)); }
      break;
    }
    case 'diff-copy-mod': {
      try {
        const msg = await invoke('copy_mod_to_instance_cmd', { srcPath: btn.dataset.path, dstInstanceId: val });
        toast('success', '已同步模组', msg);
        if (S.diffLeftId && S.diffRightId) {
          S.diffReport = await invoke('diff_instances_cmd', { leftId: S.diffLeftId, rightId: S.diffRightId }).catch(() => S.diffReport);
        }
        renderPage(false);
      } catch (e) { toast('error', '复制模组失败', String(e)); }
      break;
    }
    case 'open-cfg-file': {
      const inst = S.selectedInstance();
      const p = btn.dataset.path;
      S.vsActiveCfgPath = p;
      try {
        S.vsActiveCfgText = await invoke('read_config_file_cmd', { instanceId: inst ? inst.id : '', path: p });
      } catch (e) {
        S.vsActiveCfgText = '';
        toast('error', '读取配置文件失败', String(e));
      }
      const slot = document.getElementById('vs-content-slot');
      if (slot) { slot.innerHTML = renderVsTabBody(S); requestAnimationFrame(() => syncSegmentedThumbs(false, slot)); }
      break;
    }
    case 'fmt-cfg-json': {
      try {
        const obj = JSON.parse(S.vsActiveCfgText || '');
        S.vsActiveCfgText = JSON.stringify(obj, null, 2);
        const ta = document.querySelector('[data-bind="vsActiveCfgText"]');
        if (ta) ta.value = S.vsActiveCfgText;
        toast('success', 'JSON 格式化完成');
      } catch (e) { toast('error', 'JSON 语法有误', e.message); }
      break;
    }
    case 'save-cfg-file': {
      const inst = S.selectedInstance();
      if (!S.vsActiveCfgPath) break;
      try {
        const msg = await invoke('save_config_file_cmd', { instanceId: inst ? inst.id : '', path: S.vsActiveCfgPath, content: S.vsActiveCfgText || '' });
        toast('success', '配置文件已保存', msg);
      } catch (e) { toast('error', '保存配置失败', String(e)); }
      break;
    }
    case 'export-launch-bat': {
      const targetId = id || S.selectedInstance()?.id;
      if (!targetId) break;
      try {
        const out = await invoke('export_launch_bat_cmd', { instanceId: targetId });
        if (out) toast('success', '已导出独立启动脚本 (.bat)', out);
      } catch (e) { toast('error', '导出失败', String(e)); }
      break;
    }
    case 'p2p-start-guest': {
      const code = (S.p2pInviteInput || '').trim();
      if (!code) return toast('warn', '请先粘贴好友发来的 TSURU-... 邀请码');
      const lport = parseInt(S.p2pGuestPort, 10) || 25565;
      try {
        S.p2pStatus = await invoke('p2p_start_guest_cmd', { inviteCode: code, localPort: lport });
        toast('success', '已接入好友 P2P 房间', `本地直连地址 ${S.p2pStatus.local_connect_addr}`);
        renderPage(false); renderRightDrawer(false);
        startP2pPeerPoller();
      } catch (e) { toast('error', '加入房间失败', String(e)); }
      break;
    }
    case 'p2p-refresh-peers': {
      S.p2pStatus = await invoke('p2p_status_cmd', { queryPeers: true }).catch(() => S.p2pStatus);
      renderPage(false);
      break;
    }
    case 'p2p-stop': {
      stopP2pPeerPoller();
      S.p2pStatus = await invoke('p2p_stop_cmd').catch(() => S.p2pStatus);
      toast('info', 'P2P 联机隧道已关闭');
      renderPage(false); renderRightDrawer(false);
      break;
    }
    case 'p2p-launch-join': {
      const addr = S.p2pStatus?.local_connect_addr;
      if (!addr) break;
      const inst = S.selectedInstance();
      if (inst) launchById(inst.id, addr);
      else toast('warn', '请先选择或安装一个游戏实例');
      break;
    }
    case 'audit-mods': {
      const inst = S.selectedInstance(); if (!inst) break;
      S.vsModAuditing = true;
      const slot0 = document.getElementById('vs-content-slot');
      if (slot0) slot0.innerHTML = renderVsTabBody(S);
      try {
        S.vsModAudit = await invoke('audit_instance_mods_cmd', { instanceId: inst.id, loader: inst.loader || 'Vanilla' });
        const errN = S.vsModAudit.error_count || 0;
        const warnN = S.vsModAudit.warn_count || 0;
        toast(errN > 0 ? 'warn' : 'success', errN + warnN === 0 ? '模组体检全部通过' : `发现 ${errN} 项冲突 / ${warnN} 项前置提示`);
      } catch (e) { toast('error', '模组体检失败', String(e)); }
      S.vsModAuditing = false;
      const slot = document.getElementById('vs-content-slot');
      if (slot) { slot.innerHTML = renderVsTabBody(S); requestAnimationFrame(() => syncSegmentedThumbs(false, slot)); }
      break;
    }
    case 'dismiss-mod-audit': {
      S.vsModAudit = null;
      const slot = document.getElementById('vs-content-slot');
      if (slot) { slot.innerHTML = renderVsTabBody(S); requestAnimationFrame(() => syncSegmentedThumbs(false, slot)); }
      break;
    }
    case 'audit-disable-mod': {
      const inst = S.selectedInstance();
      await invoke('toggle_content_file', { path: btn.dataset.path });
      toast('info', '已禁用冲突/重复模组');
      if (inst) S.vsModAudit = await invoke('audit_instance_mods_cmd', { instanceId: inst.id, loader: inst.loader || 'Vanilla' }).catch(() => null);
      await loadVersionSettingsData(true);
      break;
    }
    case 'audit-search-dep': {
      S.resourceKind = 'mod';
      S.resourceQuery = val || '';
      S.resourcePage = 0;
      await navigate('resources');
      searchResources(true);
      break;
    }
    case 'backup-world': {
      const inst = S.selectedInstance(); if (!inst) break;
      S.vsWorldBackingUp = val;
      const slot0 = document.getElementById('vs-content-slot');
      if (slot0) slot0.innerHTML = renderVsTabBody(S);
      try {
        const bk = await invoke('backup_world_cmd', { instanceId: inst.id, folderName: val });
        toast('success', `存档「${val}」备份完成`, `${bk.file_name} (${bk.size_kb} KB)`);
      } catch (e) { toast('error', '存档备份失败', String(e)); }
      S.vsWorldBackingUp = null;
      await loadVersionSettingsData(true);
      break;
    }
    case 'restore-world-backup': {
      const inst = S.selectedInstance(); if (!inst) break;
      try {
        const msg = await invoke('restore_world_backup_cmd', { instanceId: inst.id, backupPath: btn.dataset.path, worldName: val });
        toast('success', '存档还原成功', msg);
        await loadVersionSettingsData(true);
      } catch (e) { toast('error', '还原失败', String(e)); }
      break;
    }
    case 'del-world-backup': {
      try {
        await invoke('delete_content_file', { path: btn.dataset.path });
        toast('info', '已将备份文件移入回收站');
        await loadVersionSettingsData(true);
      } catch (e) { toast('error', '删除失败', String(e)); }
      break;
    }
    case 'inspect-world-nbt': {
      const datPath = `${btn.dataset.path}\\level.dat`;
      S.activeLabTool = 'nbt';
      S.nbtFilter = '';
      await navigate('lab', true, true);
      try {
        S.nbtResult = await invoke('inspect_nbt_file_cmd', { path: datPath });
        renderPage(false);
        toast('success', '已解析世界 level.dat', `${S.nbtResult.total_nodes} 个 NBT 节点`);
      } catch (e) { toast('error', '解析 level.dat 失败', String(e)); }
      break;
    }
    case 'preview-screenshot': {
      const p = btn.dataset.path;
      openModal({ type: 'screenshot-preview', width: '780px', path: p, name: btn.dataset.name, meta: btn.dataset.meta, fullUrl: null });
      invoke('read_image_full_data_url_cmd', { path: p }).then((url) => {
        if (S.modal?.type === 'screenshot-preview' && S.modal.path === p) {
          S.modal.fullUrl = url;
          updateModalBody();
        }
      }).catch(() => {});
      break;
    }
    case 'copy-screenshot': {
      try {
        await invoke('copy_screenshot_to_clipboard_cmd', { path: btn.dataset.path });
        toast('success', '截图已复制到剪贴板', '可直接 Ctrl+V 粘贴到聊天窗口');
      } catch (e) { toast('error', '复制图片失败', String(e)); }
      break;
    }
    case 'pick-nbt-file': {
      const p = await invoke('pick_file_dialog', { title: '选择 Minecraft NBT 文件', filter: 'NBT/DAT 文件 (*.dat;*.nbt;*.dat_old)|*.dat;*.nbt;*.dat_old|所有文件 (*.*)|*.*' });
      if (p) {
        try {
          S.nbtFilter = '';
          S.nbtResult = await invoke('inspect_nbt_file_cmd', { path: p });
          renderPage(false);
          toast('success', 'NBT 解析完成', `${S.nbtResult.file_name} · ${S.nbtResult.total_nodes} 节点`);
        } catch (e) { toast('error', 'NBT 解析失败', String(e)); }
      }
      break;
    }
    case 'load-nbt-servers': {
      const datPath = `${S.cfg.game_path}\\servers.dat`;
      try {
        S.nbtFilter = '';
        S.nbtResult = await invoke('inspect_nbt_file_cmd', { path: datPath });
        renderPage(false);
        toast('success', '已解析 servers.dat', `${S.nbtResult.total_nodes} 节点`);
      } catch (e) { toast('warn', '读取 servers.dat 失败', String(e)); }
      break;
    }
    case 'set-nbt-view': {
      S.nbtViewMode = val;
      renderPage(false);
      break;
    }
    case 'check-mod-updates': {
      const inst = S.selectedInstance(); if (!inst) break;
      S.modUpdating = true;
      const slot0 = document.getElementById('vs-content-slot');
      if (slot0) slot0.innerHTML = renderVsTabBody(S);
      toast('info', '正在通过 Modrinth SHA-1 检查可更新模组...');
      try {
        const rep = await invoke('preview_mod_updates_cmd', { instanceId: inst.id, mcVersion: inst.mc_version, loader: inst.loader.toLowerCase() });
        if (!rep.updates?.length) {
          toast('success', '全部模组已是最新版本', `共扫描 ${rep.checked_count} 个 Mod`);
        } else {
          openModal({
            type: 'mod-updates',
            width: '660px',
            instanceId: inst.id,
            checkedCount: rep.checked_count,
            items: rep.updates,
            selected: rep.updates.map((u) => u.old_path),
          });
        }
      } catch (e) { toast('error', '检查更新失败', String(e)); }
      S.modUpdating = false;
      const slot1 = document.getElementById('vs-content-slot');
      if (slot1) { slot1.innerHTML = renderVsTabBody(S); requestAnimationFrame(() => syncSegmentedThumbs(false, slot1)); }
      break;
    }
    case 'mod-upd-toggle':
      if (S.modal?.type === 'mod-updates') {
        const it = S.modal.items?.[Number(btn.dataset.idx)];
        if (it) {
          const set = new Set(S.modal.selected || []);
          if (set.has(it.old_path)) set.delete(it.old_path); else set.add(it.old_path);
          S.modal.selected = Array.from(set);
          updateModalBody();
        }
      }
      break;
    case 'mod-upd-select-all':
      if (S.modal?.type === 'mod-updates') {
        const all = (S.modal.items || []).map((x) => x.old_path);
        S.modal.selected = (S.modal.selected?.length === all.length) ? [] : all;
        updateModalBody();
      }
      break;
    case 'apply-mod-updates':
      if (S.modal?.type === 'mod-updates' && !S.modUpdateApplying) {
        const set = new Set(S.modal.selected || []);
        const chosen = (S.modal.items || []).filter((x) => set.has(x.old_path));
        if (!chosen.length) break;
        const targetInst = S.modal.instanceId;
        S.modUpdateApplying = true;
        updateModalBody();
        try {
          const [ok, failed] = await invoke('apply_selected_mod_updates_cmd', { instanceId: targetInst, items: chosen });
          closeModal();
          toast(failed === 0 ? 'success' : 'warn', `模组更新完成：成功 ${ok} 个${failed ? `，失败 ${failed} 个` : ''}`, '旧版本已自动备份至 mods/.backup/');
          await loadVersionSettingsData(true);
        } catch (e) {
          toast('error', '更新模组失败', String(e));
        } finally {
          S.modUpdateApplying = false;
        }
      }
      break;
    case 'open-storage-lens': openStorageLensModal(); break;
    case 'open-recipes-modal': openRecipesModal(); break;
    case 'install-recipe-bundle': {
      const inst = S.selectedInstance();
      if (!inst || S.recipeBusy) break;
      const bundle = (S.starterRecipes || []).find((b) => b.id === id);
      if (!bundle) break;
      const missing = (bundle.items || []).filter((x) => !x.installed);
      if (!missing.length) break;
      S.recipeBusy = true;
      S.batchProgress = { done: 0, total: missing.length, ok: 0, current: missing[0].name };
      if (S.modal?.type === 'recipes') updateModalBody();
      toast('info', `开始 4 线程并行安装「${bundle.title}」`, `共 ${missing.length} 项 → ${inst.id}`);
      try {
        const entries = missing.map((x) => ({ pid: x.project_id, vid: '', name: x.name, kind: x.kind || 'mod' }));
        const [ok, total] = await invoke('apply_instance_share_code_cmd', { instanceId: inst.id, entries });
        toast(ok === total ? 'success' : 'warn', `配方安装完成：${ok} / ${total}`, `已自动匹配 ${inst.loader} ${inst.mc_version}`);
        await refreshLocal();
        S.starterRecipes = await invoke('list_starter_recipes_cmd', { instanceId: inst.id }).catch(() => S.starterRecipes);
        if (S.page === 'version-settings') loadVersionSettingsData(true);
      } catch (e) {
        toast('error', '配方安装失败', String(e));
      } finally {
        S.recipeBusy = false;
        S.batchProgress = null;
        if (S.modal?.type === 'recipes') updateModalBody();
      }
      break;
    }
    case 'open-share-modal': openShareModal(); break;
    case 'open-importer-modal': openImporterModal(); break;
    case 'imp-toggle-opt': {
      const k = btn.dataset.key;
      if (k in S) { S[k] = !S[k]; if (S.modal?.type === 'importer') updateModalBody(); }
      break;
    }
    case 'imp-rescan':
      S.extScanning = true; if (S.modal?.type === 'importer') updateModalBody();
      S.extProfiles = await invoke('discover_external_profiles_cmd').catch(() => []);
      S.extScanning = false; if (S.modal?.type === 'importer') updateModalBody();
      break;
    case 'imp-pick-custom-dir': {
      const p = await invoke('pick_folder_dialog', { description: '选择外部启动器游戏目录（包含 mods / saves 文件夹）' });
      if (p) await runExternalImport(p);
      break;
    }
    case 'imp-run-profile': await runExternalImport(btn.dataset.path); break;
    case 'flight-open-login':
      closeModal();
      openModal({ type: 'login', kind: 'microsoft', in1: '', in2: '', in3: '', busy: false, err: '', yggStatus: '' });
      break;
    case 'flight-install-java': {
      const major = Number(val) || 21;
      const pend = S.flightPending;
      closeModal();
      runAdoptiumInstallTask(major, pend);
      break;
    }
    case 'flight-disable-mod': {
      if (val) {
        await invoke('toggle_content_file', { path: val });
        toast('success', '已禁用冲突模组', '正在重新预检...');
        const pend = S.flightPending;
        if (pend) {
          const check = await invoke('pre_launch_flight_check_cmd', { instanceId: pend.id }).catch(() => null);
          if (check?.can_launch_clean) {
            closeModal();
            launchById(pend.id, pend.quickPlayServer, pend.quickPlayWorld, true);
          } else if (check) {
            openModal({ type: 'flight-check', width: '560px', report: check });
          }
        }
      }
      break;
    }
    case 'flight-force-launch': {
      const pend = S.flightPending;
      closeModal();
      if (pend) launchById(pend.id, pend.quickPlayServer, pend.quickPlayWorld, true);
      break;
    }
    case 'set-share-tab':
      S.shareTab = val;
      if (S.modal?.type === 'share-code') updateModalBody();
      break;
    case 'gen-share-code': {
      const inst = S.selectedInstance();
      if (!inst || S.shareExportBusy) break;
      S.shareExportBusy = true;
      if (S.modal?.type === 'share-code') updateModalBody();
      try {
        const exp = await invoke('export_instance_share_code_cmd', { instanceId: inst.id });
        S.shareExportResult = { ...exp, instance_id: inst.id };
        toast('success', '分享码已生成', `共打包 ${S.shareExportResult.resolved_count} 个 Modrinth 模组`);
      } catch (e) {
        toast('error', '生成分享码失败', String(e));
      } finally {
        S.shareExportBusy = false;
        if (S.modal?.type === 'share-code') updateModalBody();
      }
      break;
    }
    case 'apply-share-code': {
      const prev = S.shareImportPreview;
      const valid = (S.instances || []).filter((i) => !i.is_broken);
      const targetId = S.shareTargetInst || S.selectedInstance()?.id || valid[0]?.id || '';
      if (!prev?.valid || !prev.mods?.length || !targetId || S.shareApplying) break;
      S.shareApplying = true;
      S.batchProgress = { done: 0, total: prev.mods.length, ok: 0, current: prev.mods[0].name };
      if (S.modal?.type === 'share-code') updateModalBody();
      toast('info', `正在 4 线程同步 ${prev.mods.length} 个模组`, `目标实例：${targetId}`);
      try {
        const [ok, total] = await invoke('apply_instance_share_code_cmd', { instanceId: targetId, entries: prev.mods });
        toast(ok === total ? 'success' : 'warn', `好友模组同步完成：${ok} / ${total}`, `已装入实例 ${targetId}`);
        await refreshLocal();
        if (S.page === 'version-settings') loadVersionSettingsData(true);
      } catch (e) {
        toast('error', '同步分享码失败', String(e));
      } finally {
        S.shareApplying = false;
        S.batchProgress = null;
        if (S.modal?.type === 'share-code') updateModalBody();
      }
      break;
    }
    case 'open-skin-fetch':
      openModal({ type: 'skin-fetch', width: '440px', username: '', busy: false, err: '' });
      break;
    case 'submit-skin-fetch':
      if (S.modal?.type === 'skin-fetch' && !S.modal.busy) {
        S.modal.busy = true; S.modal.err = ''; updateModalBody();
        try {
          const [cname, isSlim] = await invoke('fetch_skin_by_username_cmd', { username: S.modal.username || '' });
          closeModal();
          toast('success', `已导入正版玩家「${cname}」的皮肤`, isSlim ? 'Slim 纤细模型' : 'Classic 经典模型');
          await refreshLocal();
          S.cfg.skin_slim = !!isSlim;
          S.cfg.active_skin_name = cname;
          await saveCfg();
          const idx = S.skins.findIndex((s) => s.name.toLowerCase() === cname.toLowerCase());
          if (idx >= 0) { S.selectedSkinIdx = idx; S.skinTab = 'saved'; }
          if (S.page === 'skin') renderPage(false);
        } catch (e) {
          S.modal.busy = false; S.modal.err = String(e); updateModalBody();
        }
      }
      break;
    case 'clean-old-logs':
      if (S.storageBusy) break;
      S.storageBusy = true;
      if (S.modal?.type === 'storage-lens') updateModalBody();
      try {
        const [freed, cnt] = await invoke('clean_old_logs_cmd');
        toast('success', `已清理 ${cnt} 个日志/崩溃文件`, `释放 ${(freed / (1024 * 1024)).toFixed(2)} MB`);
        S.storageReport = await invoke('analyze_storage_cmd');
      } catch (e) { toast('error', '清理日志失败', String(e)); }
      S.storageBusy = false;
      if (S.modal?.type === 'storage-lens') updateModalBody();
      break;
    case 'storage-clear-cache':
      if (S.storageBusy) break;
      S.storageBusy = true;
      if (S.modal?.type === 'storage-lens') updateModalBody();
      try {
        const freed = await invoke('clear_disk_cache');
        S.cacheBytes = 0;
        resSearchCache.clear();
        resDetailCache.clear();
        toast('success', '磁盘与内存缓存已清理', `释放 ${(freed / (1024 * 1024)).toFixed(2)} MB`);
        S.storageReport = await invoke('analyze_storage_cmd');
      } catch (e) { toast('error', '清理缓存失败', String(e)); }
      S.storageBusy = false;
      if (S.modal?.type === 'storage-lens') updateModalBody();
      if (S.page === 'settings') renderPage(false);
      break;
    case 'lab-load-latest-crash': {
      const inst = S.selectedInstance();
      if (!inst) return toast('warn', '请先选择或安装一个游戏实例');
      try {
        const f = await invoke('load_latest_crash_cmd', { instanceId: inst.id });
        S.crashInput = f.content;
        S.crashReport = await invoke('analyze_crash_cmd', { raw: f.content });
        renderPage(false);
        toast('success', `已载入 ${f.file_name}`, `修改时间 ${f.modified_label}（已自动脱敏路径与令牌）`);
      } catch (e) { toast('warn', '未找到崩溃日志', String(e)); }
      break;
    }
    case 'copy-ai-crash-prompt': {
      const raw = S.modal?.type === 'crash' ? (S.modal.tail || '') : (S.crashInput || '');
      if (!raw.trim()) return toast('warn', '请先粘贴崩溃日志或点击「读取最新崩溃」');
      const inst = S.selectedInstance();
      try {
        const prompt = await invoke('build_ai_crash_prompt_cmd', { raw, instanceId: inst ? inst.id : '' });
        await navigator.clipboard.writeText(prompt).catch(() => {});
        toast('success', '已复制 AI 脱敏诊断提问包', '直接 Ctrl+V 粘贴到 ChatGPT / Claude / DeepSeek 即可精确定位');
      } catch (e) { toast('error', '生成提问包失败', String(e)); }
      break;
    }
    case 'export-mrpack': {
      const inst = S.selectedInstance(); if (!inst) break;
      try { const n = await invoke('export_instance_mrpack_cmd', { instanceId: inst.id, mcVersion: inst.mc_version }); if (n) toast('success', '整合包导出成功', `打包 ${n} 个文件`); }
      catch (e) { toast('error', '导出失败', String(e)); }
      break;
    }
    case 'pick-inst-icon': {
      const p = await invoke('pick_file_dialog', { title: '选择实例图标', filter: '图片 (*.png;*.jpg;*.jpeg;*.webp)|*.png;*.jpg;*.jpeg;*.webp' });
      if (p) {
        S.instProfile = S.instProfile || {};
        S.instProfile.custom_icon_path = p;
        S.instIconDataUrl = await invoke('read_wallpaper_data_url', { path: p }).catch(() => null);
        await saveInstanceProfileOnly();
        toast('success', '已更新实例自定义图标');
        const slot = document.getElementById('vs-content-slot');
        if (slot) slot.innerHTML = renderVsTabBody(S);
      }
      break;
    }
    case 'reset-inst-icon': {
      S.instProfile = S.instProfile || {};
      S.instProfile.custom_icon_path = '';
      S.instIconDataUrl = null;
      await saveInstanceProfileOnly();
      toast('info', '已恢复默认实例图标');
      const slot = document.getElementById('vs-content-slot');
      if (slot) slot.innerHTML = renderVsTabBody(S);
      break;
    }
    case 'set-update-channel': {
      S.instProfile = S.instProfile || {};
      if (S.instProfile.update_channel === val) break;
      S.instProfile.update_channel = val;
      const grp = document.querySelector('[data-seg="vs-channel"]');
      if (grp) {
        grp.querySelectorAll('.filter-chip').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, grp.parentElement);
      }
      await saveInstanceProfileOnly();
      break;
    }
    case 'toggle-vs-prof': {
      const k = btn.dataset.key;
      S.instProfile = S.instProfile || {};
      S.instProfile[k] = !S.instProfile[k];
      if (['fullscreen', 'maximize'].includes(k)) S.instProfile.custom_window = true;
      btn.classList.toggle('on', !!S.instProfile[k]);
      const box = btn.querySelector('.ios-check-box');
      if (box) box.innerHTML = S.instProfile[k] ? icon('check', 12) : '';
      saveInstanceProfileOnly();
      break;
    }
    case 'select-java': {
      if (S.page === 'version-settings') {
        S.instProfile = S.instProfile || {};
        S.instProfile.custom_java = true;
        S.instProfile.java_path = btn.dataset.path;
        await saveInstanceProfileOnly();
        const slot = document.getElementById('vs-content-slot');
        if (slot) slot.innerHTML = renderVsTabBody(S);
      } else {
        S.cfg.java_path = btn.dataset.path;
        await saveCfg();
      }
      break;
    }
    case 'auto-match-java': {
      const req = S.selectedInstance()?.required_java || 21;
      const found = S.javas.find((j) => j.major === req) || S.javas.find((j) => j.major >= req) || S.javas[0];
      if (found) {
        if (S.page === 'version-settings') {
          S.instProfile = S.instProfile || {};
          S.instProfile.custom_java = true;
          S.instProfile.java_path = found.path;
          await saveInstanceProfileOnly();
          const slot = document.getElementById('vs-content-slot');
          if (slot) slot.innerHTML = renderVsTabBody(S);
        } else {
          S.cfg.java_path = found.path;
          await saveCfg();
        }
        toast('success', `已匹配 Java ${found.major}`, found.path);
      } else toast('warn', `未找到 Java ${req}`, '请使用下方按钮下载 Adoptium JRE');
      break;
    }
    case 'browse-java': {
      const p = await invoke('pick_file_dialog', { title: '选择 javaw.exe', filter: 'Java (javaw.exe;java.exe)|javaw.exe;java.exe' });
      if (p) {
        if (S.page === 'version-settings') {
          S.instProfile = S.instProfile || {};
          S.instProfile.custom_java = true;
          S.instProfile.java_path = p;
          await saveInstanceProfileOnly();
          const slot = document.getElementById('vs-content-slot');
          if (slot) slot.innerHTML = renderVsTabBody(S);
        } else {
          S.cfg.java_path = p; await saveCfg(); await refreshLocal();
        }
      }
      break;
    }
    case 'install-adoptium': {
      const major = Number(val);
      runAdoptiumInstallTask(major);
      break;
    }
    case 'cycle-jvm-preset': {
      S.instProfile = S.instProfile || {};
      const cur = (S.instProfile.jvm_args || S.cfg.extra_jvm_args || '').trim();
      const next = !cur ? '-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200 -XX:+UnlockExperimentalVMOptions -XX:+DisableExplicitGC'
        : cur.includes('UseG1GC') ? '-XX:+UseZGC -XX:+ZGenerational' : '';
      S.instProfile.jvm_args = next;
      S.instProfile.custom_jvm_args = !!next;
      await saveInstanceProfileOnly();
      const inp = document.querySelector('[data-pbind="jvm_args"]');
      if (inp) inp.value = next;
      toast('info', '已切换当前实例 JVM 参数预设');
      break;
    }
    case 'upload-live-mclogs': uploadLiveLogs(); break;
    case 'upload-file-mclogs':
      toast('info', '正在上传日志到 mclo.gs...');
      try { const u = await invoke('upload_file_mclogs', { path: btn.dataset.path }); await navigator.clipboard.writeText(u).catch(() => {}); toast('success', '上传成功（已复制链接）', u); }
      catch (e) { toast('error', '上传失败', String(e)); }
      break;
    case 'copy-live-logs': await navigator.clipboard.writeText(S.launchLogs.join('\n')).catch(() => {}); toast('success', '已复制全部日志'); break;
    case 'save-live-logs': { const p = await invoke('save_live_logs_dialog'); if (p) toast('success', '日志已保存', p); break; }
    case 'clear-live-logs': await invoke('clear_live_logs'); S.launchLogs = []; renderPage(false); break;
    case 'toggle-log-err-only': {
      S.logErrorOnly = !S.logErrorOnly;
      btn.classList.toggle('active', S.logErrorOnly);
      btn.textContent = `仅看错误/警告：${S.logErrorOnly ? '开' : '关'}`;
      const box = document.getElementById('live-log-box');
      if (box) box.innerHTML = renderLaunchLogLines(S);
      break;
    }
    case 'toggle-log-autoscroll': {
      S.logAutoScroll = S.logAutoScroll === false;
      btn.classList.toggle('active', S.logAutoScroll);
      btn.textContent = `自动滚底：${S.logAutoScroll ? '开' : '关'}`;
      break;
    }
    case 'open-crash-lab':
      S.crashInput = S.modal?.tail || ''; closeModal(); S.activeLabTool = 'crash';
      S.crashReport = await invoke('analyze_crash_cmd', { raw: S.crashInput });
      await navigate('lab', true, true); break;

    // ── Lab & NCRE 620-Q (Real Enter/Back Transitions + In-Place Star!) ────
    case 'toggle-lab-fav': {
      const k = btn.dataset.key;
      const arr = S.cfg.favorite_lab_tools || [];
      const idx = arr.indexOf(k);
      const nowFav = idx < 0;
      if (nowFav) arr.push(k); else arr.splice(idx, 1);
      S.cfg.favorite_lab_tools = arr;
      saveCfg();
      if (btn.classList.contains('lab-star-btn')) {
        btn.classList.toggle('fav', nowFav);
        btn.innerHTML = icon('star', 17, '', nowFav ? 'currentColor' : 'none');
        if (S.labFavOnly) {
          const gs = document.getElementById('lab-grid-slot');
          if (gs) gs.innerHTML = renderLabGridCards(S);
        }
      } else {
        btn.classList.toggle('active', nowFav);
        btn.innerHTML = `${icon('star', 14, '', nowFav ? 'currentColor' : 'none')} ${nowFav ? '已加入常用收藏' : '收藏到常用'}`;
      }
      break;
    }
    case 'open-lab-tool': {
      const entering = !!val;
      S.activeLabTool = val;
      if (val === 'quiz') await ensureQuizBankLoaded();
      if (val === 'seed') S.computedUuid = await invoke('offline_uuid_cmd', { username: S.seedInput || 'Player' });
      if (val === 'nbt' && !S.nbtResult && S.worlds?.length) {
        S.nbtResult = await invoke('inspect_nbt_file_cmd', { path: `${S.worlds[0].path}\\level.dat` }).catch(() => null);
      }
      if (val === 'p2p') {
        S.p2pStatus = await invoke('p2p_status_cmd', { queryPeers: true }).catch(() => null);
        if (S.p2pStatus?.running) startP2pPeerPoller();
      }
      if (val === 'diff') {
        const valid = (S.instances || []).filter((i) => !i.is_broken);
        if (!S.diffLeftId && valid[0]) S.diffLeftId = valid[0].id;
        if (!S.diffRightId && valid[1]) S.diffRightId = valid[1].id;
        if (S.diffLeftId && S.diffRightId && S.diffLeftId !== S.diffRightId && !S.diffReport) {
          S.diffReport = await invoke('diff_instances_cmd', { leftId: S.diffLeftId, rightId: S.diffRightId }).catch(() => null);
        }
      }
      const rootSlot = document.getElementById('lab-root-slot');
      if (rootSlot) {
        if (entering) {
          playContentCrossfade(rootSlot, renderLabToolDetail(S), { offsetY: 24, fromScale: 0.985, enterMs: 260, leaveMs: 120, easing: EASE_SIDEBAR });
          requestAnimationFrame(() => syncSegmentedThumbs(false, rootSlot));
        } else {
          playContentCrossfade(rootSlot, renderLabList(S), { offsetY: -18, fromScale: 0.985, enterMs: 220, leaveMs: 160, easing: EASE_OUT });
          const st = rootSlot.querySelector('[data-stagger-host]');
          if (st) playStagger(st);
        }
      } else {
        renderPage(true);
      }
      break;
    }
    case 'lab-load-crash-file': {
      const txt = await invoke('read_text_file_dialog');
      if (txt) { S.crashInput = txt; S.crashReport = await invoke('analyze_crash_cmd', { raw: txt }); renderPage(false); }
      break;
    }
    case 'lab-sample-crash':
      S.crashInput = 'java.lang.UnsupportedClassVersionError: class file version 65.0\njava.lang.OutOfMemoryError: Java heap space\nIncompatible mod set! fabric-api missing';
      S.crashReport = await invoke('analyze_crash_cmd', { raw: S.crashInput }); renderPage(false); break;
    case 'lab-clear-crash': S.crashInput = ''; S.crashReport = null; renderPage(false); break;
    case 'lab-jvm-mode': S.labUseAikar = val === 'aikar'; S.labUseZgc = val === 'zgc'; renderPage(false); break;
    case 'lab-grad-preset':
      S.gradStart = btn.dataset.start || '#10B981';
      S.gradEnd = btn.dataset.end || '#3B82F6';
      renderPage(false);
      break;
    case 'apply-lab-jvm': S.cfg.extra_jvm_args = btn.dataset.text; await saveCfg(); toast('success', '已写入全局 JVM 参数'); break;
    case 'lab-text-clear': S.textEncIn = ''; S.textEncOut = ''; renderPage(false); break;
    case 'lab-text-swap': S.textEncIn = S.textEncOut || ''; S.textEncOut = ''; renderPage(false); break;
    case 'lab-text-op': {
      const src = S.textEncIn || '';
      try {
        if (val === 'b64e') S.textEncOut = btoa(unescape(encodeURIComponent(src)));
        else if (val === 'b64d') S.textEncOut = decodeURIComponent(escape(atob(src.trim())));
        else if (val === 'urle') S.textEncOut = encodeURIComponent(src);
        else if (val === 'urld') S.textEncOut = decodeURIComponent(src);
        else if (val === 'jsonp') S.textEncOut = JSON.stringify(JSON.parse(src), null, 2);
        else if (val === 'jsonm') S.textEncOut = JSON.stringify(JSON.parse(src));
      } catch (e) { S.textEncOut = '转换失败：' + e.message; }
      renderPage(false); break;
    }
    case 'ai-check-updates':
      S.aiToolsBusy = true; renderPage(false);
      S.aiTools = await invoke('probe_ai_tools_cmd', { checkUpdates: true });
      S.aiToolsBusy = false; toast('success', 'AI CLI 版本检测完成'); renderPage(false); break;
    case 'ai-launch':
      try { toast('success', '已启动终端', await invoke('launch_ai_tool_cmd', { key: btn.dataset.key })); }
      catch (e) { toast('error', '启动失败', String(e)); }
      break;
    case 'ai-install':
      try { toast('info', '已打开安装终端', await invoke('install_ai_tool_cmd', { key: btn.dataset.key })); }
      catch (e) { toast('error', '安装失败', String(e)); }
      break;
    case 'ai-update-all':
      for (const t of S.aiTools) {
        const curVer = t.version || t.local_version;
        if (t.installed && t.latest_version && t.latest_version !== curVer) invoke('install_ai_tool_cmd', { key: t.key }).catch(() => {});
      }
      toast('info', '已触发可更新工具升级'); break;
    case 'ai-create-shortcuts':
      try { const n = await invoke('create_ai_shortcuts_cmd'); toast('success', `已生成 ${n} 个桌面快捷方式`); }
      catch (e) { toast('error', '创建失败', String(e)); }
      break;

    // ── NCRE Quiz Actions ──────────────────────────────────────────────────
    case 'quiz-mode':
      S.quizMode = val; S.quizIndex = 0; S.quizSelectedOpt = null; S.quizShowRef = false; S.quizPyResult = null;
      if (val === 'code') {
        const cs = S.filteredQuizCodes();
        if (cs.length) S.quizCodeInput = cs[0].template || '';
      }
      renderPage(false); break;
    case 'quiz-cat': S.quizChoiceCat = val; S.quizIndex = 0; S.quizSelectedOpt = null; S.quizShuffleOrder = []; renderPage(false); break;
    case 'quiz-code-cat': {
      S.quizCodeCat = val; S.quizIndex = 0; S.quizPyResult = null; S.quizShowRef = false;
      const cs = S.filteredQuizCodes();
      S.quizCodeInput = cs.length ? (cs[0].template || '') : '';
      renderPage(false); break;
    }
    case 'quiz-toggle-shuffle':
      S.quizShuffle = !S.quizShuffle; S.quizIndex = 0; S.quizSelectedOpt = null; S.quizShuffleOrder = [];
      if (S.quizShuffle) S.rebuildQuizShuffle(S.filteredQuizChoices().length);
      renderPage(false); break;
    case 'quiz-toggle-wrong': S.quizWrongOnly = !S.quizWrongOnly; S.quizIndex = 0; S.quizSelectedOpt = null; S.quizShuffleOrder = []; renderPage(false); break;
    case 'quiz-toggle-real': S.quizRealOnly = !S.quizRealOnly; S.quizIndex = 0; S.quizSelectedOpt = null; S.quizShuffleOrder = []; renderPage(false); break;
    case 'quiz-restart':
      S.quizIndex = 0; S.quizSelectedOpt = null;
      if (S.quizShuffle) S.rebuildQuizShuffle(S.filteredQuizChoices().length);
      renderPage(false); break;
    case 'quiz-pick-opt': {
      if (S.quizSelectedOpt) break;
      const list = S.filteredQuizChoices();
      const q = S.currentChoiceQuestion(list);
      if (q) {
        S.quizSelectedOpt = val;
        const ok = val === (q.answer || '').toUpperCase();
        S.quizProgress = await invoke('record_quiz_choice_cmd', { questionId: q.id, ok });
        renderPage(false);
      }
      break;
    }
    case 'quiz-next':
      S.quizIndex++; S.quizSelectedOpt = null; S.quizPyResult = null; S.quizShowRef = false;
      if (S.quizMode === 'code') { const cs = S.filteredQuizCodes(); if (cs.length) S.quizCodeInput = cs[S.quizIndex % cs.length].template || ''; }
      renderPage(false); break;
    case 'quiz-prev':
      S.quizIndex = Math.max(0, S.quizIndex - 1); S.quizSelectedOpt = null; S.quizPyResult = null; S.quizShowRef = false;
      if (S.quizMode === 'code') { const cs = S.filteredQuizCodes(); if (cs.length) S.quizCodeInput = cs[S.quizIndex % cs.length].template || ''; }
      renderPage(false); break;
    case 'quiz-toggle-ref': S.quizShowRef = !S.quizShowRef; renderPage(false); break;
    case 'quiz-master': S.quizProgress = await invoke('toggle_code_mastered_cmd', { questionId: id }); renderPage(false); break;
    case 'quiz-run-py': {
      const cs = S.filteredQuizCodes();
      const curQ = cs.length ? cs[S.quizIndex % cs.length] : null;
      const expected = curQ ? (curQ.expected_output || curQ.expectedOutput || '') : '';
      S.quizPyRunning = true; renderPage(false);
      S.quizPyResult = await invoke('run_python_code_cmd', { code: S.quizCodeInput, stdinText: S.quizStdinInput, expectedOutput: expected });
      S.quizPyRunning = false;
      if (S.quizPyResult?.matched_expected === true && curQ) {
        if (!(S.quizProgress?.mastered_code_ids || []).includes(curQ.id)) S.quizProgress = await invoke('toggle_code_mastered_cmd', { questionId: curQ.id });
      }
      renderPage(false); break;
    }
    case 'quiz-rm-wrong': S.quizProgress = await invoke('remove_wrong_id_cmd', { questionId: id }); renderPage(false); break;
    case 'quiz-clear-wrong': S.quizProgress = await invoke('clear_wrong_book_cmd'); renderPage(false); break;
    case 'quiz-reset-all': {
      const [prog, bak] = await invoke('reset_quiz_progress_cmd');
      S.quizProgress = prog; toast('warn', '已重置刷题进度', bak ? `已备份至 ${bak}` : ''); renderPage(false); break;
    }
    case 'exam-start': startExam(); break;
    case 'exam-jump': if (S.examPaper) { S.examPaper.current_idx = Number(btn.dataset.idx); renderPage(false); } break;
    case 'exam-pick': if (S.examPaper && !S.examPaper.submitted) { S.examPaper.choice_answers[Number(btn.dataset.idx)] = val; renderPage(false); } break;
    case 'exam-rate': if (S.examPaper && !S.examPaper.submitted) { S.examPaper.code_self_rates[Number(btn.dataset.idx)] = Number(val); renderPage(false); } break;
    case 'exam-submit':
      if (S.examPaper && !S.examPaper.submitted) {
        if (examTimer) clearInterval(examTimer);
        const [paper, prog] = await invoke('submit_exam_paper_cmd', { paper: S.examPaper });
        S.examPaper = paper; S.quizProgress = prog;
        toast('success', `模拟考交卷：${(paper.choice_score + paper.code_score).toFixed(1)} / 100 分`);
        renderPage(false);
      }
      break;

    // ── Settings (All Non-Destructive In-Place Spring Controls!) ───────────
    case 'pick-game-path': {
      const p = await invoke('pick_folder_dialog', { description: '选择默认 Minecraft 目录 (.minecraft)' });
      if (p) { S.cfg.game_path = p; await saveCfg(); await refreshLocal(); }
      break;
    }
    case 'toggle-isolation': toggleCfgBool('version_isolation', btn, () => refreshLocal()); break;
    case 'set-theme': setThemeMode(val); break;
    case 'set-accent': {
      S.cfg.accent_color = val; S.cfg.follow_system_accent = false;
      applyTheme(S.cfg, S.osAccentHex);
      document.querySelectorAll('.accent-chip').forEach((c) => c.classList.toggle('active', c.dataset.val === val));
      document.querySelector('[data-act="toggle-sys-accent"]')?.classList.remove('on');
      saveCfg();
      break;
    }
    case 'apply-custom-accent':
      if (parseHex(S.cfg.custom_accent_hex)) {
        S.cfg.accent_color = 'custom'; S.cfg.follow_system_accent = false;
        applyTheme(S.cfg, S.osAccentHex);
        document.querySelectorAll('.accent-chip').forEach((c) => c.classList.remove('active'));
        document.querySelector('[data-act="toggle-sys-accent"]')?.classList.remove('on');
        saveCfg();
        toast('success', '已应用自定义强调色', S.cfg.custom_accent_hex);
      } else toast('error', 'HEX 格式无效', '请输入 6 位色值，如 #10B981');
      break;
    case 'toggle-sys-accent': toggleCfgBool('follow_system_accent', btn); break;
    case 'toggle-specular': toggleCfgBool('enable_specular_highlight', btn); break;
    case 'pick-bg-image': {
      const p = await invoke('pick_file_dialog', { title: '选择自定义背景壁纸', filter: '图片 (*.png;*.jpg;*.jpeg;*.webp)|*.png;*.jpg;*.jpeg;*.webp' });
      if (p) {
        S.cfg.background_image_path = p; await saveCfg();
        S.wallpaperDataUrl = await invoke('read_wallpaper_data_url', { path: p });
        applyWallpaperUrl(S.wallpaperDataUrl);
        renderPage(false);
      }
      break;
    }
    case 'clear-bg-image': ev.stopPropagation(); S.cfg.background_image_path = ''; S.wallpaperDataUrl = null; await saveCfg(); applyWallpaperUrl(null); renderPage(false); break;
    case 'set-dl-src': {
      S.cfg.download_source = val;
      const seg = document.querySelector('[data-seg="dl-src"]');
      if (seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, seg.parentElement);
      }
      saveCfg();
      break;
    }
    case 'toggle-mcim':
      resSearchCache.clear();
      resDetailCache.clear();
      toggleCfgBool('prefer_mcim_mirror', btn, () => {
        if (S.page === 'resources') {
          const mBtn = document.getElementById('res-mirror-btn');
          if (mBtn) mBtn.innerHTML = `${icon('globe', 14)} ${S.cfg.prefer_mcim_mirror ? 'MCIM 镜像' : '官方源'}`;
          updateResSourceSub();
          searchResources(true, true);
        }
      });
      break;
    case 'reset-modrinth-url': S.cfg.modrinth_api_url = ''; S.cfg.prefer_mcim_mirror = true; await saveCfg(); toast('success', '已恢复自动镜像路由'); renderPage(false); break;
    case 'toggle-auto-ram': toggleCfgBool('auto_memory', btn); break;
    case 'toggle-zgc': toggleCfgBool('use_generational_zgc', btn); break;
    case 'set-vis': {
      S.cfg.launcher_visibility = val;
      const seg = document.querySelector('[data-seg="vis"]');
      if (seg) {
        seg.querySelectorAll('.seg-btn').forEach((b) => b.classList.toggle('active', b.dataset.val === val));
        syncSegmentedThumbs(true, seg.parentElement);
      }
      saveCfg();
      break;
    }
    case 'toggle-show-log': toggleCfgBool('show_launch_log_on_start', btn); break;
    case 'toggle-privacy': toggleCfgBool('privacy_mode', btn); break;
    case 'set-lang':
      S.cfg.language = val;
      await saveCfg();
      renderAll(false);
      break;
    case 'toggle-hidden-page': {
      const arr = S.cfg.hidden_pages || [];
      const i = arr.indexOf(val);
      if (i >= 0) arr.splice(i, 1); else arr.push(val);
      S.cfg.hidden_pages = arr;
      btn.classList.toggle('active', !arr.includes(val));
      await saveCfg();
      renderNavRail(true);
      break;
    }
    case 'clear-cache':
      try { const freed = await invoke('clear_disk_cache'); S.cacheBytes = 0; toast('success', '磁盘缓存已清理', `释放 ${(freed / (1024 * 1024)).toFixed(2)} MB`); renderPage(false); }
      catch (e) { toast('error', '清理失败', String(e)); }
      break;
    case 'check-updates':
      S.updateChecking = true; renderPage(false);
      try {
        S.updateResult = await invoke('check_github_update');
        toast(S.updateResult.is_newer ? 'success' : 'info', S.updateResult.is_newer ? `发现新版本 ${S.updateResult.latest_tag}` : '已是最新版本');
      } catch (e) { toast('error', '检查更新失败', String(e)); }
      S.updateChecking = false; renderPage(false); break;
    case 'apply-app-update': {
      const u = S.updateResult;
      if (!u?.exe_download_url) return toast('warn', '未找到新版安装包直链');
      S.updateDownloading = true;
      S.updateProgress = { stage: '正在准备下载...', percent: 2, downloaded_mb: 0, total_mb: 0 };
      renderPage(false);
      try {
        const msg = await invoke('download_and_apply_update_cmd', {
          setupUrl: u.exe_download_url,
          sumsUrl: u.sums_download_url || null,
          versionTag: u.latest_tag || '',
          silent: false,
        });
        toast('success', '更新校验通过，已启动安装向导', msg);
      } catch (e) {
        toast('error', '安全热更失败', String(e));
      } finally {
        S.updateDownloading = false;
        renderPage(false);
      }
      break;
    }
  }
});

// Ear handle + 24px collapsed edge hit strip
document.getElementById('drawer-ear')?.addEventListener('click', toggleRightDrawer);
document.getElementById('drawer-edge-strip')?.addEventListener('click', () => {
  if (!S.rightDrawerOpen) toggleRightDrawer();
});

let p2pPollTimer = null;
function startP2pPeerPoller() {
  stopP2pPeerPoller();
  p2pPollTimer = setInterval(async () => {
    if (!S.p2pStatus?.running) { stopP2pPeerPoller(); return; }
    const st = await invoke('p2p_status_cmd', { queryPeers: S.page === 'lab' && S.activeLabTool === 'p2p' }).catch(() => null);
    if (!st) return;
    S.p2pStatus = st;
    if (!st.running) { stopP2pPeerPoller(); renderRightDrawer(false); }
    if (S.page === 'lab' && S.activeLabTool === 'p2p') {
      const slot = document.getElementById('lab-root-slot');
      if (slot) slot.innerHTML = renderLabToolDetail(S);
    }
  }, 3500);
}
function stopP2pPeerPoller() {
  if (p2pPollTimer) { clearInterval(p2pPollTimer); p2pPollTimer = null; }
}
async function openP2pTool() {
  S.activeLabTool = 'p2p';
  S.p2pStatus = await invoke('p2p_status_cmd', { queryPeers: true }).catch(() => null);
  await navigate('lab', true, true);
  if (S.p2pStatus?.running) startP2pPeerPoller();
}
async function openDiffTool() {
  S.activeLabTool = 'diff';
  const valid = (S.instances || []).filter((i) => !i.is_broken);
  if (!S.diffLeftId && valid[0]) S.diffLeftId = valid[0].id;
  if (!S.diffRightId && valid[1]) S.diffRightId = valid[1].id;
  if (S.diffLeftId && S.diffRightId && S.diffLeftId !== S.diffRightId) {
    S.diffReport = await invoke('diff_instances_cmd', { leftId: S.diffLeftId, rightId: S.diffRightId }).catch(() => null);
  }
  await navigate('lab', true, true);
}
async function openTelemetryModal() {
  openModal({ type: 'telemetry', width: '690px' });
  try {
    S.telemetryReport = await invoke('get_telemetry_report_cmd');
    if (S.modal?.type === 'telemetry') updateModalBody();
  } catch (e) { toast('error', '加载游玩洞察失败', String(e)); }
}
async function refreshFpsDoctor() {
  const inst = S.selectedInstance();
  try {
    S.fpsDoctorReport = await invoke('run_fps_doctor_cmd', { instanceId: inst ? inst.id : '' });
    if (S.modal?.type === 'fps-doctor') updateModalBody();
  } catch (e) { toast('warn', '帧率体检失败', String(e)); }
}
async function openFpsDoctorModal() {
  S.fpsDoctorReport = null;
  openModal({ type: 'fps-doctor', width: '690px' });
  await refreshFpsDoctor();
}
async function openStorageLensModal() {
  S.storageReport = null;
  openModal({ type: 'storage-lens', width: '690px' });
  try {
    S.storageReport = await invoke('analyze_storage_cmd');
    if (S.modal?.type === 'storage-lens') updateModalBody();
  } catch (e) { toast('error', '存储分析失败', String(e)); }
}
async function openRecipesModal() {
  const inst = S.selectedInstance();
  S.starterRecipes = [];
  openModal({ type: 'recipes', width: '720px' });
  try {
    S.starterRecipes = await invoke('list_starter_recipes_cmd', { instanceId: inst ? inst.id : '' });
    if (S.modal?.type === 'recipes') updateModalBody();
  } catch (e) { toast('error', '读取配方失败', String(e)); }
}
function openShareModal() {
  const curId = S.selectedInstance()?.id || '';
  if (S.shareExportResult && S.shareExportResult.instance_id && S.shareExportResult.instance_id !== curId) {
    S.shareExportResult = null;
  }
  S.shareTargetInst = curId;
  openModal({ type: 'share-code', width: '640px' });
}
async function openImporterModal() {
  S.impTargetInst = S.selectedInstance()?.id || '';
  S.extScanning = true;
  openModal({ type: 'importer', width: '680px' });
  S.extProfiles = await invoke('discover_external_profiles_cmd').catch(() => []);
  S.extScanning = false;
  if (S.modal?.type === 'importer') updateModalBody();
}
async function runExternalImport(srcDir) {
  const valid = (S.instances || []).filter((i) => !i.is_broken);
  const dstId = S.impTargetInst || S.selectedInstance()?.id || valid[0]?.id || '';
  if (!dstId || !srcDir || S.extImporting) return;
  S.extImporting = true;
  if (S.modal?.type === 'importer') updateModalBody();
  try {
    const sum = await invoke('import_external_profile_cmd', {
      srcGameDir: srcDir,
      dstInstanceId: dstId,
      includeMods: !!S.impMods,
      includeWorlds: !!S.impWorlds,
      includePacks: !!S.impPacks,
      includeConfigs: !!S.impConfigs,
    });
    toast('success', `已安全导入至 ${dstId}`, `模组 ${sum.mods_copied} · 存档 ${sum.worlds_copied} · 资源/光影 ${sum.packs_copied} · 配置 ${sum.configs_copied}`);
    await refreshLocal();
  } catch (e) {
    toast('error', '迁移导入失败', String(e));
  } finally {
    S.extImporting = false;
    if (S.modal?.type === 'importer') updateModalBody();
  }
}

async function resolvePickerDeps(modal) {
  if (!modal || modal.type !== 'install-picker') return;
  const targetInst = modal.instanceId || '';
  modal.depsLoading = true;
  updateModalBody();
  try {
    const resolved = await invoke('resolve_mod_deps_cmd', { depRefs: modal.deps || [], instanceId: targetInst });
    if (S.modal !== modal) return;
    modal.resolvedDeps = resolved || [];
    modal.selectedDepRefs = modal.resolvedDeps.filter((d) => !d.already_installed).map((d) => d.dep_ref);
  } catch (_) {}
  if (S.modal === modal) {
    modal.depsLoading = false;
    updateModalBody();
  }
}

function openServersModal() {
  openModal({ type: 'servers', width: '580px', newSrvName: '', newSrvAddr: '' });
  if ((S.cfg.favorite_servers || []).length) pingAllFavoriteServers();
}

async function pingAllFavoriteServers() {
  const favs = S.cfg.favorite_servers || [];
  if (!favs.length) return;
  S.serverBatchLoading = true;
  if (S.modal?.type === 'servers') updateModalBody();
  try {
    const res = await invoke('ping_servers_batch_cmd', { addresses: favs.map((f) => f.address) });
    for (const st of res || []) {
      S.serverBatchMap[(st.address || '').toLowerCase()] = st;
    }
  } catch (_) {}
  S.serverBatchLoading = false;
  if (S.modal?.type === 'servers') updateModalBody();
}

function formatSupportedMcRange(gameVersions) {
  if (!Array.isArray(gameVersions) || !gameVersions.length) return '';
  if (gameVersions.length <= 3) return gameVersions.join(' / ');
  return `${gameVersions[0]} ~ ${gameVersions[gameVersions.length - 1]} (${gameVersions.length} 个版本)`;
}

function mcMinorKey(v) {
  const m = String(v || '').trim().toLowerCase().match(/^(\d+\.\d+)/);
  return m ? m[1] : '';
}

function checkResourceCompat(inst, kind, gameVersions, loaders) {
  if (!inst || kind === 'modpack') return { ok: true, severity: 'ok', rank: 0, badge: '', reason: '' };
  const instMc = String(inst.mc_version || '').trim().toLowerCase();
  const instLoader = String(inst.loader || 'Vanilla').trim().toLowerCase();
  const gvList = Array.isArray(gameVersions) ? gameVersions.map((x) => String(x).trim()) : [];
  const gvLow = gvList.map((x) => x.toLowerCase());
  const ldLow = (Array.isArray(loaders) ? loaders : []).map((x) => String(x).trim().toLowerCase());
  const modLoaders = ldLow.filter((l) => ['fabric', 'forge', 'neoforge', 'quilt'].includes(l));

  // 1. Loader check (only for Mods declaring mod loaders)
  let loaderMismatch = false;
  if (kind === 'mod' && modLoaders.length > 0) {
    if (!modLoaders.includes(instLoader)) {
      loaderMismatch = true;
    }
  }

  // 2. Minecraft version check (for ALL resource kinds: Mod / ResourcePack / Shader / Datapack)
  let mcState = 'exact';
  if (gvLow.length > 0 && instMc) {
    if (gvLow.includes(instMc)) {
      mcState = 'exact';
    } else {
      const minor = mcMinorKey(instMc);
      const near = minor && gvLow.some((v) => mcMinorKey(v) === minor);
      mcState = near && kind !== 'mod' ? 'near' : 'mismatch';
    }
  }

  const rangeText = formatSupportedMcRange(gvList);
  if (loaderMismatch && mcState === 'mismatch') {
    return {
      ok: false, severity: 'mismatch', rank: 3, badge: '版本与加载器不匹配',
      reason: `所选实例「${inst.id}」(${inst.loader} · ${inst.mc_version}) 既不在该模组支持的加载器 (${modLoaders.join('/')}) 内，也不在声明的 MC 版本 (${rangeText}) 内。`,
    };
  }
  if (mcState === 'mismatch') {
    const kindLabel = kind === 'resourcepack' ? '资源包' : kind === 'shader' ? '光影' : kind === 'datapack' ? '数据包' : '模组';
    return {
      ok: false, severity: 'mismatch', rank: 2, badge: '版本不匹配',
      reason: `所选实例「${inst.id}」(MC ${inst.mc_version}) 不在该${kindLabel}声明的支持版本（${rangeText}）范围内，安装后游戏可能无法识别、材质错乱或启动报错。`,
    };
  }
  if (loaderMismatch) {
    return {
      ok: false, severity: 'mismatch', rank: 2, badge: '加载器不匹配',
      reason: `所选实例「${inst.id}」为 ${inst.loader}，而该模组仅支持 ${modLoaders.join(' / ')} 加载器。`,
    };
  }
  if (mcState === 'near') {
    return {
      ok: true, severity: 'warn', rank: 1, badge: '近似版本',
      reason: `所选实例为 MC ${inst.mc_version}，与该资源声明的版本（${rangeText}）同属大版本系列但非精确匹配，通常可用，若异常请更换精确版本。`,
    };
  }
  return { ok: true, severity: 'ok', rank: 0, badge: gvLow.length ? '兼容' : '', reason: '' };
}

function isCancelError(err) {
  return String(err || '').includes('下载已取消');
}

function dispatchRetryDownloadTask(task) {
  if (task.retryType === 'mod') runModDownloadTask(task.retryPayload);
  else if (task.retryType === 'instance') runInstanceInstallTask(task.retryPayload);
  else if (task.retryType === 'java') runAdoptiumInstallTask(task.retryPayload.major);
  else if (task.retryType === 'p2p') runP2pDownloadTask();
  else if (task.retryType === 'launch' && task.retryPayload?.id) {
    launchById(task.retryPayload.id, task.retryPayload.quickPlayServer, task.retryPayload.quickPlayWorld, true);
  }
}

// Helper: Reusable Mod, Instance, Adoptium JRE & EasyTier Download Tasks (supports Cancel & Retry!)
async function runModDownloadTask(payload) {
  const dlId = S.nextDlId++;
  S.downloadTasks.unshift({
    id: dlId, title: payload.title, subtitle: payload.filename, progress: 0.05,
    statusLabel: '下载中', detail: '正在连接镜像源...', speedLabel: '', done: false, failed: false, cancelled: false, cancelling: false,
    retryType: 'mod', retryPayload: payload,
  });
  renderTopbar();
  toast('info', `开始下载 ${payload.title}`, payload.filename);
  try {
    const resPath = await invoke('install_resource_file', { ...payload, dlId });
    const task = S.downloadTasks.find((t) => t.id === dlId);
    if (task) { task.done = true; task.cancelling = false; task.progress = 1; task.speedLabel = ''; task.statusLabel = '已完成'; task.detail = resPath; }
    toast('success', `已安装 ${payload.title}`, resPath);
    await refreshLocal();
  } catch (e) {
    const cancelled = isCancelError(e);
    const task = S.downloadTasks.find((t) => t.id === dlId);
    if (task) {
      task.done = true; task.cancelling = false; task.speedLabel = '';
      if (cancelled) { task.cancelled = true; task.failed = false; task.statusLabel = '已取消'; task.detail = '已取消并清理临时文件'; }
      else { task.failed = true; task.statusLabel = '失败'; task.detail = String(e); }
    }
    if (cancelled) toast('info', '已取消下载', payload.title);
    else toast('error', '下载失败', String(e));
  }
  renderTopbar(); if (S.page === 'downloads') renderPage(false);
}

async function runInstanceInstallTask(payload) {
  S.installingVanilla = true;
  const dlId = S.nextDlId++;
  S.downloadTasks.unshift({
    id: dlId, title: `安装 ${payload.mv.id} (${payload.kind})`, subtitle: payload.loaderVersion || 'Vanilla',
    progress: 0.05, statusLabel: '安装中', detail: '拉取核心 JSON / JAR / 库与资源索引...', speedLabel: '', done: false, failed: false, cancelled: false, cancelling: false,
    retryType: 'instance', retryPayload: payload,
  });
  renderTopbar();
  toast('info', `开始安装 ${payload.mv.id}`, payload.kind.toUpperCase());
  try {
    const newId = await invoke('install_instance_cmd', { ...payload, dlId });
    const t = S.downloadTasks.find((x) => x.id === dlId);
    if (t) { t.done = true; t.cancelling = false; t.progress = 1; t.speedLabel = ''; t.statusLabel = '已完成'; t.detail = `实例 ${newId} 安装成功`; }
    toast('success', '实例安装完成', newId);
    await refreshLocal();
  } catch (e) {
    const cancelled = isCancelError(e);
    const t = S.downloadTasks.find((x) => x.id === dlId);
    if (t) {
      t.done = true; t.cancelling = false; t.speedLabel = '';
      if (cancelled) { t.cancelled = true; t.failed = false; t.statusLabel = '已取消'; t.detail = '已取消实例安装并清理临时目录'; }
      else { t.failed = true; t.statusLabel = '失败'; t.detail = String(e); }
    }
    if (cancelled) toast('info', '已取消安装', `${payload.mv.id} (${payload.kind})`);
    else toast('error', '安装失败', String(e));
  } finally {
    S.installingVanilla = false; renderTopbar(); if (S.page === 'downloads' || S.page === 'loader-sel') renderPage(false);
  }
}

async function runP2pDownloadTask() {
  if (S.p2pDownloading) {
    toast('info', '正在下载 EasyTier 核心', '点击顶栏「下载中」可查看实时进度');
    return;
  }
  const dlId = S.nextDlId++;
  S.p2pDownloading = true;
  S.p2pDlId = dlId;
  S.p2pDlProgress = { stage: '正在连接 GitHub / 镜像源...', percent: 5 };
  S.downloadTasks.unshift({
    id: dlId,
    title: 'EasyTier P2P 联机核心',
    subtitle: 'Windows x64 免管理员组网内核 (~8 MB)',
    progress: 0.05,
    statusLabel: '下载中',
    detail: '正在查询 EasyTier 最新 Windows 核心...',
    speedLabel: '',
    done: false,
    failed: false,
    cancelled: false,
    cancelling: false,
    retryType: 'p2p',
    retryPayload: { p2p: true },
  });
  S.statusText = '正在下载 EasyTier 联机核心...';
  renderTopbar();
  if (S.page === 'downloads' || (S.page === 'lab' && S.activeLabTool === 'p2p')) renderPage(false);
  toast('info', '已加入下载队列：EasyTier 联机核心', '可在下载进度页或 P2P 面板随时查看进度或取消');
  try {
    const tag = await invoke('p2p_download_core_cmd', { dlId });
    const t = S.downloadTasks.find((x) => x.id === dlId);
    if (t) {
      t.done = true; t.cancelling = false; t.progress = 1; t.speedLabel = ''; t.statusLabel = '已完成';
      t.detail = `EasyTier ${tag} 已解压就绪`;
    }
    S.p2pStatus = await invoke('p2p_status_cmd', { queryPeers: false });
    toast('success', `EasyTier 核心 (${tag}) 安装成功`, '现在可以免管理员创建或加入 P2P 联机房间');
  } catch (e) {
    const cancelled = isCancelError(e);
    const t = S.downloadTasks.find((x) => x.id === dlId);
    if (t) {
      t.done = true; t.cancelling = false; t.speedLabel = '';
      if (cancelled) { t.cancelled = true; t.failed = false; t.statusLabel = '已取消'; t.detail = '已取消并清理临时文件'; }
      else { t.failed = true; t.statusLabel = '失败'; t.detail = String(e); }
    }
    if (cancelled) toast('info', '已取消 EasyTier 核心下载');
    else toast('error', '下载 EasyTier 失败', String(e));
  } finally {
    S.p2pDownloading = false;
    S.p2pDlId = null;
    if (!S.runningPid && S.statusText.startsWith('正在下载 EasyTier')) S.statusText = '准备就绪';
    renderTopbar();
    if (S.page === 'downloads' || (S.page === 'lab' && S.activeLabTool === 'p2p')) renderPage(false);
  }
}

async function runAdoptiumInstallTask(major, pendingFlight = null) {
  if (S.adoptiumInstalling) {
    toast('info', `正在下载 JRE ${S.adoptiumInstalling}`, '点击顶栏「下载中」可查看实时进度');
    return;
  }
  const dlId = S.nextDlId++;
  S.adoptiumInstalling = major;
  S.adoptiumDlId = dlId;
  S.downloadTasks.unshift({
    id: dlId,
    title: `Adoptium Temurin JRE ${major}`,
    subtitle: 'Windows x64 运行时 · 清华镜像优先 + 自动解压',
    progress: 0.02,
    statusLabel: '下载中',
    detail: `正在解析 Adoptium JRE ${major} 最快镜像源...`,
    speedLabel: '',
    done: false,
    failed: false,
    cancelled: false,
    cancelling: false,
    retryType: 'java',
    retryPayload: { major },
  });
  S.statusText = `正在下载 JRE ${major}...`;
  renderTopbar();
  if (S.page === 'downloads' || S.page === 'settings') renderPage(false);
  else if (S.page === 'version-settings') {
    const slot = document.getElementById('vs-content-slot');
    if (slot) slot.innerHTML = renderVsTabBody(S);
  }
  toast('info', `已加入下载队列：Adoptium JRE ${major}`, '可在顶栏「下载中」或下载进度页查看实时速度与百分比');
  try {
    const javaPath = await invoke('install_adoptium_java_cmd', { major, dlId });
    const t = S.downloadTasks.find((x) => x.id === dlId);
    if (t) {
      t.done = true;
      t.cancelling = false;
      t.progress = 1;
      t.speedLabel = '';
      t.statusLabel = '已完成';
      t.detail = `已安装至 ${javaPath}`;
    }
    toast('success', `JRE ${major} 安装完成`, javaPath);
    await refreshLocal();
    if (pendingFlight) {
      const check = await invoke('pre_launch_flight_check_cmd', { instanceId: pendingFlight.id }).catch(() => null);
      if (check?.can_launch_clean) {
        launchById(pendingFlight.id, pendingFlight.quickPlayServer, pendingFlight.quickPlayWorld, true);
      } else if (check) {
        openModal({ type: 'flight-check', width: '560px', report: check });
      }
    }
  } catch (e) {
    const cancelled = isCancelError(e);
    const t = S.downloadTasks.find((x) => x.id === dlId);
    if (t) {
      t.done = true;
      t.cancelling = false;
      t.speedLabel = '';
      if (cancelled) {
        t.cancelled = true;
        t.failed = false;
        t.statusLabel = '已取消';
        t.detail = '已取消并清理临时文件';
      } else {
        t.failed = true;
        t.statusLabel = '失败';
        t.detail = String(e);
      }
    }
    if (cancelled) toast('info', `已取消 JRE ${major} 下载`);
    else toast('error', `JRE ${major} 下载失败`, String(e));
  } finally {
    S.adoptiumInstalling = null;
    S.adoptiumDlId = null;
    if (!S.runningPid && S.statusText.startsWith('正在下载 JRE')) S.statusText = '准备就绪';
    renderTopbar();
    if (S.page === 'downloads' || S.page === 'settings') renderPage(false);
    else if (S.page === 'version-settings') {
      const slot = document.getElementById('vs-content-slot');
      if (slot) slot.innerHTML = renderVsTabBody(S);
    }
  }
}

function updateVsRamVisual(mb) {
  const numInp = document.getElementById('vs-ram-num-input');
  if (numInp && document.activeElement !== numInp) numInp.value = String(mb);
  const gbEl = document.getElementById('vs-ram-alloc-gb');
  if (gbEl) gbEl.textContent = `游戏分配 ${(mb / 1024).toFixed(1)} GB`;
  const barEl = document.getElementById('vs-ram-alloc-bar');
  if (barEl) {
    const totalMb = Math.max(4096, S.totalRamMb || 16384);
    const usedPct = Math.min(82, ((S.usedRamMb || 4096) / totalMb) * 100);
    barEl.style.width = `${Math.min(100 - usedPct, (mb / totalMb) * 100).toFixed(1)}%`;
  }
}

function syncGradPreviewInPlace() {
  const css = `linear-gradient(${Math.round(S.gradAngle)}deg, ${S.gradStart}, ${S.gradEnd})`;
  const xaml = `<LinearGradientBrush StartPoint="0,0" EndPoint="1,0"><GradientStop Color="${S.gradStart}" Offset="0"/><GradientStop Color="${S.gradEnd}" Offset="1"/></LinearGradientBrush>`;
  const mini = `<gradient:${S.gradStart}:${S.gradEnd}>${S.gradText}</gradient>`;
  const prev = document.getElementById('lab-grad-preview');
  if (prev) { prev.textContent = S.gradText || 'Tsuru Launcher'; prev.style.background = css; prev.style.webkitBackgroundClip = 'text'; }
  const ang = document.getElementById('lab-grad-angle-val');
  if (ang) ang.textContent = `${Math.round(S.gradAngle)}°`;
  const act = document.getElementById('lab-grad-actions');
  if (act) {
    const btns = act.querySelectorAll('button');
    if (btns[0]) btns[0].dataset.text = mini;
    if (btns[1]) btns[1].dataset.text = `background: ${css};`;
    if (btns[2]) btns[2].dataset.text = xaml;
  }
}

function syncColorPreviewInPlace(sourceEl = null) {
  const rgb = parseHex(S.colorHex) || [16, 185, 129];
  const [h, s, l] = rgbToHsl(...rgb);
  const hexNorm = '#' + rgb.map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase();
  const rgbStr = `rgb(${rgb[0]}, ${rgb[1]}, ${rgb[2]})`;
  const hslStr = `hsl(${Math.round(h)}, ${Math.round(s)}%, ${Math.round(l)}%)`;
  const sw = document.getElementById('lab-color-swatch');
  if (sw) { sw.style.background = hexNorm; sw.style.boxShadow = `0 8px 24px ${hexNorm}55`; }
  document.querySelectorAll('[data-bind="colorHex"]').forEach((inp) => { if (inp !== sourceEl) inp.value = hexNorm; });
  const rEl = document.querySelector('[data-bind="colorR"]'); if (rEl && rEl !== sourceEl) rEl.value = String(rgb[0]);
  const gEl = document.querySelector('[data-bind="colorG"]'); if (gEl && gEl !== sourceEl) gEl.value = String(rgb[1]);
  const bEl = document.querySelector('[data-bind="colorB"]'); if (bEl && bEl !== sourceEl) bEl.value = String(rgb[2]);
  const row = document.getElementById('lab-color-copy-row');
  if (row) {
    const bs = row.querySelectorAll('button');
    if (bs[0]) { bs[0].dataset.text = hexNorm; bs[0].textContent = hexNorm; }
    if (bs[1]) { bs[1].dataset.text = rgbStr; bs[1].textContent = rgbStr; }
    if (bs[2]) { bs[2].dataset.text = hslStr; bs[2].textContent = hslStr; }
  }
}

// Input & Live Slider Bindings
document.addEventListener('input', async (ev) => {
  const el = ev.target;
  // Ctrl+K Palette search updates ONLY the rows slot — ZERO popup re-bounce!
  if (el.id === 'palette-input') {
    S.paletteQuery = el.value;
    S.paletteIdx = 0;
    updatePaletteListOnly();
    return;
  }
  if (el.dataset.mbind && S.modal) { S.modal[el.dataset.mbind] = el.value; return; }
  if (el.dataset.examCode !== undefined && S.examPaper) { S.examPaper.code_answers[Number(el.dataset.examCode)] = el.value; return; }

  // Per-instance Version Settings bindings (zero cross-instance pollution!)
  if (el.dataset.pbind) {
    const k = el.dataset.pbind;
    const v = el.value;
    S.instProfile = S.instProfile || {};
    if (['width', 'height', 'hook_timeout_secs', 'max_ram_mb'].includes(k)) {
      const n = Number(v) || 0;
      S.instProfile[k] = n;
      if (k === 'width' || k === 'height') S.instProfile.custom_window = true;
      if (k === 'max_ram_mb') {
        S.instProfile.custom_memory = true;
        const sl = document.querySelector('[data-slider="vs_max_ram_mb"]');
        if (sl && n >= 1024) { sl.value = String(n); updateSliderPct(sl); }
        if (n >= 512) updateVsRamVisual(n);
      }
    } else {
      S.instProfile[k] = v;
      if (k === 'window_title') S.instProfile.custom_window = true;
      if (k === 'java_path') S.instProfile.custom_java = !!v.trim();
      if (k === 'jvm_args') S.instProfile.custom_jvm_args = !!v.trim();
      if (k === 'env_vars') S.instProfile.custom_env_vars = !!v.trim();
      if (k === 'pre_launch_cmd' || k === 'post_exit_cmd') S.instProfile.custom_hooks = true;
    }
    return;
  }

  if (el.dataset.slider) {
    updateSliderPct(el);
    const k = el.dataset.slider;
    const v = Number(el.value);
    if (k === 'background_opacity_pct') { S.cfg.background_opacity = v / 100; applyTheme(S.cfg, S.osAccentHex); }
    else if (k === 'glass_transparency_pct') { S.cfg.glass_transparency = v / 100; applyTheme(S.cfg, S.osAccentHex); }
    else if (k === 'background_blur') { S.cfg.background_blur = v; applyTheme(S.cfg, S.osAccentHex); }
    else if (k === 'max_ram_mb') { S.cfg.max_ram_mb = v; }
    else if (k === 'vs_max_ram_mb') {
      S.instProfile = S.instProfile || {};
      S.instProfile.custom_memory = true;
      S.instProfile.max_ram_mb = v;
      updateVsRamVisual(v);
      return;
    }
    else if (k === 'max_download_threads') { S.cfg.max_download_threads = v; }
    else if (k === 'labRamMb') {
      S.labRamMb = v;
      const args = computeLabJvmArgs(S);
      const rv = document.getElementById('lab-jvm-ram-val');
      if (rv) rv.textContent = `${v} MB (${(v / 1024).toFixed(1)} GB)`;
      const out = document.getElementById('lab-jvm-output');
      if (out) out.textContent = args;
      const cp = document.getElementById('lab-jvm-copy'); if (cp) cp.dataset.text = args;
      const ap = document.getElementById('lab-jvm-apply'); if (ap) ap.dataset.text = args;
      return;
    }
    else if (k === 'gradAngle') { S.gradAngle = v; syncGradPreviewInPlace(); return; }
    else if (k === 'circleRadius') {
      S.circleRadius = v;
      const rv = document.getElementById('lab-circle-r-val'); if (rv) rv.textContent = `${v} 格`;
      const sl = document.getElementById('lab-circle-slot'); if (sl) sl.innerHTML = renderCircleBlueprintHtml(S);
      return;
    }
    else if (k === 'opt_render_distance' && S.vsGameOptions) {
      S.vsGameOptions.render_distance = v;
      const lb = document.getElementById('opt-rd-val'); if (lb) lb.textContent = `${v} 区块`;
      return;
    }
    else if (k === 'opt_simulation_distance' && S.vsGameOptions) {
      S.vsGameOptions.simulation_distance = v;
      const lb = document.getElementById('opt-sd-val'); if (lb) lb.textContent = `${v} 区块`;
      return;
    }
    else if (k === 'opt_max_fps' && S.vsGameOptions) {
      S.vsGameOptions.max_fps = v;
      const lb = document.getElementById('opt-fps-val'); if (lb) lb.textContent = v >= 260 ? '无限制' : `${v} FPS`;
      return;
    }
    else if (k === 'opt_gamma_pct' && S.vsGameOptions) {
      S.vsGameOptions.gamma = v / 100;
      const lb = document.getElementById('opt-gamma-val'); if (lb) lb.textContent = `${v}%`;
      return;
    }
    else if (k === 'opt_fov_degrees' && S.vsGameOptions) {
      S.vsGameOptions.fov_degrees = v;
      const lb = document.getElementById('opt-fov-val'); if (lb) lb.textContent = `${v}°`;
      return;
    }
    const labelSpan = el.parentElement?.querySelector('.mono');
    if (labelSpan && labelSpan.tagName !== 'INPUT') {
      labelSpan.textContent = k.endsWith('pct') ? `${v}%` : k === 'background_blur' ? `${v} px` : k === 'max_ram_mb' ? `${v} MB` : `${v} 线程`;
    }
    return;
  }

  if (el.dataset.bind) {
    const k = el.dataset.bind;
    const v = el.value;
    if (k in S.cfg) {
      S.cfg[k] = ['window_width', 'window_height', 'hook_timeout_secs', 'max_ram_mb'].includes(k) ? (Number(v) || 0) : v;
      if (k === 'custom_accent_hex') {
        document.querySelectorAll('[data-bind="custom_accent_hex"]').forEach((inp) => {
          if (inp !== el && (inp.type !== 'color' || parseHex(v))) inp.value = v;
        });
      }
    } else if (k === 'colorR' || k === 'colorG' || k === 'colorB') {
      const rgb = parseHex(S.colorHex) || [16, 185, 129];
      const n = Math.max(0, Math.min(255, parseInt(v, 10) || 0));
      if (k === 'colorR') rgb[0] = n; else if (k === 'colorG') rgb[1] = n; else rgb[2] = n;
      S.colorHex = '#' + rgb.map((x) => x.toString(16).padStart(2, '0')).join('').toUpperCase();
      syncColorPreviewInPlace(el);
    } else if (k === 'colorHex') {
      S.colorHex = v;
      if (parseHex(v)) syncColorPreviewInPlace(el);
    } else if (k === 'gradText' || k === 'gradStart' || k === 'gradEnd') {
      S[k] = v;
      if (k === 'gradStart' || k === 'gradEnd') {
        document.querySelectorAll(`[data-bind="${k}"]`).forEach((inp) => {
          if (inp !== el && (inp.type !== 'color' || parseHex(v))) inp.value = v;
        });
      }
      syncGradPreviewInPlace();
    } else {
      S[k] = v;
      if (k === 'wizardCustomName') {
        const prevEl = document.getElementById('wiz-path-preview');
        if (prevEl) {
          const baseDir = S.cfg.game_path || '.minecraft';
          const tp = maskPath(
            S.wizardDirMode === 1
              ? `${baseDir}\\versions\\${v.trim() || S.wizardMc?.id || '<版本名>'}`
              : baseDir,
            S.cfg.privacy_mode
          );
          prevEl.textContent = `安装路径：${tp}`;
          prevEl.title = tp;
        }
      } else if (k === 'nbtFilter') {
        const slot = document.getElementById('nbt-tree-slot');
        if (slot && S.nbtResult?.root) {
          slot.innerHTML = renderNbtTreeNode(S.nbtResult.root, v, 0) || '<div style="padding:16px;text-align:center;color:var(--t3)">没有匹配该关键词的 NBT 节点</div>';
        }
      } else if (k === 'coordsX' || k === 'coordsZ') {
        const slot = document.getElementById('lab-coords-slot');
        if (slot) slot.innerHTML = renderCoordsReadoutHtml(S);
      } else if (k === 'labSearch') {
        const gs = document.getElementById('lab-grid-slot');
        if (gs) gs.innerHTML = renderLabGridCards(S);
      } else if (k === 'instanceSearch') {
        const ls = document.getElementById('download-list-slot');
        if (ls) ls.innerHTML = renderDownloadList(S);
      } else if (k === 'vsSelectorSearch') {
        const ls = document.getElementById('vs-selector-list-slot');
        if (ls) ls.innerHTML = renderVersionSelectorList(S);
      } else if (k === 'vsModSearch') {
        const slot = document.getElementById('vs-content-slot');
        if (slot) {
          const pos = el.selectionStart;
          slot.innerHTML = renderVsTabBody(S);
          requestAnimationFrame(() => syncSegmentedThumbs(false, slot));
          const ref = document.querySelector('[data-bind="vsModSearch"]');
          if (ref) { ref.focus(); try { ref.setSelectionRange(pos, pos); } catch (_) {} }
        }
      } else if (k === 'vsCfgSearch') {
        const slot = document.getElementById('vs-content-slot');
        if (slot) {
          const pos = el.selectionStart;
          slot.innerHTML = renderVsTabBody(S);
          requestAnimationFrame(() => syncSegmentedThumbs(false, slot));
          const ref = document.querySelector('[data-bind="vsCfgSearch"]');
          if (ref) { ref.focus(); try { ref.setSelectionRange(pos, pos); } catch (_) {} }
        }
      } else if (k === 'p2pInviteInput') {
        const seq = ++p2pPrevSeq;
        const pos = el.selectionStart;
        const trimmed = (v || '').trim();
        const prev = !trimmed
          ? null
          : await invoke('p2p_preview_invite_cmd', { inviteCode: trimmed }).catch(() => null);
        if (seq !== p2pPrevSeq) return;
        S.p2pInvitePreview = prev;
        const slot = document.getElementById('lab-root-slot');
        if (slot && S.page === 'lab' && S.activeLabTool === 'p2p') {
          slot.innerHTML = renderLabToolDetail(S);
          requestAnimationFrame(() => syncSegmentedThumbs(false, slot));
          const ref = document.querySelector('[data-bind="p2pInviteInput"]');
          if (ref) { ref.focus(); try { ref.setSelectionRange(pos, pos); } catch (_) {} }
        }
      } else if (k === 'shareImportInput') {
        const seq = ++sharePrevSeq;
        const pos = el.selectionStart;
        const trimmed = (v || '').trim();
        const prev = !trimmed
          ? null
          : await invoke('preview_instance_share_code_cmd', { code: trimmed }).catch(() => null);
        if (seq !== sharePrevSeq) return;
        S.shareImportPreview = prev;
        if (S.modal?.type === 'share-code') {
          updateModalBody();
          const ref = document.querySelector('[data-bind="shareImportInput"]');
          if (ref) { ref.focus(); try { ref.setSelectionRange(pos, pos); } catch (_) {} }
        }
      } else if (k === 'logSearch') {
        const box = document.getElementById('live-log-box');
        if (box) box.innerHTML = renderLaunchLogLines(S);
      } else if (k === 'crashInput') {
        const seq = ++crashSeq;
        const rep = await invoke('analyze_crash_cmd', { raw: v });
        if (seq !== crashSeq) return;
        S.crashReport = rep;
        const slot = document.getElementById('lab-crash-result');
        if (slot) slot.innerHTML = renderCrashResultsHtml(S);
      } else if (k === 'seedInput') {
        const seq = ++seedSeq;
        const trimmed = (v || '').trim();
        let seedNum = '0';
        if (/^-?\d+$/.test(trimmed)) seedNum = trimmed;
        else if (trimmed.length > 0) {
          let h = 0;
          for (let i = 0; i < trimmed.length; i++) h = (Math.imul(31, h) + trimmed.charCodeAt(i)) | 0;
          seedNum = String(h);
        }
        const snEl = document.getElementById('lab-seed-num'); if (snEl) snEl.textContent = seedNum;
        const scEl = document.getElementById('lab-seed-num-copy'); if (scEl) scEl.dataset.text = seedNum;
        const uuid = await invoke('offline_uuid_cmd', { username: v || 'Player' });
        if (seq !== seedSeq) return;
        S.computedUuid = uuid;
        const uEl = document.getElementById('lab-seed-uuid'); if (uEl) uEl.textContent = uuid;
        const ucEl = document.getElementById('lab-seed-uuid-copy'); if (ucEl) ucEl.dataset.text = uuid;
      } else if (k === 'detailVerFilter') {
        const pos = el.selectionStart;
        const slot = document.getElementById('detail-tab-slot');
        if (slot) slot.innerHTML = renderResourceDetailTabBody(S);
        const refocus = document.querySelector('[data-bind="detailVerFilter"]');
        if (refocus) { refocus.focus(); try { refocus.setSelectionRange(pos, pos); } catch (_) {} }
      } else if (k === 'resourceCatSearch') {
        const pos = el.selectionStart;
        renderRightDrawer(false);
        const refocus = document.querySelector('[data-bind="resourceCatSearch"]');
        if (refocus) { refocus.focus(); try { refocus.setSelectionRange(pos, pos); } catch (_) {} }
      }
    }
  }
});

// Commit saves on change
document.addEventListener('change', (ev) => {
  const el = ev.target;
  if (el.dataset.pbind) {
    if (el.dataset.pbind === 'max_ram_mb') {
      const maxS = Math.max(8192, Math.min(32768, S.totalRamMb || 16384));
      const clamped = Math.max(1024, Math.min(maxS, Number(el.value) || 4096));
      S.instProfile.max_ram_mb = clamped;
      el.value = String(clamped);
      const sl = document.querySelector('[data-slider="vs_max_ram_mb"]');
      if (sl) { sl.value = String(clamped); updateSliderPct(sl); }
      updateVsRamVisual(clamped);
    }
    saveInstanceProfileOnly();
    return;
  }
  if (el.dataset.slider === 'vs_max_ram_mb') { saveInstanceProfileOnly(); return; }
  if (el.dataset.slider && ['background_opacity_pct', 'glass_transparency_pct', 'background_blur', 'max_ram_mb', 'max_download_threads'].includes(el.dataset.slider)) {
    saveCfg();
  }
  if (el.dataset.bind && (el.dataset.bind in S.cfg)) saveCfg();
});

// Keyboard Shortcuts (Ctrl+K, Ctrl+B, Ctrl+1..6, Alt+Left/Right, F12, Esc)
document.addEventListener('keydown', (ev) => {
  if (ev.key === 'Enter' && ev.target?.dataset?.enter) {
    const act = ev.target.dataset.enter;
    if (act === 'search-resources') {
      S.resourcePage = 0;
      if (S.resourceQuery?.trim()) S.resourceExpandedAll = true;
      searchResources(true);
    }
    else if (act === 'ping-server') document.querySelector('[data-act="ping-server"]')?.click();
    return;
  }
  if (S.paletteOpen) {
    if (ev.key === 'Escape') { closePalette(); return; }
    const len = Math.min(14, buildPaletteItems().length);
    if (ev.key === 'ArrowDown' && len) { ev.preventDefault(); S.paletteIdx = (S.paletteIdx + 1) % len; updatePaletteListOnly(); return; }
    if (ev.key === 'ArrowUp' && len) { ev.preventDefault(); S.paletteIdx = (S.paletteIdx - 1 + len) % len; updatePaletteListOnly(); return; }
    if (ev.key === 'Enter' && len) { ev.preventDefault(); const it = buildPaletteItems()[S.paletteIdx]; closePalette(); if (it) it.run(); return; }
  }
  const inEditable = ev.target && (ev.target.tagName === 'INPUT' || ev.target.tagName === 'TEXTAREA' || ev.target.isContentEditable);
  if (ev.ctrlKey && !ev.altKey) {
    const k = ev.key.toLowerCase();
    if (k === 'k') { ev.preventDefault(); S.paletteOpen ? closePalette() : openPalette(); return; }
    if (k === '/' && !inEditable) { ev.preventDefault(); S.modal?.type === 'shortcuts' ? closeModal() : openModal({ type: 'shortcuts', width: '540px' }); return; }
    if (k === 'b' && !inEditable && !S.modal) { ev.preventDefault(); toggleRightDrawer(); return; }
    const numMap = { '1': 'home', '2': 'resources', '3': 'download', '4': 'skin', '5': 'lab', '6': 'settings' };
    if (numMap[k] && !inEditable && !S.modal) { ev.preventDefault(); navigate(numMap[k]); return; }
  }
  if (!inEditable && !S.modal && ev.altKey && ev.key === 'ArrowLeft') { ev.preventDefault(); if (S.navCursor > 0) { S.navCursor--; navigate(S.navHistory[S.navCursor], false); } return; }
  if (!inEditable && !S.modal && ev.altKey && ev.key === 'ArrowRight') { ev.preventDefault(); if (S.navCursor + 1 < S.navHistory.length) { S.navCursor++; navigate(S.navHistory[S.navCursor], false); } return; }
  if (S.modal?.type === 'gallery-lightbox' && S.modal.items?.length > 1) {
    if (ev.key === 'ArrowLeft') { ev.preventDefault(); S.modal.idx = (S.modal.idx - 1 + S.modal.items.length) % S.modal.items.length; updateModalBody(); return; }
    if (ev.key === 'ArrowRight') { ev.preventDefault(); S.modal.idx = (S.modal.idx + 1) % S.modal.items.length; updateModalBody(); return; }
  }
  if (ev.key === '?' && !inEditable && !S.paletteOpen) {
    ev.preventDefault();
    S.modal?.type === 'shortcuts' ? closeModal() : openModal({ type: 'shortcuts', width: '540px' });
    return;
  }
  if (ev.key === 'F12' && !S.modal) { ev.preventDefault(); navigate('settings'); return; }
  if (ev.key === 'Escape') {
    if (activeGlassDd) closeGlassDd();
    else if (S.modal) closeModal();
    else if (S.notifOpen) closeNotifs();
    else if (S.accountDropdownOpen) {
      S.accountDropdownOpen = false;
      document.querySelector('#right-drawer-inner .acc-dropdown-wrap')?.classList.remove('open');
      document.querySelector('#right-drawer-inner .acc-chevron')?.classList.remove('open');
    }
  }
});

// Close glass dropdown if outer container scrolls
document.addEventListener('scroll', (ev) => {
  if (activeGlassDd && !ev.target?.closest?.('.glass-dd-menu')) closeGlassDd(true);
}, true);

// Resync thumbs on window resize
window.addEventListener('resize', () => {
  closeGlassDd(true);
  syncSegmentedThumbs(false);
  const slider = document.getElementById('nav-slider');
  const activeBtn = document.querySelector('#nav-items .nav-btn.active');
  if (slider && activeBtn) animateNavSlider(slider, activeBtn, false);
});

// ── Live Rust Backend Events (Log Stream, Crash Exit, Smooth Drop Fade) ──────
async function setupListeners() {
  await listen('launch-log', ({ payload }) => {
    if (payload.pid > 0 && !exitedPids.has(payload.pid)) {
      S.runningPid = payload.pid;
    }
    S.launchLogs.push(...(payload.lines || []));
    if (S.launchLogs.length > 3000) S.launchLogs.splice(0, S.launchLogs.length - 3000);
    if (S.page === 'logs') {
      const box = document.getElementById('live-log-box');
      if (box) {
        box.innerHTML = renderLaunchLogLines(S);
        if (S.logAutoScroll !== false) box.scrollTop = box.scrollHeight;
      }
      const sub = document.getElementById('log-count-sub');
      if (sub) sub.textContent = `共 ${S.launchLogs.length} 行 · ${S.runningPid ? `进程运行中 (PID ${S.runningPid})` : (S.launching ? '正在准备启动与补全文件...' : '等待启动实例')}`;
      const pidEl = document.getElementById('log-pid-badge');
      if (pidEl) pidEl.textContent = S.runningPid ? `PID ${S.runningPid}` : (S.launching ? 'PREPARING' : 'IDLE');
    }
  });
  await listen('config-updated', ({ payload }) => {
    if (payload && typeof payload === 'object') {
      S.cfg = payload;
      renderRightDrawer(false);
      if (S.page === 'home' && !S.cfg.home_minimal) {
        const slot = document.getElementById('home-content-slot');
        if (slot) slot.innerHTML = renderHomeInner(S);
      }
    }
  });
  await listen('install-progress', ({ payload }) => {
    if (!payload) return;
    const activeTask = S.downloadTasks.find((t) => !t.done && t.retryType === 'instance');
    if (activeTask) {
      activeTask.progress = Math.max(0.05, Math.min(1, (payload.progress || 20) / 100));
      activeTask.detail = payload.stage || activeTask.detail;
      if (S.page === 'downloads') renderPage(false);
    }
  });
  await listen('update-progress', ({ payload }) => {
    if (!payload) return;
    S.updateProgress = payload;
    if (S.page === 'settings') renderPage(false);
  });
  await listen('p2p-dl-progress', ({ payload }) => {
    if (!payload) return;
    S.p2pDlProgress = payload;
    if (S.page === 'lab' && S.activeLabTool === 'p2p') {
      const stEl = document.getElementById('p2p-dl-stage');
      const pcEl = document.getElementById('p2p-dl-pct');
      const flEl = document.getElementById('p2p-dl-fill');
      if (stEl && pcEl && flEl) {
        stEl.textContent = payload.stage || '正在下载 EasyTier...';
        pcEl.textContent = `${payload.percent || 0}%`;
        flEl.style.width = `${payload.percent || 0}%`;
      } else {
        renderPage(false);
      }
    }
  });
  await listen('batch-progress', ({ payload }) => {
    if (!payload) return;
    S.batchProgress = payload;
    if (S.modal?.type === 'recipes' || S.modal?.type === 'share-code') updateModalBody();
  });
  await listen('dl-progress', ({ payload }) => {
    if (!payload) return;
    let t = S.downloadTasks.find((x) => x.id === payload.dl_id && !x.done);
    let autoCreated = false;
    if (!t && payload.auto_title) {
      // Auto-register on-demand tasks (e.g. pre-launch missing core repair) ONLY when repair is actually needed!
      const launchMeta = S.pendingLaunchMeta[payload.dl_id] || null;
      t = {
        id: payload.dl_id,
        title: payload.auto_title,
        subtitle: payload.auto_subtitle || '自动补全核心文件',
        progress: 0.03,
        statusLabel: '补全中',
        detail: payload.stage || '正在补全核心文件...',
        speedLabel: '',
        done: false,
        failed: false,
        cancelled: false,
        cancelling: false,
        retryType: launchMeta ? 'launch' : null,
        retryPayload: launchMeta,
      };
      S.downloadTasks.unshift(t);
      autoCreated = true;
      renderTopbar();
    }
    if (!t) return;
    const tot = payload.total_bytes || 0;
    const got = payload.downloaded_bytes || 0;
    if (typeof payload.percent === 'number' && Number.isFinite(payload.percent)) {
      t.progress = Math.max(0.02, Math.min(1, payload.percent / 100));
    } else if (tot > 0) {
      t.progress = Math.max(0.04, Math.min(0.99, got / tot));
    }
    const mbGot = (got / (1024 * 1024)).toFixed(2);
    const mbTot = tot > 0 ? ` / ${(tot / (1024 * 1024)).toFixed(2)} MB` : '';
    const spd = payload.speed_kbps > 0
      ? (payload.speed_kbps >= 1024
        ? `${(payload.speed_kbps / 1024).toFixed(2)} MB/s`
        : `${Math.round(payload.speed_kbps)} KB/s`)
      : '';
    t.speedLabel = spd;
    if (payload.stage) {
      t.detail = got > 0 && spd
        ? `${payload.stage} ${mbGot} MB${mbTot} · ${spd}`
        : payload.stage;
    } else {
      t.detail = `已下载 ${mbGot} MB${mbTot}${spd ? ` · ${spd}` : ''}`;
    }
    const pct = Math.round((t.progress || 0) * 100);
    if (t.retryType === 'launch' && S.launching) {
      S.statusText = `正在补全核心文件 (${pct}%)，完成后自动启动...`;
      const stTop = document.querySelector('.topbar-status');
      if (stTop) stTop.textContent = S.statusText;
    }
    // In-place 60fps DOM update on Download Queue page (zero full-page flicker!)
    if (S.page === 'downloads') {
      const fill = document.getElementById(`dl-fill-${t.id}`);
      const det = document.getElementById(`dl-detail-${t.id}`);
      const spEl = document.getElementById(`dl-speed-${t.id}`);
      const pcEl = document.getElementById(`dl-pct-${t.id}`);
      const avgEl = document.getElementById('dl-avg-pct');
      if (!autoCreated && fill && det) {
        fill.style.width = `${pct}%`;
        det.textContent = t.detail;
        det.title = t.detail;
        if (spEl) { spEl.textContent = spd; spEl.style.display = spd ? '' : 'none'; }
        if (pcEl) { pcEl.textContent = `${pct}%`; pcEl.style.display = ''; }
        if (avgEl) {
          const active = S.downloadTasks.filter((x) => !x.done);
          const avg = active.length ? ((active.reduce((a, b) => a + (b.progress || 0), 0) / active.length) * 100).toFixed(1) : '0.0';
          avgEl.textContent = `${avg} %`;
        }
      } else {
        renderPage(false);
      }
    }
    // In-place DOM update for inline JRE progress strip on Settings & Version Settings
    if (t.id === S.adoptiumDlId) {
      const stEl = document.getElementById('java-dl-stage');
      const pcEl = document.getElementById('java-dl-pct');
      const flEl = document.getElementById('java-dl-fill');
      if (stEl) stEl.textContent = t.detail;
      if (pcEl) pcEl.textContent = `${pct}%`;
      if (flEl) flEl.style.width = `${pct}%`;
    }
    // In-place DOM update for inline EasyTier progress strip on Lab P2P panel
    if (t.id === S.p2pDlId) {
      S.p2pDlProgress = { stage: t.detail, percent: pct };
      const stEl = document.getElementById('p2p-dl-stage');
      const pcEl = document.getElementById('p2p-dl-pct');
      const flEl = document.getElementById('p2p-dl-fill');
      if (stEl) stEl.textContent = t.detail;
      if (pcEl) pcEl.textContent = `${pct}%`;
      if (flEl) flEl.style.width = `${pct}%`;
    }
  });
  await listen('launch-perf', ({ payload }) => {
    if (!payload) return;
    if (S.runningPid && payload.pid === S.runningPid) {
      S.livePerf = payload;
      renderTopbar();
    }
  });
  await listen('launch-exit', ({ payload }) => {
    if (payload.pid) exitedPids.add(payload.pid);
    if (!payload.pid || !S.runningPid || S.runningPid === payload.pid) {
      S.runningPid = null;
      S.livePerf = null;
    }
    if (payload.was_killed) {
      S.statusText = '已强制终止游戏进程';
    } else if (payload.exit_code !== 0) {
      S.statusText = `异常退出 (Code ${payload.exit_code})`;
      openModal({ type: 'crash', code: payload.exit_code, tail: payload.tail || '' });
      toast('error', `游戏异常退出 (Code ${payload.exit_code})`, '点击可一键进入实验室离线诊断');
    } else {
      S.statusText = '准备就绪';
      toast('info', '游戏已正常退出', `本次游玩 ${payload.elapsed_secs} 秒`);
    }
    if (S.page === 'logs') {
      const sub = document.getElementById('log-count-sub');
      if (sub) sub.textContent = `共 ${S.launchLogs.length} 行 · ${S.runningPid ? `进程运行中 (PID ${S.runningPid})` : '已退出'}`;
      const pidEl = document.getElementById('log-pid-badge');
      if (pidEl) pidEl.textContent = S.runningPid ? `PID ${S.runningPid}` : 'IDLE';
    }
    renderTopbar();
    renderRightDrawer(false);
  });
  await listen('file-drop-hover', ({ payload }) => {
    const ov = document.getElementById('drop-overlay');
    const ic = document.getElementById('drop-icon-slot');
    const ti = document.getElementById('drop-title');
    if (ic) ic.innerHTML = icon('upload', 42);
    if (ti) ti.textContent = `松手即可安装：${payload || '文件'}`;
    if (ov) ov.classList.add('visible');
  });
  await listen('file-drop-leave', () => {
    document.getElementById('drop-overlay')?.classList.remove('visible');
  });
  await listen('file-drop-paths', async ({ payload }) => {
    document.getElementById('drop-overlay')?.classList.remove('visible');
    try {
      const res = await invoke('handle_file_drop_cmd', { paths: payload || [] });
      toast('success', '拖放安装成功', res.message);
      await refreshLocal();
    } catch (e) {
      toast('error', '拖放安装失败', String(e));
    }
  });
}

// ── Boot Sequence (Harmonic Spring Engine + Real Event-Driven Splash!) ───────
async function boot() {
  installSpringCssVars();
  initLiquidSpecular(() => S.cfg.enable_specular_highlight !== false);
  initLiquidSmoothScroll();

  setSplash(18, '正在读取配置与 DPAPI 安全凭据...');
  const bootData = await invoke('get_bootstrap');
  S.cfg = bootData.cfg;
  S.totalRamMb = bootData.total_ram_mb;
  S.usedRamMb = bootData.used_ram_mb;
  S.osAccentHex = bootData.os_accent_hex;
  S.allGameDirs = bootData.all_game_dirs || [];
  S.pythonExe = bootData.python_exe;
  S.aiTools = bootData.ai_tools || [];
  S.quizProgress = bootData.quiz_progress;
  S.runningPid = bootData.running_pid;
  S.launchLogs = bootData.launch_logs || [];
  S.labRamMb = Math.max(1024, Math.min(16384, S.cfg.max_ram_mb || 4096));
  S.seedInput = S.cfg.username || 'Player';
  S.splashHold = !!bootData.cli?.splash_hold;

  const cli = bootData.cli || {};
  if (cli.no_splash && !cli.splash_hold) {
    S.splashDone = true;
    document.getElementById('splash-overlay')?.classList.add('gone');
  }
  if (cli.open_account) S.accountDropdownOpen = true;
  if (cli.home_edit) S.homeEditMode = true;
  if (cli.skin_official) S.skinTab = 'official';
  if (cli.vs_tab) S.vsTab = cli.vs_tab;
  if (cli.vs_sub) S.vsContentSub = cli.vs_sub;
  if (cli.lab_tool) S.activeLabTool = cli.lab_tool;
  if (cli.quiz_mode) S.quizMode = cli.quiz_mode;
  if (cli.page && PAGE_META[cli.page]) {
    S.page = cli.page;
    S.navHistory = [cli.page];
  }

  applyTheme(S.cfg, S.osAccentHex);
  applyWallpaperUrl(null);
  renderAll(false);
  if (cli.open_palette) openPalette();
  if (cli.open_servers) openServersModal();
  if (cli.open_wizard) {
    openModal({ type: 'create-wizard', width: '560px' });
    loadManifest();
  }
  await setupListeners();

  if (!S.splashDone && !S.splashHold) setTimeout(finishSplash, 2600);

  setSplash(48, '正在扫描本地实例、Java 与 3D 皮肤...');
  const pLocal = refreshLocal().then(() => setSplash(78, '本地实例与皮肤已就绪，正在同步官方资讯...'));
  const pNews = invoke('fetch_minecraft_news').then((items) => {
    S.news = items || [];
    if (S.page === 'home' && !S.cfg.home_minimal) {
      const slot = document.getElementById('home-content-slot');
      if (slot) slot.innerHTML = renderHomeInner(S);
    }
    if (S.page === 'home' || S.rightDrawerOpen) renderRightDrawer(false);
  }).catch(() => {});
  const pRes = searchResources(false).catch(() => {});

  if (S.page === 'lab' && S.activeLabTool === 'quiz') {
    await ensureQuizBankLoaded();
    if (S.quizMode === 'exam') S.examPaper = await invoke('generate_exam_paper_cmd');
    renderPage(false);
  }
  if (!cli.open_wizard && !S.manifestVersions.length) loadManifest().catch(() => {});

  const waitNet = cli.open_detail
    ? Promise.race([pRes, new Promise((r) => setTimeout(r, 4500))])
    : Promise.race([Promise.all([pNews, pRes]), new Promise((r) => setTimeout(r, 1500))]);
  await pLocal;
  if (cli.open_telemetry) openTelemetryModal();
  if (cli.open_fps_doctor) openFpsDoctorModal();
  if (cli.open_storage) openStorageLensModal();
  if (cli.open_recipes) openRecipesModal();
  if (cli.open_share) openShareModal();
  if (cli.open_importer) openImporterModal();
  if (cli.open_shortcuts) openModal({ type: 'shortcuts', width: '540px' });
  await waitNet;
  if (S.page === 'version-settings') await loadVersionSettingsData();
  if (S.page === 'lab' && S.activeLabTool === 'nbt' && !S.nbtResult && S.worlds?.length) {
    S.nbtResult = await invoke('inspect_nbt_file_cmd', { path: `${S.worlds[0].path}\\level.dat` }).catch(() => null);
    renderPage(false);
  }
  if (S.page === 'lab' && S.activeLabTool === 'p2p') {
    S.p2pStatus = await invoke('p2p_status_cmd', { queryPeers: false }).catch(() => null);
    renderPage(false);
  }
  if (S.page === 'lab' && S.activeLabTool === 'diff') {
    const valid = (S.instances || []).filter((i) => !i.is_broken);
    if (!S.diffLeftId && valid[0]) S.diffLeftId = valid[0].id;
    if (!S.diffRightId && valid[1]) S.diffRightId = valid[1].id;
    if (S.diffLeftId && S.diffRightId && S.diffLeftId !== S.diffRightId) {
      S.diffReport = await invoke('diff_instances_cmd', { leftId: S.diffLeftId, rightId: S.diffRightId }).catch(() => null);
    }
    renderPage(false);
  }
  if (cli.open_detail && S.modrinthHits.length) await openResourceDetail(S.modrinthHits[0].project_id, S.modrinthHits[0].author || '');
  finishSplash();
  if (cli.launch_version) {
    launchById(cli.launch_version);
  }

  if (cli.screenshot_path) {
    const waitMs = Math.max(450, Number(cli.screenshot_delay_ms) || 1200);
    setTimeout(async () => {
      try {
        await invoke('capture_window_png_cmd', { path: cli.screenshot_path });
      } catch (_) {
        appWindow.close();
      }
    }, waitMs);
  }
}

boot();
