import { icon } from './icons.js';

export const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
export const maskPath = (p, privacy) => privacy ? String(p ?? '').replace(/^([A-Za-z]:\\Users\\)[^\\]+/i, '$1Player') : String(p ?? '');
export const trunc = (s, n = 40) => {
  const str = String(s ?? '');
  return str.length <= n ? str : str.slice(0, n) + '…';
};
export const fmtDownloads = (n) => {
  n = Number(n || 0);
  if (n >= 1e6) return (n / 1e6).toFixed(1) + 'M';
  if (n >= 1e3) return (n / 1e3).toFixed(1) + 'K';
  return String(n);
};
export const fmtPlaytime = (secs) => {
  secs = Number(secs || 0);
  return secs >= 3600 ? `${(secs / 3600).toFixed(1)} h` : `${Math.floor(secs / 60)} min`;
};
export const greeting = (en) => {
  const h = new Date().getHours();
  if (en) return h <= 5 ? 'Late Night' : h <= 11 ? 'Good Morning' : h <= 13 ? 'Good Noon' : h <= 18 ? 'Good Afternoon' : 'Good Evening';
  return h <= 5 ? '凌晨好' : h <= 11 ? '早上好' : h <= 13 ? '中午好' : h <= 18 ? '下午好' : '晚上好';
};
export const instSubtitle = (i) => {
  if (!i) return '';
  const parts = [i.release_type === 'snapshot' ? '快照' : '正式版'];
  if (i.loader && i.loader !== 'Vanilla') parts.push(`${i.loader}${i.loader_version ? ' ' + i.loader_version : ''}`);
  else parts.push('原版');
  parts.push(`Java ${i.required_java}+`);
  return parts.join(' · ');
};
export const sliderPct = (val, min, max) => {
  const p = ((Number(val) - Number(min)) / Math.max(1e-6, Number(max) - Number(min))) * 100;
  return `${Math.max(0, Math.min(100, p)).toFixed(1)}%`;
};

// Reusable iOS 26 Liquid Glass Custom Dropdown (replaces ugly native Windows <select>!)
export function renderGlassDropdown({ id, bindKey, value, options, variant = '', width = '' }) {
  const cur = options.find((o) => String(o.val) === String(value)) || options[0] || { val: '', label: '' };
  const optsJson = esc(JSON.stringify(options));
  const wStyle = width ? `style="width:${width}"` : '';
  const wrapStyle = width === '100%' ? 'style="width:100%"' : '';
  return `<div class="glass-dd" ${wrapStyle} data-dd-id="${esc(id)}" data-dd-key="${esc(bindKey)}" data-dd-val="${esc(cur.val)}" data-dd-opts="${optsJson}">
    <button type="button" class="glass-dd-trigger ${variant}" ${wStyle} data-act="open-glass-dd">
      <span class="truncate" data-dd-label>${esc(cur.label)}</span>
      <span class="glass-dd-chev">${icon('chevronDown', 13)}</span>
    </button>
  </div>`;
}

