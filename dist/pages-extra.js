import { icon } from './icons.js';
import { esc, trunc, fmtPlaytime, sliderPct, maskPath } from './pages-main.js';

// ── 6. SKIN SELECTOR (EXACT WPF THREE.JS WEBGL 3D STAGE + CROSSFADE TABS!) ──

export function renderSkinGalleryInner(S) {
  const isOfficial = S.skinTab === 'official';
  const savedSkins = S.skins.filter((s) => !s.is_official);
  const officialSkins = S.skins.filter((s) => s.is_official);
  const visible = isOfficial ? officialSkins : savedSkins;

  const addTile = !isOfficial
    ? `<button class="skin-card specular-card" style="border-style:dashed;justify-content:center;gap:8px" data-act="import-skin">
         <div class="btn-circle accent" style="width:40px;height:40px">${icon('plus', 18)}</div>
         <div style="font-size:13px;font-weight:700;color:var(--t1)">添加皮肤</div>
         <div style="font-size:11px;color:var(--t3)">拖放 PNG 到窗口</div>
       </button>`
    : '';

  const cards = visible.map((sk) => {
    const origIdx = S.skins.indexOf(sk);
    const sel = origIdx === S.selectedSkinIdx;
    const badge = sk.is_current_account
      ? `<span class="badge-accent">当前使用</span>`
      : sk.is_official
        ? `<span class="badge-neutral">${sk.default_slim ? 'Slim' : 'Classic'}</span>`
        : `<span class="badge-neutral">本地皮肤</span>`;
    const delBtn = !sk.is_official && !sk.is_account && sk.path
      ? `<button class="skin-card-del" data-act="req-del-skin" data-path="${esc(sk.path)}" title="移入回收站">${icon('trash', 12)}</button>`
      : '';
    return `<div class="skin-card specular-card ${sel ? 'selected' : ''}" data-act="select-skin" data-idx="${origIdx}">
      ${delBtn}
      <img class="skin-thumb" src="${sk.thumb_data_url}" alt="${esc(sk.name)}" />
      <div class="truncate" style="width:100%;text-align:center;font-size:12.5px;font-weight:${sel ? 700 : 600};color:${sel ? 'var(--accent)' : 'var(--t1)'}">${esc(sk.name)}</div>
      ${badge}
    </div>`;
  }).join('');

  return `<div class="col" style="gap:10px">
    <div class="row" style="gap:6px;font-size:12.5px;font-weight:600;color:var(--t2)">
      ${icon('chevronUp', 13)}
      <span>${isOfficial ? `官方默认皮肤 (${officialSkins.length})` : `已保存皮肤 (${savedSkins.length})`}</span>
      <span style="font-size:11.5px;font-weight:400;color:var(--t3);margin-left:4px">${isOfficial ? '点击即刻 3D 预览，支持直接上传至微软正版' : '支持直接拖放 64×64 PNG 到窗口导入'}</span>
    </div>
    <div class="skin-cards-grid" data-stagger-host>
      ${addTile}
      ${cards}
    </div>
  </div>`;
}

export function renderSkin(S) {
  const isOfficial = S.skinTab === 'official';
  const savedSkins = S.skins.filter((s) => !s.is_official);
  const officialSkins = S.skins.filter((s) => s.is_official);
  const active = S.skins[S.selectedSkinIdx] || S.skins[0] || null;

  return `<div class="skin-page">
    <div class="skin-topbar">
      <div style="font-size:21px;font-weight:700">皮肤选择器</div>
      <div class="row-between">
        <div class="seg-control" data-seg="skin-tab">
          <div class="seg-thumb"></div>
          <button class="seg-btn ${!isOfficial ? 'active' : ''}" data-act="skin-tab" data-val="saved">已保存皮肤 (${savedSkins.length})</button>
          <button class="seg-btn ${isOfficial ? 'active' : ''}" data-act="skin-tab" data-val="official">官方皮肤 (${officialSkins.length})</button>
        </div>
        <div class="row">
          <button class="btn-ghost" data-act="sync-skin">${icon('refresh', 13)} 同步账号皮肤</button>
          <button class="btn-primary" style="padding:7px 15px;font-size:12.5px" data-act="import-skin">${icon('plus', 14)} 创建皮肤</button>
        </div>
      </div>
    </div>

    <div class="skin-body">
      <div class="skin-stage">
        <div style="width:100%;display:flex;justify-content:flex-start">
          ${active ? `<span id="skin-active-badge" class="badge-accent">${esc(active.name)}</span>` : ''}
        </div>
        <div class="skin-3d-frame-wrap">
          <iframe id="skin3d-iframe" src="assets/SkinPreview/index.html" allowtransparency="true"></iframe>
          <div class="skin-ground-shadow"></div>
        </div>
        <div class="col" style="align-items:center;gap:8px;width:100%">
          <div class="row" style="font-size:11.5px;color:var(--t3);gap:5px">${icon('moveHorizontal', 13)} 拖动以旋转</div>
          <div class="row">
            <button class="btn-ghost" style="padding:6px 14px;font-size:12px" data-act="edit-skin-ext">${icon('edit', 13)} 编辑皮肤</button>
            <button class="btn-primary" style="padding:7px 18px;font-size:12.5px" data-act="req-upload-skin" ${S.skinUploading ? 'disabled' : ''}>${S.skinUploading ? '上传中...' : '应用到账号'}</button>
          </div>
          <div class="row" style="gap:6px">
            <button class="btn-ghost btn-sm" data-act="skin-yaw" data-val="15.75">正面</button>
            <button class="btn-ghost btn-sm" data-act="skin-yaw" data-val="195.75">背面</button>
            <button class="btn-ghost btn-sm ${S.cfg.skin_slim ? 'active' : ''}" data-act="toggle-skin-slim">${S.cfg.skin_slim ? 'Slim 纤细' : 'Classic 经典'}</button>
          </div>
        </div>
      </div>

      <div class="skin-gallery" id="skin-gallery-slot">
        ${renderSkinGalleryInner(S)}
      </div>
    </div>
  </div>`;
}

