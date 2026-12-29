import { icon } from './icons.js';
import { esc, trunc, fmtPlaytime, sliderPct, maskPath } from './pages-main.js';

// ── 6. SKIN SELECTOR (EXACT WPF THREE.JS WEBGL 3D STAGE + CROSSFADE TABS!) ──

export function renderSkinGalleryInner(S) {
  const isOfficial = S.skinTab === 'official';
  const savedSkins = S.skins.filter((s) => !s.is_official);
  const officialSkins = S.skins.filter((s) => s.is_official);
  const visible = isOfficial ? officialSkins : savedSkins;

  const addTile = !isOfficial
    ? `<button class="skin-drop-card" data-act="import-skin">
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
      <div class="truncate skin-card-name">${esc(sk.name)}</div>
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
      <div class="row" style="gap:14px;flex-wrap:wrap">
        <div style="font-size:21px;font-weight:700">皮肤选择器</div>
        <div class="seg-control" data-seg="skin-tab">
          <div class="seg-thumb"></div>
          <button class="seg-btn ${!isOfficial ? 'active' : ''}" data-act="skin-tab" data-val="saved">已保存皮肤 (${savedSkins.length})</button>
          <button class="seg-btn ${isOfficial ? 'active' : ''}" data-act="skin-tab" data-val="official">官方皮肤 (${officialSkins.length})</button>
        </div>
      </div>
      <div class="row" style="flex-wrap:wrap">
        <button class="btn-ghost" data-act="open-skin-fetch" title="输入任意正版 Minecraft 玩家名实时拉取 3D 皮肤">${icon('search', 13)} 按玩家名获取</button>
        <button class="btn-ghost" data-act="sync-skin">${icon('refresh', 13)} 同步账号皮肤</button>
        <button class="btn-primary" style="padding:7px 15px;font-size:12.5px" data-act="import-skin">${icon('plus', 14)} 创建皮肤</button>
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
          <div class="row" style="gap:6px;flex-wrap:wrap;justify-content:center">
            <button class="btn-ghost btn-sm" data-act="skin-yaw" data-val="15.75">正面</button>
            <button class="btn-ghost btn-sm" data-act="skin-yaw" data-val="195.75">背面</button>
            <button class="btn-ghost btn-sm ${S.cfg.skin_slim ? 'active' : ''}" data-act="toggle-skin-slim">${S.cfg.skin_slim ? 'Slim 纤细' : 'Classic 经典'}</button>
          </div>
          <div class="row" style="gap:5px;flex-wrap:wrap;justify-content:center">
            ${[['idle', '呼吸'], ['walk', '行走'], ['spin', '旋转'], ['freeze', '定格']].map(([mk, ml]) =>
              `<button class="btn-ghost btn-sm ${(S.skinMotion || 'idle') === mk ? 'active' : ''}" style="min-height:26px;padding:0 9px;font-size:11px" data-act="skin-motion" data-val="${mk}">${ml}</button>`).join('')}
            <button class="btn-ghost btn-sm" style="min-height:26px;padding:0 9px;font-size:11px" data-act="export-skin-render" title="导出透明背景 3D 皮肤立绘 PNG">${icon('camera', 11)} 导出 3D PNG</button>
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
    return `<div class="col" style="gap:16px">
      <div class="settings-group-card">
        <div class="settings-row" style="gap:20px;align-items:flex-start;flex-wrap:wrap">
          <div class="flex-1 col" style="gap:14px;min-width:220px">
            <div>
              <div style="font-size:13px;font-weight:700;color:var(--t2);margin-bottom:6px">实例名称</div>
              <input class="glass-input" style="width:100%" value="${esc(instId)}" readonly />
            </div>
            <div>
              <div style="font-size:13px;font-weight:700;color:var(--t2);margin-bottom:6px">桌面快捷方式</div>
              <div class="row" style="flex-wrap:wrap">
                <button class="btn-ghost" data-act="create-shortcut" data-id="${esc(instId)}">${icon('window', 14)} 创建桌面快捷方式</button>
                <span style="font-size:12px;color:var(--t3)">双击可直接启动此实例</span>
              </div>
            </div>
          </div>
          <div class="col" style="align-items:center;gap:8px;flex-shrink:0">
            <div style="font-size:13px;font-weight:700;color:var(--t2)">实例图标</div>
            <div class="glass-card specular-card interactive" style="width:84px;height:84px;border-radius:18px;display:flex;align-items:center;justify-content:center;cursor:pointer;overflow:hidden;color:var(--accent)" data-act="pick-inst-icon" title="点击更换自定义图标">
              ${S.instIconDataUrl ? `<img src="${S.instIconDataUrl}" style="width:100%;height:100%;object-fit:cover" />` : icon('cube', 36)}
            </div>
            <button class="btn-ghost btn-sm" data-act="reset-inst-icon">恢复默认</button>
          </div>
        </div>

        <div class="settings-row col" style="align-items:stretch;gap:10px">
          <div class="row-between">
            <div>
              <div style="font-size:14px;font-weight:700">游戏目录与版本隔离</div>
              <div class="truncate" style="font-size:12px;color:var(--t3);margin-top:2px">${esc(maskPath(inst ? inst.version_dir : S.cfg.game_path, S.cfg.privacy_mode))}</div>
            </div>
            <button class="ios-switch ${S.cfg.version_isolation ? 'on' : ''}" data-act="toggle-isolation"></button>
          </div>
          <div class="row" style="flex-wrap:wrap;gap:8px">
            <button class="btn-ghost btn-sm" data-act="open-inst-folder" data-id="${esc(instId)}">${icon('folder', 13)} 打开实例目录</button>
            <button class="btn-ghost btn-sm" data-act="open-clone" data-id="${esc(instId)}">${icon('copy', 13)} 克隆实例</button>
            <button class="btn-ghost btn-sm" data-act="export-mrpack">${icon('upload', 13)} 导出 .mrpack 整合包</button>
          </div>
        </div>

        <div class="settings-row col" style="align-items:stretch;gap:8px">
          <div style="font-size:14px;font-weight:700">更新渠道</div>
          <div class="filter-chip-group" data-seg="vs-channel">
            <div class="seg-thumb chip-thumb"></div>
            ${[['release', '正式版'], ['beta', 'Beta 测试版'], ['alpha', 'Alpha 测试版']].map(([k, l]) =>
              `<button class="filter-chip ${ch === k ? 'active' : ''}" data-act="set-update-channel" data-val="${k}">${l}</button>`).join('')}
          </div>
          <div style="font-size:11.5px;color:var(--t3)">只有所选渠道的版本会被显示为可用更新。</div>
        </div>
      </div>

      <div class="danger-zone-card">
        <div class="flex-1" style="min-width:200px">
          <div style="font-size:14px;font-weight:700;color:var(--danger)">删除此实例</div>
          <div style="font-size:12px;color:var(--t3);margin-top:2px">永久删除该实例的版本文件夹及独立配置，删除前请确认重要存档已备份。</div>
        </div>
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
      ['configs', '配置', (S.vsConfigFiles || []).length || counts.configs || 0],
      ['logs', '日志', counts.logs ?? 0],
    ];
    const sub = S.vsContentSub || 'mods';
    const mq = (S.vsModSearch || '').trim().toLowerCase();
    const filteredMods = S.mods.filter((m) =>
      !mq || (m.display_name || '').toLowerCase().includes(mq) || (m.file_name || '').toLowerCase().includes(mq) || (m.loader || '').toLowerCase().includes(mq)
    );
    let itemsHtml = '';
    if (sub === 'mods') {
      const bisect = S.vsBisect;
      const bisectHtml = bisect ? (() => {
        const isFound = bisect.status === 'found';
        const remEst = bisect.suspects?.length > 1 ? Math.ceil(Math.log2(bisect.suspects.length)) : 0;
        return `<div class="bisect-card ${isFound ? 'found' : ''}" style="margin-bottom:4px">
          <div class="row-between" style="flex-wrap:wrap;gap:8px">
            <div class="row" style="gap:8px">
              <span style="color:${isFound ? 'var(--success)' : 'var(--accent)'};display:flex">${icon('gitBranch', 17)}</span>
              <div>
                <div style="font-size:13.5px;font-weight:700">${isFound ? `已精准锁定问题模组：${esc(bisect.culprit || '')}` : `Mod 二分排查进行中 · 第 ${bisect.round} 轮（预计还需 ${remEst} 轮）`}</div>
                <div style="font-size:11.5px;color:var(--t3)">${isFound ? '已自动保持该模组禁用，其余所有原本启用的模组已全部恢复启用。' : '点击「启动本轮测试」运行游戏，然后根据结果点「本轮正常」或「本轮崩溃」。'}</div>
              </div>
            </div>
            <span class="${isFound ? 'badge-accent' : 'badge-info'}">${isFound ? '定位完成' : `剩余怀疑 ${bisect.suspects.length} 个`}</span>
          </div>
          <div class="bisect-stats">
            <div class="bisect-stat"><div class="lbl">本轮启用测试</div><div class="val">${bisect.testing_half.length}</div></div>
            <div class="bisect-stat"><div class="lbl">本轮暂禁对照</div><div class="val">${bisect.parked_half.length}</div></div>
            <div class="bisect-stat"><div class="lbl">已排除安全模组</div><div class="val">${bisect.cleared.length}</div></div>
          </div>
          <div class="row" style="flex-wrap:wrap;gap:7px">
            ${isFound ? `
              <button class="btn-primary btn-sm" style="min-height:32px;padding:0 14px;border-radius:999px" data-act="bisect-finish">${icon('check', 13)} 保持禁用并完成排查</button>
              <button class="btn-ghost btn-sm" data-act="bisect-abort">全量恢复原状</button>
            ` : `
              <button class="btn-primary btn-sm" style="min-height:32px;padding:0 14px;border-radius:999px" data-act="launch-selected">${icon('play', 12)} 启动本轮测试</button>
              <button class="btn-ghost btn-sm active" data-act="bisect-step" data-val="0">${icon('check', 13)} 本轮正常（排查另一半）</button>
              <button class="btn-danger btn-sm" data-act="bisect-step" data-val="1">${icon('bug', 13)} 本轮崩溃（缩小本半）</button>
              <button class="btn-ghost btn-sm" data-act="bisect-abort">中止并恢复原状</button>
            `}
          </div>
          ${(bisect.history || []).length ? `<div style="font-size:11px;color:var(--t3);line-height:1.55;max-height:76px;overflow-y:auto;padding-top:4px;border-top:1px solid var(--divider)">
            ${bisect.history.map((h) => `<div>• ${esc(h)}</div>`).join('')}
          </div>` : ''}
        </div>`;
      })() : '';

      const audit = S.vsModAudit;
      const auditHtml = audit ? (() => {
        const cls = audit.error_count > 0 ? 'has-err' : (audit.warn_count > 0 ? 'has-warn' : 'ok');
        const headText = audit.issues.length === 0
          ? `体检通过：已扫描 ${audit.total_enabled} 个启用模组，未发现重复 ID、加载器冲突或缺失前置`
          : `体检完成（${audit.total_enabled} 个启用模组）：${audit.error_count} 项严重问题 · ${audit.warn_count} 项缺失前置提示`;
        return `<div class="audit-banner ${cls}" style="margin-bottom:4px">
          <div class="row-between">
            <div class="row" style="gap:7px">
              <span style="color:${audit.error_count > 0 ? 'var(--danger)' : (audit.warn_count > 0 ? 'var(--warning)' : 'var(--success)')};display:flex">${icon('shield', 16)}</span>
              <span style="font-size:13px;font-weight:700">${esc(headText)}</span>
            </div>
            <button class="chrome-btn" style="width:24px;height:24px" data-act="dismiss-mod-audit" title="收起报告">${icon('close', 12)}</button>
          </div>
          ${audit.issues.length ? `<div class="col" style="gap:6px">${audit.issues.map((iss) => `
            <div class="audit-item">
              <span class="audit-dot ${iss.severity === 'error' ? 'error' : 'warn'}"></span>
              <div class="flex-1 truncate">
                <div style="font-size:12.5px;font-weight:700;color:var(--t1)">${esc(iss.title)}</div>
                <div style="font-size:11px;color:var(--t3);margin-top:2px;white-space:normal;line-height:1.45">${esc(iss.detail)}</div>
              </div>
              ${iss.action_path ? `<button class="btn-danger btn-sm" data-act="audit-disable-mod" data-path="${esc(iss.action_path)}">${esc(iss.action_label || '禁用')}</button>` : ''}
              ${iss.search_query ? `<button class="btn-primary btn-sm" style="min-height:28px;padding:0 11px;border-radius:999px;font-size:11.5px" data-act="audit-search-dep" data-val="${esc(iss.search_query)}">${esc(iss.action_label || '去安装')}</button>` : ''}
            </div>`).join('')}</div>` : ''}
        </div>`;
      })() : '';

      const modCards = filteredMods.length
        ? filteredMods.map((m) => {
            const gv = Array.isArray(m.game_versions) && m.game_versions.length ? m.game_versions.slice(0, 2).join('/') : '';
            const kb = m.size_kb != null ? Math.max(1, Number(m.size_kb)) : Math.max(1, Math.round((m.size_bytes || 0) / 1024));
            const metaParts = [gv, m.version, `${kb} KB`, m.file_name].filter(Boolean).join(' · ');
            return `<div class="glass-card-sm specular-card row" style="padding:11px 14px;gap:10px">
              <div class="flex-1 truncate">
                <div class="row" style="gap:7px">
                  <span class="truncate" style="font-weight:700;font-size:13.5px;color:${m.disabled ? 'var(--t3)' : 'var(--t1)'}">${esc(m.display_name)}</span>
                  <span class="badge-accent">${esc(m.loader)}</span>
                  ${m.disabled ? '<span class="badge-neutral">已禁用</span>' : ''}
                </div>
                <div class="truncate" style="font-size:11.5px;color:var(--t3);margin-top:2px">${esc(metaParts)}</div>
              </div>
              <button class="btn-ghost btn-sm ${!m.disabled ? 'active' : ''}" data-act="toggle-content" data-path="${esc(m.path)}">${m.disabled ? '启用' : '禁用'}</button>
              <button class="btn-danger btn-sm" data-act="del-content" data-path="${esc(m.path)}">删除</button>
            </div>`;
          }).join('')
        : `<div class="glass-card col" style="padding:36px 24px;align-items:center;text-align:center;gap:10px">
             <div style="font-size:15px;font-weight:700">${S.mods.length ? '没有匹配的模组' : '这个目录里还没有模组'}</div>
             <div style="font-size:12px;color:var(--t3)">${S.mods.length ? '试试清空搜索关键词。' : '点右上角「添加内容」直接去资源站找，或把 .jar 拖进窗口即可安装。'}</div>
             ${!S.mods.length ? `<button class="btn-primary" style="margin-top:4px;padding:8px 18px" data-act="nav" data-page="resources">${icon('plus', 14)} 去资源站挑选模组</button>` : ''}
           </div>`;
      itemsHtml = `${bisectHtml}${auditHtml}${modCards}`;
    } else if (sub === 'worlds') {
      const worlds = S.vsRichWorlds || [];
      const backups = S.vsWorldBackups || [];
      const worldCards = worlds.length
        ? worlds.map((w) => {
            const busy = S.vsWorldBackingUp === w.folder_name;
            const modeCls = w.hardcore ? 'badge-warn' : 'badge-accent';
            return `<div class="glass-card-sm specular-card world-rich-card">
              <div class="world-icon-box">
                ${w.icon_data_url ? `<img src="${w.icon_data_url}" alt="${esc(w.level_name)}" />` : icon('globe', 24)}
              </div>
              <div class="flex-1 truncate col" style="gap:4px">
                <div class="row" style="gap:6px;flex-wrap:wrap">
                  <span class="truncate" style="font-size:14px;font-weight:700;color:var(--t1)">${esc(w.level_name)}</span>
                  <span class="${modeCls}">${esc(w.game_mode)}</span>
                  ${w.version_name ? `<span class="badge-neutral">${esc(w.version_name)}</span>` : ''}
                  ${w.backup_count > 0 ? `<span class="badge-info">${w.backup_count} 份备份</span>` : ''}
                </div>
                <div class="row" style="gap:8px;flex-wrap:wrap;font-size:11.5px;color:var(--t3)">
                  <span>${esc(w.difficulty)} · 第 ${w.day_count} 天 · ${w.size_mb.toFixed(1)} MB · ${esc(w.last_played_label)}</span>
                  ${w.seed ? `<button class="seed-chip" data-act="copy-text" data-text="${esc(w.seed)}" data-label="已复制世界种子 ${esc(w.seed)}" title="点击复制世界种子">种子 ${esc(trunc(w.seed, 16))}</button>` : ''}
                </div>
              </div>
              <div class="row" style="gap:6px;flex-wrap:wrap">
                <button class="btn-primary btn-sm" style="min-height:30px;padding:0 12px;border-radius:999px;font-size:11.5px" data-act="launch-world" data-val="${esc(w.folder_name)}" title="使用 QuickPlay 直接启动并进入此存档 (MC 1.20+)">${icon('play', 11)} 直进世界</button>
                <button class="btn-ghost btn-sm active" data-act="backup-world" data-val="${esc(w.folder_name)}" ${busy ? 'disabled' : ''}>${icon('archive', 12)} ${busy ? '打包中...' : '备份 ZIP'}</button>
                <button class="btn-ghost btn-sm" data-act="inspect-world-nbt" data-path="${esc(w.path)}" title="在实验室 NBT 浏览器查看 level.dat">${icon('database', 12)} NBT</button>
                <button class="btn-ghost btn-sm" data-act="open-path" data-path="${esc(w.path)}" title="打开存档目录">${icon('folder', 12)}</button>
                <button class="btn-danger btn-sm" data-act="del-content" data-path="${esc(w.path)}">删除</button>
              </div>
            </div>`;
          }).join('')
        : `<div class="glass-card" style="padding:32px;text-align:center;color:var(--t3)">该实例还没有单人存档。进入游戏创建世界后，这里会显示封面、种子、天数并支持一键 ZIP 备份与还原。</div>`;

      const backupBox = backups.length ? `
        <div class="inset-card col" style="padding:13px 15px;gap:8px;margin-top:4px">
          <div class="row-between">
            <div class="row" style="gap:6px"><span style="color:var(--accent);display:flex">${icon('archive', 14)}</span><b style="font-size:13px">存档 ZIP 备份历史 (${backups.length})</b></div>
            <span style="font-size:11px;color:var(--t3)">还原前会自动将当前存档移入回收站，安全防误删</span>
          </div>
          <div class="col" style="gap:6px;max-height:220px;overflow-y:auto">
            ${backups.map((b) => `<div class="row-between" style="padding:7px 10px;border-radius:10px;background:var(--glass-card);border:1px solid var(--glass-border)">
              <div class="flex-1 truncate">
                <div class="truncate" style="font-size:12.5px;font-weight:600">${esc(b.world_name)} <span style="font-weight:400;color:var(--t3)">· ${esc(b.file_name)}</span></div>
                <div style="font-size:11px;color:var(--t3)">${b.size_kb >= 1024 ? `${(b.size_kb / 1024).toFixed(1)} MB` : `${b.size_kb} KB`} · ${esc(b.created_label)}</div>
              </div>
              <div class="row" style="gap:6px">
                <button class="btn-ghost btn-sm active" data-act="restore-world-backup" data-path="${esc(b.path)}" data-val="${esc(b.world_name)}">一键还原</button>
                <button class="btn-danger btn-sm" data-act="del-world-backup" data-path="${esc(b.path)}">删除</button>
              </div>
            </div>`).join('')}
          </div>
        </div>` : '';
      itemsHtml = `${worldCards}${backupBox}`;
    } else if (sub === 'screenshots') {
      const shots = S.vsScreenshots || [];
      itemsHtml = shots.length
        ? `<div class="shot-grid">${shots.map((sh) => `
            <div class="shot-card">
              <button class="shot-thumb-wrap" data-act="preview-screenshot" data-path="${esc(sh.path)}" data-name="${esc(sh.file_name)}" data-meta="${sh.width}×${sh.height} · ${sh.size_kb} KB · ${esc(sh.taken_label)}">
                <img src="${sh.thumb_data_url}" alt="${esc(sh.file_name)}" loading="lazy" />
                <span class="shot-res-pill">${sh.width}×${sh.height}</span>
              </button>
              <div class="shot-meta">
                <div class="flex-1 truncate">
                  <div class="truncate" style="font-size:12px;font-weight:600;color:var(--t1)">${esc(sh.file_name)}</div>
                  <div style="font-size:10.5px;color:var(--t3)">${esc(sh.taken_label)} · ${sh.size_kb} KB</div>
                </div>
                <div class="row" style="gap:4px">
                  <button class="chrome-btn" style="width:26px;height:26px" data-act="copy-screenshot" data-path="${esc(sh.path)}" title="复制图片到剪贴板">${icon('copy', 12)}</button>
                  <button class="chrome-btn" style="width:26px;height:26px" data-act="open-path" data-path="${esc(sh.path)}" title="系统打开">${icon('external', 12)}</button>
                  <button class="chrome-btn" style="width:26px;height:26px;color:var(--danger)" data-act="del-content" data-path="${esc(sh.path)}" title="移入回收站">${icon('trash', 12)}</button>
                </div>
              </div>
            </div>`).join('')}</div>`
        : `<div class="glass-card col" style="padding:36px 24px;align-items:center;text-align:center;gap:8px;color:var(--t3)">
             <div style="color:var(--accent)">${icon('image', 28)}</div>
             <div style="font-size:14.5px;font-weight:700;color:var(--t1)">暂无游戏截图</div>
             <div style="font-size:12px">在游戏里按 F2 截图后，这里会自动生成高清照片墙，支持大图预览和一键复制到剪贴板。</div>
           </div>`;
    } else if (sub === 'resourcepacks') {
      const packs = S.vsRichPacks || [];
      itemsHtml = packs.length
        ? packs.map((pk) => `
            <div class="glass-card-sm specular-card world-rich-card">
              <div class="world-icon-box" style="width:52px;height:52px">
                ${pk.icon_data_url ? `<img src="${pk.icon_data_url}" alt="${esc(pk.name)}" />` : icon('palette', 22)}
              </div>
              <div class="flex-1 truncate col" style="gap:3px">
                <div class="row" style="gap:6px;flex-wrap:wrap">
                  <span class="truncate" style="font-size:13.5px;font-weight:700;color:${pk.disabled ? 'var(--t3)' : 'var(--t1)'}">${esc(pk.name)}</span>
                  ${pk.mc_version_hint ? `<span class="badge-info">${esc(pk.mc_version_hint)}</span>` : ''}
                  ${pk.disabled ? '<span class="badge-neutral">已禁用</span>' : ''}
                  ${pk.is_dir ? '<span class="badge-neutral">文件夹</span>' : ''}
                </div>
                <div class="truncate" style="font-size:11.5px;color:var(--t3)">${esc(pk.description || `${pk.size_kb} KB 资源包`)}</div>
              </div>
              <div class="row" style="gap:6px">
                <button class="btn-ghost btn-sm ${!pk.disabled ? 'active' : ''}" data-act="toggle-content" data-path="${esc(pk.path)}">${pk.disabled ? '启用' : '禁用'}</button>
                <button class="btn-danger btn-sm" data-act="del-content" data-path="${esc(pk.path)}">删除</button>
              </div>
            </div>`).join('')
        : `<div class="glass-card" style="padding:32px;text-align:center;color:var(--t3)">暂无材质资源包，可前往资源站下载或直接将 .zip 拖入窗口自动安装。</div>`;
    } else if (sub === 'configs') {
      const files = S.vsConfigFiles || [];
      const qCfg = (S.vsCfgSearch || '').trim().toLowerCase();
      const visFiles = files.filter((f) => !qCfg || f.rel_path.toLowerCase().includes(qCfg));
      const curPath = S.vsActiveCfgPath || '';
      itemsHtml = files.length
        ? `<div class="cfg-split">
            <div class="col" style="gap:8px">
              <div class="search-box sm pill"><span style="color:var(--t3);display:flex">${icon('search', 12)}</span><input placeholder="筛选 config 文件..." value="${esc(S.vsCfgSearch || '')}" data-bind="vsCfgSearch" /></div>
              <div class="cfg-file-list">
                ${visFiles.map((f) => `<button class="cfg-file-btn ${curPath === f.path ? 'active' : ''}" data-act="open-cfg-file" data-path="${esc(f.path)}">
                  <span class="truncate">${esc(f.rel_path)}</span>
                  <span class="badge-neutral" style="font-size:9.5px;padding:1px 5px">${esc(f.ext)}</span>
                </button>`).join('')}
              </div>
            </div>
            <div class="glass-card col" style="padding:13px 15px;gap:10px">
              ${curPath ? `
                <div class="row-between" style="flex-wrap:wrap;gap:6px">
                  <div class="row truncate" style="gap:6px"><span style="color:var(--accent);display:flex">${icon('fileCode', 15)}</span><b class="truncate mono" style="font-size:12.5px">${esc(files.find((x) => x.path === curPath)?.rel_path || curPath)}</b></div>
                  <div class="row" style="gap:6px">
                    ${curPath.toLowerCase().endsWith('.json') ? `<button class="btn-ghost btn-sm" data-act="fmt-cfg-json">格式化 JSON</button>` : ''}
                    <button class="btn-primary btn-sm" style="min-height:30px;padding:0 13px;border-radius:999px" data-act="save-cfg-file">${icon('check', 12)} 保存（自动备份 .bak）</button>
                  </div>
                </div>
                <textarea class="glass-input mono flex-1" rows="15" style="width:100%;font-size:12px;line-height:1.55;resize:vertical" data-bind="vsActiveCfgText">${esc(S.vsActiveCfgText || '')}</textarea>
              ` : `<div class="col" style="flex:1;align-items:center;justify-content:center;color:var(--t3);gap:6px;padding:40px 16px">
                <div style="color:var(--accent)">${icon('fileCode', 26)}</div>
                <div style="font-size:13.5px;font-weight:700;color:var(--t1)">选择一个 Mod 配置文件开始编辑</div>
                <div style="font-size:11.5px">支持 .json / .toml / .properties / .cfg，保存前自动生成 .bak 防改坏。</div>
              </div>`}
            </div>
          </div>`
        : `<div class="glass-card" style="padding:32px;text-align:center;color:var(--t3)">该实例的 config 目录暂无配置文件（启动带 Mod 实例后会自动生成）。</div>`;
    } else {
      itemsHtml = S.vsGenericContent.length
        ? S.vsGenericContent.map((it) => `
            <div class="glass-card-sm specular-card row" style="padding:11px 14px;gap:10px">
              <div class="flex-1 truncate">
                <div class="row" style="gap:6px"><span class="truncate" style="font-weight:600;color:${it.disabled ? 'var(--t3)' : 'var(--t1)'}">${esc(it.name)}</span>${it.is_dir ? '<span class="badge-neutral">文件夹</span>' : ''}</div>
                <div style="font-size:11.5px;color:var(--t3)">${esc(it.detail)}</div>
              </div>
              ${sub === 'logs' && (it.name.endsWith('.log') || it.name.endsWith('.txt')) ? `<button class="btn-primary btn-sm" data-act="upload-file-mclogs" data-path="${esc(it.path)}">上传 mclo.gs</button>` : ''}
              ${(sub === 'resourcepacks' || sub === 'shaderpacks') ? `<button class="btn-ghost btn-sm ${!it.disabled ? 'active' : ''}" data-act="toggle-content" data-path="${esc(it.path)}">${it.disabled ? '启用' : '禁用'}</button>` : ''}
              <button class="btn-danger btn-sm" data-act="del-content" data-path="${esc(it.path)}">删除</button>
            </div>`).join('')
        : `<div class="glass-card" style="padding:32px;text-align:center;color:var(--t3)">该目录目前为空。</div>`;
    }

    return `<div class="col" style="gap:12px">
      <div class="vs-sub-scroll">
        <div class="seg-control" data-seg="vs-sub" style="width:fit-content">
          <div class="seg-thumb"></div>
          ${subs.map(([k, l, cnt]) => `<button class="seg-btn ${sub === k ? 'active' : ''}" data-act="vs-sub" data-val="${k}">${l} · ${cnt}</button>`).join('')}
        </div>
      </div>
      <div class="row-between" style="flex-wrap:wrap;gap:8px">
        <div class="row" style="gap:10px;flex-wrap:wrap">
          <span style="font-size:14.5px;font-weight:700">${subs.find(([k]) => k === sub)?.[1] || ''}管理</span>
          ${sub === 'mods' && S.mods.length ? `<div class="search-box sm pill" style="width:190px"><span style="color:var(--t3);display:flex">${icon('search', 13)}</span><input placeholder="搜索模组…" value="${esc(S.vsModSearch || '')}" data-bind="vsModSearch" /></div>` : ''}
        </div>
        <div class="row" style="flex-wrap:wrap">
          ${sub === 'mods' ? `<button class="btn-ghost active" data-act="open-recipes-modal" title="一键安装高帧电竞 / 光影 / 生电 / QoL 精选包">${icon('sparkles', 13)} 一键配方</button>` : ''}
          ${sub === 'mods' ? `<button class="btn-ghost" data-act="open-share-modal" title="导出或同步 TSURU-MODS 好友分享码">${icon('share2', 13)} 分享码</button>` : ''}
          ${sub === 'mods' && !S.vsBisect ? `<button class="btn-ghost" data-act="bisect-start" title="整合包一启就崩？二分法 O(log N) 精准定位崩溃 Mod">${icon('gitBranch', 13)} 二分排查</button>` : ''}
          ${sub === 'mods' ? `<button class="btn-ghost" data-act="audit-mods" ${S.vsModAuditing ? 'disabled' : ''}>${icon('shield', 13)} ${S.vsModAuditing ? '体检中...' : '冲突体检'}</button>` : ''}
          ${sub === 'mods' ? `<button class="btn-ghost" data-act="check-mod-updates" ${S.modUpdating ? 'disabled' : ''}>${icon('refresh', 13)} ${S.modUpdating ? '检查更新中...' : '检查 Mod 更新'}</button>` : ''}
          <button class="btn-ghost" data-act="open-active-folder">${icon('folder', 13)} 打开文件夹</button>
          <button class="btn-ghost" data-act="refresh-vs-content">${icon('refresh', 13)} 刷新</button>
          ${sub !== 'configs' && sub !== 'logs' ? `<button class="btn-primary" style="padding:7px 15px;font-size:12px" data-act="nav" data-page="resources">${icon('plus', 13)} 添加内容</button>` : ''}
        </div>
      </div>
      <div class="col" style="gap:8px" id="vs-mods-list-slot" data-stagger-host>${itemsHtml}</div>
    </div>`;
  }

  if (tab === 'options') {
    const o = S.vsGameOptions;
    if (!o) {
      return `<div class="glass-card" style="padding:36px;text-align:center;color:var(--t3)">正在读取实例的 options.txt / Sodium 配置…</div>`;
    }
    const fpsTxt = o.max_fps >= 260 ? '无限制' : `${o.max_fps} FPS`;
    const gammaPct = Math.round((o.gamma || 0) * 100);
    const fullbright = gammaPct >= 500;
    return `<div class="col" style="gap:15px">
      <div class="row-between" style="flex-wrap:wrap;gap:8px">
        <div>
          <div style="font-size:16px;font-weight:700">游戏设置可视化调优</div>
          <div style="font-size:11.5px;color:var(--t3);margin-top:2px">${o.options_exists ? `已读取 ${esc(maskPath(o.options_path, S.cfg.privacy_mode))}` : '尚未生成 options.txt，保存后将自动为该实例预创建配置'}</div>
        </div>
        <div class="row" style="gap:7px">
          <button class="btn-ghost btn-sm" data-act="reload-game-options">${icon('refresh', 12)} 重新读取</button>
          <button class="btn-primary" style="padding:7px 16px;font-size:12.5px" data-act="save-game-options">${icon('check', 13)} 保存到游戏配置</button>
        </div>
      </div>

      <!-- One-click presets -->
      <div class="opt-preset-bar">
        <button class="opt-preset-btn" data-act="apply-opt-preset" data-val="esports">
          <b style="font-size:13px;color:var(--accent)">极致高帧电竞</b>
          <span style="font-size:11px;color:var(--t3)">8 区块 · 流畅 · 无限帧 · 关垂直同步</span>
        </button>
        <button class="opt-preset-btn" data-act="apply-opt-preset" data-val="balanced">
          <b style="font-size:13px;color:var(--t1)">均衡推荐预设</b>
          <span style="font-size:11px;color:var(--t3)">12 区块 · 华丽 · 144 FPS · 简体中文</span>
        </button>
        <button class="opt-preset-btn" data-act="apply-opt-preset" data-val="ultra">
          <b style="font-size:13px;color:var(--t1)">高清视距画质</b>
          <span style="font-size:11px;color:var(--t3)">20 区块 · 极佳 · 全粒子 · 华丽云</span>
        </button>
        <button class="opt-preset-btn" data-act="apply-opt-preset" data-val="fullbright" style="${fullbright ? 'border-color:var(--accent);background:var(--accent-soft)' : ''}">
          <b style="font-size:13px;color:${fullbright ? 'var(--accent)' : 'var(--t1)'}">${fullbright ? '超限夜视已开启' : '一键超限夜视'}</b>
          <span style="font-size:11px;color:var(--t3)">Gamma 1000% · 矿洞/黑夜全亮</span>
        </button>
      </div>

      <!-- 1. Core Render & FPS -->
      <div class="settings-group-card">
        <div class="settings-row col" style="align-items:stretch;gap:7px">
          <div class="row-between"><span style="font-weight:600">渲染距离 (Render Distance)</span><b class="mono" id="opt-rd-val">${o.render_distance} 区块</b></div>
          <input type="range" class="glass-slider" min="2" max="32" step="1" value="${o.render_distance}" style="--pct:${sliderPct(o.render_distance, 2, 32)}" data-slider="opt_render_distance" />
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:7px">
          <div class="row-between"><span style="font-weight:600">模拟距离 (Simulation Distance)</span><b class="mono" id="opt-sd-val">${o.simulation_distance} 区块</b></div>
          <input type="range" class="glass-slider" min="5" max="32" step="1" value="${o.simulation_distance}" style="--pct:${sliderPct(o.simulation_distance, 5, 32)}" data-slider="opt_simulation_distance" />
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:7px">
          <div class="row-between"><span style="font-weight:600">最大帧率上限 (Max FPS)</span><b class="mono" id="opt-fps-val">${fpsTxt}</b></div>
          <input type="range" class="glass-slider" min="30" max="260" step="10" value="${Math.min(260, Math.max(30, o.max_fps || 120))}" style="--pct:${sliderPct(Math.min(260, Math.max(30, o.max_fps || 120)), 30, 260)}" data-slider="opt_max_fps" />
        </div>
        <div class="settings-row row-between"><span style="font-weight:600">垂直同步 (VSync)</span><button class="ios-switch ${o.enable_vsync ? 'on' : ''}" data-act="toggle-opt-bool" data-key="enable_vsync"></button></div>
        <div class="settings-row row-between" style="flex-wrap:wrap;gap:8px">
          <span style="font-weight:600">画质等级</span>
          <div class="seg-control" data-seg="opt-gfx">
            <div class="seg-thumb"></div>
            ${[[0, '流畅'], [1, '华丽'], [2, '极佳']].map(([k, l]) => `<button class="seg-btn ${o.graphics_mode === k ? 'active' : ''}" data-act="set-opt-val" data-key="graphics_mode" data-val="${k}">${l}</button>`).join('')}
          </div>
        </div>
        <div class="settings-row row-between" style="flex-wrap:wrap;gap:8px">
          <span style="font-weight:600">粒子效果</span>
          <div class="seg-control" data-seg="opt-part">
            <div class="seg-thumb"></div>
            ${[[0, '全部'], [1, '减少'], [2, '最少']].map(([k, l]) => `<button class="seg-btn ${o.particles === k ? 'active' : ''}" data-act="set-opt-val" data-key="particles" data-val="${k}">${l}</button>`).join('')}
          </div>
        </div>
        <div class="settings-row row-between" style="flex-wrap:wrap;gap:8px">
          <span style="font-weight:600">云朵渲染</span>
          <div class="seg-control" data-seg="opt-clouds">
            <div class="seg-thumb"></div>
            ${[['true', '华丽'], ['fast', '流畅'], ['false', '关闭']].map(([k, l]) => `<button class="seg-btn ${o.render_clouds === k ? 'active' : ''}" data-act="set-opt-val" data-key="render_clouds" data-val="${k}">${l}</button>`).join('')}
          </div>
        </div>
        <div class="settings-row row-between"><span style="font-weight:600">实体阴影</span><button class="ios-switch ${o.entity_shadows ? 'on' : ''}" data-act="toggle-opt-bool" data-key="entity_shadows"></button></div>
      </div>

      <!-- 2. Gamma, FOV, Language & Controls -->
      <div class="settings-group-card">
        <div class="settings-row col" style="align-items:stretch;gap:7px">
          <div class="row-between">
            <div class="row" style="gap:7px"><span style="font-weight:600">画面亮度 (Gamma)</span>${fullbright ? '<span class="badge-accent">超限夜视</span>' : ''}</div>
            <b class="mono" id="opt-gamma-val">${gammaPct}%</b>
          </div>
          <input type="range" class="glass-slider" min="0" max="1000" step="25" value="${Math.min(1000, gammaPct)}" style="--pct:${sliderPct(Math.min(1000, gammaPct), 0, 1000)}" data-slider="opt_gamma_pct" />
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:7px">
          <div class="row-between"><span style="font-weight:600">视场角 (FOV)</span><b class="mono" id="opt-fov-val">${o.fov_degrees}°</b></div>
          <input type="range" class="glass-slider" min="30" max="110" step="1" value="${o.fov_degrees}" style="--pct:${sliderPct(o.fov_degrees, 30, 110)}" data-slider="opt_fov_degrees" />
        </div>
        <div class="settings-row row-between" style="flex-wrap:wrap;gap:8px">
          <span style="font-weight:600">游戏语言</span>
          <div class="seg-control" data-seg="opt-lang">
            <div class="seg-thumb"></div>
            ${[['zh_cn', '简体中文'], ['zh_tw', '繁體中文'], ['en_us', 'English'], ['ja_jp', '日本語']].map(([k, l]) => `<button class="seg-btn ${o.lang === k ? 'active' : ''}" data-act="set-opt-val" data-key="lang" data-val="${k}">${l}</button>`).join('')}
          </div>
        </div>
        <div class="settings-row row-between" style="flex-wrap:wrap;gap:8px">
          <span style="font-weight:600">界面缩放 (GUI Scale)</span>
          <div class="seg-control" data-seg="opt-gui">
            <div class="seg-thumb"></div>
            ${[[0, '自动'], [1, '1x'], [2, '2x'], [3, '3x'], [4, '4x']].map(([k, l]) => `<button class="seg-btn ${o.gui_scale === k ? 'active' : ''}" data-act="set-opt-val" data-key="gui_scale" data-val="${k}">${l}</button>`).join('')}
          </div>
        </div>
        <div class="settings-row row-between"><span style="font-weight:600">视角摇晃 (View Bobbing)</span><button class="ios-switch ${o.bob_view ? 'on' : ''}" data-act="toggle-opt-bool" data-key="bob_view"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">原始鼠标输入 (Raw Input)</span><button class="ios-switch ${o.raw_mouse_input ? 'on' : ''}" data-act="toggle-opt-bool" data-key="raw_mouse_input"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">切出窗口自动暂停</span><button class="ios-switch ${o.pause_on_lost_focus ? 'on' : ''}" data-act="toggle-opt-bool" data-key="pause_on_lost_focus"></button></div>
      </div>

      <!-- 3. Sodium Optimization Section -->
      <div class="settings-group-card">
        <div class="settings-row row-between">
          <div>
            <div class="row" style="gap:7px"><b style="font-size:14px">Sodium 渲染器专项优化</b><span class="${o.has_sodium ? 'badge-accent' : 'badge-neutral'}">${o.has_sodium ? '已检测到 sodium-options.json' : '可一键预写'}</span></div>
            <div style="font-size:11.5px;color:var(--t3);margin-top:2px">直接读写 config/sodium-options.json 性能剔除管线</div>
          </div>
          <button class="btn-ghost btn-sm" data-act="save-game-options" data-val="sodium">写入 Sodium 配置</button>
        </div>
        <div class="settings-row row-between"><span style="font-weight:600">方块背面剔除 (Block Face Culling)</span><button class="ios-switch ${o.sodium_block_face_culling ? 'on' : ''}" data-act="toggle-opt-bool" data-key="sodium_block_face_culling"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">迷雾剔除优化 (Fog Occlusion)</span><button class="ios-switch ${o.sodium_fog_occlusion ? 'on' : ''}" data-act="toggle-opt-bool" data-key="sodium_fog_occlusion"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">视野外实体剔除 (Entity Culling)</span><button class="ios-switch ${o.sodium_entity_culling ? 'on' : ''}" data-act="toggle-opt-bool" data-key="sodium_entity_culling"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">仅更新可见动态材质</span><button class="ios-switch ${o.sodium_animate_visible_only ? 'on' : ''}" data-act="toggle-opt-bool" data-key="sodium_animate_visible_only"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">延迟区块更新防掉帧</span><button class="ios-switch ${o.sodium_always_defer_chunk ? 'on' : ''}" data-act="toggle-opt-bool" data-key="sodium_always_defer_chunk"></button></div>
      </div>

      ${o.has_optifine ? `<div class="settings-group-card">
        <div class="settings-row"><b style="font-size:14px">OptiFine 专项设置 (optionsof.txt)</b></div>
        <div class="settings-row row-between"><span style="font-weight:600">快速渲染 (Fast Render)</span><button class="ios-switch ${o.of_fast_render ? 'on' : ''}" data-act="toggle-opt-bool" data-key="of_fast_render"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">快速数学 (Fast Math)</span><button class="ios-switch ${o.of_fast_math ? 'on' : ''}" data-act="toggle-opt-bool" data-key="of_fast_math"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">平滑帧率 (Smooth FPS)</span><button class="ios-switch ${o.of_smooth_fps ? 'on' : ''}" data-act="toggle-opt-bool" data-key="of_smooth_fps"></button></div>
      </div>` : ''}
    </div>`;
  }

  if (tab === 'window') {
    const customWin = !!prof.custom_window;
    const fsVal = customWin ? !!prof.fullscreen : !!S.cfg.window_fullscreen;
    const maxVal = customWin ? !!prof.maximize : !!S.cfg.window_maximize;
    const wVal = customWin ? (prof.width || 854) : (S.cfg.window_width || 854);
    const hVal = customWin ? (prof.height || 480) : (S.cfg.window_height || 480);
    const tVal = customWin ? (prof.window_title || '') : (S.cfg.window_title || '');
    return `<div class="col" style="gap:14px">
      <div class="row-between">
        <div style="font-size:16px;font-weight:700">游戏窗口设置</div>
        <button class="ios-check ${customWin ? 'on' : ''}" data-act="toggle-vs-prof" data-key="custom_window">
          <span class="ios-check-box">${customWin ? icon('check', 12) : ''}</span>
          <span>独立覆盖全局窗口配置</span>
        </button>
      </div>
      <div class="settings-group-card">
        <div class="settings-row row-between"><span style="font-weight:600">全屏启动</span><button class="ios-switch ${fsVal ? 'on' : ''}" data-act="toggle-vs-prof" data-key="fullscreen"></button></div>
        <div class="settings-row row-between"><span style="font-weight:600">启动后自动最大化</span><button class="ios-switch ${maxVal ? 'on' : ''}" data-act="toggle-vs-prof" data-key="maximize"></button></div>
        <div class="settings-row" style="gap:12px;flex-wrap:wrap">
          <div class="flex-1" style="min-width:120px"><div style="font-size:12px;font-weight:600;color:var(--t2);margin-bottom:5px">窗口宽度 (px)</div><input class="glass-input" style="width:100%" value="${esc(wVal)}" data-pbind="width" /></div>
          <div class="flex-1" style="min-width:120px"><div style="font-size:12px;font-weight:600;color:var(--t2);margin-bottom:5px">窗口高度 (px)</div><input class="glass-input" style="width:100%" value="${esc(hVal)}" data-pbind="height" /></div>
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:6px">
          <div style="font-size:12px;font-weight:600;color:var(--t2)">自定义游戏窗口标题</div>
          <input class="glass-input" style="width:100%" placeholder="留空使用 Minecraft 默认标题" value="${esc(tVal)}" data-pbind="window_title" />
        </div>
      </div>
    </div>`;
  }

  if (tab === 'javaram') {
    const totalMb = Math.max(4096, S.totalRamMb || 16384);
    const usedMb = Math.min(totalMb, S.usedRamMb || 4096);
    const maxSlider = Math.max(8192, Math.min(32768, totalMb));
    const customJavaOn = !!prof.custom_java;
    const customMemOn = !!prof.custom_memory;
    const effJava = customJavaOn ? (prof.java_path || '') : (S.cfg.java_path || '');
    const allocMb = Math.max(1024, Math.min(maxSlider, Number(customMemOn ? (prof.max_ram_mb || 4096) : (S.cfg.max_ram_mb || 4096)) || 4096));
    const usedPct = Math.min(82, (usedMb / totalMb) * 100);
    const allocPct = Math.min(100 - usedPct, (allocMb / totalMb) * 100);
    const reqJava = inst ? inst.required_java : 21;
    const effJvmArgs = prof.custom_jvm_args ? (prof.jvm_args || '') : (S.cfg.extra_jvm_args || '');

    return `<div class="col" style="gap:16px">
      <div class="settings-group-card">
        <div class="settings-row col" style="align-items:stretch;gap:11px">
          <div class="row-between" style="flex-wrap:wrap;gap:8px">
            <div class="row" style="gap:8px"><span style="font-size:15px;font-weight:700">Java 运行时</span><span class="badge-info">需 Java ${reqJava}+</span></div>
            <button class="ios-check ${customJavaOn ? 'on' : ''}" data-act="toggle-vs-prof" data-key="custom_java">
              <span class="ios-check-box">${customJavaOn ? icon('check', 12) : ''}</span>
              <span>为此实例单独指定 Java</span>
            </button>
          </div>
          <div class="row" style="gap:8px">
            <input class="glass-input flex-1 mono" style="font-size:12px" value="${esc(maskPath(effJava, S.cfg.privacy_mode))}" placeholder="留空将自动匹配最佳本机 Java 运行时..." data-pbind="java_path" ${S.cfg.privacy_mode ? 'readonly' : ''} />
            <button class="btn-ghost" data-act="auto-match-java">自动匹配</button>
            <button class="btn-ghost" data-act="browse-java">浏览...</button>
          </div>
          <div class="col" style="gap:6px">
            ${S.javas.map((j) => {
              const cur = effJava.toLowerCase() === (j.path || '').toLowerCase() && !!effJava;
              const isRec = j.major === reqJava;
              const verText = j.version_raw || j.version || '';
              return `<button class="java-row-card ${cur ? 'active' : ''}" data-act="select-java" data-path="${esc(j.path)}">
                <div class="flex-1 truncate">
                  <div class="row" style="gap:6px">
                    <span style="font-size:13px;font-weight:${cur ? 700 : 600}">Java ${j.major}${j.vendor ? ` · ${esc(j.vendor)}` : ''}</span>
                    ${verText ? `<span class="badge-neutral">${esc(trunc(verText, 24))}</span>` : ''}
                    ${isRec ? '<span class="badge-info">推荐</span>' : ''}
                  </div>
                  <div class="truncate mono" style="font-size:11px;color:var(--t3);margin-top:3px">${esc(maskPath(j.path, S.cfg.privacy_mode))}</div>
                </div>
                ${cur ? '<span class="badge-accent">当前</span>' : ''}
              </button>`;
            }).join('') || '<div style="font-size:12px;color:var(--t3)">未检测到本机 Java，可使用下方 Adoptium 一键下载</div>'}
          </div>
          <div class="row" style="flex-wrap:wrap;gap:6px;padding-top:2px">
            <span style="font-size:12px;color:var(--t3)">一键下载 Adoptium JRE：</span>
            ${[8, 17, 21, 25].map((m) => `<button class="btn-ghost btn-sm" data-act="install-adoptium" data-val="${m}" ${S.adoptiumInstalling ? 'disabled' : ''}>${S.adoptiumInstalling === m ? `下载 JRE ${m}...` : `JRE ${m}`}</button>`).join('')}
          </div>
          ${(() => {
            const jt = S.adoptiumInstalling && S.downloadTasks.find((t) => t.id === S.adoptiumDlId && !t.done);
            if (!jt) return '';
            const pct = Math.round((jt.progress || 0) * 100);
            return `<div class="inset-card col" style="padding:10px 13px;gap:6px">
              <div class="row-between" style="font-size:11.5px;gap:8px">
                <span id="java-dl-stage" class="truncate" style="color:var(--t2)">${esc(jt.detail || `正在下载 Adoptium JRE ${S.adoptiumInstalling}...`)}</span>
                <div class="row" style="gap:7px;flex-shrink:0">
                  <span id="java-dl-pct" class="mono" style="color:var(--accent);font-weight:700">${pct}%</span>
                  <button class="btn-ghost btn-sm" style="min-height:22px;padding:0 9px;font-size:11px;border-radius:999px" data-act="nav" data-page="downloads">查看下载进度 →</button>
                  <button class="btn-danger btn-sm" style="min-height:22px;padding:0 9px;font-size:11px;border-radius:999px" data-act="cancel-dl" data-val="${jt.id}" ${jt.cancelling ? 'disabled' : ''}>${jt.cancelling ? '取消中...' : '取消'}</button>
                </div>
              </div>
              <div class="update-prog-track"><div id="java-dl-fill" class="update-prog-fill" style="width:${pct}%"></div></div>
            </div>`;
          })()}
        </div>

        <div class="settings-row col" style="align-items:stretch;gap:10px">
          <div class="row-between" style="flex-wrap:wrap;gap:8px">
            <span style="font-size:15px;font-weight:700">内存分配</span>
            <button class="ios-check ${customMemOn ? 'on' : ''}" data-act="toggle-vs-prof" data-key="custom_memory">
              <span class="ios-check-box">${customMemOn ? icon('check', 12) : ''}</span>
              <span>为此实例独立分配内存</span>
            </button>
          </div>
          <div class="inset-card col" style="padding:13px 15px;gap:10px">
            <div class="row-between" style="font-size:12px;color:var(--t2)">
              <span>系统已用 <b>${(usedMb / 1024).toFixed(1)} GB</b> / ${(totalMb / 1024).toFixed(1)} GB</span>
              <span style="color:var(--accent);font-weight:700" id="vs-ram-alloc-gb">游戏分配 ${(allocMb / 1024).toFixed(1)} GB</span>
            </div>
            <div class="ram-bar-track">
              <div class="ram-bar-used" style="width:${usedPct.toFixed(1)}%"></div>
              <div class="ram-bar-alloc" id="vs-ram-alloc-bar" style="width:${allocPct.toFixed(1)}%"></div>
            </div>
            <div class="row" style="gap:12px">
              <input type="range" class="glass-slider flex-1" min="1024" max="${maxSlider}" step="256" value="${allocMb}" style="--pct:${sliderPct(allocMb, 1024, maxSlider)}" data-slider="vs_max_ram_mb" />
              <div class="row" style="gap:4px">
                <input class="glass-input mono" id="vs-ram-num-input" style="width:76px;padding:5px 9px;text-align:right;font-size:12.5px" value="${allocMb}" data-pbind="max_ram_mb" />
                <span style="font-size:12px;color:var(--t3)">MB</span>
              </div>
            </div>
          </div>
        </div>

        <div class="settings-row col" style="align-items:stretch;gap:10px">
          <div class="row-between"><span style="font-size:14px;font-weight:700">Java 参数与 GC 优化</span><button class="btn-ghost btn-sm" data-act="cycle-jvm-preset">切换优化预设</button></div>
          <div class="inset-card row-between" style="padding:10px 14px">
            <span style="font-size:13px;font-weight:600">Java 21+ 分代 ZGC 低延迟垃圾回收</span>
            <button class="ios-switch ${S.cfg.use_generational_zgc ? 'on' : ''}" data-act="toggle-zgc"></button>
          </div>
          <input class="glass-input mono" style="width:100%" placeholder="附加 JVM 参数，如 -XX:+UseG1GC ..." value="${esc(effJvmArgs)}" data-pbind="jvm_args" />
        </div>
      </div>
    </div>`;
  }

  const effEnv = prof.custom_env_vars ? (prof.env_vars || '') : (S.cfg.env_vars || '');
  const effPre = prof.custom_hooks ? (prof.pre_launch_cmd || '') : (S.cfg.pre_launch_cmd || '');
  const effPost = prof.custom_hooks ? (prof.post_exit_cmd || '') : (S.cfg.post_exit_cmd || '');
  const effTimeout = prof.custom_hooks ? (prof.hook_timeout_secs || 60) : (S.cfg.hook_timeout_secs || 60);
  const effGameArgs = prof.extra_game_args || S.cfg.extra_game_args || '';

  return `<div class="col" style="gap:14px">
    <div style="font-size:16px;font-weight:700">启动钩子、环境变量与高级选项</div>
    <div class="settings-group-card">
      <div class="settings-row col" style="align-items:stretch;gap:6px">
        <div style="font-size:12.5px;font-weight:600;color:var(--t2)">自定义环境变量 (KEY=VALUE;KEY2=VALUE2)</div>
        <input class="glass-input mono" style="width:100%" placeholder="如 MESA_GL_VERSION_OVERRIDE=4.6" value="${esc(effEnv)}" data-pbind="env_vars" />
      </div>
      <div class="settings-row col" style="align-items:stretch;gap:6px">
        <div style="font-size:12.5px;font-weight:600;color:var(--t2)">启动前命令 (Pre-launch Hook)</div>
        <input class="glass-input mono" style="width:100%" placeholder="在启动 Minecraft 前执行的 Shell 命令" value="${esc(effPre)}" data-pbind="pre_launch_cmd" />
      </div>
      <div class="settings-row col" style="align-items:stretch;gap:6px">
        <div style="font-size:12.5px;font-weight:600;color:var(--t2)">退出后命令 (Post-exit Hook)</div>
        <input class="glass-input mono" style="width:100%" placeholder="游戏退出后执行的清理或备份命令" value="${esc(effPost)}" data-pbind="post_exit_cmd" />
      </div>
      <div class="settings-row" style="gap:12px;flex-wrap:wrap">
        <div style="width:150px"><div style="font-size:12px;font-weight:600;color:var(--t2);margin-bottom:5px">钩子超时 (秒)</div><input class="glass-input" style="width:100%" value="${esc(effTimeout)}" data-pbind="hook_timeout_secs" /></div>
        <div class="flex-1" style="min-width:180px"><div style="font-size:12px;font-weight:600;color:var(--t2);margin-bottom:5px">附加游戏参数</div><input class="glass-input mono" style="width:100%" placeholder="如 --demo 或自定义参数" value="${esc(effGameArgs)}" data-pbind="extra_game_args" /></div>
      </div>
    </div>
    <div class="settings-group-card">
      <div class="settings-row row-between"><span style="font-weight:600">忽略 Java 版本不匹配警告</span><button class="ios-switch ${prof.ignore_java_warning ? 'on' : ''}" data-act="toggle-vs-prof" data-key="ignore_java_warning"></button></div>
      <div class="settings-row row-between"><span style="font-weight:600">跳过资源与库完整性校验</span><button class="ios-switch ${prof.skip_integrity_check ? 'on' : ''}" data-act="toggle-vs-prof" data-key="skip_integrity_check"></button></div>
      <div class="settings-row row-between"><span style="font-weight:600">禁止此实例自动检查 Mod 更新</span><button class="ios-switch ${prof.disable_mod_update_check ? 'on' : ''}" data-act="toggle-vs-prof" data-key="disable_mod_update_check"></button></div>
      <div class="settings-row row-between">
        <div><div style="font-weight:600">导出独立启动脚本 (.bat)</div><div style="font-size:11.5px;color:var(--t3)">生成可双击直启该实例的 Windows 批处理脚本</div></div>
        <button class="btn-ghost btn-sm" data-act="export-launch-bat" data-id="${esc(instId)}">${icon('fileCode', 12)} 导出 .bat</button>
      </div>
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
    ['options', '游戏优化', 'sliders'],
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
        <button class="btn-ghost" style="padding:7px 13px;font-size:12.5px" data-act="open-fps-doctor">${icon('activity', 13)} 帧率体检</button>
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
  return filtered.slice(-500).map((line) => {
    const low = line.toLowerCase();
    const cls = (low.includes('[error]') || low.includes('exception') || low.includes('fatal') || low.includes('error:'))
      ? 'lvl-err'
      : low.includes('warn')
        ? 'lvl-warn'
        : low.includes('[exit]')
          ? 'lvl-exit'
          : low.includes('[status]') || low.includes('[tsuru]')
            ? 'lvl-status'
            : '';
    return `<div class="log-line ${cls}">${esc(line)}</div>`;
  }).join('') || '<div style="color:#64748B">暂无匹配日志，启动游戏实例后将实时输出标准日志流…</div>';
}

export function renderLaunchLog(S) {
  return `<div class="page-pad" style="height:100%;display:flex;flex-direction:column;gap:12px">
    <div class="row-between" style="flex-wrap:wrap;gap:8px">
      <div class="row" style="gap:10px">
        <button class="btn-circle" style="width:34px;height:34px" data-act="nav-back">${icon('arrowLeft', 14)}</button>
        <div>
          <div style="font-size:18px;font-weight:700">实时启动日志</div>
          <div style="font-size:11.5px;color:var(--t3)" id="log-count-sub">共 ${S.launchLogs.length} 行 · ${S.runningPid ? `进程运行中 (PID ${S.runningPid})` : '等待启动实例'}</div>
        </div>
      </div>
      <div class="row" style="flex-wrap:wrap;gap:7px">
        <button class="btn-primary" style="padding:7px 14px;font-size:12px" data-act="upload-live-mclogs">${icon('upload', 13)} 上传 mclo.gs (脱敏)</button>
        <button class="btn-ghost btn-sm" data-act="copy-live-logs">${icon('copy', 12)} 复制</button>
        <button class="btn-ghost btn-sm" data-act="save-live-logs">保存</button>
        <button class="btn-ghost btn-sm" data-act="open-logs-dir">目录</button>
        <button class="btn-danger btn-sm" data-act="clear-live-logs">清空</button>
      </div>
    </div>
    <div class="row" style="gap:8px;flex-wrap:wrap">
      <div class="search-box sm pill flex-1" style="min-width:200px">
        <span style="color:var(--t3);display:flex">${icon('search', 14)}</span>
        <input placeholder="搜索日志关键词 (如 Exception、Mixin、Mod ID)..." value="${esc(S.logSearch)}" data-bind="logSearch" />
      </div>
      <button class="btn-ghost btn-sm ${S.logErrorOnly ? 'active' : ''}" data-act="toggle-log-err-only">仅看错误/警告：${S.logErrorOnly ? '开' : '关'}</button>
      <button class="btn-ghost btn-sm ${S.logAutoScroll !== false ? 'active' : ''}" data-act="toggle-log-autoscroll">自动滚底：${S.logAutoScroll !== false ? '开' : '关'}</button>
    </div>
    <div class="log-console flex-1" style="min-height:0">
      <div class="log-console-head">
        <div class="row" style="gap:10px">
          <span class="log-dots"><i style="background:#EF4444"></i><i style="background:#F59E0B"></i><i style="background:#22C55E"></i></span>
          <span class="mono">latest_launch_rs.log</span>
        </div>
        <span id="log-pid-badge" class="mono">${S.runningPid ? `PID ${S.runningPid}` : (S.launching ? 'PREPARING' : 'IDLE')}</span>
      </div>
      <div id="live-log-box" class="mono flex-1" style="padding:12px 16px;overflow-y:auto;font-size:12px;line-height:1.65;user-select:text">
        ${renderLaunchLogLines(S)}
      </div>
    </div>
  </div>`;
}

// ── 9. DEFAULT RIGHT DRAWER (1:1 r6b-light-blue-home.png!) ───────────────────

export function renderDefaultRightDrawer(S) {
  const accounts = S.cfg.accounts || [];
  const hasAcc = accounts.length > 0;
  const user = !hasAcc ? '未登录' : (S.cfg.privacy_mode ? 'Player' : (S.cfg.username || 'Player'));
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

  const DAILY_CHALLENGES = [
    { t: '只用石制工具，撑过游戏里的第一夜。', sub: '先不放床，看看天亮时还能剩多少经验。', cat: '生存', diff: '中等', lv: 2 },
    { t: '不合成铁镐，直接靠宝箱/村庄凑齐钻石装备。', sub: '探索废弃传送门、沙漠神殿或沉船寻找宝藏。', cat: '探索', diff: '困难', lv: 3 },
    { t: '10 分钟内搭建一座至少 3 层高的火柴盒升级版木屋。', sub: '用原木框架 + 台阶屋顶，告别纯方盒子！', cat: '建筑', diff: '简单', lv: 1 },
    { t: '带着一桶水从 Y=120 高空落地水成功。', sub: '极限操作热身，别忘了带把备用稿子。', cat: '技巧', diff: '中等', lv: 2 },
    { t: '下矿全程不插火把，靠听声辨位或夜视采回 32 颗铁矿。', sub: '搭配「游戏优化」一键超限夜视体验更佳。', cat: '挖矿', diff: '中等', lv: 2 },
    { t: '用红石做一个全自动甘蔗或烤肉机。', sub: '侦测器 + 活塞 + 漏斗，解放双手的开始。', cat: '红石', diff: '中等', lv: 2 },
    { t: '驯服一只狼或猫并给它起一个专属命名牌。', sub: '把家里变成真正有烟火气的小据点。', cat: '休闲', diff: '简单', lv: 1 },
    { t: '在不使用鞘翅的情况下徒步跨越 3 个不同生物群系。', sub: '顺手按 F2 截几张风景照放进启动器截图墙。', cat: '旅行', diff: '简单', lv: 1 },
    { t: '在下界不使用圆石桥，靠炽足兽横渡岩浆海。', sub: '带上一根诡异菌钓竿，享受岩浆冲浪。', cat: '下界', diff: '困难', lv: 3 },
    { t: '单次钓鱼钓出至少 1 本附魔书或马鞍。', sub: '雨天露天水面钓鱼速度更快哦。', cat: '休闲', diff: '简单', lv: 1 },
  ];
  const daySeed = Math.floor(Date.now() / 86400000);
  const chIdx = (daySeed + (S.challengeOffset || 0)) % DAILY_CHALLENGES.length;
  const ch = DAILY_CHALLENGES[chIdx];
  const activeSkinObj = (S.skins || []).find((x) => x.is_current_account)
    || (S.skins || []).find((x) => x.name === S.cfg.active_skin_name)
    || (S.skins || [])[0];
  const avatarUrl = hasAcc && !S.cfg.privacy_mode && activeSkinObj?.avatar_data_url ? activeSkinObj.avatar_data_url : '';

  return `
    <div>
      <div class="rd-section-title"><span>当前游玩账号</span></div>
      <button class="acc-header-card specular-card" data-act="toggle-acc-drop">
        <div class="acc-avatar" style="overflow:hidden">${avatarUrl ? `<img class="avatar-img" src="${avatarUrl}" alt="avatar" />` : icon('user', 17)}</div>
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
      <div class="rd-section-title">
        <span>游玩洞察</span>
        <button class="btn-ghost" style="padding:1px 8px;font-size:10px;border-radius:999px;min-height:20px" data-act="open-telemetry" title="查看近 30 周游玩热力图与 10 项成就">${icon('award', 10)} 热力图 &amp; 成就</button>
      </div>
      <div class="kpi-grid">
        <div class="kpi-card specular-card" style="cursor:pointer" data-act="open-telemetry"><div class="kpi-label">游玩时长</div><div class="kpi-val">${fmtPlaytime(S.cfg.total_play_seconds)}</div></div>
        <div class="kpi-card specular-card" style="cursor:pointer" data-act="open-telemetry"><div class="kpi-label">启动次数</div><div class="kpi-val">${S.cfg.total_launches || 0}</div></div>
        <div class="kpi-card specular-card"><div class="kpi-label">版本数</div><div class="kpi-val">${validCount}</div></div>
        <div class="kpi-card specular-card"><div class="kpi-label">模组数</div><div class="kpi-val">${curMods}</div></div>
      </div>
    </div>

    <div>
      <div class="rd-section-title">
        <span>每日小挑战</span>
        <div class="row" style="gap:4px">
          <button class="chrome-btn" style="width:20px;height:20px" data-act="next-challenge" title="换一个挑战">${icon('refresh', 11)}</button>
          <button class="btn-ghost" style="padding:1px 7px;font-size:10px;border-radius:999px;min-height:20px;${S.challengeDone ? 'color:var(--accent);border-color:var(--accent)' : ''}" data-act="toggle-challenge-done">${S.challengeDone ? '已打卡 ✓' : '打卡'}</button>
        </div>
      </div>
      <div class="glass-card-sm specular-card col" style="padding:12px;gap:6px">
        <div style="font-size:12.5px;font-weight:600;color:${S.challengeDone ? 'var(--t3)' : 'var(--t1)'};text-decoration:${S.challengeDone ? 'line-through' : 'none'}">${esc(ch.t)}</div>
        <div style="font-size:11px;color:var(--t3)">${esc(ch.sub)}</div>
        <div class="row" style="margin-top:2px">
          <span class="badge-neutral">${esc(ch.cat)}</span>
          <span class="badge-neutral">${esc(ch.diff)}</span>
          <span class="diff-dots"><span class="diff-dot ${ch.lv >= 1 ? 'on' : ''}"></span><span class="diff-dot ${ch.lv >= 2 ? 'on' : ''}"></span><span class="diff-dot ${ch.lv >= 3 ? 'on' : ''}"></span></span>
        </div>
      </div>
    </div>

    <div>
      <div class="rd-section-title">
        <div class="row" style="gap:5px">
          <span>服务器直连</span>
          <button class="btn-ghost" style="padding:1px 7px;font-size:10px;border-radius:999px;min-height:20px" data-act="open-servers-modal" title="打开多服监控台 &amp; 导入 servers.dat">${icon('server', 10)} 多服${(S.cfg.favorite_servers || []).length ? ` (${S.cfg.favorite_servers.length})` : ''}</button>
          <button class="btn-ghost" style="padding:1px 7px;font-size:10px;border-radius:999px;min-height:20px;${S.p2pStatus?.running ? 'color:var(--accent);border-color:var(--accent)' : ''}" data-act="open-p2p-lab" title="打开 EasyTier 免管理员 P2P 联机房间">${icon('radio', 10)} ${S.p2pStatus?.running ? '联机中' : 'P2P'}</button>
        </div>
        <span class="row" style="gap:5px;font-weight:500;font-size:11px;color:var(--t3)">
          <span style="width:6px;height:6px;border-radius:50%;background:${pingDotColor};display:inline-block"></span>
          ${esc(pingMsText)}
        </span>
      </div>
      <div class="glass-card-sm specular-card col" style="padding:11px;gap:8px">
        <div class="row" style="gap:5px">
          <input class="glass-input flex-1" style="padding:6px 9px;font-size:12px;border-radius:10px" placeholder="如 mc.hypixel.net" value="${esc(S.cfg.server_address)}" data-bind="server_address" data-enter="ping-server" />
          <button class="btn-ghost" style="padding:6px 9px;font-size:11.5px;border-radius:10px" data-act="ping-server">${S.pingingServer ? '...' : '探测'}</button>
          <button class="btn-ghost" style="padding:6px 7px;border-radius:10px;color:${(S.cfg.favorite_servers || []).some((s) => s.address.toLowerCase() === (S.cfg.server_address || '').trim().toLowerCase()) ? 'var(--warning)' : 'var(--t3)'}" data-act="toggle-fav-server" title="收藏 / 取消收藏当前服务器">${icon('star', 13, '', (S.cfg.favorite_servers || []).some((s) => s.address.toLowerCase() === (S.cfg.server_address || '').trim().toLowerCase()) ? 'currentColor' : 'none')}</button>
        </div>
        <div class="row-between" style="gap:8px">
          ${st?.favicon_data_url ? `<img src="${esc(st.favicon_data_url)}" alt="icon" style="width:28px;height:28px;border-radius:7px;image-rendering:pixelated;flex-shrink:0;border:1px solid var(--glass-border)" />` : ''}
          <div class="flex-1 truncate">
            <div style="font-size:12.5px;font-weight:700">${esc(srvTop)}</div>
            <div class="truncate" style="font-size:10.5px;color:var(--t3)">${esc(st?.online && st.motd ? trunc(st.motd, 22) : srvSub)}</div>
          </div>
          <button class="btn-primary" style="padding:6px 14px;font-size:12px" data-act="launch-server">直连</button>
        </div>
        ${(S.cfg.favorite_servers || []).length ? `<div class="col" style="gap:4px;padding-top:4px;border-top:1px solid var(--divider)">
          ${S.cfg.favorite_servers.slice(0, 3).map((fs) => `<button class="server-fav-chip" data-act="pick-fav-server" data-val="${esc(fs.address)}">
            <span class="truncate" style="font-weight:600">${esc(fs.name)}</span>
            <span class="mono truncate" style="font-size:10px;color:var(--t3);max-width:110px">${esc(fs.address)}</span>
          </button>`).join('')}
        </div>` : ''}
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