// Safe lightweight Markdown -> HTML renderer (1:1 WPF MarkdownView.cs for Resource Detail!)
export function renderMarkdown(md) {
  if (!md) return '<p>暂无详细介绍</p>';
  let src = String(md).replace(/\r\n/g, '\n');

  // Strip HTML comments & stray closing </img> tags before tokenizing
  src = src.replace(/<!--[\s\S]*?-->/g, '');
  src = src.replace(/<\/img\s*>/gi, '');

  // Use Unicode PUA sentinels (zero underscores/asterisks/@) so inline formatting NEVER corrupts tokens!
  const codeBlocks = [];
  src = src.replace(/```([a-zA-Z0-9_-]*)\n([\s\S]*?)```/g, (_, _lang, code) => {
    const idx = codeBlocks.length;
    codeBlocks.push(`<pre><code>${esc(code.trimEnd())}</code></pre>`);
    return `\uE000C${idx}\uE001`;
  });

  // Convert simple HTML <img> / <a href> / <br> / <hr> from Modrinth/CurseForge descriptions cleanly
  const imgTokens = [];
  src = src.replace(/<img[^>]*src=["']([^"']+)["'][^>]*>/gi, (_, url) => {
    if (!/^https?:\/\//i.test(url)) return '';
    const idx = imgTokens.length;
    imgTokens.push(`<img src="${esc(url)}" loading="lazy" alt="" />`);
    return `\uE000I${idx}\uE001`;
  });
  src = src.replace(/<a[^>]*href=["'](https?:\/\/[^"']+)["'][^>]*>([\s\S]*?)<\/a>/gi, (_, url, inner) => {
    const label = inner.replace(/<[^>]+>/g, '').trim() || url;
    return `[${label}](${url})`;
  });
  src = src.replace(/<hr\s*\/?>/gi, '\n---\n');
  src = src.replace(/<br\s*\/?>/gi, '\n');
  src = src.replace(/<\/?(?:p|div|center|span|details|summary|table|thead|tbody|tr|td|th|h[1-6]|ul|ol|li|b|strong|i|em|a)[^>]*>/gi, (tag) => {
    if (/^<\/?(?:p|div|br|tr|h[1-6]|li)/i.test(tag)) return '\n';
    return '';
  });

  const inline = (line) => {
    // Normalize minor spacing that machine translation may inject around Markdown links/images
    let s = esc(line)
      .replace(/!\s+\[/g, '![')
      .replace(/\]\s+\((https?:\/\/[^)\s]+)\)/g, ']($1)');
    const linkTokens = [];
    // 1. Extract Markdown images ![alt](url) -> PUA token
    s = s.replace(/!\[([^\]]*)\]\((https?:\/\/[^)\s]+)\)/g, (_, alt, url) => {
      const idx = linkTokens.length;
      linkTokens.push(`<img src="${url}" alt="${alt}" loading="lazy" />`);
      return `\uE000L${idx}\uE001`;
    });
    // 2. Extract Markdown links [txt](url) (including nested badge links [![alt](img)](url)!)
    s = s.replace(/\[([^\]]+)\]\((https?:\/\/[^)\s]+)\)/g, (_, txt, url) => {
      const idx = linkTokens.length;
      linkTokens.push(`<a href="#" data-act="open-url" data-url="${url}">${txt}</a>`);
      return `\uE000L${idx}\uE001`;
    });
    // 3. Inline code
    s = s.replace(/`([^`]+)`/g, '<code>$1</code>');
    // 4. Bold & italic
    s = s.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
    s = s.replace(/__([^_]+)__/g, '<strong>$1</strong>');
    s = s.replace(/(^|[^*])\*([^*]+)\*(?!\*)/g, '$1<em>$2</em>');
    // 5. Multi-pass restoration so nested tokens (e.g. [![badge](img)](url) & <a><img></a>) expand completely!
    for (let pass = 0; pass < 4; pass++) {
      const before = s;
      s = s.replace(/\uE000L(\d+)\uE001/g, (_, i) => linkTokens[Number(i)] || '');
      s = s.replace(/\uE000I(\d+)\uE001/g, (_, i) => imgTokens[Number(i)] || '');
      if (s === before) break;
    }
    return s;
  };

  const lines = src.split('\n');
  const out = [];
  let inUl = false;
  let inOl = false;
  const closeLists = () => {
    if (inUl) { out.push('</ul>'); inUl = false; }
    if (inOl) { out.push('</ol>'); inOl = false; }
  };

  for (const rawLine of lines) {
    const line = rawLine.trim();
    if (!line) { closeLists(); continue; }

    const cbMatch = line.match(/^\uE000C(\d+)\uE001$/);
    if (cbMatch) { closeLists(); out.push(codeBlocks[Number(cbMatch[1])] || ''); continue; }

    if (/^[-*_]{3,}$/.test(line)) { closeLists(); out.push('<hr/>'); continue; }

    const hMatch = line.match(/^(#{1,6})\s+(.+)$/);
    if (hMatch) {
      closeLists();
      const lvl = Math.min(4, hMatch[1].length);
      out.push(`<h${lvl}>${inline(hMatch[2])}</h${lvl}>`);
      continue;
    }

    if (line.startsWith('>')) {
      closeLists();
      out.push(`<blockquote>${inline(line.replace(/^>\s?/, ''))}</blockquote>`);
      continue;
    }

    const ulMatch = line.match(/^[-*+]\s+(.+)$/);
    if (ulMatch) {
      if (inOl) { out.push('</ol>'); inOl = false; }
      if (!inUl) { out.push('<ul>'); inUl = true; }
      out.push(`<li>${inline(ulMatch[1])}</li>`);
      continue;
    }

    const olMatch = line.match(/^\d+\.\s+(.+)$/);
    if (olMatch) {
      if (inUl) { out.push('</ul>'); inUl = false; }
      if (!inOl) { out.push('<ol>'); inOl = true; }
      out.push(`<li>${inline(olMatch[1])}</li>`);
      continue;
    }

    closeLists();
    out.push(`<p>${inline(line)}</p>`);
  }
  closeLists();
  return out.join('\n');
}

// ── 1. HOME PAGE (Minimal + 2-Col Editable 8-Widget Grid + Pinned Bottom-Right Capsule) ──

export function renderHomeFloatCapsule(S) {
  if (S.homeEditMode && !S.cfg.home_minimal) {
    return `<div class="home-float-capsule">
      <button class="btn-ghost ${S.cfg.home_compact ? 'active' : ''}" style="padding:5px 11px;font-size:12px" data-act="toggle-home-compact">${S.cfg.home_compact ? '紧凑：开' : '紧凑模式'}</button>
      <button class="btn-ghost" style="padding:5px 11px;font-size:12px" data-act="undo-home-widgets" ${S.homeUndoStack.length ? '' : 'disabled'}>撤销${S.homeUndoStack.length ? ` (${S.homeUndoStack.length})` : ''}</button>
      <button class="btn-ghost" style="padding:5px 11px;font-size:12px" data-act="reset-home-widgets">重置布局</button>
      <button class="btn-primary" style="padding:6px 14px;font-size:12px" data-act="toggle-home-edit">完成编辑</button>
    </div>`;
  }
  return `<div class="home-float-capsule">
    <div class="seg-control soft-pill" data-seg="home-mode" style="padding:2px;border:none;background:transparent;box-shadow:none">
      <div class="seg-thumb soft" style="border-radius:999px"></div>
      <button class="seg-btn float-pill-btn ${S.cfg.home_minimal ? 'active' : ''}" style="padding:0;width:32px;height:32px" data-act="set-home-minimal" data-val="1" title="极简主页">${icon('list', 15)}</button>
      <button class="seg-btn float-pill-btn ${!S.cfg.home_minimal ? 'active' : ''}" style="padding:0;width:32px;height:32px" data-act="set-home-minimal" data-val="0" title="信息主页（小组件）">${icon('grid', 15)}</button>
    </div>
    ${!S.cfg.home_minimal ? `<button class="btn-ghost" style="padding:5px 12px;font-size:12px" data-act="toggle-home-edit">${icon('edit', 13)} 编辑</button>` : ''}
  </div>`;
}

export function renderHomeInner(S) {
  const en = S.cfg.language === 'en-US';
  const sep = en ? ', ' : '，';
  const hasAccount = (S.cfg.accounts || []).length > 0 && S.cfg.username && S.cfg.username !== '未登录';
  const user = S.cfg.privacy_mode ? 'Player' : S.cfg.username;
  const heroGreetingText = hasAccount ? `${greeting(en)}${sep}${esc(user)}` : greeting(en);
  const active = S.selectedInstance();

  if (S.cfg.home_minimal) {
    const heroCard = active
      ? `<div class="glass-card specular-card hero-launch-card">
           <div class="hero-inst-icon">${icon('cube', 26)}</div>
           <div class="flex-1">
             <div style="font-size:20px;font-weight:700;color:var(--t1)">${esc(active.id)}</div>
             <div style="font-size:12.5px;color:var(--t3);margin-top:3px">${esc(instSubtitle(active))}</div>
           </div>
           <button class="btn-primary" style="min-height:44px;padding:0 26px;font-size:14.5px" data-act="launch-selected">${icon('play', 14)} ${en ? 'Play' : '开始游戏'}</button>
           <button class="btn-ghost" style="min-height:42px;padding:0 16px;font-size:13.5px" data-act="nav" data-page="version-settings">${en ? 'Settings' : '版本设置'}</button>
           <button class="btn-circle" style="width:42px;height:42px" data-act="open-fps-doctor" title="帧率体检与硬件智能优化">${icon('activity', 16)}</button>
           <button class="btn-circle accent" style="width:42px;height:42px" data-act="nav" data-page="versions" title="选择版本">${icon('list', 16)}</button>
         </div>`
      : `<div class="glass-card specular-card hero-launch-card">
           <div class="hero-inst-icon">${icon('list', 22)}</div>
           <div class="flex-1" style="font-size:15px;font-weight:600;color:var(--t2)">还没有实例</div>
           <button class="btn-primary" data-act="nav" data-page="download">${icon('plus', 15)} 创建实例</button>
         </div>`;

    return `<div class="home-minimal">
      <div class="hero-greeting">${heroGreetingText}</div>
      <div class="hero-accent-bar"></div>
      ${heroCard}
    </div>`;
  }

  const widgets = (S.cfg.home_widgets || []).map((w, idx) => ({ w, idx })).filter((x) => x.w.visible);
  const cards = widgets.map(({ w, idx }) => {
    const spanCls = w.span >= 2 ? 'span-2' : '';
    const editBar = S.homeEditMode
      ? `<div class="row" style="margin-bottom:10px;padding-bottom:8px;border-bottom:1px dashed var(--accent-border);flex-wrap:wrap;gap:5px">
           <span class="badge-accent">${esc(w.title)}</span>
           <div class="flex-1"></div>
           <button class="btn-ghost btn-sm" style="padding:2px 8px" data-act="move-widget" data-idx="${idx}" data-dir="-1" title="前移">↑</button>
           <button class="btn-ghost btn-sm" style="padding:2px 8px" data-act="move-widget" data-idx="${idx}" data-dir="1" title="后移">↓</button>
           <button class="btn-ghost btn-sm" data-act="span-widget" data-idx="${idx}">${w.span >= 2 ? '整行' : '半宽'}</button>
           <button class="btn-danger btn-sm" data-act="toggle-widget" data-idx="${idx}">隐藏</button>
         </div>`
      : '';
    return `<div class="glass-card specular-card ${spanCls}" data-widget-idx="${idx}" style="padding:${S.cfg.home_compact ? 14 : 18}px">${editBar}${renderHomeWidgetBody(S, w.key)}</div>`;
  }).join('');

  return `<div class="page-pad">
    <div class="page-header-row">
      <div>
        <div class="page-h1">${heroGreetingText}</div>
        <div class="page-sub">${active ? `当前实例：${esc(active.id)} · ${esc(instSubtitle(active))}` : '从下方快速进入游戏或探索模组资源'}</div>
      </div>
    </div>
    <div class="home-widget-grid ${S.cfg.home_compact ? 'compact' : ''}" id="home-widgets-grid">
      ${cards}
    </div>
  </div>`;
}

export function renderHome(S) {
  return `<div class="home-root">
    <div id="home-content-slot">${renderHomeInner(S)}</div>
    <div id="home-capsule-slot">${renderHomeFloatCapsule(S)}</div>
  </div>`;
}

function renderHomeWidgetBody(S, key) {
  const active = S.selectedInstance();
  const validCount = S.instances.filter((i) => !i.is_broken).length;
  switch (key) {
    case 'pinned':
    case 'launch':
      return active
        ? `<div class="row" style="gap:14px">
             <div class="hero-inst-icon" style="width:48px;height:48px">${icon('cube', 22)}</div>
             <div class="flex-1">
               <div style="font-size:11.5px;color:var(--t3)">从最近的实例开始</div>
               <div style="font-size:18px;font-weight:700;color:var(--t1)">${esc(active.id)}</div>
               <div style="font-size:12px;color:var(--t3)">${esc(instSubtitle(active))}</div>
             </div>
             <button class="btn-primary" data-act="launch-selected">${icon('play', 14)} 开始游戏</button>
             <button class="btn-ghost" data-act="nav" data-page="versions">选版本</button>
           </div>`
        : `<div class="row-between"><span>尚未安装实例</span><button class="btn-primary" data-act="nav" data-page="download">+ 创建实例</button></div>`;
    case 'account': {
      const hasAcc = (S.cfg.accounts || []).length > 0;
      const dispName = !hasAcc ? '未登录' : (S.cfg.privacy_mode ? 'Player' : S.cfg.username);
      const tail = (S.cfg.account_uuid || '').trim().slice(-4);
      return `<div class="col" style="gap:10px">
        <div class="row-between"><span style="font-weight:700;font-size:14px">当前账号</span><span class="badge-accent">${esc(S.activeAccountTag())}</span></div>
        <div class="inset-card row" style="padding:10px 12px;gap:10px">
          <div class="acc-avatar">${icon('user', 17)}</div>
          <div class="flex-1 truncate"><div class="truncate" style="font-weight:700">${esc(dispName)}</div><div class="truncate" style="font-size:11.5px;color:var(--t3)">${hasAcc ? `${esc(S.cfg.account_type_label)}${tail ? ` · 尾号 ${esc(tail)}` : ''}` : '前往右侧账号栏登录'}</div></div>
        </div>
        <div class="kpi-grid">
          <div class="inset-card" style="padding:10px 12px"><div class="kpi-label">Java 运行时</div><div class="kpi-val">${S.javas.length} 个</div></div>
          <div class="inset-card" style="padding:10px 12px"><div class="kpi-label">本地版本</div><div class="kpi-val">${validCount}</div></div>
        </div>
      </div>`;
    }
    case 'stats':
      return `<div class="col" style="gap:10px">
        <div style="font-weight:700;font-size:14px">游玩与系统统计</div>
        <div class="kpi-grid">
          <div class="inset-card" style="padding:10px 12px"><div class="kpi-label">总游玩时长</div><div class="kpi-val">${fmtPlaytime(S.cfg.total_play_seconds)}</div></div>
          <div class="inset-card" style="padding:10px 12px"><div class="kpi-label">累计启动</div><div class="kpi-val">${S.cfg.total_launches || 0}</div></div>
          <div class="inset-card" style="padding:10px 12px"><div class="kpi-label">当前模组</div><div class="kpi-val">${active ? active.mod_count : 0}</div></div>
          <div class="inset-card" style="padding:10px 12px"><div class="kpi-label">系统内存</div><div class="kpi-val">${(S.usedRamMb / 1024).toFixed(1)}/${(S.totalRamMb / 1024).toFixed(1)} GB</div></div>
        </div>
      </div>`;
    case 'worlds':
      return `<div class="col" style="gap:8px">
        <div class="row-between"><span style="font-weight:700;font-size:14px">最近的世界</span><button class="btn-ghost btn-sm" data-act="open-active-folder">打开文件夹</button></div>
        ${S.worlds.length ? S.worlds.slice(0, 3).map((w) => {
          const wName = w.folder_name || w.name || '未命名存档';
          const wSub = [w.size_mb ? `${Number(w.size_mb).toFixed(1)} MB` : '', w.modified_label || w.last_played_str || ''].filter(Boolean).join(' · ');
          return `<div class="inset-card row-between" style="padding:8px 11px;gap:6px">
            <div class="flex-1 truncate"><div class="truncate" style="font-weight:600;font-size:13px">${esc(wName)}</div><div class="truncate" style="font-size:11px;color:var(--t3)">${esc(wSub || '本地世界存档')}</div></div>
            <div class="row" style="gap:4px">
              <button class="btn-primary btn-sm" style="min-height:26px;padding:0 9px;font-size:11px;border-radius:999px" data-act="launch-world" data-val="${esc(wName)}" title="QuickPlay 直进存档">${icon('play', 10)} 直进</button>
              <button class="btn-ghost btn-sm" data-act="open-path" data-path="${esc(w.path)}">打开</button>
            </div>
          </div>`;
        }).join('')
          : `<div class="inset-card" style="padding:14px;font-size:12.5px;color:var(--t3)">暂无最近游玩的世界，启动游戏进入存档后自动显示。</div>`}
      </div>`;
    case 'news': {
      const items = S.news.length ? S.news.slice(0, 3) : [
        { title: 'Minecraft 26.4 已发布', category: '官方更新', date: '2026-12', read_more_url: 'https://www.minecraft.net/article' },
        { title: 'Fabric API · 307.5M 下载', category: '热门 Mod', date: 'Modrinth', read_more_url: 'https://modrinth.com/mod/fabric-api' },
        { title: 'Sodium · 269.3M 下载', category: '性能优化', date: 'Modrinth', read_more_url: 'https://modrinth.com/mod/sodium' },
      ];
      return `<div class="col" style="gap:8px">
        <div class="row-between"><span style="font-weight:700;font-size:14px">Minecraft 新闻</span><button class="btn-ghost btn-sm" data-act="nav" data-page="logs">日志</button></div>
        ${items.map((n) => `
          <button class="inset-card interactive row-between" style="width:100%;padding:9px 11px;text-align:left;cursor:pointer" data-act="open-url" data-url="${esc(n.read_more_url)}">
            <div class="flex-1 truncate"><div class="truncate" style="font-weight:600;font-size:13px;color:var(--t1)">${esc(trunc(n.title, 36))}</div><div class="truncate" style="font-size:11px;color:var(--t3);margin-top:2px">${esc(n.category)} · ${esc(n.date)}</div></div>
            <span style="color:var(--t3);display:flex">${icon('chevronRight', 13)}</span>
          </button>`).join('')}
      </div>`;
    }
    case 'java':
      return `<div class="col" style="gap:8px">
        <div class="row-between"><span style="font-weight:700;font-size:14px">运行环境 (Java)</span><span class="badge-accent">${S.javas.length} 个运行时</span></div>
        <div style="font-size:12px;color:var(--t2)" class="truncate">${esc(maskPath(S.cfg.java_path || (S.javas[0]?.path) || '未选择默认 Java，可在设置或版本设置中自动匹配', S.cfg.privacy_mode))}</div>
        <div class="row" style="gap:6px">
          <button class="btn-ghost btn-sm" data-act="auto-match-java">自动匹配 Java</button>
          <button class="btn-ghost btn-sm" data-act="nav" data-page="version-settings">版本设置</button>
        </div>
      </div>`;
    case 'server':
      return `<div class="col" style="gap:8px">
        <div class="row-between"><span style="font-weight:700;font-size:14px">快捷服务器直连</span><span class="badge-neutral">${S.serverStatus?.online ? S.serverStatus.latency_ms + ' ms' : '-- ms'}</span></div>
        <div class="row">
          <input class="glass-input flex-1" placeholder="如 mc.hypixel.net" value="${esc(S.cfg.server_address)}" data-bind="server_address" />
          <button class="btn-ghost" data-act="ping-server">${S.pingingServer ? '...' : '探测'}</button>
          <button class="btn-primary" style="padding:7px 14px;font-size:12px" data-act="launch-server">直连</button>
        </div>
      </div>`;
    case 'shortcuts':
      return `<div class="col" style="gap:8px">
        <div style="font-weight:700;font-size:14px">快捷入口</div>
        <div class="row" style="flex-wrap:wrap">
          <button class="btn-ghost" data-act="nav" data-page="resources">${icon('resources', 14)} 浏览资源</button>
          <button class="btn-ghost" data-act="nav" data-page="skin">${icon('skin', 14)} 3D 皮肤</button>
          <button class="btn-ghost" data-act="nav" data-page="lab">${icon('lab', 14)} 实验室</button>
          <button class="btn-ghost" data-act="nav" data-page="logs">${icon('terminal', 14)} 实时日志</button>
        </div>
      </div>`;
    default:
      return `<div class="col" style="gap:6px">
        <div style="font-weight:700;font-size:14px">每日小挑战</div>
        <div style="font-size:13px;color:var(--t1)">只用石制工具，撑过游戏里的第一夜。</div>
        <div class="row"><span class="badge-neutral">生存</span><span class="badge-neutral">中等</span><span class="diff-dots"><span class="diff-dot on"></span><span class="diff-dot on"></span><span class="diff-dot"></span></span></div>
      </div>`;
  }
}

export function renderHomeEditDrawer(S) {
  const widgets = S.cfg.home_widgets || [];
  const enabled = widgets.map((w, idx) => ({ w, idx })).filter((x) => x.w.visible);
  const hidden = widgets.map((w, idx) => ({ w, idx })).filter((x) => !x.w.visible);
  return `
    <div style="font-size:15px;font-weight:700;color:var(--t1)">编辑小组件</div>
    <div class="rd-section-title"><span>已启用小组件</span><span class="badge-neutral">${enabled.length}</span></div>
    <div class="col" style="gap:6px">
      ${enabled.map(({ w, idx }) => `
        <div class="glass-card-sm row" style="padding:8px 10px">
          <span class="flex-1 truncate" style="font-size:12.5px;font-weight:600">${esc(w.title)}</span>
          <button class="btn-ghost" style="padding:3px 8px;font-size:11px" data-act="span-widget" data-idx="${idx}">${w.span >= 2 ? '整行' : '半宽'}</button>
          <button class="btn-danger" style="padding:3px 6px" data-act="toggle-widget" data-idx="${idx}">${icon('close', 11)}</button>
        </div>`).join('')}
    </div>
    <div class="divider"></div>
    <div class="rd-section-title"><span>可添加小组件</span><span class="badge-neutral">${hidden.length}</span></div>
    <div class="col" style="gap:6px">
      ${hidden.length ? hidden.map(({ w, idx }) => `
        <button class="acc-add-btn" data-act="toggle-widget" data-idx="${idx}">${icon('plus', 13)} ${esc(w.title)}</button>`).join('')
        : `<div style="font-size:12px;color:var(--t3)">全部小组件均已展示</div>`}
    </div>
    <div class="divider"></div>
    <div class="row-between" style="padding:4px 2px"><span style="font-size:12.5px">紧凑模式</span><button class="ios-switch ${S.cfg.home_compact ? 'on' : ''}" data-act="toggle-home-compact"></button></div>
    <button class="btn-ghost" style="width:100%" data-act="reset-home-widgets">重置默认布局</button>
    <button class="btn-primary" style="width:100%" data-act="toggle-home-edit">完成编辑</button>
  `;
}

// ── 2. VERSION SELECTOR + RIGHT FOLDERS DRAWER ───────────────────────────────

export function renderVersionSelectorList(S) {
  const q = (S.vsSelectorSearch || '').trim().toLowerCase();
  const match = (i) => !q || i.id.toLowerCase().includes(q) || (i.loader || '').toLowerCase().includes(q) || (i.mc_version || '').toLowerCase().includes(q);
  const valid = S.instances.filter((i) => !i.is_broken && match(i));
  const broken = S.instances.filter((i) => i.is_broken && match(i));
  const moddable = valid.filter((i) => i.loader && i.loader !== 'Vanilla');
  const regular = valid.filter((i) => !i.loader || i.loader === 'Vanilla');
  const f = S.vsSelectorFilter || 'all';

  const renderRow = (inst) => {
    const sel = inst.id === S.cfg.selected_version;
    return `<div class="glass-card specular-card interactive row" style="padding:13px 16px;gap:12px">
      <div class="hero-inst-icon" style="width:44px;height:44px;border-radius:13px">${icon(inst.loader && inst.loader !== 'Vanilla' ? 'cpu' : 'cube', 20)}</div>
      <div class="flex-1">
        <div class="row" style="gap:7px">
          <span style="font-size:15px;font-weight:700">${esc(inst.id)}</span>
          ${sel ? '<span class="badge-accent">当前选中</span>' : ''}
        </div>
        <div style="font-size:12px;color:var(--t3);margin-top:3px">${esc(instSubtitle(inst))}</div>
      </div>
      <button class="${sel ? 'btn-primary' : 'btn-ghost'}" style="padding:7px 16px" data-act="select-inst-back" data-id="${esc(inst.id)}">${sel ? '已选择' : '选择'}</button>
      <button class="btn-circle" style="width:34px;height:34px" data-act="open-inst-settings" data-id="${esc(inst.id)}" title="版本设置">${icon('settings', 15)}</button>
    </div>`;
  };

  return `${(f === 'all' || f === 'moddable') && moddable.length ? `<div class="col" style="gap:9px" data-stagger-host><div class="settings-group-label" style="margin-bottom:2px">可装 Mod · ${moddable.length}</div>${moddable.map(renderRow).join('')}</div>` : ''}
    ${(f === 'all' || f === 'regular') && regular.length ? `<div class="col" style="gap:9px" data-stagger-host><div class="settings-group-label" style="margin-bottom:2px">常规版本 · ${regular.length}</div>${regular.map(renderRow).join('')}</div>` : ''}
    ${broken.length ? `<div class="col" style="gap:9px"><div class="row"><span class="settings-group-label" style="margin-bottom:0;color:var(--warning)">异常 / 损坏版本</span><span class="badge-warn">${broken.length}</span></div>${broken.map((b) => `<div class="glass-card-sm row-between" style="padding:11px 14px;border-color:color-mix(in srgb,var(--warning) 45%,transparent)"><div><div style="font-weight:700">${esc(b.id)}</div><div style="font-size:11.5px;color:var(--warning)">缺少有效 JSON 清单，请重新安装</div></div><button class="btn-ghost" data-act="open-inst-folder" data-id="${esc(b.id)}">打开目录</button></div>`).join('')}</div>` : ''}
    ${!valid.length && !broken.length ? `<div class="glass-card" style="padding:28px;text-align:center;color:var(--t3)">当前目录下没有匹配的游戏版本</div>` : ''}`;
}

export function renderVersionSelector(S) {
  const f = S.vsSelectorFilter || 'all';
  return `<div class="page-pad">
    <div class="page-header-row">
      <div><div class="page-h1">版本选择</div><div class="page-sub">选择要启动的游戏实例，或管理多目录版本库</div></div>
      <div class="row">
        <button class="btn-ghost" data-act="refresh-local">${icon('refresh', 14)} 刷新</button>
        <button class="btn-primary" data-act="nav" data-page="download">${icon('plus', 14)} 新建实例</button>
      </div>
    </div>
    <div class="row-between" style="flex-wrap:wrap;gap:10px">
      <div class="seg-control" data-seg="vs-filter">
        <div class="seg-thumb"></div>
        <button class="seg-btn ${f === 'all' ? 'active' : ''}" data-act="vs-sel-filter" data-val="all">全部</button>
        <button class="seg-btn ${f === 'moddable' ? 'active' : ''}" data-act="vs-sel-filter" data-val="moddable">可装 Mod</button>
        <button class="seg-btn ${f === 'regular' ? 'active' : ''}" data-act="vs-sel-filter" data-val="regular">常规版本</button>
      </div>
      <div class="search-box sm pill" style="width:240px">
        <span style="color:var(--t3);display:flex">${icon('search', 14)}</span>
        <input placeholder="搜索版本名 / 加载器…" value="${esc(S.vsSelectorSearch)}" data-bind="vsSelectorSearch" />
      </div>
    </div>
    <div id="vs-selector-list-slot" class="col" style="gap:14px">${renderVersionSelectorList(S)}</div>
  </div>`;
}

export function renderVersionDirsDrawer(S) {
  const dirs = S.allGameDirs || [];
  return `
    <div>
      <div style="font-size:15px;font-weight:700;color:var(--t1)">文件夹列表</div>
      <div style="font-size:11.5px;color:var(--t3);margin-top:2px">共 ${dirs.length} 个目录</div>
    </div>
    <div class="col" style="gap:7px">
      ${dirs.map(([label, path]) => {
        const cur = path.toLowerCase() === (S.cfg.game_path || '').toLowerCase();
        return `<button class="glass-card-sm interactive" style="padding:10px 12px;text-align:left;cursor:pointer;${cur ? 'background:var(--accent-soft);border-color:var(--accent-border)' : ''}" data-act="switch-game-dir" data-path="${esc(path)}">
          <div style="font-size:12.5px;font-weight:700;color:${cur ? 'var(--accent)' : 'var(--t1)'}">${esc(label)}</div>
          <div class="truncate" style="font-size:11px;color:var(--t3);margin-top:2px">${esc(path)}</div>
        </button>`;
      }).join('')}
    </div>
    <div style="flex:1"></div>
    <button class="btn-ghost" style="width:100%" data-act="add-game-dir">${icon('plus', 14)} 添加文件夹</button>
  `;
}

// ── 3. RESOURCES PAGE (Exact WPF Image 1 & Image 2: 3-Col Cards + Featured Hot/New + 2-Axis Filter!) ──

export const RES_KINDS = [
  ['modpack', '整合包', 'box', 'Minecraft 整合包'],
  ['mod', '模组', 'cpu', 'Minecraft Mod'],
  ['resourcepack', '资源包', 'palette', 'Minecraft 资源包'],
  ['datapack', '数据包', 'code', 'Minecraft 数据包'],
  ['shader', '光影', 'sparkles', 'Minecraft 光影'],
];

const RES_SIDE_ORDER = ['mod', 'modpack', 'resourcepack', 'shader', 'datapack'];
const RES_KIND_INFO = Object.fromEntries(RES_KINDS.map(([k, lbl, ic, title]) => [k, { lbl, ic, title }]));

function renderProjectCardsBlock(S, hits) {
  const platformBadge = S.resourceSource === 'curseforge' ? 'CurseForge' : 'Modrinth';
  const cartIds = new Set((S.resCart || []).map((x) => x.project_id));
  if (S.resourceGridView) {
    return `<div class="res-grid" data-stagger-host>${hits.map((h) => {
      const inCart = cartIds.has(h.project_id);
      const canCart = !String(h.project_id || '').startsWith('cf:') && S.resourceKind !== 'modpack';
      return `<div class="glass-card specular-card interactive col" style="padding:13px;gap:8px;cursor:pointer;min-height:146px" data-act="open-res-detail" data-id="${esc(h.project_id)}" data-author="${esc(h.author)}">
        <div class="row" style="gap:9px">
          ${h.icon_url ? `<img class="res-icon-img" style="width:38px;height:38px;border-radius:10px" src="${esc(h.icon_url)}" loading="lazy" />` : `<div class="res-icon-img row" style="width:38px;height:38px;border-radius:10px;justify-content:center;color:var(--accent);font-weight:700">${esc((h.title || 'M')[0])}</div>`}
          <div class="flex-1 truncate">
            <div class="truncate" style="font-size:13px;font-weight:700;color:var(--t1)" title="${esc(h.title)}">${esc(h.title)}</div>
            <div class="truncate" style="font-size:11px;color:var(--t3);margin-top:1px">${esc(h.author)}</div>
          </div>
        </div>
        <div style="font-size:11.5px;color:var(--t2);line-height:1.45;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;min-height:33px">${esc(h.description)}</div>
        <div class="row-between" style="margin-top:auto;gap:5px">
          <span style="font-size:11px;color:var(--t3);display:inline-flex;align-items:center;gap:4px">${icon('download', 11)} ${fmtDownloads(h.downloads)}</span>
          <div class="row" style="gap:4px">
            ${canCart ? `<button class="btn-ghost btn-sm ${inCart ? 'active' : ''}" style="min-height:26px;padding:0 8px;font-size:11px;border-radius:999px" data-act="cart-toggle" data-id="${esc(h.project_id)}" data-title="${esc(h.title)}" data-kind="${esc(S.resourceKind)}" title="加入批量安装购物袋">${inCart ? '已选 ✓' : '+ 清单'}</button>` : ''}
            <button class="btn-primary btn-sm" data-act="open-res-detail" data-id="${esc(h.project_id)}" data-author="${esc(h.author)}">+ 安装</button>
          </div>
        </div>
      </div>`;
    }).join('')}</div>`;
  }
  return `<div class="col" style="gap:9px" data-stagger-host>${hits.map((h) => `
    <div class="glass-card specular-card interactive row" style="padding:12px 14px;gap:12px;cursor:pointer" data-act="open-res-detail" data-id="${esc(h.project_id)}" data-author="${esc(h.author)}">
      ${h.icon_url ? `<img class="res-icon-img-lg" src="${esc(h.icon_url)}" loading="lazy" />` : `<div class="res-icon-img-lg row" style="justify-content:center;color:var(--accent);font-weight:700">${esc((h.title || 'M')[0])}</div>`}
      <div class="flex-1 truncate">
        <div class="row" style="gap:7px">
          <span class="truncate" style="font-size:14px;font-weight:700;max-width:240px" title="${esc(h.title)}">${esc(h.title)}</span>
          <span class="badge-info">${platformBadge}</span>
          <span class="truncate" style="font-size:11px;color:var(--t3)">${esc(h.author)}</span>
        </div>
        <div class="truncate" style="font-size:12px;color:var(--t2);margin-top:4px">${esc(h.description)}</div>
        ${(h.categories || []).length ? `<div class="row" style="gap:4px;margin-top:6px;flex-wrap:wrap">${h.categories.slice(0, 4).map((c) => `<span class="badge-neutral" style="padding:1px 7px;font-size:10.5px">${esc(c)}</span>`).join('')}</div>` : ''}
      </div>
      <div class="col" style="align-items:flex-end;gap:2px;flex-shrink:0">
        <span style="font-size:12px;font-weight:600;color:var(--t2);display:inline-flex;align-items:center;gap:4px">${icon('download', 12)} ${fmtDownloads(h.downloads)}</span>
        <span style="font-size:10.5px;color:var(--t3)">${esc(S.modrinthSourceLabel)}</span>
      </div>
      <button class="btn-primary btn-sm" style="min-height:32px;padding:0 15px;border-radius:999px;flex-shrink:0" data-act="open-res-detail" data-id="${esc(h.project_id)}" data-author="${esc(h.author)}">+ 安装</button>
    </div>`).join('')}</div>`;
}

export function renderResourcesResults(S) {
  const totalPages = Math.max(1, Math.ceil((S.modrinthTotalHits || 0) / S.resourcePageSize));

  if (S.modrinthLoading) {
    const skel = Array.from({ length: 6 }, () => `
      <div class="glass-card skeleton-card col" style="padding:13px;gap:9px;min-height:146px">
        <div class="row" style="gap:9px">
          <div class="skeleton-bar" style="width:38px;height:38px;border-radius:10px"></div>
          <div class="flex-1 col" style="gap:6px">
            <div class="skeleton-bar" style="width:72%;height:11px"></div>
            <div class="skeleton-bar" style="width:44%;height:9px"></div>
          </div>
        </div>
        <div class="skeleton-bar" style="width:100%;height:10px"></div>
        <div class="skeleton-bar" style="width:76%;height:10px"></div>
        <div class="row-between" style="margin-top:auto">
          <div class="skeleton-bar" style="width:58px;height:16px;border-radius:8px"></div>
          <div class="skeleton-bar" style="width:56px;height:26px;border-radius:8px"></div>
        </div>
      </div>`).join('');
    return `<div class="res-grid">${skel}</div>`;
  }

  if (!S.modrinthHits.length) {
    return `<div class="glass-card col" style="padding:32px 24px;align-items:center;gap:12px;margin:24px auto;max-width:400px;text-align:center">
      <div style="color:var(--t3)">${icon('search', 34)}</div>
      <div style="font-size:15.5px;font-weight:700">未找到匹配的资源</div>
      <div style="font-size:12px;color:var(--t3);line-height:1.5">可尝试清除筛选条件、换个关键词，或切换至国内 MCIM 镜像重新加载。</div>
      <div class="row" style="margin-top:4px">
        <button class="btn-ghost" data-act="clear-res-filters">清除筛选</button>
        <button class="btn-ghost" data-act="toggle-mcim">切换镜像</button>
        <button class="btn-primary" style="min-height:34px;padding:0 16px;font-size:12.5px" data-act="search-resources">重新加载</button>
      </div>
    </div>`;
  }

  const cartBar = (S.resCart || []).length ? `
    <div class="cart-float-bar">
      <div class="row flex-1 truncate" style="gap:10px">
        <span style="color:var(--accent);display:flex">${icon('shoppingBag', 18)}</span>
        <div class="truncate">
          <b style="font-size:13px">批量安装购物袋 · 已选 ${S.resCart.length} 项</b>
          <div class="truncate" style="font-size:11px;color:var(--t3)">${esc(S.resCart.map((c) => c.title).join(' · '))}</div>
        </div>
      </div>
      <div class="row" style="gap:7px;flex-shrink:0">
        <button class="btn-ghost btn-sm" data-act="cart-clear">清空</button>
        <button class="btn-primary btn-sm" style="min-height:34px;padding:0 16px;border-radius:999px" data-act="cart-install-all" ${S.cartInstalling ? 'disabled' : ''}>${icon('download', 13)} ${S.cartInstalling ? '批量安装中...' : `一键装入 ${esc(S.selectedInstance()?.id || '当前实例')}`}</button>
      </div>
    </div>` : '';

  // Exact WPF Featured Dual-Section (🔥 热门 + 🆕 最新) when browsing default精选 view!
  const isFeatured = !S.resourceExpandedAll && !S.resourceQuery?.trim() && !S.resourceCat && S.resourceEnv === 'all' && !S.resourceVer && S.resourcePage === 0;
  if (isFeatured) {
    const hotHits = S.modrinthHits.slice(0, 6);
    const newHits = (S.modrinthNewestHits && S.modrinthNewestHits.length ? S.modrinthNewestHits : S.modrinthHits.slice(6, 12)).slice(0, 6);
    return `
      <div class="col" style="gap:12px">
        <div class="row-between">
          <span class="row" style="font-size:14.5px;font-weight:700;gap:6px"><span style="color:var(--accent);display:flex">${icon('sparkles', 15)}</span> 热门</span>
          <span style="font-size:11.5px;color:var(--t3)">社区下载最多</span>
        </div>
        ${renderProjectCardsBlock(S, hotHits)}
        ${newHits.length ? `
          <div class="row-between" style="margin-top:6px">
            <span class="row" style="font-size:14.5px;font-weight:700;gap:6px"><span style="color:var(--accent);display:flex">${icon('refresh', 14)}</span> 最新</span>
            <span style="font-size:11.5px;color:var(--t3)">最近更新</span>
          </div>
          ${renderProjectCardsBlock(S, newHits)}` : ''}
        <div class="row" style="justify-content:center;padding:8px 0 14px">
          <button class="btn-ghost" data-act="res-expand-all">展开全部 ${S.modrinthTotalHits} 个资源</button>
        </div>
        ${cartBar}
      </div>`;
  }

  return `<div class="col" style="gap:10px">
    <div class="row-between">
      <span style="font-size:14px;font-weight:700">搜索结果 · ${S.modrinthTotalHits} 个</span>
      <button class="btn-tool" style="min-height:28px;font-size:11.5px" data-act="res-back-featured">返回精选</button>
    </div>
    ${renderProjectCardsBlock(S, S.modrinthHits)}
    <div class="row" style="justify-content:center;padding:12px 0 16px;gap:12px">
      <button class="btn-ghost" data-act="res-page-prev" ${S.resourcePage <= 0 ? 'disabled style="opacity:.4"' : ''}>上一页</button>
      <span style="font-size:12px;color:var(--t3)">第 ${S.resourcePage + 1} / ${totalPages} 页 · 共 ${S.modrinthTotalHits} 条</span>
      <button class="btn-ghost" data-act="res-page-next" ${S.resourcePage + 1 >= totalPages ? 'disabled style="opacity:.4"' : ''}>下一页</button>
    </div>
    ${cartBar}
  </div>`;
}

export function renderResources(S) {
  const collapsed = S.resourceSidebarCollapsed;
  const info = RES_KIND_INFO[S.resourceKind] || RES_KIND_INFO.mod;
  const mirrorTxt = S.cfg.prefer_mcim_mirror ? 'MCIM 镜像' : '官方源';

  return `<div class="resources-layout">
    <aside class="glass-card res-sidebar ${collapsed ? 'collapsed' : ''}" id="res-sidebar">
      <div class="res-sidebar-head">
        <span class="res-sidebar-text" style="font-size:11.5px;font-weight:700;color:var(--t3);padding-left:4px">资源站</span>
        <button class="btn-circle" id="res-sidebar-toggle-btn" style="width:26px;height:26px" data-act="toggle-res-sidebar" title="收起 / 展开侧栏">
          ${icon(collapsed ? 'chevronRight' : 'chevronLeft', 13)}
        </button>
      </div>

      <div class="res-nav-list" data-seg="res-side">
        <div class="seg-thumb soft"></div>
        ${RES_SIDE_ORDER.map((k) => {
          const item = RES_KIND_INFO[k];
          return `<button class="res-nav-btn ${S.resourceKind === k ? 'active' : ''}" data-act="res-kind" data-val="${k}" title="${item.lbl}">
            ${icon(item.ic, 16)}
            <span class="res-sidebar-text">${item.lbl}</span>
          </button>`;
        }).join('')}
      </div>

      <div class="res-sidebar-extras">
        <button class="btn-tool" style="width:100%;margin-top:4px" data-act="res-expand-all">展开全部</button>
        <div class="divider"></div>
        <div style="font-size:11px;font-weight:700;color:var(--t3);padding-left:6px">已安装 (${S.mods.length})</div>
        <div class="col" style="gap:3px;overflow-y:auto;flex:1;min-height:0">
          ${S.mods.slice(0, 10).map((m) => `
            <div class="row-between" style="font-size:11.5px;color:var(--t2);padding:3px 6px;border-radius:8px">
              <span class="truncate flex-1" title="${esc(m.display_name)}">${esc(m.display_name)}</span>
              <button class="chrome-btn" style="width:20px;height:20px;color:var(--t3)" data-act="del-content" data-path="${esc(m.path)}" title="移入回收站">${icon('close', 11)}</button>
            </div>`).join('') || '<div style="font-size:11px;color:var(--t4);padding:4px 6px">暂无已装模组</div>'}
        </div>
        <button class="btn-tool" style="width:100%" data-act="import-mrpack">${icon('box', 13)} 导入整合包</button>
        <button class="btn-tool" style="width:100%" data-act="open-active-folder">${icon('folder', 13)} 本地 Mod</button>
      </div>
    </aside>

    <div class="res-main" id="res-main-scroll">
      <div class="row-between" style="gap:10px">
        <div>
          <div id="res-kind-heading" class="row" style="font-size:21px;font-weight:800;color:var(--t1);gap:8px">
            <span style="display:flex;color:var(--t1)">${icon(info.ic, 20)}</span>
            <span>${info.title}</span>
          </div>
          <div id="res-src-sub" style="font-size:11.5px;color:var(--t3);margin-top:2px">当前内容源：${S.resourceSource === 'curseforge' ? 'CurseForge' : `Modrinth (${mirrorTxt})`}</div>
        </div>
        <div class="row" style="gap:8px">
          <button class="btn-ghost active" data-act="open-recipes-modal" title="高帧电竞 / 电影光影 / 生电红石 / QoL 一键配方包">${icon('sparkles', 14)} 一键配方</button>
          <button class="btn-ghost" id="res-mirror-btn" data-act="toggle-mcim">${icon('globe', 14)} ${mirrorTxt}</button>
          <button class="btn-ghost" data-act="search-resources" data-force="1">${icon('refresh', 13)} 刷新</button>
        </div>
      </div>

      <!-- Full-width atmospheric category capsule bar (1:1 WPF Image 1!) -->
      <div class="seg-control res-cat-bar" data-seg="res-kind">
        <div class="seg-thumb"></div>
        ${RES_KINDS.map(([k, lbl, ic]) => `<button class="seg-btn ${S.resourceKind === k ? 'active' : ''}" data-act="res-kind" data-val="${k}">${icon(ic, 14)} <span>${lbl}</span></button>`).join('')}
      </div>

      <!-- Borderless soft search + Glass Dropdown source + generous Search CTA -->
      <div class="row" style="gap:9px">
        <div class="search-box flex-1">
          <span style="color:var(--t3);display:flex">${icon('search', 15)}</span>
          <input placeholder="搜索模组、整合包、资源包…" value="${esc(S.resourceQuery)}" data-bind="resourceQuery" data-enter="search-resources" />
        </div>
        ${renderGlassDropdown({
          id: 'res-src-dd',
          bindKey: 'resourceSource',
          value: S.resourceSource,
          variant: 'tall',
          width: '184px',
          options: [
            { val: 'modrinth', label: '所有来源 · Modrinth' },
            { val: 'curseforge', label: '所有来源 · CurseForge' },
          ],
        })}
        <button class="btn-primary" style="min-height:40px;padding:0 24px;font-size:13.5px" data-act="search-resources">搜索</button>
      </div>

      <!-- Sleek compact sort / count / view toolbar -->
      <div class="row" style="gap:14px;flex-wrap:wrap">
        <div class="row" style="gap:7px">
          <span style="font-size:12px;color:var(--t3)">排序方式</span>
          ${renderGlassDropdown({
            id: 'res-sort-dd',
            bindKey: 'resourceSort',
            value: S.resourceSort,
            width: '116px',
            options: [
              { val: 'downloads', label: '下载量' },
              { val: 'relevance', label: '相关度' },
              { val: 'updated', label: '最近更新' },
            ],
          })}
        </div>
        <div class="row" style="gap:7px">
          <span style="font-size:12px;color:var(--t3)">查看数量</span>
          ${renderGlassDropdown({
            id: 'res-size-dd',
            bindKey: 'resourcePageSize',
            value: String(S.resourcePageSize),
            width: '74px',
            options: [
              { val: '12', label: '12' },
              { val: '20', label: '20' },
              { val: '36', label: '36' },
            ],
          })}
        </div>
        <button class="btn-tool" id="res-view-toggle-btn" data-act="toggle-res-grid" title="网格 / 列表切换">
          ${icon(S.resourceGridView ? 'grid' : 'list', 14)} <span>${S.resourceGridView ? '网格' : '列表'}</span>
        </button>
      </div>

      <div id="res-results-slot">${renderResourcesResults(S)}</div>
    </div>
  </div>`;
}

// Exact WPF Image 2 category chips order & labels!
const RES_CATS = [
  ['multiplayer', '多人'], ['technology', '科技'], ['adventure', '冒险'], ['magic', '魔法'],
  ['lightweight', '轻量'], ['quests', '任务'], ['kitchen-sink', '水槽'], ['challenging', '挑战'],
  ['optimization', '优化'], ['combat', '战斗'], ['decoration', '建造'],
  ['worldgen', '世界生成'], ['mobs', '生物'], ['equipment', '装备'],
  ['food', '食物'], ['transportation', '运输'], ['redstone', '红石'], ['utility', '实用'],
];

export function renderResourceFilterDrawer(S) {
  const cq = (S.resourceCatSearch || '').trim().toLowerCase();
  const cats = RES_CATS.filter(([s, l]) => !cq || s.includes(cq) || l.includes(cq));
  return `
    <div style="font-size:15px;font-weight:700;color:var(--t1)">筛选</div>

    <div>
      <div class="row-between" style="margin-bottom:8px">
        <span style="font-size:12px;font-weight:700;color:var(--t2)">类别</span>
        <button class="btn-circle" style="width:24px;height:24px" data-act="toggle-res-cat-collapse" title="展开 / 收起类别">
          <span id="res-cat-chev" class="acc-chevron ${S.resourceCatCollapsed ? '' : 'open'}" style="display:flex">${icon('chevronUp', 12)}</span>
        </button>
      </div>
      <div id="res-cat-acc" class="acc-dropdown-wrap ${S.resourceCatCollapsed ? '' : 'open'}" style="margin-top:0">
        <div class="acc-dropdown-inner" style="padding:1px 1px 4px">
          <div class="filter-chip-group" data-seg="res-cat" id="res-cat-group">
            <div class="seg-thumb chip-thumb"></div>
            ${cats.map(([slug, lbl]) => `<button class="filter-chip ${S.resourceCat === slug ? 'active' : ''}" data-act="res-cat" data-val="${slug}">${lbl}</button>`).join('')}
          </div>
        </div>
      </div>
    </div>

    <div>
      <div style="font-size:12px;font-weight:700;color:var(--t2);margin-bottom:6px">包含内容</div>
      <div class="search-box sm">
        <span style="color:var(--t3);display:flex">${icon('search', 13)}</span>
        <input placeholder="按包含内容筛选…" value="${esc(S.resourceCatSearch)}" data-bind="resourceCatSearch" />
      </div>
    </div>

    <div>
      <div style="font-size:12px;font-weight:700;color:var(--t2);margin-bottom:7px">运行环境</div>
      <div class="filter-chip-group" data-seg="res-env" id="res-env-group">
        <div class="seg-thumb chip-thumb"></div>
        ${[['all', '全部'], ['client', '客户端'], ['server', '服务端']].map(([k, l]) => `<button class="filter-chip ${S.resourceEnv === k ? 'active' : ''}" data-act="res-env" data-val="${k}">${l}</button>`).join('')}
      </div>
    </div>

    <div>
      <div style="font-size:12px;font-weight:700;color:var(--t2);margin-bottom:7px">游戏版本</div>
      <div class="filter-chip-group" data-seg="res-ver" id="res-ver-group">
        <div class="seg-thumb chip-thumb"></div>
        ${['1.21', '1.20', '1.19', '1.18', '1.17', '1.16', '1.12'].map((v) => `<button class="filter-chip ${S.resourceVer === v ? 'active' : ''}" data-act="res-ver" data-val="${v}">${v}</button>`).join('')}
      </div>
    </div>

    <button class="btn-ghost" style="width:100%;margin-top:6px" data-act="clear-res-filters">清除筛选</button>
  `;
}

// ── 4. RESOURCE DETAIL 3-TAB PAGE + MARKDOWN RENDERER (1:1 r5c-light-resdetail.png!) ──

export function renderResourceDetailTabBody(S) {
  const proj = S.detailProject;
  if (!proj) return '';

  if (S.detailTab === 'description') {
    const rawBody = S.detailTranslated || proj.body || proj.description || '暂无详细介绍';
    return `<div class="glass-card col" style="padding:22px 24px;gap:12px">
      <div class="row-between">
        <div class="row" style="font-weight:700;font-size:15px">${icon('book', 16)} 描述</div>
        ${S.detailTranslated ? '<span class="badge-accent">中文翻译视图</span>' : ''}
      </div>
      <div class="md-body">${renderMarkdown(rawBody)}</div>
    </div>`;
  }

  if (S.detailTab === 'versions') {
    const vf = (S.detailVerFilter || '').trim().toLowerCase();
    const lf = (S.detailLoaderFilter || '').trim().toLowerCase();
    const filtered = S.detailVersions.filter((v) =>
      (!vf || (v.game_versions || []).some((g) => g.toLowerCase().includes(vf))) &&
      (!lf || (v.loaders || []).some((l) => l.toLowerCase().includes(lf)))
    );
    const shown = S.detailShowAllVers ? filtered : filtered.slice(0, 20);
    return `<div class="col" style="gap:10px">
      <div class="row" style="flex-wrap:wrap;gap:8px">
        <div class="search-box sm pill" style="width:180px">
          <span style="color:var(--t3);display:flex">${icon('search', 13)}</span>
          <input placeholder="筛 MC 版本 (如 1.21)" value="${esc(S.detailVerFilter)}" data-bind="detailVerFilter" />
        </div>
        ${renderGlassDropdown({
          id: 'detail-loader-dd',
          bindKey: 'detailLoaderFilter',
          value: S.detailLoaderFilter || '',
          variant: 'pill',
          width: '132px',
          options: [
            { val: '', label: '全部加载器' },
            { val: 'fabric', label: 'Fabric' },
            { val: 'forge', label: 'Forge' },
            { val: 'neoforge', label: 'NeoForge' },
            { val: 'quilt', label: 'Quilt' },
          ],
        })}
        <button class="btn-ghost btn-sm" data-act="clear-detail-filters">清除筛选</button>
        <div class="flex-1"></div>
        <span style="font-size:12px;color:var(--t3)">共 ${filtered.length} 个匹配版本</span>
      </div>
      <div class="col" style="gap:8px" data-stagger-host>
        ${shown.map((v) => {
          const actInst = S.selectedInstance();
          const instMc = actInst?.mc_version || '';
          const instL = (actInst?.loader || '').toLowerCase();
          const mcOk = instMc && (v.game_versions || []).includes(instMc);
          const lOk = !instL || instL === 'vanilla' || !(v.loaders || []).length || (v.loaders || []).some((l) => l.toLowerCase() === instL);
          const isMatch = mcOk && lOk;
          return `<div class="glass-card-sm specular-card row" style="padding:12px 15px;gap:10px;${isMatch ? 'border-color:color-mix(in srgb,var(--accent) 45%,var(--glass-border))' : ''}">
            <div class="flex-1 truncate">
              <div class="row" style="gap:7px">
                <span class="truncate" style="font-weight:700;font-size:13.5px">${esc(v.name || v.version_number)}</span>
                ${isMatch ? `<span class="badge-accent" style="font-size:10.5px">✓ 匹配当前实例</span>` : ''}
              </div>
              <div class="row" style="margin-top:4px;flex-wrap:wrap;gap:5px">
                ${(v.loaders || []).slice(0, 3).map((l) => `<span class="badge-accent">${esc(l)}</span>`).join('')}
                ${(v.game_versions || []).slice(0, 4).map((g) => `<span class="badge-neutral">${esc(g)}</span>`).join('')}
                <span style="font-size:11px;color:var(--t3)">${esc((v.date_published || '').slice(0, 10))}</span>
              </div>
            </div>
            <button class="btn-primary btn-sm" style="min-height:32px;padding:0 15px;border-radius:999px" data-act="open-install-picker" data-ver-idx="${S.detailVersions.indexOf(v)}">${icon('download', 13)} 安装</button>
          </div>`;
        }).join('')}
      </div>
      ${filtered.length > 20 && !S.detailShowAllVers ? `<button class="btn-ghost" style="align-self:center" data-act="show-all-detail-vers">展开全部 ${filtered.length} 个版本</button>` : ''}
    </div>`;
  }

  const gal = proj.gallery || [];
  return gal.length
    ? `<div style="display:grid;grid-template-columns:repeat(2,1fr);gap:12px" data-stagger-host>${gal.map((g, gi) => `
        <button class="glass-card specular-card interactive col" style="padding:10px;gap:8px;overflow:hidden;cursor:pointer;text-align:left" data-act="open-gallery-lightbox" data-idx="${gi}">
          <img src="${esc(g.url)}" style="width:100%;height:190px;object-fit:cover;border-radius:12px" loading="lazy" />
          ${g.title ? `<div style="font-weight:600;font-size:13px;color:var(--t1)">${esc(g.title)}</div>` : ''}
        </button>`).join('')}</div>`
    : `<div class="glass-card" style="padding:28px;text-align:center;color:var(--t3)">该项目暂无图库截图</div>`;
}

export function renderResourceDetail(S) {
  if (S.detailLoading) {
    return `<div class="page-pad"><button class="btn-ghost" style="width:fit-content" data-act="nav-back">${icon('arrowLeft', 14)} 返回</button><div class="glass-card" style="padding:36px;text-align:center;color:var(--t2)">正在加载项目详情与兼容版本列表...</div></div>`;
  }
  const proj = S.detailProject;
  if (!proj) {
    return `<div class="page-pad"><button class="btn-ghost" style="width:fit-content" data-act="nav-back">${icon('arrowLeft', 14)} 返回</button><div class="glass-card" style="padding:28px;color:var(--t3)">未加载到资源项目</div></div>`;
  }

  const latestVer = S.detailVersions[0];
  return `<div class="page-pad">
    <div class="row" style="gap:12px">
      <button class="btn-circle" style="width:36px;height:36px" data-act="nav-back">${icon('arrowLeft', 15)}</button>
      <div class="page-h1" style="font-size:21px">资源详情</div>
    </div>

    <div class="glass-card specular-card row" style="padding:20px 22px;gap:18px;flex-wrap:wrap">
      ${proj.icon_url ? `<img src="${esc(proj.icon_url)}" style="width:76px;height:76px;border-radius:16px;object-fit:cover;border:1px solid var(--glass-border);flex-shrink:0" />` : `<div class="hero-inst-icon" style="width:76px;height:76px">${icon('cube', 32)}</div>`}
      <div class="flex-1" style="min-width:220px">
        <div style="font-size:22px;font-weight:700;line-height:1.25">${esc(proj.title)}</div>
        <div class="row" style="margin-top:5px;gap:8px;flex-wrap:wrap">
          <span style="font-size:13px;color:var(--accent);font-weight:600">by ${esc(S.detailAuthor || proj.author || (String(proj.project_id || '').startsWith('cf:') ? 'CurseForge' : 'Modrinth'))}</span>
          <span class="badge-accent">${esc(String(proj.project_id || '').startsWith('cf:') ? 'CurseForge' : 'Modrinth')}</span>
        </div>
        <div style="font-size:13px;color:var(--t2);margin-top:7px;line-height:1.5">${esc(proj.description)}</div>
      </div>
      <div class="col" style="align-items:flex-end;gap:10px;flex-shrink:0">
        <div class="row">
          <div class="inset-card" style="min-width:92px;padding:8px 12px;text-align:center"><div class="kpi-val" style="font-size:16px">${fmtDownloads(proj.downloads)}</div><div class="kpi-label" style="margin:0">下载量</div></div>
          <div class="inset-card" style="min-width:92px;padding:8px 12px;text-align:center"><div class="kpi-val" style="font-size:16px">${fmtDownloads(proj.followers)}</div><div class="kpi-label" style="margin:0">关注者</div></div>
        </div>
        <div class="row">
          <button class="btn-ghost" data-act="detail-translate">${icon('translate', 14)} ${S.detailTranslating ? '翻译中...' : S.detailTranslated ? '看原文' : '翻译'}</button>
          ${latestVer ? `<button class="btn-primary" data-act="open-install-picker" data-ver-idx="0">${icon('download', 14)} 安装</button>` : ''}
        </div>
      </div>
    </div>

    <div class="seg-control" data-seg="detail-tab" style="width:fit-content">
      <div class="seg-thumb"></div>
      <button class="seg-btn ${S.detailTab === 'description' ? 'active' : ''}" data-act="detail-tab" data-val="description">描述</button>
      <button class="seg-btn ${S.detailTab === 'versions' ? 'active' : ''}" data-act="detail-tab" data-val="versions">版本 (${S.detailVersions.length})</button>
      <button class="seg-btn ${S.detailTab === 'gallery' ? 'active' : ''}" data-act="detail-tab" data-val="gallery">图库 (${(proj.gallery || []).length})</button>
    </div>

    <div id="detail-tab-slot">${renderResourceDetailTabBody(S)}</div>
  </div>`;
}

export function renderResourceDetailDrawer(S) {
  const proj = S.detailProject;
  if (!proj) return `<div style="font-size:12.5px;color:var(--t3)">正在加载侧栏信息...</div>`;
  const links = [
    ['报告问题', proj.issues_url, 'bug'],
    ['查看源代码', proj.source_url, 'code'],
    ['前往 Wiki', proj.wiki_url, 'book'],
    ['加入 Discord 服务器', proj.discord_url, 'globe'],
    ['项目主页', proj.project_url || `https://modrinth.com/project/${proj.slug || proj.project_id}`, 'external'],
  ].filter(([, u]) => u);
  return `
    <div style="font-size:14px;font-weight:700">兼容性</div>
    <div style="font-size:11.5px;color:var(--t3)">Minecraft: Java 版</div>
    <div style="display:flex;flex-wrap:wrap;gap:5px">
      ${(proj.game_versions || []).slice().reverse().slice(0, 12).map((v) => `<span class="badge-neutral">${esc(v)}</span>`).join('')}
    </div>
    <div style="font-size:11.5px;color:var(--t3);margin-top:4px">平台</div>
    <div style="display:flex;flex-wrap:wrap;gap:5px">
      ${(proj.loaders || []).map((l) => `<span class="badge-accent">${esc(l)}</span>`).join('')}
    </div>
    <div style="font-size:11.5px;color:var(--t3);margin-top:4px">支持的环境</div>
    <div class="row" style="flex-wrap:wrap">
      ${proj.client_side && proj.client_side !== 'unsupported' ? `<span class="badge-neutral">客户端 (${esc(proj.client_side)})</span>` : ''}
      ${proj.server_side && proj.server_side !== 'unsupported' ? `<span class="badge-neutral">服务端 (${esc(proj.server_side)})</span>` : ''}
    </div>
    <div class="divider"></div>
    <div style="font-size:14px;font-weight:700">相关链接</div>
    <div class="col" style="gap:6px">
      ${links.map(([lbl, url, ic]) => `<button class="btn-ghost" style="width:100%;justify-content:center;border-radius:12px" data-act="open-url" data-url="${esc(url)}">${icon(ic, 13)} ${lbl}</button>`).join('')}
    </div>
    <div class="divider"></div>
    <div style="font-size:14px;font-weight:700">标签</div>
    <div style="display:flex;flex-wrap:wrap;gap:5px">${(proj.categories || []).map((c) => `<span class="badge-neutral">${esc(c)}</span>`).join('')}</div>
    <div class="divider"></div>
    <div style="font-size:14px;font-weight:700">信息</div>
    <div style="font-size:12px;color:var(--t2);line-height:1.8">
      <div>许可证：<b>${esc(proj.license || 'MIT')}</b></div>
      <div>发布于：${esc((proj.published || '').slice(0, 10))}</div>
      <div>更新于：${esc((proj.updated || '').slice(0, 10))}</div>
    </div>
  `;
}