// ── 7. VERSION SETTINGS (1:1 r6-light-green-vs.png, r4b-light-vs-mods.png, r5-light-vs-java.png!) ──

export function renderVsTabBody(S) {
  const inst = S.selectedInstance();
  const instId = inst ? inst.id : (S.cfg.selected_version || '未选择实例');
  const prof = S.instProfile || {};
  const tab = S.vsTab || 'general';

  if (tab === 'general') {
    const ch = prof.update_channel || S.cfg.update_channel || 'release';
    return `<div class="col" style="gap:18px">
      <div class="row" style="gap:24px;align-items:flex-start">
        <div class="flex-1 col" style="gap:16px">
          <div>
            <div style="font-size:13.5px;font-weight:700;margin-bottom:6px">名称</div>
            <input class="glass-input" style="width:100%;background:var(--glass-card)" value="${esc(instId)}" readonly />
          </div>
          <div>
            <div style="font-size:13.5px;font-weight:700;margin-bottom:6px">桌面快捷方式</div>
            <button class="btn-ghost" style="border-radius:12px;padding:8px 14px" data-act="create-shortcut" data-id="${esc(instId)}">${icon('window', 14)} 创建桌面快捷方式</button>
            <div style="font-size:12px;color:var(--t3);margin-top:6px">在桌面创建可直接启动此实例的快捷方式。</div>
          </div>
        </div>
        <div class="col" style="align-items:center;gap:8px;flex-shrink:0">
          <div style="font-size:13.5px;font-weight:700">图标</div>
          <div class="glass-card specular-card interactive" style="width:88px;height:88px;border-radius:20px;display:flex;align-items:center;justify-content:center;cursor:pointer;overflow:hidden;color:var(--accent)" data-act="pick-inst-icon" title="点击更换自定义图标">
            ${S.instIconDataUrl ? `<img src="${S.instIconDataUrl}" style="width:100%;height:100%;object-fit:cover" />` : icon('cube', 38)}
          </div>
          <button class="btn-ghost btn-sm" data-act="reset-inst-icon">恢复默认</button>
        </div>
      </div>

      <div>
        <div style="font-size:13.5px;font-weight:700;margin-bottom:4px">游戏目录</div>
        <div style="font-size:12px;color:var(--t3);margin-bottom:8px">将一个独立的文件夹作为此实例的工作目录，互不干扰。</div>
        <div class="glass-card-sm row-between" style="padding:11px 14px">
          <span class="truncate flex-1" style="font-size:12.5px;color:var(--t2)">${esc(maskPath(inst ? inst.version_dir : S.cfg.game_path, S.cfg.privacy_mode))}</span>
          <span style="font-size:12px;color:var(--t2);margin-right:6px">版本隔离</span>
          <button class="ios-switch ${S.cfg.version_isolation ? 'on' : ''}" data-act="toggle-isolation"></button>
        </div>
        <div class="row" style="margin-top:10px;flex-wrap:wrap">
          <button class="btn-ghost" data-act="open-inst-folder" data-id="${esc(instId)}">${icon('folder', 13)} 打开实例目录</button>
          <button class="btn-ghost" data-act="open-clone" data-id="${esc(instId)}">${icon('copy', 13)} 克隆实例</button>
          <button class="btn-ghost" data-act="export-mrpack">${icon('upload', 13)} 导出整合包</button>
        </div>
      </div>

      <div>
        <div style="font-size:13.5px;font-weight:700;margin-bottom:8px">更新渠道</div>
        <div class="filter-chip-group" data-seg="vs-channel">
          <div class="seg-thumb chip-thumb"></div>
          ${[['release', '正式版'], ['beta', 'Beta 测试版'], ['alpha', 'Alpha 测试版']].map(([k, l]) =>
            `<button class="filter-chip ${ch === k ? 'active' : ''}" data-act="set-update-channel" data-val="${k}">${l}</button>`).join('')}
        </div>
        <div style="font-size:11.5px;color:var(--t3);margin-top:6px">只有所选渠道的版本会被显示为可用更新。</div>
      </div>

      <div>
        <div style="font-size:13.5px;font-weight:700;margin-bottom:4px">删除实例</div>
        <div style="font-size:12px;color:var(--t3);margin-bottom:10px">永久删除该实例的版本文件夹及独立配置，删除前请确认重要存档已备份。</div>
        <button class="btn-danger" data-act="open-delete" data-id="${esc(instId)}">${icon('trash', 13)} 删除实例</button>
      </div>
    </div>`;
  }

  if (tab === 'install') {
    return `<div class="col" style="gap:14px">
      <div style="font-size:16px;font-weight:700">安装信息</div>
      <div class="settings-group-card">
        <div class="settings-row row-between"><span style="color:var(--t2)">平台</span><b>${esc(inst ? inst.loader : 'Vanilla')} ${esc(inst?.loader_version || '')}</b></div>
        <div class="settings-row row-between"><span style="color:var(--t2)">游戏版本</span><b>${esc(inst ? inst.mc_version : '-')}</b></div>
        <div class="settings-row row-between"><span style="color:var(--t2)">所需 Java 运行时</span><b>Java ${inst ? inst.required_java : 21}+</b></div>
      </div>
      <div class="row">
        <button class="btn-primary" data-act="open-loader-sel" data-id="${esc(instId)}">${icon('edit', 14)} 更改 / 安装加载器</button>
        <button class="btn-ghost" data-act="nav" data-page="download">前往实例库</button>
      </div>
      <div class="row" style="font-size:12px;color:var(--t3);gap:6px">${icon('info', 14)} 修改核心加载器后，请确认现有模组与目标版本及加载器兼容。</div>
    </div>`;
  }

  if (tab === 'mods') {
    const counts = S.vsContentCounts || {};
    const subs = [
      ['mods', '模组', S.mods.length],
      ['resourcepacks', '资源包', counts.resourcepacks ?? 0],
      ['shaderpacks', '光影', counts.shaderpacks ?? 0],
      ['worlds', '世界', counts.worlds ?? 0],
      ['screenshots', '截图', counts.screenshots ?? 0],
      ['logs', '日志', counts.logs ?? 0],
    ];
    const sub = S.vsContentSub || 'mods';
    const itemsHtml = sub === 'mods'
      ? (S.mods.length
        ? S.mods.map((m) => `
            <div class="glass-card-sm specular-card row" style="padding:11px 14px;gap:10px">
              <div class="flex-1 truncate">
                <div class="row" style="gap:7px">
                  <span style="font-weight:700;font-size:13.5px;color:${m.disabled ? 'var(--t3)' : 'var(--t1)'}">${esc(m.display_name)}</span>
                  <span class="badge-accent">${esc(m.loader)}</span>
                  ${m.disabled ? '<span class="badge-neutral">已禁用</span>' : ''}
                </div>
                <div class="truncate" style="font-size:11.5px;color:var(--t3);margin-top:2px">${esc(m.mc_version || '')} · ${esc(m.version || '')} · ${Math.round((m.size_bytes || 0) / 1024)} KB · ${esc(m.file_name)}</div>
              </div>
              <button class="btn-ghost ${!m.disabled ? 'active' : ''}" style="padding:5px 12px;font-size:12px" data-act="toggle-content" data-path="${esc(m.path)}">${m.disabled ? '启用' : '禁用'}</button>
              <button class="btn-danger" style="padding:5px 11px;font-size:12px" data-act="del-content" data-path="${esc(m.path)}">删除</button>
            </div>`).join('')
        : `<div class="glass-card col" style="padding:36px 24px;align-items:center;text-align:center;gap:10px">
             <div style="font-size:15px;font-weight:700">这个目录里还没有模组</div>
             <div style="font-size:12px;color:var(--t3)">点右上角「添加内容」直接去资源站找，或把 .jar 拖进窗口即可安装。</div>
             <button class="btn-primary" style="margin-top:4px;padding:8px 18px" data-act="nav" data-page="resources">${icon('plus', 14)} 去资源站挑选模组</button>
           </div>`)
      : (S.vsGenericContent.length
        ? S.vsGenericContent.map((it) => `
            <div class="glass-card-sm specular-card row" style="padding:11px 14px;gap:10px">
              <div class="flex-1 truncate">
                <div class="row" style="gap:6px"><span style="font-weight:600;color:${it.disabled ? 'var(--t3)' : 'var(--t1)'}">${esc(it.name)}</span>${it.is_dir ? '<span class="badge-neutral">文件夹</span>' : ''}</div>
                <div style="font-size:11.5px;color:var(--t3)">${esc(it.detail)}</div>
              </div>
              ${sub === 'logs' && it.name.endsWith('.log') ? `<button class="btn-primary" style="padding:5px 11px;font-size:11.5px" data-act="upload-file-mclogs" data-path="${esc(it.path)}">上传 mclo.gs</button>` : ''}
              ${(sub === 'resourcepacks' || sub === 'shaderpacks') ? `<button class="btn-ghost ${!it.disabled ? 'active' : ''}" style="padding:5px 11px;font-size:11.5px" data-act="toggle-content" data-path="${esc(it.path)}">${it.disabled ? '启用' : '禁用'}</button>` : ''}
              <button class="btn-danger" style="padding:5px 10px;font-size:11.5px" data-act="del-content" data-path="${esc(it.path)}">删除</button>
            </div>`).join('')
        : `<div class="glass-card" style="padding:32px;text-align:center;color:var(--t3)">该目录目前为空。</div>`);

    return `<div class="col" style="gap:12px">
      <div class="seg-control" data-seg="vs-sub" style="width:fit-content">
        <div class="seg-thumb"></div>
        ${subs.map(([k, l, cnt]) => `<button class="seg-btn ${sub === k ? 'active' : ''}" data-act="vs-sub" data-val="${k}">${l} · ${cnt}</button>`).join('')}
      </div>
      <div class="row-between" style="flex-wrap:wrap;gap:8px">
        <span style="font-size:14.5px;font-weight:700">${subs.find(([k]) => k === sub)?.[1] || ''}管理</span>
        <div class="row">
          ${sub === 'mods' ? `<button class="btn-ghost active" data-act="check-mod-updates" ${S.modUpdating ? 'disabled' : ''}>${S.modUpdating ? '检查更新中...' : '检查 Mod 更新'}</button>` : ''}
          <button class="btn-ghost" data-act="open-active-folder">${icon('folder', 13)} 打开文件夹</button>
          <button class="btn-ghost" data-act="refresh-vs-content">${icon('refresh', 13)} 刷新</button>
          <button class="btn-primary" style="padding:7px 15px;font-size:12px" data-act="nav" data-page="resources">${icon('plus', 13)} 添加内容</button>
        </div>
      </div>
      <div class="col" style="gap:8px" data-stagger-host>${itemsHtml}</div>
    </div>`;
  }

  if (tab === 'window') {
    return `<div class="col" style="gap:14px">
      <div style="font-size:16px;font-weight:700">游戏窗口设置</div>
      <div class="settings-group-card">
        <div class="settings-row row-between"><span style="font-weight:600">全屏启动</span><button class="ios-switch ${S.cfg.window_fullscreen ? 'on' : ''}" data-act="toggle-vs-fullscreen"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">启动后自动最大化</span><button class="ios-switch ${S.cfg.window_maximize ? 'on' : ''}" data-act="toggle-vs-maximize"></button></div>
      </div>
      <div class="row" style="gap:12px">
        <div class="flex-1"><div style="font-size:12.5px;font-weight:600;color:var(--t2);margin-bottom:5px">窗口宽度</div><input class="glass-input" style="width:100%;background:var(--glass-card)" value="${esc(S.cfg.window_width)}" data-bind="window_width" /></div>
        <div class="flex-1"><div style="font-size:12.5px;font-weight:600;color:var(--t2);margin-bottom:5px">窗口高度</div><input class="glass-input" style="width:100%;background:var(--glass-card)" value="${esc(S.cfg.window_height)}" data-bind="window_height" /></div>
      </div>
      <div><div style="font-size:12.5px;font-weight:600;color:var(--t2);margin-bottom:5px">自定义游戏窗口标题</div><input class="glass-input" style="width:100%;background:var(--glass-card)" placeholder="留空使用 Minecraft 默认标题" value="${esc(S.cfg.window_title)}" data-bind="window_title" /></div>
    </div>`;
  }

  if (tab === 'javaram') {
    const totalMb = Math.max(4096, S.totalRamMb || 16384);
    const usedMb = Math.min(totalMb, S.usedRamMb || 4096);
    const maxSlider = Math.max(8192, Math.min(32768, totalMb));
    const allocMb = Math.max(1024, Math.min(maxSlider, Number(S.cfg.max_ram_mb) || 4096));
    const usedPct = Math.min(82, (usedMb / totalMb) * 100);
    const allocPct = Math.min(100 - usedPct, (allocMb / totalMb) * 100);
    const customJavaOn = prof.custom_java !== false && !!(S.cfg.java_path || '').trim();
    const customMemOn = prof.custom_memory !== false;

    return `<div class="col" style="gap:16px">
      <div class="col" style="gap:10px">
        <div style="font-size:15px;font-weight:700">Java 安装</div>
        <button class="ios-check ${customJavaOn ? 'on' : ''}" data-act="toggle-vs-custom-java">
          <span class="ios-check-box">${customJavaOn ? icon('check', 12) : ''}</span>
          <span>为此实例使用自定义 Java</span>
        </button>
        <div class="row" style="gap:8px">
          <input class="glass-input flex-1 mono" style="background:var(--glass-card);font-size:12px" value="${esc(S.cfg.java_path || '')}" placeholder="自动匹配最佳本机 Java 运行时..." data-bind="java_path" />
          <button class="btn-ghost" data-act="auto-match-java">自动匹配</button>
          <button class="btn-ghost" data-act="browse-java">浏览...</button>
        </div>
        <div class="col" style="gap:6px">
          ${S.javas.map((j) => {
            const cur = (S.cfg.java_path || '').toLowerCase() === (j.path || '').toLowerCase();
            return `<button class="glass-card-sm row-between" style="padding:8px 12px;cursor:pointer;${cur ? 'background:var(--accent-soft);border-color:var(--accent-border)' : ''}" data-act="select-java" data-path="${esc(j.path)}">
              <span class="truncate" style="font-size:12.5px;font-weight:${cur ? 700 : 500}">Java ${j.major}${j.version ? ` (${esc(j.version)})` : ''} · ${esc(j.path)}</span>
              ${cur ? '<span class="badge-accent">当前</span>' : ''}
            </button>`;
          }).join('') || '<div style="font-size:12px;color:var(--t3)">未检测到本机 Java，可使用下方 Adoptium 一键下载</div>'}
        </div>
        <div class="row" style="flex-wrap:wrap;gap:6px">
          <span style="font-size:12px;color:var(--t3)">一键下载 Adoptium JRE：</span>
          ${[8, 17, 21, 25].map((m) => `<button class="btn-ghost" style="padding:5px 11px;font-size:12px" data-act="install-adoptium" data-val="${m}" ${S.adoptiumInstalling ? 'disabled' : ''}>${S.adoptiumInstalling === m ? `下载 JRE ${m}...` : `JRE ${m}`}</button>`).join('')}
        </div>
      </div>

      <div class="divider"></div>

      <div class="col" style="gap:10px">
        <div style="font-size:15px;font-weight:700">内存分配</div>
        <button class="ios-check ${customMemOn ? 'on' : ''}" data-act="toggle-vs-custom-mem">
          <span class="ios-check-box">${customMemOn ? icon('check', 12) : ''}</span>
          <span>自定义内存分配</span>
        </button>
        <div class="glass-card-sm col" style="padding:14px 16px;gap:10px">
          <div class="row-between" style="font-size:12px;color:var(--t2)">
            <span>已使用内存 <b>${(usedMb / 1024).toFixed(1)} GB</b> / ${(totalMb / 1024).toFixed(1)} GB</span>
            <span style="color:var(--accent);font-weight:700" id="vs-ram-alloc-gb">游戏分配 ${(allocMb / 1024).toFixed(1)} GB</span>
          </div>
          <div class="ram-bar-track">
            <div class="ram-bar-used" style="width:${usedPct.toFixed(1)}%"></div>
            <div class="ram-bar-alloc" id="vs-ram-alloc-bar" style="width:${allocPct.toFixed(1)}%"></div>
          </div>
          <div class="row" style="gap:12px">
            <input type="range" class="glass-slider flex-1" min="1024" max="${maxSlider}" step="256" value="${allocMb}" style="--pct:${sliderPct(allocMb, 1024, maxSlider)}" data-slider="max_ram_mb" />
            <div class="row" style="gap:4px">
              <input class="glass-input mono" id="vs-ram-num-input" style="width:76px;padding:5px 9px;text-align:right;font-size:12.5px" value="${allocMb}" data-bind="max_ram_mb" />
              <span style="font-size:12px;color:var(--t3)">MB</span>
            </div>
          </div>
        </div>
      </div>

      <div class="divider"></div>

      <div class="col" style="gap:10px">
        <div class="row-between"><span style="font-size:14px;font-weight:700">Java 参数与 GC 优化</span><button class="btn-ghost" style="padding:4px 11px;font-size:11.5px" data-act="cycle-jvm-preset">切换优化预设</button></div>
        <div class="glass-card-sm row-between" style="padding:11px 14px">
          <span style="font-size:13px;font-weight:600">Java 21+ 分代 ZGC 低延迟垃圾回收</span>
          <button class="ios-switch ${S.cfg.use_generational_zgc ? 'on' : ''}" data-act="toggle-zgc"></button>
        </div>
        <input class="glass-input mono" style="width:100%;background:var(--glass-card)" placeholder="附加 JVM 参数，如 -XX:+UseG1GC ..." value="${esc(S.cfg.extra_jvm_args)}" data-bind="extra_jvm_args" />
      </div>
    </div>`;
  }

  return `<div class="col" style="gap:14px">
    <div style="font-size:16px;font-weight:700">启动钩子、环境变量与高级选项</div>
    <div><div style="font-size:12.5px;font-weight:600;color:var(--t2);margin-bottom:5px">自定义环境变量 (KEY=VALUE;KEY2=VALUE2)</div><input class="glass-input mono" style="width:100%;background:var(--glass-card)" value="${esc(S.cfg.env_vars)}" data-bind="env_vars" /></div>
    <div><div style="font-size:12.5px;font-weight:600;color:var(--t2);margin-bottom:5px">启动前命令 (Pre-launch Hook)</div><input class="glass-input mono" style="width:100%;background:var(--glass-card)" value="${esc(S.cfg.pre_launch_cmd)}" data-bind="pre_launch_cmd" /></div>
    <div><div style="font-size:12.5px;font-weight:600;color:var(--t2);margin-bottom:5px">退出后命令 (Post-exit Hook)</div><input class="glass-input mono" style="width:100%;background:var(--glass-card)" value="${esc(S.cfg.post_exit_cmd)}" data-bind="post_exit_cmd" /></div>
    <div class="row" style="gap:12px">
      <div style="width:160px"><div style="font-size:12.5px;font-weight:600;color:var(--t2);margin-bottom:5px">钩子超时 (秒)</div><input class="glass-input" style="width:100%;background:var(--glass-card)" value="${esc(S.cfg.hook_timeout_secs)}" data-bind="hook_timeout_secs" /></div>
      <div class="flex-1"><div style="font-size:12.5px;font-weight:600;color:var(--t2);margin-bottom:5px">附加游戏参数</div><input class="glass-input mono" style="width:100%;background:var(--glass-card)" value="${esc(S.cfg.extra_game_args)}" data-bind="extra_game_args" /></div>
    </div>
    <div class="settings-group-card">
      <div class="settings-row row-between"><span style="font-weight:600">忽略 Java 版本不匹配警告</span><button class="ios-switch ${S.cfg.ignore_java_warning ? 'on' : ''}" data-act="toggle-ignore-java"></button></div>
      <div class="settings-row row-between"><span style="font-weight:600">跳过资源与库完整性校验</span><button class="ios-switch ${S.cfg.skip_integrity_check ? 'on' : ''}" data-act="toggle-skip-integrity"></button></div>
      <div class="settings-row row-between"><span style="font-weight:600">禁止此实例自动检查 Mod 更新</span><button class="ios-switch ${S.cfg.disable_mod_update_check ? 'on' : ''}" data-act="toggle-disable-mod-upd"></button></div>
    </div>
  </div>`;
}

export function renderVersionSettings(S) {
  const inst = S.selectedInstance();
  const instId = inst ? inst.id : (S.cfg.selected_version || '未选择实例');
  const tab = S.vsTab || 'general';

  const navTabs = [
    ['general', '通用', 'home'],
    ['install', '安装', 'wrench'],
    ['mods', '内容与 Mod', 'resources'],
    ['window', '游戏窗口', 'window'],
    ['javaram', 'Java 及内存', 'cpu'],
    ['launch', '启动准备', 'terminal'],
  ];

  return `<div class="vs-layout">
    <div class="row-between" style="padding-bottom:10px;border-bottom:1px solid var(--divider)">
      <div class="row" style="gap:10px">
        <div class="news-icon" style="width:36px;height:36px">${icon('cube', 18)}</div>
        <span style="font-size:16px;font-weight:700">${esc(instId)}</span>
        <span style="color:var(--t3)">&gt;</span>
        <span style="font-size:16px;font-weight:700">设置</span>
      </div>
      <div class="row">
        <button class="btn-primary" style="padding:7px 16px" data-act="launch-selected">${icon('play', 13)} 启动实例</button>
        <button class="btn-circle" style="width:34px;height:34px" data-act="nav-back">${icon('close', 14)}</button>
      </div>
    </div>
    <div class="vs-body">
      <div class="vs-nav" data-seg="vs-tab">
        <div class="seg-thumb"></div>
        ${navTabs.map(([k, lbl, ic]) => `<button class="vs-tab-btn ${tab === k ? 'active' : ''}" data-act="vs-tab" data-val="${k}">${icon(ic, 15)} ${lbl}</button>`).join('')}
      </div>
      <div class="vs-content" id="vs-content-slot">${renderVsTabBody(S)}</div>
    </div>
  </div>`;
}