// ── 5. DOWNLOAD / INSTANCES LIBRARY + LOADER SELECTION + DOWNLOAD MANAGER ────

export function renderDownloadList(S) {
  const q = (S.instanceSearch || '').trim().toLowerCase();
  const f = S.instanceFilter || 'all';
  const list = S.instances.filter((i) => {
    if (i.is_broken) return false;
    if (f === 'modpack' && !i.has_modpack_meta) return false;
    if (f === 'server' && !i.has_servers_dat) return false;
    if (f === 'custom' && i.loader === 'Vanilla') return false;
    return !q || i.id.toLowerCase().includes(q) || (i.mc_version || '').toLowerCase().includes(q) || (i.loader || '').toLowerCase().includes(q);
  });

  return list.length
    ? list.map((inst) => `
        <div class="glass-card specular-card interactive row" style="padding:14px 18px;gap:14px">
          <div class="hero-inst-icon" style="width:46px;height:46px;border-radius:14px">${icon(inst.loader && inst.loader !== 'Vanilla' ? 'cpu' : 'cube', 21)}</div>
          <div class="flex-1 truncate">
            <div class="truncate" style="font-size:15.5px;font-weight:700" title="${esc(inst.id)}">${esc(inst.id)}</div>
            <div class="row" style="margin-top:4px;gap:6px;flex-wrap:wrap">
              <span class="badge-accent">${esc(inst.loader)}${inst.loader_version ? ' ' + esc(inst.loader_version) : ''}</span>
              <span class="badge-neutral">${esc(inst.mc_version)}</span>
              <span class="badge-neutral">${inst.mod_count} Mod</span>
              <span class="badge-neutral">Java ${inst.required_java}+</span>
            </div>
          </div>
          <div class="inst-actions">
            <button class="btn-icon-sq" data-act="open-loader-sel" data-id="${esc(inst.id)}" title="更换 / 安装加载器">${icon('cpu', 15)}</button>
            <button class="btn-icon-sq" data-act="open-clone" data-id="${esc(inst.id)}" title="克隆实例">${icon('copy', 14)}</button>
            <button class="btn-icon-sq" data-act="create-shortcut" data-id="${esc(inst.id)}" title="创建桌面快捷方式">${icon('window', 14)}</button>
            <button class="btn-icon-sq danger" data-act="open-delete" data-id="${esc(inst.id)}" title="删除实例">${icon('trash', 14)}</button>
            <button class="btn-ghost" style="min-height:34px;padding:0 14px;font-size:12.5px" data-act="open-inst-settings" data-id="${esc(inst.id)}">${icon('settings', 13)} 设置</button>
            <button class="btn-primary" style="min-height:34px;padding:0 17px;font-size:12.5px" data-act="launch-id" data-id="${esc(inst.id)}">${icon('play', 13)} 开始游戏</button>
          </div>
        </div>`).join('')
    : `<div class="glass-card" style="padding:32px;text-align:center;color:var(--t3)">暂无匹配实例，点击右上角「+ 创建实例」安装原版或模组加载器</div>`;
}