// ── 8. DEDICATED LIVE LAUNCH LOG CONSOLE ─────────────────────────────────────

export function renderLaunchLogLines(S) {
  const q = (S.logSearch || '').trim().toLowerCase();
  const filtered = S.launchLogs.filter((l) => {
    const low = l.toLowerCase();
    if (S.logErrorOnly && !low.includes('error') && !low.includes('exception') && !low.includes('warn') && !low.includes('fatal')) return false;
    return !q || low.includes(q);
  });
  return filtered.slice(-400).map((line) => {
    const low = line.toLowerCase();
    const col = (low.includes('error') || low.includes('exception') || low.includes('fatal'))
      ? 'var(--danger)' : low.includes('warn') ? 'var(--warning)' : 'var(--t1)';
    return `<div style="color:${col};white-space:pre-wrap;word-break:break-all">${esc(line)}</div>`;
  }).join('') || '<div style="color:var(--t3)">暂无匹配日志</div>';
}

export function renderLaunchLog(S) {
  return `<div class="page-pad" style="height:100%;display:flex;flex-direction:column">
    <div class="row-between" style="flex-wrap:wrap;gap:8px">
      <div class="row" style="gap:10px">
        <button class="btn-circle" style="width:34px;height:34px" data-act="nav-back">${icon('arrowLeft', 14)}</button>
        <span style="font-size:17px;font-weight:700">实时启动日志 · 共 ${S.launchLogs.length} 条</span>
      </div>
      <div class="row" style="flex-wrap:wrap">
        <button class="btn-primary" style="padding:6px 14px;font-size:12px" data-act="upload-live-mclogs">上传 mclo.gs (自动脱敏)</button>
        <button class="btn-ghost" data-act="copy-live-logs">复制全部</button>
        <button class="btn-ghost" data-act="save-live-logs">保存日志</button>
        <button class="btn-ghost" data-act="open-logs-dir">日志目录</button>
        <button class="btn-danger" data-act="clear-live-logs">清空</button>
      </div>
    </div>
    <div class="row">
      <input class="glass-input pill flex-1" placeholder="搜索日志关键词 (如 Exception、Mixin、Mod ID)..." value="${esc(S.logSearch)}" data-bind="logSearch" />
      <button class="btn-ghost ${S.logErrorOnly ? 'active' : ''}" data-act="toggle-log-err-only">仅看错误/警告：${S.logErrorOnly ? '开' : '关'}</button>
    </div>
    <div id="live-log-box" class="glass-card mono flex-1" style="padding:14px 16px;overflow-y:auto;font-size:12px;line-height:1.6;user-select:text">
      ${renderLaunchLogLines(S)}
    </div>
  </div>`;
}