export function renderDownload(S) {
  const f = S.instanceFilter || 'all';
  const validCount = S.instances.filter((i) => !i.is_broken).length;
  return `<div class="page-pad">
    <div class="page-header-row">
      <div><div class="page-h1">实例库</div><div class="page-sub">管理已安装的游戏版本，或创建并安装新的实例与加载器</div></div>
      <div class="row" style="flex-wrap:wrap">
        <button class="btn-ghost" data-act="open-importer-modal" title="从 Prism / MultiMC / Modrinth App 或自定义目录一键迁移存档与 Mod">${icon('upload', 14)} 迁移导入</button>
        <button class="btn-ghost" data-act="open-share-modal" title="一键导出或导入好友的紧凑 Mod 分享码">${icon('share2', 14)} Mod 分享码</button>
        <button class="btn-ghost" data-act="nav" data-page="downloads">${icon('download', 14)} 下载进度</button>
        <button class="btn-ghost" data-act="refresh-local">${icon('refresh', 14)} 刷新</button>
        <button class="btn-primary" data-act="open-create-wizard">${icon('plus', 14)} 创建实例</button>
      </div>
    </div>

    <div class="row-between" style="flex-wrap:wrap;gap:10px">
      <div class="row" style="gap:10px">
        <div class="seg-control" data-seg="inst-filter">
          <div class="seg-thumb"></div>
          ${[['all', '全部实例'], ['modpack', '整合包'], ['server', '服务器'], ['custom', '自定义']].map(([k, l]) =>
            `<button class="seg-btn ${f === k ? 'active' : ''}" data-act="inst-filter" data-val="${k}">${l}</button>`).join('')}
        </div>
        <span style="font-size:12.5px;color:var(--t3)">${validCount} 个实例</span>
      </div>
      <div class="search-box sm pill" style="width:240px">
        <span style="color:var(--t3);display:flex">${icon('search', 14)}</span>
        <input placeholder="搜索实例名 / 版本号…" value="${esc(S.instanceSearch)}" data-bind="instanceSearch" />
      </div>
    </div>

    <div id="download-list-slot" class="col" style="gap:10px" data-stagger-host>${renderDownloadList(S)}</div>
  </div>`;
}

export function renderLoaderVersionChips(S, k, name) {
  if (S.wizardLoaderKind !== k) return '';
  if (S.wizardLoaderLoading) return `<div style="font-size:12.5px;color:var(--t3)">正在从镜像源获取 ${name} 版本列表...</div>`;
  if (!S.wizardLoaderVersions.length) return `<div style="font-size:12.5px;color:var(--t3)">该 Minecraft 版本暂未收录 ${name} 构建</div>`;
  return `<div style="display:flex;flex-wrap:wrap;gap:6px;max-height:150px;overflow-y:auto">${S.wizardLoaderVersions.slice(0, 30).map((lv) => `
    <button class="btn-ghost ${S.wizardLoaderSelected === lv.version ? 'active' : ''}" style="padding:5px 11px;font-size:12px;border-radius:10px" data-act="wiz-loader-ver" data-val="${esc(lv.version)}">${esc(lv.version)}${lv.stable ? ' · 稳定' : ''}</button>`).join('')}</div>`;
}

export function renderLoaderSelection(S) {
  const mcVer = S.wizardMc?.id || S.loaderTargetInstance || '1.21.4';
  const loaders = [
    ['fabric', 'Fabric', '推荐', '轻量高速现代加载器 · 点击展开选择', 'cpu', true],
    ['forge', 'Forge', '', '经典大型模组生态 · 点击展开选择', 'wrench', false],
    ['neoforge', 'NeoForge', '', '现代 Forge 分支 · 高版本首选', 'sparkles', false],
    ['quilt', 'Quilt', '', 'Fabric 兼容社区加载器 · 点击展开选择', 'box', false],
    ['optifine', 'OptiFine', '', '高清光影与性能优化 · 点击展开选择', 'palette', false],
  ];
  return `<div class="page-pad" style="height:100%;display:flex;flex-direction:column">
    <div class="row-between">
      <div class="row" style="gap:12px">
        <button class="btn-circle" style="width:36px;height:36px" data-act="nav-back">${icon('arrowLeft', 15)}</button>
        <div class="hero-inst-icon" style="width:44px;height:44px;border-radius:13px">${icon('cube', 20)}</div>
        <div>
          <div style="font-size:21px;font-weight:700">Minecraft <span style="color:var(--accent)">${esc(mcVer)}</span></div>
          <div style="font-size:12px;color:var(--t3)">选择模组加载器（可留空直接安装纯原版）</div>
        </div>
      </div>
      <span id="loader-selected-badge" class="badge-accent">${S.wizardLoaderKind === 'vanilla' ? '纯原版 Vanilla（未附加加载器）' : `${S.wizardLoaderKind.toUpperCase()} ${esc(S.wizardLoaderSelected || '')}`}</span>
    </div>

    <div class="col flex-1" style="gap:10px" data-stagger-host>
      ${loaders.map(([k, name, tag, desc, ic, isRec]) => {
        const active = S.wizardLoaderKind === k;
        return `<div class="glass-card specular-card" data-loader-card="${k}" style="padding:16px 18px;${active ? 'border-color:var(--accent);background:linear-gradient(180deg, rgba(var(--accent-rgb), 0.08), rgba(var(--accent-rgb), 0.02))' : ''}">
          <div class="row" style="cursor:pointer;gap:12px" data-act="wiz-loader-kind" data-val="${k}">
            <div class="news-icon" style="width:42px;height:42px;border-radius:12px;${isRec ? '' : 'background:var(--surface-pill);border-color:var(--glass-border);color:var(--t2)'}">${icon(ic, 19)}</div>
            <div class="flex-1">
              <div class="row" style="gap:8px"><span style="font-size:16px;font-weight:700">${name}</span>${tag ? `<span class="badge-accent">${tag}</span>` : ''}</div>
              <div style="font-size:12px;color:var(--t3);margin-top:2px">${desc}</div>
            </div>
            <span class="acc-chevron ${active ? 'open' : ''}">${icon('chevronDown', 16)}</span>
          </div>
          <div class="loader-accordion-wrap ${active ? 'open' : ''}" data-loader-acc="${k}">
            <div class="loader-accordion-inner">
              <div style="padding-top:12px;border-top:1px solid var(--divider)" data-loader-body="${k}">
                ${renderLoaderVersionChips(S, k, name)}
              </div>
            </div>
          </div>
        </div>`;
      }).join('')}
    </div>

    <div class="row-between" style="padding-top:12px;border-top:1px solid var(--divider)">
      <span class="row" style="font-size:12px;color:var(--t3);gap:6px">${icon('info', 14)} 安装完成后将自动刷新实例库，并支持一键进入模组管理。</span>
      <div class="row">
        <button class="btn-ghost" data-act="nav-back">返回</button>
        <button class="btn-primary" data-act="wiz-install-confirm" ${S.installingVanilla ? 'disabled' : ''}>${icon('download', 14)} ${S.installingVanilla ? '正在安装...' : '开始安装'}</button>
      </div>
    </div>
  </div>`;
}