// ── 9. DEFAULT RIGHT DRAWER (1:1 r6b-light-blue-home.png!) ───────────────────

export function renderDefaultRightDrawer(S) {
  const accounts = S.cfg.accounts || [];
  const hasAcc = accounts.length > 0;
  const user = S.cfg.privacy_mode ? 'Player' : (hasAcc ? (S.cfg.username || 'Player') : '未登录');
  const rawUuid = (S.cfg.account_uuid || '').trim();
  const uuidTail = rawUuid ? rawUuid.slice(-4) : '';
  const subAccText = hasAcc && rawUuid
    ? `${S.cfg.account_type_label || '账户'} · UUID 尾号 ${uuidTail}`
    : (hasAcc ? (S.cfg.account_type_label || '游戏账号') : '点击展开添加正版 / 离线账号');
  const validCount = S.instances.filter((i) => !i.is_broken).length;
  const active = S.selectedInstance();
  const curMods = active ? active.mod_count : 0;
  const accRows = accounts.length
    ? accounts.map((a) => {
        const key = a.uuid ? a.uuid : `${a.username}|${a.kind}`;
        const isCur = key.toLowerCase() === (S.cfg.current_account_key || '').toLowerCase()
          || (a.username === S.cfg.username && a.uuid === S.cfg.account_uuid);
        const disp = S.cfg.privacy_mode ? 'Player' : a.username;
        const tag = a.kind === 'Microsoft' ? '正版' : a.kind === 'Yggdrasil' ? '外置' : '离线';
        return `<div class="acc-row ${isCur ? 'current' : ''}">
          <div class="acc-avatar" style="width:26px;height:26px">${icon('user', 13)}</div>
          <div class="flex-1 truncate" style="cursor:pointer" data-act="switch-account" data-key="${esc(key)}">
            <div class="row" style="gap:5px"><span class="truncate" style="font-size:12.5px;font-weight:700;color:${isCur ? 'var(--accent)' : 'var(--t1)'}">${esc(disp)}</span>${isCur ? '<span class="badge-accent" style="padding:1px 6px;font-size:10px">当前</span>' : ''}</div>
            <div style="font-size:10px;color:var(--t3)">${tag}</div>
          </div>
          <button class="chrome-btn" style="width:24px;height:24px" data-act="copy-text" data-text="${esc(a.username)}" data-label="已复制用户名 ${esc(a.username)}" title="复制用户名">${icon('copy', 12)}</button>
          <button class="chrome-btn" style="width:24px;height:24px;color:var(--danger)" data-act="delete-account" data-key="${esc(key)}" title="移除账号">${icon('close', 12)}</button>
        </div>`;
      }).join('')
    : `<div style="font-size:12px;color:var(--t3);padding:4px">尚未添加账号</div>`;

  const st = S.serverStatus;
  const pingDotColor = st ? (st.online ? 'var(--success)' : 'var(--danger)') : 'var(--t4)';
  const pingMsText = st ? (st.online ? `${st.latency_ms} ms` : '离线') : '-- ms';
  const srvTop = st && st.online ? `${st.players_online} / ${st.players_max}` : '-- / --';
  const srvSub = st ? (st.online ? '服务器在线 · 点击直连进入' : trunc(st.error || '无法连接', 18)) : '输入服务器地址后点击探测';

  const newsList = S.news.length
    ? S.news.slice(0, 3).map((n, i) => ({ title: n.title, sub: n.text || `${n.category} · ${n.date}`, url: n.read_more_url, ic: i === 0 ? 'sparkles' : 'cpu' }))
    : [
        { title: 'Minecraft 26.4 已发布', sub: '最新正式版 · 官方更新日志', url: 'https://www.minecraft.net/article', ic: 'sparkles' },
        { title: 'Fabric API', sub: '热门 Mod · 307.5M 次下载', url: 'https://modrinth.com/mod/fabric-api', ic: 'cpu' },
        { title: 'Sodium', sub: '热门 Mod · 269.3M 次下载', url: 'https://modrinth.com/mod/sodium', ic: 'cpu' },
      ];

  return `
    <div>
      <div class="rd-section-title"><span>当前游玩账号</span></div>
      <button class="acc-header-card specular-card" data-act="toggle-acc-drop">
        <div class="acc-avatar">${icon('user', 17)}</div>
        <div class="flex-1 truncate">
          <div class="row" style="gap:6px"><span class="truncate" style="font-size:14px;font-weight:700">${esc(user)}</span>${hasAcc ? `<span class="badge-accent">${esc(S.activeAccountTag())}</span>` : '<span class="badge-neutral">点击添加</span>'}</div>
          <div class="truncate" style="font-size:10.5px;color:var(--t3);margin-top:2px">${esc(subAccText)}</div>
        </div>
        <span class="acc-chevron ${S.accountDropdownOpen ? 'open' : ''}">${icon('chevronDown', 14)}</span>
      </button>

      <div class="acc-dropdown-wrap ${S.accountDropdownOpen ? 'open' : ''}">
        <div class="acc-dropdown-inner">
          <div class="acc-dropdown-card">
            <div style="font-size:11px;font-weight:700;color:var(--t3)">账号切换 (${accounts.length})</div>
            <div class="col" style="gap:5px;max-height:150px;overflow-y:auto">${accRows}</div>
            <div class="divider"></div>
            <button class="acc-add-btn" data-act="open-login" data-kind="microsoft">${icon('plus', 13)} 添加 Microsoft 账户</button>
            <button class="acc-add-btn" data-act="open-login" data-kind="yggdrasil">${icon('plus', 13)} 添加第三方账号 (外置登录)</button>
            <button class="acc-add-btn" data-act="open-login" data-kind="offline">${icon('plus', 13)} 添加离线账户</button>
          </div>
        </div>
      </div>
    </div>

    <div>
      <div class="rd-section-title"><span>游玩洞察</span></div>
      <div class="kpi-grid">
        <div class="kpi-card specular-card"><div class="kpi-label">游玩时长</div><div class="kpi-val">${fmtPlaytime(S.cfg.total_play_seconds)}</div></div>
        <div class="kpi-card specular-card"><div class="kpi-label">启动次数</div><div class="kpi-val">${S.cfg.total_launches || 0}</div></div>
        <div class="kpi-card specular-card"><div class="kpi-label">版本数</div><div class="kpi-val">${validCount}</div></div>
        <div class="kpi-card specular-card"><div class="kpi-label">模组数</div><div class="kpi-val">${curMods}</div></div>
      </div>
    </div>

    <div>
      <div class="rd-section-title"><span>每日小挑战</span></div>
      <div class="glass-card-sm specular-card col" style="padding:12px;gap:6px">
        <div style="font-size:12.5px;font-weight:600;color:var(--t1)">只用石制工具，撑过游戏里的第一夜。</div>
        <div style="font-size:11px;color:var(--t3)">先不放床，看看天亮时还能剩多少经验。</div>
        <div class="row" style="margin-top:2px">
          <span class="badge-neutral">生存</span>
          <span class="badge-neutral">中等</span>
          <span class="diff-dots"><span class="diff-dot on"></span><span class="diff-dot on"></span><span class="diff-dot"></span></span>
        </div>
      </div>
    </div>

    <div>
      <div class="rd-section-title">
        <span>服务器直连</span>
        <span class="row" style="gap:5px;font-weight:500;font-size:11px;color:var(--t3)">
          <span style="width:6px;height:6px;border-radius:50%;background:${pingDotColor};display:inline-block"></span>
          ${esc(pingMsText)}
        </span>
      </div>
      <div class="glass-card-sm specular-card col" style="padding:11px;gap:8px">
        <div class="row" style="gap:6px">
          <input class="glass-input flex-1" style="padding:6px 9px;font-size:12px;border-radius:10px" placeholder="如 mc.hypixel.net" value="${esc(S.cfg.server_address)}" data-bind="server_address" data-enter="ping-server" />
          <button class="btn-ghost" style="padding:6px 11px;font-size:11.5px;border-radius:10px" data-act="ping-server">${S.pingingServer ? '...' : '探测'}</button>
        </div>
        <div class="row-between">
          <div class="flex-1 truncate">
            <div style="font-size:12.5px;font-weight:700">${esc(srvTop)}</div>
            <div class="truncate" style="font-size:10.5px;color:var(--t3)">${esc(srvSub)}</div>
          </div>
          <button class="btn-primary" style="padding:6px 14px;font-size:12px" data-act="launch-server">直连</button>
        </div>
      </div>
    </div>

    <div>
      <div class="rd-section-title"><span>Minecraft 新闻</span><span class="badge-neutral">${newsList.length}</span></div>
      <div class="col" style="gap:7px">
        ${newsList.map((n) => `
          <button class="news-item specular-card" data-act="open-url" data-url="${esc(n.url)}">
            <div class="news-icon">${icon(n.ic, 16)}</div>
            <div class="flex-1 truncate">
              <div class="truncate" style="font-size:12.5px;font-weight:700;color:var(--t1)">${esc(n.title)}</div>
              <div class="truncate" style="font-size:10.5px;color:var(--t3);margin-top:2px">${esc(n.sub)}</div>
            </div>
          </button>`).join('')}
      </div>
    </div>
  `;
}