export function renderDownloadManager(S) {
  const active = S.downloadTasks.filter((t) => !t.done);
  const failed = S.downloadTasks.filter((t) => t.failed);
  const retryable = S.downloadTasks.filter((t) => (t.failed || t.cancelled) && t.retryPayload);
  const avgPct = active.length ? ((active.reduce((a, b) => a + (b.progress || 0), 0) / active.length) * 100).toFixed(1) : '0.0';

  return `<div style="display:grid;grid-template-columns:236px 1fr;gap:16px;padding:18px 22px;height:100%;overflow:hidden">
    <aside class="glass-card col" style="padding:18px 16px;gap:11px;height:100%;overflow-y:auto">
      <div style="font-size:17px;font-weight:700;padding-left:2px">下载概览</div>
      <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">当前进度</div><div class="kpi-val mono" id="dl-avg-pct" style="font-size:21px">${avgPct} %</div></div>
      <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">传输状态</div><div class="kpi-val" style="font-size:16px;color:var(--accent)">${active.length ? '多路并行拉取中' : '空闲就绪'}</div></div>
      <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">进行中 / 失败</div><div class="kpi-val mono" style="font-size:20px">${active.length} <span style="font-size:13px;color:var(--t3)">/ ${failed.length}</span></div></div>
      <div class="flex-1"></div>
      <button class="inset-card interactive row" style="padding:12px;gap:10px;text-align:left;cursor:pointer;width:100%" data-act="open-active-folder">
        <div class="news-icon">${icon('folder', 16)}</div>
        <div class="truncate"><div style="font-weight:700;font-size:13px;color:var(--t1)">打开目录</div><div style="font-size:11px;color:var(--t3)">浏览已下载的文件</div></div>
      </button>
    </aside>

    <div class="col" style="height:100%;overflow-y:auto;gap:14px;padding:4px 4px 12px 0">
      <div class="row-between">
        <div class="row" style="gap:10px">
          <button class="btn-circle" style="width:34px;height:34px" data-act="nav-back">${icon('arrowLeft', 14)}</button>
          <div>
            <div style="font-size:20px;font-weight:700">下载队列</div>
            <div style="font-size:11.5px;color:var(--t3)">实时追踪游戏核心、补全修复、JRE、EasyTier 与资源站任务（支持单任务随时取消）</div>
          </div>
        </div>
        <div class="row" style="gap:8px">
          <button class="btn-circle warn" style="width:34px;height:34px" data-act="retry-failed-dls" title="重试失败/已取消任务 (${retryable.length})" ${retryable.length ? '' : 'disabled'}>${icon('rotateCcw', 14)}</button>
          <button class="btn-circle" style="width:34px;height:34px" data-act="clear-done-dls" title="清除已完成">${icon('trash', 14)}</button>
          <button class="btn-circle danger" style="width:34px;height:34px" data-act="clear-all-dls" title="取消进行中任务并清空全部">${icon('close', 14)}</button>
        </div>
      </div>

      ${S.downloadTasks.length
        ? `<div class="col" style="gap:10px" data-stagger-host>${S.downloadTasks.map((t) => `
          <div class="glass-card specular-card col" data-dl-card="${t.id}" style="padding:15px 18px;gap:8px">
            <div class="row-between" style="gap:10px">
              <div class="flex-1 truncate"><div class="truncate" style="font-weight:700;font-size:14px">${esc(t.title)}</div><div class="truncate" style="font-size:11.5px;color:var(--t3)">${esc(t.subtitle)}</div></div>
              <div class="row" style="gap:6px;flex-shrink:0">
                <span id="dl-speed-${t.id}" class="badge-info mono" style="font-size:10.5px;${t.speedLabel && !t.done ? '' : 'display:none'}">${esc(t.speedLabel || '')}</span>
                <span id="dl-pct-${t.id}" class="mono" style="font-size:11.5px;font-weight:700;color:var(--accent);${!t.done ? '' : 'display:none'}">${Math.round((t.progress || 0) * 100)}%</span>
                <span id="dl-status-${t.id}" class="${t.failed ? 'badge-warn' : t.cancelled ? 'badge-neutral' : t.done ? 'badge-accent' : 'badge-neutral'}">${esc(t.statusLabel)}</span>
                ${!t.done ? `<button class="btn-danger btn-sm" style="min-height:23px;padding:0 9px;font-size:11px;border-radius:999px" data-act="cancel-dl" data-val="${t.id}" ${t.cancelling ? 'disabled' : ''}>${t.cancelling ? '取消中...' : '取消'}</button>` : ''}
                ${t.done && (t.failed || t.cancelled) && t.retryPayload ? `<button class="btn-ghost btn-sm" style="min-height:23px;padding:0 9px;font-size:11px;border-radius:999px" data-act="retry-one-dl" data-val="${t.id}">${icon('rotateCcw', 11)} 重试</button>` : ''}
              </div>
            </div>
            <div class="splash-track" style="width:100%"><div id="dl-fill-${t.id}" class="splash-fill" style="width:${Math.round((t.progress || 0) * 100)}%;${t.failed ? 'background:var(--danger)' : t.cancelled ? 'background:var(--t3);opacity:.5' : ''}"></div></div>
            <div id="dl-detail-${t.id}" class="truncate" style="font-size:11.5px;color:${t.failed ? 'var(--danger)' : 'var(--t3)'}" title="${esc(t.detail)}">${esc(t.detail)}</div>
          </div>`).join('')}</div>`
        : `<div class="glass-card specular-card col" style="margin:auto;padding:34px 42px;align-items:center;text-align:center;max-width:440px;gap:12px">
             <div class="hero-inst-icon" style="width:58px;height:58px">${icon('download', 26)}</div>
             <div style="font-size:18px;font-weight:700">当前没有下载任务</div>
             <div style="font-size:12.5px;color:var(--t3);line-height:1.5">安装游戏核心、启动前核心补全、Adoptium JRE、EasyTier 联机核心或资源站模组时，实时速度与进度会显示在这里，并支持单任务随时取消。</div>
             <div class="row" style="margin-top:6px">
               <button class="btn-primary" data-act="nav" data-page="download">前往实例库</button>
               <button class="btn-ghost" data-act="nav" data-page="resources">浏览资源站</button>
             </div>
           </div>`}
    </div>
  </div>`;
}
