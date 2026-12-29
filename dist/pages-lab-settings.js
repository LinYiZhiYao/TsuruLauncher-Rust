import { icon } from './icons.js';
import { ACCENT_PRESETS, parseHex, rgbToHsl } from './theme.js';
import { esc, sliderPct, renderGlassDropdown, maskPath } from './pages-main.js';

// ── 10. LAB PAGE (1:1 r5-light-lab.png + ALL 8 TOOLS + 6-VIEW NCRE EXAM ENGINE!) ──

const LAB_TOOLS = [
  { id: 'crash',    name: '崩溃日志分析',     desc: '粘贴 crash-report 或 logs/latest.log，13 条离线规则自动匹配并给出处理建议', cat: '工具', ic: 'bug' },
  { id: 'jvm',      name: 'JVM 参数生成器',   desc: '按内存大小生成推荐的 Aikar G1GC / Java 21+ 分代 ZGC 参数，一键复制',       cat: '工具', ic: 'cpu' },
  { id: 'gradient', name: '渐变色文字生成器', desc: '做启动器横幅、服务器名字时的渐变文字，支持角度调节与 CSS/XAML/MiniMessage', cat: '创作', ic: 'palette' },
  { id: 'color',    name: '颜色转换',         desc: 'HEX / RGB / HSL 四向实时互转，改任意一栏其它栏都会同步',                      cat: '创作', ic: 'sparkles' },
  { id: 'seed',     name: '种子与离线 UUID',  desc: '把文字种子换算成 Java String.hashCode() 数字种子，同步计算 RFC 4122 离线 UUID', cat: '世界', ic: 'globe' },
  { id: 'text',     name: '文本 / 编码工具',  desc: 'Base64、URL 编解码与 JSON 美化压缩，全部在本地离线处理',                       cat: '工具', ic: 'code' },
  { id: 'quiz',     name: 'NCRE 二级 Python 刷题', desc: '内置 620 道完整题库 · 6 视图（含 120 分钟 100 分全真模拟考与本机 Python 判题）', cat: '学习', ic: 'book' },
  { id: 'ai',       name: 'AI 工具管理器',    desc: '检测 OpenClaw / Claude Code / DSH，支持一键检查更新、全部更新与桌面快捷方式', cat: '工具', ic: 'wrench' },
  { id: 'nbt',      name: 'NBT 结构浏览器',   desc: '纯 Rust 离线解析 level.dat / servers.dat / .nbt，支持树形展开、搜索过滤与 JSON 导出', cat: '世界', ic: 'database' },
  { id: 'p2p',      name: 'P2P 联机房间',     desc: '内嵌 EasyTier 免管理员局域网隧道，公益节点并发测速优选、一键邀请码与自动局域网广播', cat: '联机', ic: 'radio' },
  { id: 'diff',     name: '实例 Mod 对比器',  desc: '左右并排对比任意两个本地实例的 Mod 差异与版本差异，一键同步复制缺失模组', cat: '工具', ic: 'gitBranch' },
  { id: 'coords',   name: '坐标换算与像素圆环蓝图', desc: '主世界↔下界 1:8 换算、Chunk 区块与 .mca 区域文件计算 + 实时像素圆环建筑网格与方块计数', cat: '世界', ic: 'compass' },
];

export function renderLabGridCards(S) {
  const favs = S.cfg.favorite_lab_tools || [];
  const q = (S.labSearch || '').trim().toLowerCase();
  const cat = S.labCategory || '全部分类';
  const visible = LAB_TOOLS.filter((t) => {
    const catOk = cat === '全部分类' || t.cat === cat;
    const favOk = !S.labFavOnly || favs.includes(t.id);
    const qOk = !q || t.name.toLowerCase().includes(q) || t.desc.toLowerCase().includes(q) || t.cat.includes(q);
    return catOk && favOk && qOk;
  });

  if (!visible.length) {
    return `<div class="glass-card" style="padding:32px;text-align:center;color:var(--t3)">没有匹配的工具，换个关键词或把分类改回「全部分类」试试。</div>`;
  }
  return `<div class="lab-grid" data-stagger-host>${visible.map((t) => {
    const isFav = favs.includes(t.id);
    return `<div class="glass-card specular-card interactive lab-card">
      <div class="row-between">
        <div class="lab-icon-box">${icon(t.ic, 21)}</div>
        <button class="lab-star-btn ${isFav ? 'fav' : ''}" data-act="toggle-lab-fav" data-key="${t.id}" title="收藏到常用">${icon('star', 17, '', isFav ? 'currentColor' : 'none')}</button>
      </div>
      <div style="font-size:16px;font-weight:700;color:var(--t1);margin-top:2px">${t.name}</div>
      <div style="font-size:12.5px;color:var(--t3);line-height:1.5;flex:1">${t.desc}</div>
      <div class="row-between" style="margin-top:6px">
        <span class="badge-neutral">${t.cat}</span>
        <button class="btn-primary" style="padding:7px 17px;font-size:12.5px" data-act="open-lab-tool" data-val="${t.id}">进入 &rarr;</button>
      </div>
    </div>`;
  }).join('')}</div>`;
}

export function renderLabList(S) {
  const cat = S.labCategory || '全部分类';
  return `<div class="page-pad">
    <div class="page-header-row">
      <div>
        <div class="page-h1">实验室</div>
        <div class="page-sub">${LAB_TOOLS.length} 个工具 · 全部在本地离线计算，不上传任何隐私内容</div>
      </div>
    </div>

    <!-- Exact r5-light-lab.png sleek single-row search + 2 iOS 26 Liquid Glass dropdown pills -->
    <div class="row" style="gap:10px;flex-wrap:wrap">
      <div class="search-box pill flex-1" style="min-width:240px">
        <span style="color:var(--t3);display:flex">${icon('search', 15)}</span>
        <input placeholder="搜索工具名 / 说明..." value="${esc(S.labSearch)}" data-bind="labSearch" />
      </div>
      ${renderGlassDropdown({
        id: 'lab-cat-dd',
        bindKey: 'labCategory',
        value: cat,
        variant: 'pill',
        width: '126px',
        options: ['全部分类', '联机', '世界', '创作', '工具', '学习'].map((c) => ({ val: c, label: c })),
      })}
      ${renderGlassDropdown({
        id: 'lab-fav-dd',
        bindKey: 'labFavOnly',
        value: S.labFavOnly ? '1' : '0',
        variant: 'pill',
        width: '126px',
        options: [
          { val: '0', label: '全部工具' },
          { val: '1', label: '仅常用收藏' },
        ],
      })}
    </div>

    <div id="lab-grid-slot">${renderLabGridCards(S)}</div>
  </div>`;
}

export function renderLab(S) {
  return `<div id="lab-root-slot" style="width:100%;min-height:100%;position:relative">${S.activeLabTool ? renderLabToolDetail(S) : renderLabList(S)}</div>`;
}

export function renderCrashResultsHtml(S) {
  const diag = S.crashReport || { diagnoses: [], key_exception: null };
  return `${diag.key_exception ? `<div class="inset-card" style="padding:10px 14px;border-color:color-mix(in srgb,var(--warning) 45%,transparent)"><span style="font-size:11.5px;color:var(--warning);font-weight:700">关键异常行：</span><span class="mono" style="font-size:12px">${esc(diag.key_exception)}</span></div>` : ''}
    ${diag.diagnoses.length
      ? diag.diagnoses.map((d) => `
        <div class="inset-card col" style="padding:14px 16px;gap:6px">
          <div class="row" style="gap:8px"><span class="badge-accent">${esc(d.severity)}</span><b style="font-size:14.5px">${esc(d.title)}</b></div>
          <div style="font-size:12.5px;color:var(--t2);line-height:1.55">${esc(d.explanation || d.cause || '')}</div>
          <div style="font-size:12.5px;color:var(--accent);font-weight:600">处理建议：${esc(d.fix_hint || d.suggestion || '')}</div>
        </div>`).join('')
      : `<div style="font-size:12.5px;color:var(--t3)">${S.crashInput.trim() ? '未命中已知离线规则，建议导出完整日志上传 mclo.gs 排查。' : '粘贴崩溃日志或读取本地 .log 文件后将立刻显示诊断结果。'}</div>`}`;
}

export function computeLabJvmArgs(S) {
  const ram = S.labRamMb || 4096;
  return S.labUseZgc
    ? `-Xms${ram}M -Xmx${ram}M -XX:+UseZGC -XX:+ZGenerational -XX:+UnlockExperimentalVMOptions -XX:+AlwaysPreTouch`
    : S.labUseAikar
      ? `-Xms${ram}M -Xmx${ram}M -XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200 -XX:+UnlockExperimentalVMOptions -XX:+DisableExplicitGC -XX:+AlwaysPreTouch -XX:G1NewSizePercent=${ram >= 12288 ? 40 : 30} -XX:G1MaxNewSizePercent=${ram >= 12288 ? 50 : 40} -XX:G1HeapRegionSize=${ram >= 12288 ? '16M' : '8M'} -XX:G1ReservePercent=15 -XX:G1HeapWastePercent=5 -XX:G1MixedGCCountTarget=4 -XX:InitiatingHeapOccupancyPercent=15 -XX:G1MixedGCLiveThresholdPercent=90 -XX:G1RSetUpdatingPauseTimePercent=5 -XX:SurvivorRatio=32 -XX:+PerfDisableSharedMem -XX:MaxTenuringThreshold=1`
      : `-Xms${Math.floor(ram / 2)}M -Xmx${ram}M -XX:+UseG1GC`;
}

export function renderLabToolDetail(S) {
  const tool = S.activeLabTool;
  const favs = S.cfg.favorite_lab_tools || [];
  const isFav = favs.includes(tool);
  let body = '';

  if (tool === 'crash') {
    body = `<div class="glass-card col" style="padding:20px;gap:12px">
      <div class="row-between" style="flex-wrap:wrap;gap:8px">
        <div style="font-size:18px;font-weight:700">崩溃日志分析（13 条离线诊断规则 + AI 脱敏提问包）</div>
        <div class="row" style="flex-wrap:wrap;gap:6px">
          <button class="btn-ghost btn-sm active" data-act="lab-load-latest-crash">${icon('activity', 13)} 读取最新崩溃</button>
          <button class="btn-ghost btn-sm" data-act="lab-load-crash-file">${icon('folder', 13)} 打开 .log 文件</button>
          <button class="btn-primary btn-sm" style="min-height:30px;padding:0 13px;border-radius:999px" data-act="copy-ai-crash-prompt">${icon('sparkles', 13)} 复制 AI 诊断提问包</button>
          <button class="btn-ghost btn-sm" data-act="lab-sample-crash">载入示例</button>
          <button class="btn-ghost btn-sm" data-act="lab-clear-crash">清空</button>
        </div>
      </div>
      <textarea class="glass-input" rows="7" placeholder="粘贴 crash-report 或 latest.log 内容，实时匹配原因..." data-bind="crashInput">${esc(S.crashInput)}</textarea>
      <div id="lab-crash-result" class="col" style="gap:9px">${renderCrashResultsHtml(S)}</div>
    </div>`;
  } else if (tool === 'jvm') {
    const ram = S.labRamMb || 4096;
    const args = computeLabJvmArgs(S);
    body = `<div class="glass-card col" style="padding:20px;gap:14px">
      <div style="font-size:18px;font-weight:700">JVM 参数生成器</div>
      <div class="row-between"><span>分配内存大小</span><b class="mono" id="lab-jvm-ram-val">${ram} MB (${(ram / 1024).toFixed(1)} GB)</b></div>
      <input type="range" class="glass-slider" min="1024" max="24576" step="512" value="${ram}" style="--pct:${sliderPct(ram, 1024, 24576)}" data-slider="labRamMb" />
      <div class="row" style="flex-wrap:wrap">
        <button class="btn-ghost ${S.labUseAikar && !S.labUseZgc ? 'active' : ''}" data-act="lab-jvm-mode" data-val="aikar">Aikar G1GC (18 项优化)</button>
        <button class="btn-ghost ${S.labUseZgc ? 'active' : ''}" data-act="lab-jvm-mode" data-val="zgc">Java 21+ 分代 ZGC</button>
        <button class="btn-ghost ${!S.labUseAikar && !S.labUseZgc ? 'active' : ''}" data-act="lab-jvm-mode" data-val="basic">轻量 G1GC</button>
      </div>
      <div id="lab-jvm-output" class="inset-card mono" style="padding:14px;font-size:12.5px;line-height:1.65;word-break:break-all;user-select:text">${esc(args)}</div>
      <div class="row">
        <button id="lab-jvm-copy" class="btn-primary" data-act="copy-text" data-text="${esc(args)}" data-label="已复制 JVM 启动参数">${icon('copy', 14)} 复制参数</button>
        <button id="lab-jvm-apply" class="btn-ghost" data-act="apply-lab-jvm" data-text="${esc(args)}">一键填入全局 JVM 参数</button>
      </div>
    </div>`;
  } else if (tool === 'gradient') {
    const css = `linear-gradient(${Math.round(S.gradAngle)}deg, ${S.gradStart}, ${S.gradEnd})`;
    const xaml = `<LinearGradientBrush StartPoint="0,0" EndPoint="1,0"><GradientStop Color="${S.gradStart}" Offset="0"/><GradientStop Color="${S.gradEnd}" Offset="1"/></LinearGradientBrush>`;
    const mini = `<gradient:${S.gradStart}:${S.gradEnd}>${S.gradText}</gradient>`;
    const presets = [
      ['极光翡翠', '#10B981', '#06B6D4'],
      ['钴海极客', '#3B82F6', '#8B5CF6'],
      ['落日琥珀', '#F59E0B', '#EF4444'],
      ['绯樱流光', '#EC4899', '#8B5CF6'],
      ['冰川曜石', '#38BDF8', '#6366F1'],
    ];
    body = `<div class="glass-card col" style="padding:20px;gap:14px">
      <div class="row-between" style="flex-wrap:wrap;gap:8px">
        <div style="font-size:18px;font-weight:700">渐变色文字生成器</div>
        <div class="row" style="flex-wrap:wrap;gap:5px">
          ${presets.map(([n, a, b]) => `<button class="btn-ghost btn-sm" data-act="lab-grad-preset" data-start="${a}" data-end="${b}"><span style="width:10px;height:10px;border-radius:50%;background:linear-gradient(135deg,${a},${b});display:inline-block"></span> ${n}</button>`).join('')}
        </div>
      </div>
      <div class="inset-card" style="padding:28px;text-align:center">
        <div id="lab-grad-preview" style="font-size:34px;font-weight:800;background:${css};-webkit-background-clip:text;-webkit-text-fill-color:transparent">${esc(S.gradText || 'Tsuru Launcher')}</div>
      </div>
      <div class="row" style="gap:10px;flex-wrap:wrap">
        <input class="glass-input flex-1" style="min-width:180px" placeholder="输入渐变文字" value="${esc(S.gradText)}" data-bind="gradText" />
        <div class="row" style="gap:6px">
          <input type="color" class="color-swatch-picker" value="${esc(parseHex(S.gradStart) ? S.gradStart : '#10B981')}" data-bind="gradStart" />
          <input class="glass-input mono" style="width:100px" value="${esc(S.gradStart)}" data-bind="gradStart" />
        </div>
        <div class="row" style="gap:6px">
          <input type="color" class="color-swatch-picker" value="${esc(parseHex(S.gradEnd) ? S.gradEnd : '#3B82F6')}" data-bind="gradEnd" />
          <input class="glass-input mono" style="width:100px" value="${esc(S.gradEnd)}" data-bind="gradEnd" />
        </div>
      </div>
      <div class="row-between"><span>角度</span><b class="mono" id="lab-grad-angle-val">${Math.round(S.gradAngle)}°</b></div>
      <input type="range" class="glass-slider" min="0" max="360" step="15" value="${S.gradAngle}" style="--pct:${sliderPct(S.gradAngle, 0, 360)}" data-slider="gradAngle" />
      <div class="row" style="flex-wrap:wrap" id="lab-grad-actions">
        <button class="btn-primary" data-act="copy-text" data-text="${esc(mini)}" data-label="已复制 MiniMessage">复制 MiniMessage</button>
        <button class="btn-ghost" data-act="copy-text" data-text="background: ${esc(css)};" data-label="已复制 CSS 渐变">复制 CSS</button>
        <button class="btn-ghost" data-act="copy-text" data-text="${esc(xaml)}" data-label="已复制 XAML 画刷">复制 XAML</button>
      </div>
    </div>`;
  } else if (tool === 'color') {
    const rgb = parseHex(S.colorHex) || [16, 185, 129];
    const [h, s, l] = rgbToHsl(...rgb);
    const hexNorm = '#' + rgb.map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase();
    const rgbStr = `rgb(${rgb[0]}, ${rgb[1]}, ${rgb[2]})`;
    const hslStr = `hsl(${Math.round(h)}, ${Math.round(s)}%, ${Math.round(l)}%)`;
    body = `<div class="glass-card col" style="padding:20px;gap:14px">
      <div style="font-size:18px;font-weight:700">颜色转换（HEX / RGB / HSL 实时互转）</div>
      <div class="row" style="gap:16px;align-items:flex-start;flex-wrap:wrap">
        <div class="col" style="align-items:center;gap:6px">
          <div id="lab-color-swatch" style="width:84px;height:84px;border-radius:18px;background:${hexNorm};border:2px solid var(--glass-border-hover);box-shadow:0 8px 24px ${hexNorm}55"></div>
          <input type="color" class="color-swatch-picker" style="width:84px;height:28px" value="${hexNorm}" data-bind="colorHex" title="取色器" />
        </div>
        <div class="flex-1 col" style="gap:10px;min-width:240px">
          <div class="row" style="gap:8px;flex-wrap:wrap">
            <div><div style="font-size:11px;color:var(--t3);margin-bottom:3px">HEX</div><input class="glass-input mono" style="width:120px" value="${esc(S.colorHex)}" data-bind="colorHex" placeholder="#10B981" /></div>
            <div><div style="font-size:11px;color:var(--t3);margin-bottom:3px">R (0-255)</div><input class="glass-input mono" style="width:72px" value="${rgb[0]}" data-bind="colorR" /></div>
            <div><div style="font-size:11px;color:var(--t3);margin-bottom:3px">G (0-255)</div><input class="glass-input mono" style="width:72px" value="${rgb[1]}" data-bind="colorG" /></div>
            <div><div style="font-size:11px;color:var(--t3);margin-bottom:3px">B (0-255)</div><input class="glass-input mono" style="width:72px" value="${rgb[2]}" data-bind="colorB" /></div>
          </div>
          <div class="row" style="flex-wrap:wrap" id="lab-color-copy-row">
            <button class="btn-ghost mono" data-act="copy-text" data-text="${hexNorm}" data-label="已复制 HEX">${hexNorm}</button>
            <button class="btn-ghost mono" data-act="copy-text" data-text="${rgbStr}" data-label="已复制 RGB">${rgbStr}</button>
            <button class="btn-ghost mono" data-act="copy-text" data-text="${hslStr}" data-label="已复制 HSL">${hslStr}</button>
          </div>
        </div>
      </div>
    </div>`;
  } else if (tool === 'seed') {
    const raw = S.seedInput || '';
    const trimmed = raw.trim();
    let seedNum = '0';
    if (/^-?\d+$/.test(trimmed)) {
      seedNum = trimmed;
    } else if (trimmed.length > 0) {
      let h = 0;
      for (let i = 0; i < trimmed.length; i++) h = (Math.imul(31, h) + trimmed.charCodeAt(i)) | 0;
      seedNum = String(h);
    }
    body = `<div class="glass-card col" style="padding:20px;gap:14px">
      <div style="font-size:18px;font-weight:700">世界种子 &amp; 离线 UUID 计算器</div>
      <input class="glass-input" placeholder="输入文字种子或离线玩家名..." value="${esc(S.seedInput)}" data-bind="seedInput" />
      <div class="kpi-grid">
        <div class="inset-card col" style="padding:12px 14px;gap:6px">
          <div class="kpi-label">Minecraft 数字种子（Java hashCode）</div>
          <div class="row-between"><span id="lab-seed-num" class="mono" style="font-size:17px;font-weight:700">${esc(seedNum)}</span><button id="lab-seed-num-copy" class="btn-ghost btn-sm" data-act="copy-text" data-text="${esc(seedNum)}" data-label="已复制种子">复制</button></div>
        </div>
        <div class="inset-card col" style="padding:12px 14px;gap:6px">
          <div class="kpi-label">离线玩家 UUID（RFC 4122 MD5 v3）</div>
          <div class="row-between"><span id="lab-seed-uuid" class="mono truncate" style="font-size:13.5px;font-weight:700">${esc(S.computedUuid || '-')}</span><button id="lab-seed-uuid-copy" class="btn-ghost btn-sm" data-act="copy-text" data-text="${esc(S.computedUuid || '')}" data-label="已复制离线 UUID">复制</button></div>
        </div>
      </div>
    </div>`;
  } else if (tool === 'text') {
    body = `<div class="glass-card col" style="padding:20px;gap:12px">
      <div class="row-between">
        <div style="font-size:18px;font-weight:700">文本 / 编码工具</div>
        <div class="row">
          <button class="btn-ghost btn-sm" data-act="lab-text-swap">↑ 结果填回输入</button>
          <button class="btn-ghost btn-sm" data-act="lab-text-clear">清空</button>
        </div>
      </div>
      <div class="row-between" style="font-size:12px;color:var(--t3)"><span>输入区</span><span class="mono">${(S.textEncIn || '').length} 字符</span></div>
      <textarea class="glass-input" rows="5" placeholder="输入原始文本、Base64、URL 或 JSON..." data-bind="textEncIn">${esc(S.textEncIn)}</textarea>
      <div class="row" style="flex-wrap:wrap">
        <button class="btn-primary" style="padding:7px 14px;font-size:12px" data-act="lab-text-op" data-val="b64e">Base64 编码</button>
        <button class="btn-ghost" data-act="lab-text-op" data-val="b64d">Base64 解码</button>
        <button class="btn-ghost" data-act="lab-text-op" data-val="urle">URL 编码</button>
        <button class="btn-ghost" data-act="lab-text-op" data-val="urld">URL 解码</button>
        <button class="btn-ghost" data-act="lab-text-op" data-val="jsonp">JSON 美化</button>
        <button class="btn-ghost" data-act="lab-text-op" data-val="jsonm">JSON 压缩</button>
      </div>
      <div class="row-between" style="font-size:12px;color:var(--t3)"><span>输出区</span><span class="mono">${(S.textEncOut || '').length} 字符</span></div>
      <textarea class="glass-input" rows="5" readonly placeholder="输出结果...">${esc(S.textEncOut)}</textarea>
      <div><button class="btn-ghost" data-act="copy-text" data-text="${esc(S.textEncOut)}" data-label="已复制转换结果">${icon('copy', 13)} 复制结果</button></div>
    </div>`;
  } else if (tool === 'ai') {
    body = `<div class="glass-card col" style="padding:20px;gap:12px">
      <div class="row-between" style="flex-wrap:wrap;gap:8px">
        <div style="font-size:18px;font-weight:700">AI CLI 工具管理器</div>
        <div class="row" style="flex-wrap:wrap">
          <button class="btn-ghost" data-act="ai-check-updates" ${S.aiToolsBusy ? 'disabled' : ''}>${S.aiToolsBusy ? '检查中...' : '检查更新'}</button>
          <button class="btn-ghost" data-act="ai-update-all">全部更新</button>
          <button class="btn-ghost" data-act="ai-create-shortcuts">创建桌面快捷方式</button>
        </div>
      </div>
      <div class="col" style="gap:9px">
        ${(S.aiTools || []).map((t) => {
          const curVer = t.version || t.local_version || '';
          const hasUpd = t.installed && t.latest_version && curVer && t.latest_version !== curVer;
          return `<div class="inset-card row" style="padding:13px 16px;gap:12px">
            <div class="news-icon" style="width:40px;height:40px">${icon('terminal', 18)}</div>
            <div class="flex-1 truncate">
              <div class="row" style="gap:7px"><b>${esc(t.name)}</b><span class="${t.installed ? 'badge-accent' : 'badge-neutral'}">${t.installed ? '已安装' : '未安装'}</span>${hasUpd ? `<span class="badge-warn">可更新 ${esc(t.latest_version)}</span>` : ''}</div>
              <div class="truncate" style="font-size:12px;color:var(--t3);margin-top:2px">${esc(t.description)} · 本地 ${esc(curVer || '-')} / 最新 ${esc(t.latest_version || '-')}</div>
            </div>
            ${t.installed ? `<button class="btn-primary btn-sm" style="min-height:32px;padding:0 14px;border-radius:999px" data-act="ai-launch" data-key="${esc(t.key)}">启动</button>` : ''}
            <button class="btn-ghost btn-sm" data-act="ai-install" data-key="${esc(t.key)}">${t.installed ? '更新 / 重装' : '一键安装'}</button>
          </div>`;
        }).join('')}
      </div>
    </div>`;
  } else if (tool === 'quiz') {
    body = renderNcreQuiz(S);
  } else if (tool === 'nbt') {
    body = renderNbtExplorer(S);
  } else if (tool === 'p2p') {
    body = renderP2pRoom(S);
  } else if (tool === 'diff') {
    body = renderInstanceDiffTool(S);
  } else if (tool === 'coords') {
    body = renderCoordsAndCircleTool(S);
  }

  return `<div class="page-pad">
    <div class="row-between">
      <button class="btn-ghost" data-act="open-lab-tool" data-val="">${icon('arrowLeft', 14)} 返回工具列表</button>
      <button class="btn-ghost ${isFav ? 'active' : ''}" data-act="toggle-lab-fav" data-key="${esc(tool)}">${icon('star', 14, '', isFav ? 'currentColor' : 'none')} ${isFav ? '已加入常用收藏' : '收藏到常用'}</button>
    </div>
    ${body}
  </div>`;
}

export function renderNbtTreeNode(node, filter, depth = 0) {
  const q = (filter || '').trim().toLowerCase();
  const selfMatch = !q
    || (node.name || '').toLowerCase().includes(q)
    || (node.value || '').toLowerCase().includes(q)
    || (node.tag_type || '').toLowerCase().includes(q);
  const hasChildren = Array.isArray(node.children) && node.children.length > 0;
  if (hasChildren) {
    const childHtml = node.children
      .map((c) => renderNbtTreeNode(c, selfMatch && q ? '' : q, depth + 1))
      .filter(Boolean)
      .join('');
    if (q && !selfMatch && !childHtml) return '';
    const openAttr = depth < 2 || !!q ? 'open' : '';
    return `<details ${openAttr}>
      <summary>
        <span class="nbt-tag-pill t-${esc(node.tag_type)}">${esc(node.tag_type)}</span>
        <b style="color:var(--t1)">${esc(node.name)}</b>
        <span style="color:var(--t3);font-size:11px">(${esc(node.value)})</span>
      </summary>
      ${childHtml}
    </details>`;
  }
  if (q && !selfMatch) return '';
  return `<div class="nbt-leaf">
    <span class="nbt-tag-pill t-${esc(node.tag_type)}">${esc(node.tag_type)}</span>
    <span style="color:var(--t2);font-weight:600">${esc(node.name)}:</span>
    <span style="color:var(--t1);word-break:break-all">${esc(node.value)}</span>
  </div>`;
}

function renderP2pRoom(S) {
  const st = S.p2pStatus || { installed: false, core_version: '', running: false, mode: 'idle', invite_code: '', local_connect_addr: '', host_port: 25565, relay_url: 'tcp://public.easytier.top:11010', lan_broadcasting: false, peers: [], logs: [] };
  const tab = S.p2pTab || 'host';
  const lanList = S.p2pLanWorlds || [];
  return `<div class="col" style="gap:14px">
    <!-- Core Status Header -->
    <div class="p2p-hero">
      <div class="row-between" style="flex-wrap:wrap;gap:10px">
        <div class="row" style="gap:11px">
          <div class="lab-icon-box" style="width:46px;height:46px;border-radius:14px">${icon('radio', 22)}</div>
          <div>
            <div class="row" style="gap:7px">
              <span style="font-size:18px;font-weight:700">P2P 联机房间 · EasyTier</span>
              <span class="${st.running ? 'badge-accent' : (st.installed ? 'badge-info' : 'badge-neutral')}">${st.running ? (st.mode === 'host' ? '房主在线' : '已连接好友') : (st.installed ? '核心就绪' : '未安装核心')}</span>
            </div>
            <div style="font-size:12px;color:var(--t3);margin-top:2px">零公网 IP · 免管理员权限 (--no-tun 端口转发) · 自动打洞直连 + 国内公益中继兜底${st.core_version ? ` · ${esc(st.core_version)}` : ''}</div>
          </div>
        </div>
        <div class="row" style="gap:7px">
          ${!st.installed ? `<button class="btn-primary" style="padding:8px 16px;font-size:12.5px" data-act="p2p-download-core" ${S.p2pDownloading ? 'disabled' : ''}>${icon('download', 14)} ${S.p2pDownloading ? '下载核心中...' : '一键下载 EasyTier 核心 (~8 MB)'}</button>` : ''}
          ${st.running ? `<button class="btn-ghost btn-sm" data-act="p2p-refresh-peers">${icon('refresh', 12)} 刷新节点</button><button class="btn-danger btn-sm" data-act="p2p-stop">关闭联机隧道</button>` : ''}
        </div>
      </div>

      ${S.p2pDownloading && S.p2pDlProgress ? `<div class="inset-card col" style="padding:10px 13px;gap:6px">
        <div class="row-between" style="font-size:11.5px;color:var(--t2);gap:8px">
          <span id="p2p-dl-stage" class="truncate">${esc(S.p2pDlProgress.stage || '正在下载 EasyTier...')}</span>
          <div class="row" style="gap:7px;flex-shrink:0">
            <span id="p2p-dl-pct" class="mono" style="color:var(--accent);font-weight:700">${S.p2pDlProgress.percent || 0}%</span>
            <button class="btn-ghost btn-sm" style="min-height:22px;padding:0 9px;font-size:11px;border-radius:999px" data-act="nav" data-page="downloads">查看下载进度 →</button>
            ${S.p2pDlId ? `<button class="btn-danger btn-sm" style="min-height:22px;padding:0 9px;font-size:11px;border-radius:999px" data-act="cancel-dl" data-val="${S.p2pDlId}">取消</button>` : ''}
          </div>
        </div>
        <div class="update-prog-track"><div id="p2p-dl-fill" class="update-prog-fill" style="width:${S.p2pDlProgress.percent || 0}%"></div></div>
      </div>` : ''}

      ${st.running ? `
        <!-- Active Tunnel Panel -->
        <div class="col" style="gap:10px">
          ${st.mode === 'host' ? `
            <div style="font-size:12.5px;font-weight:700;color:var(--t2)">房间邀请码（发给朋友粘贴加入即可）：</div>
            <div class="p2p-invite-box">
              <div class="p2p-code">${esc(st.invite_code)}</div>
              <button class="btn-primary btn-sm" style="min-height:32px;padding:0 14px;border-radius:999px" data-act="copy-text" data-text="${esc(st.invite_code)}" data-label="已复制 P2P 邀请码，快发给好友吧！">${icon('copy', 12)} 复制邀请码</button>
            </div>
            <div style="font-size:11.5px;color:var(--t3)">当前正在共享本机端口 <b class="mono">${st.host_port}</b>，请确保游戏内已点击「对局域网开放」且端口一致。</div>
          ` : `
            <div class="p2p-invite-box">
              <div class="flex-1">
                <div style="font-size:12px;color:var(--t3)">本地映射进服地址${st.lan_broadcasting ? '（已自动广播到游戏「多人游戏 -> 局域网世界」）' : ''}</div>
                <div class="p2p-code" style="font-size:15px;margin-top:2px">${esc(st.local_connect_addr)}</div>
              </div>
              <button class="btn-ghost btn-sm" data-act="copy-text" data-text="${esc(st.local_connect_addr)}" data-label="已复制本地联机地址">${icon('copy', 12)} 复制地址</button>
              <button class="btn-primary btn-sm" style="min-height:34px;padding:0 16px;border-radius:999px" data-act="p2p-launch-join">${icon('play', 12)} 启动并直连进房</button>
            </div>
          `}

          <div class="col" style="gap:6px">
            <div class="row-between">
              <b style="font-size:13px">实时节点与链路质量 (${(st.peers || []).length})</b>
              <span style="font-size:11px;color:var(--t3)">中继节点：${esc(st.relay_url)}</span>
            </div>
            ${(st.peers || []).length ? st.peers.map((pr) => {
              const pCls = pr.cost === 'P2P 直连' || pr.cost === '本机' ? 'good' : 'mid';
              return `<div class="p2p-peer-row">
                <div class="row" style="gap:8px">
                  <span style="font-weight:700;font-size:13px">${esc(pr.hostname)}</span>
                  <span class="badge-neutral mono">${esc(pr.ipv4 || 'no-tun')}</span>
                  <span class="ping-pill ${pCls}">${esc(pr.cost)}</span>
                </div>
                <div class="row" style="gap:8px;font-size:11.5px;color:var(--t3)">
                  <span class="mono">${esc(pr.tunnel_proto)}</span>
                  <b class="mono" style="color:var(--t1)">${pr.latency_ms > 0 ? `${pr.latency_ms.toFixed(1)} ms` : '-'}</b>
                </div>
              </div>`;
            }).join('') : `<div class="inset-card" style="padding:12px 14px;font-size:12px;color:var(--t3)">隧道已启动，正在握手连接中继与好友节点… 约 2 秒后点「刷新节点」查看 P2P 延迟。</div>`}
          </div>
        </div>
      ` : `
        <!-- Create / Join Mode Switcher -->
        <div class="seg-control" data-seg="p2p-tab" style="width:fit-content">
          <div class="seg-thumb"></div>
          <button class="seg-btn ${tab === 'host' ? 'active' : ''}" data-act="set-p2p-tab" data-val="host">我是房主（开房间）</button>
          <button class="seg-btn ${tab === 'guest' ? 'active' : ''}" data-act="set-p2p-tab" data-val="guest">加入好友房间</button>
        </div>

        ${tab === 'host' ? `
          <div class="col" style="gap:11px">
            <div class="inset-card col" style="padding:12px 14px;gap:8px">
              <div class="row-between" style="flex-wrap:wrap;gap:6px">
                <span style="font-size:12.5px;font-weight:700">第 1 步：游戏内点击「对局域网开放」，然后自动抓取端口</span>
                <button class="btn-ghost btn-sm" data-act="p2p-scan-lan" ${S.p2pScanningLan ? 'disabled' : ''}>${icon('search', 12)} ${S.p2pScanningLan ? '嗅探局域网广播中...' : '自动扫描局域网世界'}</button>
              </div>
              ${lanList.length ? `<div class="row" style="flex-wrap:wrap;gap:6px">
                ${lanList.map((w) => `<button class="btn-ghost btn-sm active" data-act="p2p-pick-lan-port" data-val="${w.port}">${icon('globe', 12)} ${esc(w.motd)} · 端口 ${w.port}</button>`).join('')}
              </div>` : `<div style="font-size:11.5px;color:var(--t3)">提示：也可直接填写你的本地开服端口（如 25565 或游戏聊天栏提示的 5 位局域网端口）。</div>`}
            </div>

            <div class="row" style="gap:10px;flex-wrap:wrap">
              <div style="width:130px">
                <div style="font-size:12px;font-weight:600;color:var(--t2);margin-bottom:5px">本地游戏端口</div>
                <input class="glass-input mono" style="width:100%" value="${esc(S.p2pHostPort || '25565')}" data-bind="p2pHostPort" placeholder="25565" />
              </div>
              <div class="flex-1" style="min-width:200px">
                <div style="font-size:12px;font-weight:600;color:var(--t2);margin-bottom:5px">主公网中继节点（打洞协调 + 兜底）</div>
                <input class="glass-input mono" style="width:100%" value="${esc(S.p2pRelayUrl || 'tcp://public.easytier.top:11010')}" data-bind="p2pRelayUrl" placeholder="tcp://public.easytier.top:11010" />
              </div>
              <div class="flex-1" style="min-width:190px">
                <div style="font-size:12px;font-weight:600;color:var(--t2);margin-bottom:5px">备用中继节点（双节点容灾，可选）</div>
                <input class="glass-input mono" style="width:100%" value="${esc(S.p2pBackupRelay || '')}" data-bind="p2pBackupRelay" placeholder="如 wss://public.easytier.top:11012" />
              </div>
            </div>

            <!-- Auto-Benchmark Public Relays -->
            <div class="inset-card col" style="padding:11px 14px;gap:8px">
              <div class="row-between" style="flex-wrap:wrap;gap:6px">
                <div class="row" style="gap:6px"><span style="color:var(--accent);display:flex">${icon('activity', 14)}</span><b style="font-size:12.5px">公益中继自动并发测速优选</b></div>
                <button class="btn-ghost btn-sm active" data-act="p2p-bench-relays" ${S.p2pBenching ? 'disabled' : ''}>${icon('refresh', 12)} ${S.p2pBenching ? '并发测速中...' : '一键测速并选最快节点'}</button>
              </div>
              ${(S.p2pRelayProbes || []).length ? `<div class="relay-bench-grid">
                ${S.p2pRelayProbes.map((rp) => {
                  const isSel = (S.p2pRelayUrl || '').toLowerCase() === rp.url.toLowerCase();
                  const pCls = !rp.online ? 'bad' : (rp.latency_ms <= 80 ? 'good' : 'mid');
                  return `<button class="relay-bench-item ${isSel ? 'active' : ''}" data-act="p2p-set-relay" data-val="${esc(rp.url)}" title="${esc(rp.url)}">
                    <div class="flex-1 truncate">
                      <div class="truncate" style="font-size:12px;font-weight:700;color:var(--t1)">${esc(rp.label)}</div>
                      <div class="truncate mono" style="font-size:10px;color:var(--t3)">${esc(rp.region)} · ${esc(rp.url.replace(/^[a-z]+:\/\//, ''))}</div>
                    </div>
                    <span class="ping-pill ${pCls}">${rp.online ? `${rp.latency_ms} ms` : '超时'}</span>
                  </button>`;
                }).join('')}
              </div>` : `<div style="font-size:11.5px;color:var(--t3)">点击右侧按钮，自动拉取 EasyTier 社区公益节点并并发测试 TCP/WSS 延迟，优先避开晚高峰拥堵节点。</div>`}
            </div>

            <div class="row" style="gap:8px;flex-wrap:wrap">
              <button class="btn-primary" style="padding:8px 20px" data-act="p2p-start-host" ${!st.installed ? 'disabled' : ''}>${icon('radio', 14)} 创建联机房间并生成邀请码</button>
              <button class="btn-ghost btn-sm" data-act="p2p-set-relay" data-val="tcp://public.easytier.top:11010">官方 TCP</button>
              <button class="btn-ghost btn-sm" data-act="p2p-set-relay" data-val="wss://public.easytier.top:11012">WSS 防封端口</button>
              <button class="btn-ghost btn-sm" data-act="p2p-set-relay" data-val="tcp://public.easytier.cn:11010">国内中继</button>
            </div>
          </div>
        ` : `
          <div class="col" style="gap:11px">
            <div>
              <div style="font-size:12px;font-weight:600;color:var(--t2);margin-bottom:5px">粘贴好友发来的 Tsuru P2P 邀请码</div>
              <input class="glass-input mono" style="width:100%" value="${esc(S.p2pInviteInput || '')}" data-bind="p2pInviteInput" placeholder="TSURU-eyJuIjoi..." />
            </div>
            ${S.p2pInvitePreview ? `<div class="inset-card row-between" style="padding:8px 12px;font-size:11.5px;border-color:${S.p2pInvitePreview.valid ? 'color-mix(in srgb,var(--success) 40%,transparent)' : 'color-mix(in srgb,var(--danger) 40%,transparent)'}">
              ${S.p2pInvitePreview.valid
                ? `<span style="color:var(--success);font-weight:700">✓ 邀请码有效</span><span class="mono" style="color:var(--t2)">房主端口 ${S.p2pInvitePreview.host_port} · 中继 ${esc(S.p2pInvitePreview.relay_url)}</span>`
                : `<span style="color:var(--danger);font-weight:600">✗ ${esc(S.p2pInvitePreview.error || '邀请码格式无效')}</span>`}
            </div>` : ''}
            <div class="row" style="gap:10px;align-items:flex-end;flex-wrap:wrap">
              <div style="width:160px">
                <div style="font-size:12px;font-weight:600;color:var(--t2);margin-bottom:5px">本地映射端口（防冲突自动顺延）</div>
                <input class="glass-input mono" style="width:100%" value="${esc(S.p2pGuestPort || '25565')}" data-bind="p2pGuestPort" placeholder="25565" />
              </div>
              <button class="btn-primary" style="padding:8px 20px" data-act="p2p-start-guest" ${!st.installed ? 'disabled' : ''}>${icon('play', 14)} 连接好友房间</button>
            </div>
            <div style="font-size:11.5px;color:var(--t3)">连接后无需任何虚拟网卡权限：游戏多人界面会自动出现「局域网世界」，也可直接用 <code>127.0.0.1:端口</code> 直连！</div>
          </div>
        `}
      `}
    </div>

    ${(st.logs || []).length ? `<div class="glass-card col" style="padding:14px 16px;gap:8px">
      <div class="row-between"><b style="font-size:13px">联机核心日志</b><span class="badge-neutral">${st.logs.length} 行</span></div>
      <div class="log-console" style="min-height:110px;max-height:180px">
        <div class="mono" style="padding:10px 13px;overflow-y:auto;font-size:11.5px;line-height:1.55;user-select:text">
          ${st.logs.slice(-30).map((l) => `<div class="log-line">${esc(l)}</div>`).join('')}
        </div>
      </div>
    </div>` : ''}
  </div>`;
}

function renderInstanceDiffTool(S) {
  const valid = (S.instances || []).filter((i) => !i.is_broken);
  const leftId = S.diffLeftId || valid[0]?.id || '';
  const rightId = S.diffRightId || valid[1]?.id || valid[0]?.id || '';
  const rep = S.diffReport;
  const opts = valid.map((i) => ({ val: i.id, label: `${i.id} (${i.loader} · ${i.mod_count} Mod)` }));

  return `<div class="glass-card col" style="padding:20px;gap:14px">
    <div class="row-between" style="flex-wrap:wrap;gap:8px">
      <div>
        <div style="font-size:18px;font-weight:700">实例 Mod 对比与同步器</div>
        <div style="font-size:12px;color:var(--t3);margin-top:2px">并排比对两个本地实例的 Mod 列表与版本号，一键同步缺失模组</div>
      </div>
      <button class="btn-primary" style="padding:8px 18px;font-size:12.5px" data-act="run-inst-diff" ${valid.length < 2 ? 'disabled' : ''}>${icon('gitBranch', 14)} 开始对比</button>
    </div>

    ${valid.length >= 2 ? `<div class="row" style="gap:10px;flex-wrap:wrap">
      <div class="flex-1" style="min-width:200px">
        <div style="font-size:11.5px;font-weight:600;color:var(--t3);margin-bottom:4px">基准实例 A</div>
        ${renderGlassDropdown({ id: 'diff-left-dd', bindKey: 'diffLeftId', value: leftId, variant: 'tall', width: '100%', options: opts })}
      </div>
      <div class="flex-1" style="min-width:200px">
        <div style="font-size:11.5px;font-weight:600;color:var(--t3);margin-bottom:4px">对比实例 B</div>
        ${renderGlassDropdown({ id: 'diff-right-dd', bindKey: 'diffRightId', value: rightId, variant: 'tall', width: '100%', options: opts })}
      </div>
    </div>` : `<div class="inset-card" style="padding:22px;text-align:center;color:var(--t3)">本地至少需要 2 个有效游戏实例才能进行 Mod 对比。</div>`}

    ${rep ? `
      <div class="bisect-stats">
        <div class="bisect-stat"><div class="lbl">共同 Mod</div><div class="val">${rep.common_count}</div></div>
        <div class="bisect-stat"><div class="lbl">仅 A 独有</div><div class="val" style="color:var(--accent)">${rep.only_left.length}</div></div>
        <div class="bisect-stat"><div class="lbl">仅 B 独有 / 版本差异</div><div class="val">${rep.only_right.length} / ${rep.version_diffs.length}</div></div>
      </div>
      <div class="diff-grid">
        <div class="inset-card col" style="padding:12px;gap:7px">
          <b style="font-size:13px">仅 ${esc(rep.left_id)} 独有 (${rep.only_left.length})</b>
          ${rep.only_left.length ? rep.only_left.map((m) => `<div class="row-between" style="padding:6px 8px;border-radius:9px;background:var(--glass-card);border:1px solid var(--glass-border)">
            <div class="flex-1 truncate"><div class="truncate" style="font-size:12px;font-weight:600">${esc(m.display_name)}</div><div class="truncate mono" style="font-size:10px;color:var(--t3)">${esc(m.version || m.file_name)}</div></div>
            <button class="btn-ghost btn-sm" data-act="diff-copy-mod" data-path="${esc(m.path)}" data-val="${esc(rep.right_id)}">复制到 B →</button>
          </div>`).join('') : '<div style="font-size:12px;color:var(--t3)">无独有模组</div>'}
        </div>
        <div class="inset-card col" style="padding:12px;gap:7px">
          <b style="font-size:13px">仅 ${esc(rep.right_id)} 独有 (${rep.only_right.length})</b>
          ${rep.only_right.length ? rep.only_right.map((m) => `<div class="row-between" style="padding:6px 8px;border-radius:9px;background:var(--glass-card);border:1px solid var(--glass-border)">
            <div class="flex-1 truncate"><div class="truncate" style="font-size:12px;font-weight:600">${esc(m.display_name)}</div><div class="truncate mono" style="font-size:10px;color:var(--t3)">${esc(m.version || m.file_name)}</div></div>
            <button class="btn-ghost btn-sm" data-act="diff-copy-mod" data-path="${esc(m.path)}" data-val="${esc(rep.left_id)}">← 复制到 A</button>
          </div>`).join('') : '<div style="font-size:12px;color:var(--t3)">无独有模组</div>'}
        </div>
      </div>
      ${rep.version_diffs.length ? `<div class="inset-card col" style="padding:12px;gap:6px">
        <b style="font-size:13px">同名但版本不同 (${rep.version_diffs.length})</b>
        ${rep.version_diffs.map((vd) => `<div class="row-between" style="font-size:12px;padding:5px 8px;border-radius:8px;background:var(--glass-card)">
          <b>${esc(vd.display_name)}</b>
          <span class="mono" style="color:var(--t3)">A: ${esc(vd.left_version || '-')} vs B: ${esc(vd.right_version || '-')}</span>
        </div>`).join('')}
      </div>` : ''}
    ` : ''}
  </div>`;
}

export function renderCoordsReadoutHtml(S) {
  const x = parseInt(S.coordsX, 10) || 0;
  const z = parseInt(S.coordsZ, 10) || 0;
  const toNether = (S.coordsDir || 'ow2n') === 'ow2n';
  const tx = toNether ? Math.floor(x / 8) : x * 8;
  const tz = toNether ? Math.floor(z / 8) : z * 8;
  const cx = Math.floor(x / 16);
  const cz = Math.floor(z / 16);
  const lx = ((x % 16) + 16) % 16;
  const lz = ((z % 16) + 16) % 16;
  const rx = Math.floor(cx / 32);
  const rz = Math.floor(cz / 32);
  const tpCmd = `/tp @s ${tx} ~ ${tz}`;
  return `<div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(175px,1fr));gap:9px">
    <div class="inset-card col" style="padding:11px 13px;gap:3px">
      <span style="font-size:11px;color:var(--t3)">${toNether ? '对应下界传送门坐标 (÷8)' : '对应主世界传送门坐标 (×8)'}</span>
      <b class="mono" style="font-size:17px;color:var(--accent)">X ${tx}, Z ${tz}</b>
    </div>
    <div class="inset-card col" style="padding:11px 13px;gap:3px">
      <span style="font-size:11px;color:var(--t3)">所在区块 Chunk / 区块内相对坐标</span>
      <b class="mono" style="font-size:15px">(${cx}, ${cz}) · [${lx}, ${lz}]</b>
    </div>
    <div class="inset-card col" style="padding:11px 13px;gap:3px">
      <span style="font-size:11px;color:var(--t3)">存档区域文件 (region/)</span>
      <b class="mono" style="font-size:15px">r.${rx}.${rz}.mca</b>
    </div>
  </div>
  <div class="row" style="gap:8px;flex-wrap:wrap">
    <button class="btn-ghost btn-sm" data-act="copy-text" data-text="${esc(tpCmd)}" data-label="已复制传送指令">${icon('copy', 12)} 复制 ${esc(tpCmd)}</button>
    <button class="btn-ghost btn-sm" data-act="copy-text" data-text="r.${rx}.${rz}.mca" data-label="已复制区域文件名">${icon('copy', 12)} 复制 r.${rx}.${rz}.mca</button>
  </div>`;
}

export function renderCircleBlueprintHtml(S) {
  const r = Math.max(3, Math.min(36, Number(S.circleRadius) || 12));
  const filled = !!S.circleFilled;
  const dim = r * 2 + 1;
  const cells = [];
  const rowCounts = [];
  let totalBlocks = 0;

  for (let dy = -r; dy <= r; dy++) {
    let rowC = 0;
    for (let dx = -r; dx <= r; dx++) {
      const dist = Math.hypot(dx, dy);
      const onEdge = dist <= r + 0.35 && (filled || dist >= r - 0.65);
      if (onEdge) {
        totalBlocks++;
        rowC++;
        const isCenter = dx === 0 && dy === 0;
        const isAxis = dx === 0 || dy === 0;
        cells.push(`<rect x="${dx + r}" y="${dy + r}" width="0.9" height="0.9" rx="0.16" fill="${isCenter ? 'var(--warning)' : isAxis ? 'var(--accent)' : 'color-mix(in srgb,var(--accent) 78%,var(--t1))'}" />`);
      }
    }
    rowCounts.push(rowC);
  }
  const stacks = Math.floor(totalBlocks / 64);
  const rem = totalBlocks % 64;
  // Compute quarter-arc edge pattern for hollow circles (helpful while placing blocks!)
  const halfRows = [];
  if (!filled) {
    for (let dy = -r; dy <= 0; dy++) {
      let c = 0;
      for (let dx = -r; dx <= r; dx++) {
        const d = Math.hypot(dx, dy);
        if (d <= r + 0.35 && d >= r - 0.65) c++;
      }
      if (dy === -r) halfRows.push(c);
    }
  }

  return `<div class="row" style="gap:16px;flex-wrap:wrap;align-items:flex-start">
    <div class="inset-card" style="padding:12px;width:290px;height:290px;display:flex;align-items:center;justify-content:center;flex-shrink:0">
      <svg viewBox="-0.5 -0.5 ${dim + 1} ${dim + 1}" width="262" height="262" style="display:block">
        <line x1="${r + 0.45}" y1="0" x2="${r + 0.45}" y2="${dim}" stroke="var(--glass-border)" stroke-width="0.18" />
        <line x1="0" y1="${r + 0.45}" x2="${dim}" y2="${r + 0.45}" stroke="var(--glass-border)" stroke-width="0.18" />
        ${cells.join('')}
        <circle cx="${r + 0.45}" cy="${r + 0.45}" r="0.32" fill="var(--warning)" />
      </svg>
    </div>
    <div class="flex-1 col" style="gap:10px;min-width:210px">
      <div class="inset-card col" style="padding:12px 14px;gap:5px">
        <span style="font-size:11.5px;color:var(--t3)">建筑材料统计（直径 ${dim} × ${dim}）</span>
        <div style="font-size:21px;font-weight:800;color:var(--accent)">${totalBlocks} 个方块</div>
        <div class="mono" style="font-size:12px;color:var(--t2)">${stacks > 0 ? `${stacks} 组 (×64) + ${rem} 个` : `${rem} 个方块`}</div>
      </div>
      <div class="inset-card col" style="padding:12px 14px;gap:4px;font-size:12px;color:var(--t2);line-height:1.6">
        <b>建造技巧</b>
        <div>• 中心橙点为圆心 <code>(0, 0)</code>，高亮十字轴线方便对齐四象限对称施工。</div>
        <div>• 顶部直线边长：<b>${halfRows[0] || dim} 格</b>，对称复制 4 边即可快速搭完塔楼或穹顶底座。</div>
      </div>
    </div>
  </div>`;
}

function renderCoordsAndCircleTool(S) {
  const dir = S.coordsDir || 'ow2n';
  const r = Math.max(3, Math.min(36, Number(S.circleRadius) || 12));
  return `<div class="col" style="gap:14px">
    <div class="glass-card col" style="padding:20px;gap:13px">
      <div class="row-between" style="flex-wrap:wrap;gap:8px">
        <div>
          <div style="font-size:18px;font-weight:700">主世界 ↔ 下界 1:8 坐标与区块换算</div>
          <div style="font-size:12px;color:var(--t3);margin-top:2px">精准计算下界交通传送门坐标、Chunk 区块与 .mca 存档区域文件</div>
        </div>
        <div class="seg-control" data-seg="coords-dir">
          <div class="seg-thumb"></div>
          <button class="seg-btn ${dir === 'ow2n' ? 'active' : ''}" data-act="coords-dir" data-val="ow2n">主世界 → 下界</button>
          <button class="seg-btn ${dir === 'n2ow' ? 'active' : ''}" data-act="coords-dir" data-val="n2ow">下界 → 主世界</button>
        </div>
      </div>
      <div class="row" style="gap:10px;flex-wrap:wrap">
        <div class="flex-1" style="min-width:140px"><div style="font-size:11.5px;color:var(--t3);margin-bottom:4px">坐标 X</div><input class="glass-input mono" type="number" style="width:100%" value="${esc(S.coordsX ?? '0')}" data-bind="coordsX" /></div>
        <div class="flex-1" style="min-width:140px"><div style="font-size:11.5px;color:var(--t3);margin-bottom:4px">坐标 Z</div><input class="glass-input mono" type="number" style="width:100%" value="${esc(S.coordsZ ?? '0')}" data-bind="coordsZ" /></div>
      </div>
      <div id="lab-coords-slot" class="col" style="gap:10px">${renderCoordsReadoutHtml(S)}</div>
    </div>

    <div class="glass-card col" style="padding:20px;gap:13px">
      <div class="row-between" style="flex-wrap:wrap;gap:8px">
        <div>
          <div style="font-size:18px;font-weight:700">像素圆环建筑蓝图生成器</div>
          <div style="font-size:12px;color:var(--t3);margin-top:2px">拖动半径实时生成对称像素圆环网格与方块组数统计</div>
        </div>
        <div class="seg-control" data-seg="circle-fill">
          <div class="seg-thumb"></div>
          <button class="seg-btn ${!S.circleFilled ? 'active' : ''}" data-act="circle-filled" data-val="0">空心圆环</button>
          <button class="seg-btn ${S.circleFilled ? 'active' : ''}" data-act="circle-filled" data-val="1">实心圆盘</button>
        </div>
      </div>
      <div class="row" style="gap:12px">
        <span style="font-size:12.5px;font-weight:600;white-space:nowrap">半径 R</span>
        <input type="range" class="glass-slider flex-1" min="3" max="36" step="1" value="${r}" style="--pct:${sliderPct(r, 3, 36)}" data-slider="circleRadius" />
        <b class="mono" id="lab-circle-r-val" style="min-width:64px;text-align:right">${r} 格</b>
      </div>
      <div id="lab-circle-slot">${renderCircleBlueprintHtml(S)}</div>
    </div>
  </div>`;
}

function renderNbtExplorer(S) {
  const res = S.nbtResult;
  const view = S.nbtViewMode || 'tree';
  const worlds = (S.worlds || []).slice(0, 4);
  return `<div class="glass-card col" style="padding:20px;gap:14px">
    <div class="row-between" style="flex-wrap:wrap;gap:8px">
      <div>
        <div style="font-size:18px;font-weight:700">Minecraft NBT 结构浏览器</div>
        <div style="font-size:12px;color:var(--t3);margin-top:2px">自动识别 GZip / ZLib / 未压缩 Raw NBT，纯本地离线解析</div>
      </div>
      <div class="row" style="flex-wrap:wrap">
        <button class="btn-primary" style="padding:7px 15px;font-size:12.5px" data-act="pick-nbt-file">${icon('folder', 14)} 选择 .dat / .nbt 文件</button>
        <button class="btn-ghost" data-act="load-nbt-servers">读取 servers.dat</button>
        ${res ? `<button class="btn-ghost" data-act="copy-text" data-text="${esc(res.json_preview || '')}" data-label="已复制 NBT JSON 预览">${icon('copy', 13)} 复制 JSON</button>` : ''}
      </div>
    </div>

    ${worlds.length ? `<div class="row" style="flex-wrap:wrap;gap:6px">
      <span style="font-size:11.5px;color:var(--t3)">快捷加载本机存档 level.dat：</span>
      ${worlds.map((w) => `<button class="btn-ghost btn-sm" data-act="inspect-world-nbt" data-path="${esc(w.path)}">${icon('globe', 12)} ${esc(w.folder_name)}</button>`).join('')}
    </div>` : ''}

    ${res ? `
      <div class="row-between" style="flex-wrap:wrap;gap:8px">
        <div class="row" style="gap:7px;flex-wrap:wrap">
          <span class="badge-accent">${esc(res.file_name)}</span>
          <span class="badge-info">${esc(res.compression)}</span>
          <span class="badge-neutral">${(res.raw_bytes / 1024).toFixed(1)} KB</span>
          <span class="badge-neutral">${res.total_nodes} 节点</span>
        </div>
        <div class="row" style="gap:8px">
          ${view === 'tree' ? `<div class="search-box sm pill" style="width:200px"><span style="color:var(--t3);display:flex">${icon('search', 13)}</span><input placeholder="筛选字段名或数值..." value="${esc(S.nbtFilter || '')}" data-bind="nbtFilter" /></div>` : ''}
          <div class="seg-control" data-seg="nbt-view">
            <div class="seg-thumb"></div>
            <button class="seg-btn ${view === 'tree' ? 'active' : ''}" data-act="set-nbt-view" data-val="tree">树形视图</button>
            <button class="seg-btn ${view === 'json' ? 'active' : ''}" data-act="set-nbt-view" data-val="json">JSON 视图</button>
          </div>
        </div>
      </div>
      ${view === 'tree'
        ? `<div class="nbt-tree" id="nbt-tree-slot">${renderNbtTreeNode(res.root, S.nbtFilter || '', 0) || '<div style="padding:16px;text-align:center;color:var(--t3)">没有匹配该关键词的 NBT 节点</div>'}</div>`
        : `<pre class="nbt-tree" style="white-space:pre-wrap;user-select:text">${esc(res.json_preview || '')}</pre>`}
    ` : `<div class="inset-card col" style="padding:36px 24px;align-items:center;text-align:center;gap:8px">
      <div style="color:var(--accent)">${icon('database', 30)}</div>
      <div style="font-size:14.5px;font-weight:700">选择一个 NBT 文件开始检查</div>
      <div style="font-size:12px;color:var(--t3)">支持世界 <code>level.dat</code>、玩家 <code>playerdata/*.dat</code>、服务器列表 <code>servers.dat</code>、结构方块 <code>.nbt</code> 与数据包结构文件。</div>
    </div>`}
  </div>`;
}

function renderNcreQuiz(S) {
  const bank = S.quizBank;
  const prog = S.quizProgress || { attempted: 0, correct: 0, wrong_ids: [], mastered_code_ids: [], category_attempted: {}, category_correct: {} };
  if (!bank) return `<div class="glass-card" style="padding:28px;text-align:center;color:var(--t2)">正在载入 620 道 NCRE Python 题库...</div>`;

  const mode = S.quizMode || 'home';
  const attempted = Number(prog.attempted ?? prog.answered_count ?? 0);
  const correct = Number(prog.correct ?? prog.correct_count ?? 0);
  const acc = attempted ? ((correct / attempted) * 100).toFixed(1) : '0.0';
  const nav = `<div class="col" style="gap:10px;margin-bottom:4px">
    <div class="row-between" style="flex-wrap:wrap;gap:8px">
      <div style="font-size:19px;font-weight:700">NCRE 二级 Python 刷题（共 ${bank.choices.length + bank.codes.length} 题）</div>
      <span class="${S.pythonExe ? 'badge-accent' : 'badge-neutral'}">${S.pythonExe ? `本机 Python 就绪` : '未检测到本机 Python'}</span>
    </div>
    <div class="vs-sub-scroll">
      <div class="seg-control" data-seg="quiz-mode" style="width:fit-content">
        <div class="seg-thumb"></div>
        ${[['home', '首页概览'], ['choice', '选择题'], ['code', '操作题'], ['exam', '模拟考试'], ['wrong', `错题本 (${(prog.wrong_ids || []).length})`], ['stats', '统计分析']].map(([k, l]) =>
          `<button class="seg-btn ${mode === k ? 'active' : ''}" data-act="quiz-mode" data-val="${k}">${l}</button>`).join('')}
      </div>
    </div>
  </div>`;

  let inner = '';
  if (mode === 'home') {
    inner = `<div class="col" style="gap:14px">
      <div class="kpi-grid" style="grid-template-columns:repeat(auto-fit,minmax(145px,1fr))">
        <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">选择题库</div><div class="kpi-val">${bank.choices.length}</div></div>
        <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">编程操作题</div><div class="kpi-val">${bank.codes.length}</div></div>
        <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">累计正确率</div><div class="kpi-val" style="color:var(--accent)">${acc}%</div></div>
        <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">待消灭错题</div><div class="kpi-val" style="color:var(--danger)">${(prog.wrong_ids || []).length}</div></div>
      </div>
      <div class="row" style="flex-wrap:wrap;gap:10px">
        <button class="btn-primary" data-act="exam-start">${icon('sparkles', 14)} 120 分钟 100 分全真模拟考</button>
        <button class="btn-ghost" data-act="quiz-mode" data-val="choice">刷选择题 (${bank.choices.length})</button>
        <button class="btn-ghost" data-act="quiz-mode" data-val="code">编程操作题 (${bank.codes.length})</button>
      </div>
    </div>`;
  } else if (mode === 'choice') {
    const filtered = S.filteredQuizChoices();
    const q = S.currentChoiceQuestion(filtered);
    const cats = bank.choice_categories || ['全部'];
    inner = `<div class="col" style="gap:12px">
      <div class="row" style="flex-wrap:wrap;gap:6px">
        <button class="btn-ghost btn-sm ${S.quizShuffle ? 'active' : ''}" data-act="quiz-toggle-shuffle">乱序：${S.quizShuffle ? '开' : '关'}</button>
        <button class="btn-ghost btn-sm ${S.quizWrongOnly ? 'active' : ''}" data-act="quiz-toggle-wrong">只看错题：${S.quizWrongOnly ? '开' : '关'}</button>
        <button class="btn-ghost btn-sm ${S.quizRealOnly ? 'active' : ''}" data-act="quiz-toggle-real">仅真题：${S.quizRealOnly ? '开' : '关'}</button>
      </div>
      <div style="display:flex;flex-wrap:wrap;gap:5px">
        ${cats.map((c) => `<button class="btn-ghost btn-sm ${(S.quizChoiceCat === c || (!S.quizChoiceCat && c.startsWith('全部'))) ? 'active' : ''}" style="border-radius:9px" data-act="quiz-cat" data-val="${esc(c)}">${esc(c)}</button>`).join('')}
      </div>
      ${q ? `<div class="inset-card col" style="padding:18px;gap:12px">
        <div class="row" style="gap:6px;flex-wrap:wrap">
          <span class="badge-accent">第 ${(S.quizIndex % filtered.length) + 1} / ${filtered.length} 题</span>
          <span class="badge-neutral">${esc(q.category)}</span>
          <span class="badge-neutral">${esc(q.id)}</span>
        </div>
        <div style="font-size:15px;font-weight:600;line-height:1.65;white-space:pre-wrap;user-select:text">${esc(q.stem)}</div>
        <div class="col" style="gap:7px">
          ${(q.options || []).map((opt, idx) => {
            const letter = ['A', 'B', 'C', 'D'][idx] || '?';
            const answered = !!S.quizSelectedOpt;
            const isAns = (q.answer || '').toUpperCase() === letter;
            const picked = S.quizSelectedOpt === letter;
            const cls = answered ? (isAns ? 'btn-primary' : picked ? 'btn-danger' : 'btn-ghost') : 'btn-ghost';
            return `<button class="${cls} quiz-opt-btn" data-act="quiz-pick-opt" data-val="${letter}"><b>${letter}.</b><span>${esc(opt)}</span></button>`;
          }).join('')}
        </div>
        ${S.quizSelectedOpt ? `<div class="glass-card-sm col" style="padding:12px 14px;gap:4px">
          <div style="font-weight:700;color:${S.quizSelectedOpt === (q.answer || '').toUpperCase() ? 'var(--success)' : 'var(--danger)'}">${S.quizSelectedOpt === (q.answer || '').toUpperCase() ? `回答正确！标准答案：${q.answer}` : `回答错误（选了 ${S.quizSelectedOpt}，正解 ${q.answer}，已加入错题本）`}</div>
          ${q.explanation ? `<div style="font-size:12.5px;color:var(--t2);line-height:1.55">${esc(q.explanation)}</div>` : ''}
        </div>` : ''}
        <div class="row">
          <button class="btn-ghost" data-act="quiz-prev" ${S.quizIndex <= 0 ? 'disabled' : ''}>上一题</button>
          <button class="btn-ghost" data-act="quiz-restart">重来一轮</button>
          <button class="btn-primary" data-act="quiz-next">下一题</button>
        </div>
      </div>` : `<div class="inset-card" style="padding:24px;color:var(--t3)">当前筛选条件下暂无题目</div>`}
    </div>`;
  } else if (mode === 'code') {
    const filtered = S.filteredQuizCodes();
    const q = filtered.length ? filtered[S.quizIndex % filtered.length] : null;
    const mastered = q && (prog.mastered_code_ids || []).includes(q.id);
    const codeCats = bank.code_categories || ['全部', ...Array.from(new Set(bank.codes.map((c) => c.category)))];
    inner = `<div class="col" style="gap:10px">
      <div style="display:flex;flex-wrap:wrap;gap:5px">
        ${codeCats.map((c) => `<button class="btn-ghost btn-sm ${(S.quizCodeCat === c || (!S.quizCodeCat && c.startsWith('全部'))) ? 'active' : ''}" style="border-radius:9px" data-act="quiz-code-cat" data-val="${esc(c)}">${esc(c)}</button>`).join('')}
      </div>
      ${q ? `<div class="inset-card col" style="padding:18px;gap:11px">
        <div class="row-between" style="flex-wrap:wrap;gap:6px">
          <div class="row" style="gap:6px;flex-wrap:wrap">
            <span class="badge-accent">操作题 ${(S.quizIndex % filtered.length) + 1} / ${filtered.length}</span>
            <span class="badge-neutral">${esc(q.category)}</span>
            <span class="badge-neutral">${esc(q.id)}</span>
            ${mastered ? '<span class="badge-accent">已掌握</span>' : ''}
          </div>
          <span class="${S.pythonExe ? 'badge-accent' : 'badge-neutral'}">${S.pythonExe ? `Python 就绪 (${esc(S.pythonExe)})` : '未检测到本机 Python'}</span>
        </div>
        <div style="font-size:14.5px;line-height:1.65;white-space:pre-wrap;user-select:text">${esc(q.stem)}</div>
        <textarea class="glass-input" rows="8" placeholder="输入 Python 代码..." data-bind="quizCodeInput">${esc(S.quizCodeInput)}</textarea>
        <input class="glass-input mono" placeholder="标准输入 stdin（含 input() 时填写）" value="${esc(S.quizStdinInput)}" data-bind="quizStdinInput" />
        <div class="row" style="flex-wrap:wrap">
          <button class="btn-primary" data-act="quiz-run-py" ${S.quizPyRunning ? 'disabled' : ''}>${S.quizPyRunning ? '运行中...' : '运行本机 Python'}</button>
          <button class="btn-ghost" data-act="quiz-toggle-ref">${S.quizShowRef ? '隐藏参考答案' : '看参考答案'}</button>
          <button class="btn-ghost ${mastered ? 'active' : ''}" data-act="quiz-master" data-id="${esc(q.id)}">${mastered ? '已掌握' : '标记已掌握'}</button>
          <div class="flex-1"></div>
          <button class="btn-ghost" data-act="quiz-prev" ${S.quizIndex <= 0 ? 'disabled' : ''}>上一题</button>
          <button class="btn-ghost" data-act="quiz-next">下一题</button>
        </div>
        ${S.quizPyResult ? `<div class="glass-card-sm mono col" style="padding:12px;gap:6px;font-size:12px">
          <div style="font-weight:700;color:${S.quizPyResult.ok && S.quizPyResult.matched_expected !== false ? 'var(--success)' : 'var(--danger)'}">${S.quizPyResult.ok ? `${esc(S.quizPyResult.python_cmd)} 运行成功` : '运行失败'}${S.quizPyResult.matched_expected === true ? ' · 自动判题通过！' : S.quizPyResult.matched_expected === false ? ' · 输出与期望不匹配' : ''}</div>
          ${S.quizPyResult.stdout ? `<pre style="white-space:pre-wrap">STDOUT:\n${esc(S.quizPyResult.stdout)}</pre>` : ''}
          ${S.quizPyResult.stderr ? `<pre style="white-space:pre-wrap;color:var(--danger)">STDERR:\n${esc(S.quizPyResult.stderr)}</pre>` : ''}
        </div>` : ''}
        ${S.quizShowRef ? `<div class="glass-card-sm col" style="padding:12px;gap:6px"><b style="color:var(--accent);font-size:12.5px">参考答案 / 模板</b><pre class="mono" style="font-size:12px;white-space:pre-wrap;user-select:text">${esc(q.reference || q.template || '开放题')}</pre></div>` : ''}
      </div>` : `<div class="inset-card" style="padding:24px;color:var(--t3)">暂无匹配操作题</div>`}
    </div>`;
  } else if (mode === 'exam') {
    const paper = S.examPaper;
    if (!paper) {
      inner = `<div class="inset-card col" style="padding:28px;align-items:center;gap:12px;text-align:center">
        <div style="font-size:18px;font-weight:700">NCRE Python 二级全真模拟考试</div>
        <div style="font-size:13px;color:var(--t2)">公共基础 10×1 + Python 选择 30×1 + 基本操作 3×5 + 简单应用 2×12.5 + 综合应用 1×20 = 100 分 · 限时 120 分钟</div>
        <button class="btn-primary" data-act="exam-start">生成试卷并开考</button>
      </div>`;
    } else {
      const total = paper.choices.length + paper.codes.length;
      const answered = Object.keys(paper.choice_answers || {}).length + Object.keys(paper.code_self_rates || {}).length;
      const mins = String(Math.floor(paper.remaining_secs / 60)).padStart(2, '0');
      const secs = String(paper.remaining_secs % 60).padStart(2, '0');
      const cur = paper.current_idx || 0;
      const isChoice = cur < paper.choices.length;
      let qPanel = '';
      if (isChoice) {
        const q = paper.choices[cur];
        const picked = (paper.choice_answers || {})[cur];
        qPanel = `<div class="col" style="gap:12px">
          <div class="row" style="gap:6px"><span class="badge-accent">选择题 第 ${cur + 1} 题 (1分)</span><span class="badge-neutral">${esc(q.category)}</span></div>
          <div style="font-size:15px;font-weight:600;line-height:1.65;white-space:pre-wrap">${esc(q.stem)}</div>
          <div class="col" style="gap:7px">
            ${(q.options || []).map((o, i) => {
              const l = ['A', 'B', 'C', 'D'][i] || '?';
              const cls = paper.submitted
                ? ((q.answer || '').toUpperCase() === l ? 'btn-primary' : picked === l ? 'btn-danger' : 'btn-ghost')
                : (picked === l ? 'btn-primary' : 'btn-ghost');
              return `<button class="${cls} quiz-opt-btn" data-act="exam-pick" data-idx="${cur}" data-val="${l}"><b>${l}.</b><span>${esc(o)}</span></button>`;
            }).join('')}
          </div>
          ${paper.submitted && q.explanation ? `<div class="glass-card-sm" style="padding:10px 13px;font-size:12.5px;color:var(--t2)">解析：${esc(q.explanation)}</div>` : ''}
        </div>`;
      } else {
        const ci = cur - paper.choices.length;
        const q = paper.codes[ci];
        const w = paper.code_weights[ci] || 5;
        const codeVal = (paper.code_answers || {})[ci] || '';
        const rate = (paper.code_self_rates || {})[ci];
        qPanel = `<div class="col" style="gap:11px">
          <div class="row" style="gap:6px"><span class="badge-accent">编程题 第 ${ci + 1} 题 (${w}分)</span><span class="badge-neutral">${esc(q.category)}</span></div>
          <div style="font-size:14.5px;line-height:1.6;white-space:pre-wrap">${esc(q.stem)}</div>
          <textarea class="glass-input" rows="7" data-exam-code="${ci}">${esc(codeVal)}</textarea>
          <div class="row" style="flex-wrap:wrap"><span style="font-size:12px;color:var(--t3)">自评得分档位：</span>
            ${[[0, '0% 不会'], [50, '50% 会一半'], [100, '100% 完整写出']].map(([r, l]) =>
              `<button class="btn-ghost btn-sm ${rate === r ? 'active' : ''}" data-act="exam-rate" data-idx="${ci}" data-val="${r}">${l}</button>`).join('')}
          </div>
          ${paper.submitted ? `<div class="glass-card-sm col" style="padding:12px;gap:6px"><b style="color:var(--accent);font-size:12.5px">参考答案</b><pre class="mono" style="font-size:12px;white-space:pre-wrap">${esc(q.reference || q.template || '开放题')}</pre></div>` : ''}
        </div>`;
      }
      inner = `<div class="exam-layout">
        <div class="inset-card col" style="padding:14px;gap:10px">
          <div class="mono" style="font-size:20px;font-weight:700;color:var(--accent)">剩余时间 ${mins}:${secs}</div>
          <div style="font-size:12px;color:var(--t3)">已答 ${answered} / ${total} 题</div>
          ${paper.submitted ? `<div class="badge-accent" style="padding:6px 10px;font-size:13px">总分：${(paper.choice_score + paper.code_score).toFixed(1)} / 100</div>` : ''}
          <div class="exam-num-grid">
            ${Array.from({ length: total }, (_, idx) => {
              const done = idx < paper.choices.length ? !!(paper.choice_answers || {})[idx] : (paper.code_self_rates || {})[idx - paper.choices.length] !== undefined;
              return `<button class="exam-num-btn ${idx === cur ? 'current' : done ? 'answered' : ''}" data-act="exam-jump" data-idx="${idx}">${idx + 1}</button>`;
            }).join('')}
          </div>
          ${paper.submitted
            ? `<button class="btn-primary" style="width:100%" data-act="exam-start">再考一套新卷</button>`
            : `<button class="btn-primary" style="width:100%" data-act="exam-submit">交卷并自动评分</button>`}
        </div>
        <div class="inset-card col" style="padding:18px;gap:14px">
          ${qPanel}
          <div class="row" style="margin-top:auto">
            <button class="btn-ghost" data-act="exam-jump" data-idx="${Math.max(0, cur - 1)}" ${cur <= 0 ? 'disabled' : ''}>上一题</button>
            <button class="btn-primary" data-act="exam-jump" data-idx="${Math.min(total - 1, cur + 1)}" ${cur >= total - 1 ? 'disabled' : ''}>下一题</button>
          </div>
        </div>
      </div>`;
    }
  } else if (mode === 'wrong') {
    const ids = prog.wrong_ids || [];
    const items = ids.map((id) => bank.choices.find((q) => q.id === id)).filter(Boolean);
    inner = `<div class="col" style="gap:10px">
      <div class="row-between"><b>错题本（共 ${items.length} 题）</b>${items.length ? `<button class="btn-danger btn-sm" data-act="quiz-clear-wrong">清空错题本</button>` : ''}</div>
      ${items.length ? items.slice(0, 40).map((q) => `
        <div class="inset-card col" style="padding:13px 16px;gap:6px">
          <div class="row-between"><span class="badge-neutral">${esc(q.category)} · ${esc(q.id)}</span><button class="btn-ghost btn-sm" data-act="quiz-rm-wrong" data-id="${esc(q.id)}">移出错题本</button></div>
          <div style="font-size:13.5px;line-height:1.55">${esc(q.stem)}</div>
          <div style="font-size:12px;color:var(--accent);font-weight:700">标准答案：${esc(q.answer)}</div>
        </div>`).join('') : `<div class="inset-card" style="padding:24px;color:var(--t3)">错题本是空的，继续保持！</div>`}
    </div>`;
  } else {
    const catAtt = prog.category_attempted || {};
    const catCor = prog.category_correct || {};
    const entries = Object.keys(catAtt).map((ch) => [ch, [Number(catAtt[ch] || 0), Number(catCor[ch] || 0)]]);
    inner = `<div class="col" style="gap:12px">
      <div class="row-between"><b>分章节正确率统计</b><button class="btn-danger btn-sm" data-act="quiz-reset-all">重置全部进度（自动备份）</button></div>
      <div class="kpi-grid" style="grid-template-columns:repeat(auto-fit,minmax(160px,1fr))">
        <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">总答题数</div><div class="kpi-val">${attempted}</div></div>
        <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">正确率</div><div class="kpi-val" style="color:var(--accent)">${acc}%</div></div>
        <div class="inset-card" style="padding:12px 14px"><div class="kpi-label">已掌握编程题</div><div class="kpi-val">${(prog.mastered_code_ids || []).length} / ${bank.codes.length}</div></div>
      </div>
      ${entries.map(([ch, [a, c]]) => {
        const pct = a ? Math.round((c / a) * 100) : 0;
        return `<div class="inset-card col" style="padding:12px 14px;gap:6px">
          <div class="row-between"><span style="font-weight:600;font-size:13px">${esc(ch)}</span><span class="mono" style="font-size:12px;color:var(--accent)">${c}/${a} (${pct}%)</span></div>
          <div class="splash-track" style="width:100%"><div class="splash-fill" style="width:${pct}%"></div></div>
        </div>`;
      }).join('') || `<div class="inset-card" style="padding:20px;color:var(--t3)">开始做题后自动统计各章节掌握率。</div>`}
    </div>`;
  }

  return `<div class="glass-card col" style="padding:20px;gap:14px">${nav}${inner}</div>`;
}

// ── 11. SETTINGS PAGE (1:1 r6b-light-green-settings.png & r6b-dark-obsidian-settings.png!) ──

export function renderSettings(S) {
  const c = S.cfg;
  const en = c.language === 'en-US';
  const mode = (c.theme_mode || 'dark').toLowerCase();
  const hidden = c.hidden_pages || [];
  const bgOpPct = Math.round((c.background_opacity ?? 0.4) * 100);
  const glassPct = Math.round((c.glass_transparency ?? 0.5) * 100);
  const blurPx = Math.round(c.background_blur || 0);
  const maxThreads = c.max_download_threads || 64;
  const maxRamSlider = Math.max(8192, Math.min(32768, S.totalRamMb || 16384));

  return `<div class="settings-stream">
    <div>
      <div class="page-h1">${en ? 'Settings' : '设置'}</div>
      <div class="page-sub">${en ? 'Configure your launcher appearance, Java, mirrors, and accounts.' : '配置您的游戏启动器偏好设置。'}</div>
    </div>

    <!-- 1. Game Environment -->
    <div>
      <div class="settings-group-label">${en ? 'Game Environment' : '游戏环境'}</div>
      <div class="settings-group-card">
        <div class="settings-row clickable" data-act="pick-game-path">
          <span style="color:var(--accent)">${icon('folder', 17)}</span>
          <span style="font-size:14.5px;font-weight:600">游戏文件夹路径</span>
          <div class="flex-1"></div>
          <span class="truncate" style="max-width:340px;font-size:13px;color:var(--t2)">${esc(maskPath(c.game_path, c.privacy_mode))}</span>
          <span style="color:var(--t3)">${icon('chevronRight', 15)}</span>
        </div>
        <div class="settings-row">
          <span style="color:var(--accent)">${icon('cube', 17)}</span>
          <span style="font-size:14.5px;font-weight:600" class="flex-1">启用版本隔离</span>
          <button class="ios-switch ${c.version_isolation ? 'on' : ''}" data-act="toggle-isolation"></button>
        </div>
      </div>
    </div>

    <!-- 2. Personalization & iOS 26 Liquid Glass -->
    <div>
      <div class="settings-group-label">${en ? 'Personalization' : '个性化'}</div>
      <div class="settings-group-card">
        <div class="settings-row col" style="align-items:stretch;gap:14px">
          <div>
            <div style="font-size:16px;font-weight:700">外观与主题</div>
            <div style="font-size:12px;color:var(--t3);margin-top:2px">选择外观模式与强调色，其余液态玻璃配色会自动生成</div>
          </div>
          <div class="row" style="gap:14px">
            <span style="width:68px;font-size:13px;color:var(--t2)">外观模式</span>
            <div class="seg-control" data-seg="theme-mode">
              <div class="seg-thumb"></div>
              <button class="seg-btn ${mode === 'light' ? 'active' : ''}" data-act="set-theme" data-val="light">浅色</button>
              <button class="seg-btn ${mode === 'dark' ? 'active' : ''}" data-act="set-theme" data-val="dark">深色</button>
              <button class="seg-btn ${mode === 'oled' ? 'active' : ''}" data-act="set-theme" data-val="oled">OLED 纯黑</button>
            </div>
          </div>
          <div class="row" style="gap:14px;align-items:flex-start">
            <span style="width:68px;font-size:13px;color:var(--t2);padding-top:6px">强调色</span>
            <div class="accent-chips-wrap flex-1">
              ${ACCENT_PRESETS.map((ap) => {
                const act = !c.follow_system_accent && (c.accent_color || 'green').toLowerCase() === ap.key;
                return `<button class="accent-chip ${act ? 'active' : ''}" data-act="set-accent" data-val="${ap.key}"><span class="accent-dot" style="background:${ap.hex}"></span>${ap.name}</button>`;
              }).join('')}
            </div>
          </div>
          <div class="row" style="gap:10px;flex-wrap:wrap">
            <span style="width:68px;font-size:13px;color:var(--t2)">自定义</span>
            <input type="color" class="color-swatch-picker" value="${esc(parseHex(c.custom_accent_hex) ? c.custom_accent_hex : '#10B981')}" data-bind="custom_accent_hex" />
            <input class="glass-input mono pill" style="width:118px;padding:6px 12px" placeholder="#RRGGBB" value="${esc(c.custom_accent_hex)}" data-bind="custom_accent_hex" />
            <button class="btn-primary" style="padding:6px 16px;font-size:12.5px" data-act="apply-custom-accent">应用</button>
          </div>
        </div>

        <div class="settings-row row-between">
          <div><div style="font-size:14px;font-weight:600">跟随 Windows 系统强调色</div><div style="font-size:11.5px;color:var(--t3)">自动同步系统主题色彩并派生液态玻璃渐变</div></div>
          <button class="ios-switch ${c.follow_system_accent ? 'on' : ''}" data-act="toggle-sys-accent"></button>
        </div>

        <div class="settings-row row-between">
          <div><div style="font-size:14px;font-weight:600">液态玻璃镜面追光</div><div style="font-size:11.5px;color:var(--t3)">卡片边缘随光标位置实时折射微光，低配机可关闭以节省 GPU</div></div>
          <button class="ios-switch ${c.enable_specular_highlight ? 'on' : ''}" data-act="toggle-specular"></button>
        </div>

        <div class="settings-row clickable" data-act="pick-bg-image">
          <span style="color:var(--accent)">${icon('palette', 17)}</span>
          <span style="font-size:14.5px;font-weight:600">背景图片</span>
          <div class="flex-1"></div>
          <span class="truncate" style="max-width:300px;font-size:12.5px;color:var(--t2)">${c.background_image_path ? esc(maskPath(c.background_image_path, c.privacy_mode)) : '内置默认壁纸'}</span>
          ${c.background_image_path ? `<button class="btn-ghost btn-sm" data-act="clear-bg-image">清除</button>` : ''}
          <span style="color:var(--t3)">${icon('chevronRight', 15)}</span>
        </div>

        <div class="settings-row col" style="align-items:stretch;gap:8px">
          <div class="row-between"><span style="font-size:14px;font-weight:600">背景遮罩可见度</span><span class="mono" style="font-size:13px;color:var(--t2)">${bgOpPct}%</span></div>
          <input type="range" class="glass-slider" min="5" max="92" step="5" value="${bgOpPct}" style="--pct:${sliderPct(bgOpPct, 5, 92)}" data-slider="background_opacity_pct" />
        </div>

        <div class="settings-row col" style="align-items:stretch;gap:8px">
          <div class="row-between"><span style="font-size:14px;font-weight:600">液态玻璃通透度</span><span class="mono" style="font-size:13px;color:var(--t2)">${glassPct}%</span></div>
          <input type="range" class="glass-slider" min="0" max="100" step="2" value="${glassPct}" style="--pct:${sliderPct(glassPct, 0, 100)}" data-slider="glass_transparency_pct" />
        </div>

        <div class="settings-row col" style="align-items:stretch;gap:8px">
          <div class="row-between"><span style="font-size:14px;font-weight:600">背景高斯模糊（GPU 实时）</span><span class="mono" style="font-size:13px;color:var(--t2)">${blurPx} px</span></div>
          <input type="range" class="glass-slider" min="0" max="48" step="2" value="${blurPx}" style="--pct:${sliderPct(blurPx, 0, 48)}" data-slider="background_blur" />
        </div>
      </div>
    </div>

    <!-- 3. Download & Mirrors -->
    <div>
      <div class="settings-group-label">下载与镜像源</div>
      <div class="settings-group-card">
        <div class="settings-row row-between">
          <span style="font-size:14px;font-weight:600">核心下载源</span>
          <div class="seg-control" data-seg="dl-src">
            <div class="seg-thumb"></div>
            <button class="seg-btn ${c.download_source === 'bmclapi' ? 'active' : ''}" data-act="set-dl-src" data-val="bmclapi">BMCLAPI 国内加速</button>
            <button class="seg-btn ${c.download_source !== 'bmclapi' ? 'active' : ''}" data-act="set-dl-src" data-val="official">Mojang 官方直连</button>
          </div>
        </div>
        <div class="settings-row row-between">
          <span style="font-size:14px;font-weight:600">优先使用 MCIM 国内资源镜像加速</span>
          <button class="ios-switch ${c.prefer_mcim_mirror ? 'on' : ''}" data-act="toggle-mcim"></button>
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:6px">
          <div class="row-between"><span style="font-size:13.5px;font-weight:600">最大并发下载线程</span><b class="mono">${maxThreads} 线程</b></div>
          <input type="range" class="glass-slider" min="4" max="128" step="4" value="${maxThreads}" style="--pct:${sliderPct(maxThreads, 4, 128)}" data-slider="max_download_threads" />
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:7px">
          <div><div style="font-size:13.5px;font-weight:600">自定义 Modrinth API 端点</div><div style="font-size:11.5px;color:var(--t3)">留空则自动根据上方 MCIM 开关选择国内镜像或官方源</div></div>
          <div class="row" style="gap:8px">
            <input class="glass-input flex-1 mono" style="font-size:12px" value="${esc(c.modrinth_api_url)}" data-bind="modrinth_api_url" placeholder="留空自动使用 MCIM / 官方源" />
            <button class="btn-ghost" data-act="reset-modrinth-url">恢复自动</button>
          </div>
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:7px">
          <div><div style="font-size:13.5px;font-weight:600">CurseForge API Key（选填）</div><div style="font-size:11.5px;color:var(--t3)">填入后可在资源中心直接检索并安装 CurseForge 模组与整合包</div></div>
          <div class="row" style="gap:8px">
            <input class="glass-input flex-1 mono" style="font-size:12px" value="${esc(c.curseforge_api_key)}" data-bind="curseforge_api_key" placeholder="$2a$10$..." />
            <button class="btn-ghost" data-act="open-url" data-url="https://console.curseforge.com/?#/api-keys">申请 Key</button>
          </div>
        </div>
      </div>
    </div>

    <!-- 4. Java & Memory -->
    <div>
      <div class="settings-group-label">Java 与全局内存</div>
      <div class="settings-group-card">
        <div class="settings-row row-between">
          <div><div style="font-size:14px;font-weight:600">自动内存分配</div><div style="font-size:11.5px;color:var(--t3)">系统总内存 ${(S.totalRamMb / 1024).toFixed(1)} GB</div></div>
          <button class="ios-switch ${c.auto_memory ? 'on' : ''}" data-act="toggle-auto-ram"></button>
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:8px">
          <div class="row-between"><span style="font-size:13.5px;font-weight:600">最大内存 (Xmx)</span><b class="mono">${c.max_ram_mb} MB</b></div>
          <input type="range" class="glass-slider" min="1024" max="${maxRamSlider}" step="256" value="${c.max_ram_mb}" style="--pct:${sliderPct(c.max_ram_mb, 1024, maxRamSlider)}" data-slider="max_ram_mb" />
        </div>
        <div class="settings-row row-between">
          <span style="font-size:14px;font-weight:600">启用分代 ZGC（Java 21+）</span>
          <button class="ios-switch ${c.use_generational_zgc ? 'on' : ''}" data-act="toggle-zgc"></button>
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:8px">
          <div class="row-between"><span style="font-size:13.5px;font-weight:600">一键下载 Adoptium JRE</span><button class="btn-ghost" style="padding:5px 12px;font-size:12px" data-act="browse-java">手动浏览...</button></div>
          <div class="row" style="flex-wrap:wrap">
            ${[8, 17, 21, 25].map((m) => `<button class="btn-ghost" data-act="install-adoptium" data-val="${m}" ${S.adoptiumInstalling ? 'disabled' : ''}>${S.adoptiumInstalling === m ? `下载中 JRE ${m}...` : `下载 JRE ${m}`}</button>`).join('')}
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
      </div>
    </div>

    <!-- 5. Accounts Management (DPAPI Encrypted Export/Import!) -->
    <div>
      <div class="settings-group-label">账号管理（Windows DPAPI 凭据加密）</div>
      <div class="settings-group-card">
        <div class="settings-row row-between" style="flex-wrap:wrap;gap:8px">
          <span style="font-size:14px;font-weight:600">已保存账号 (${(c.accounts || []).length})</span>
          <div class="row">
            <button class="btn-ghost" data-act="open-login" data-kind="microsoft">+ 正版</button>
            <button class="btn-ghost" data-act="open-login" data-kind="yggdrasil">+ 外置</button>
            <button class="btn-ghost" data-act="open-login" data-kind="offline">+ 离线</button>
            <button class="btn-ghost" data-act="export-accounts">导出备份</button>
            <button class="btn-ghost" data-act="import-accounts">导入备份</button>
          </div>
        </div>
      </div>
    </div>

    <!-- 6. Behavior, Privacy, Hidden Pages & Language -->
    <div>
      <div class="settings-group-label">启动行为、隐私与导航自定义</div>
      <div class="settings-group-card">
        <div class="settings-row row-between">
          <span style="font-size:14px;font-weight:600">启动游戏后启动器行为</span>
          <div class="seg-control" data-seg="vis">
            <div class="seg-thumb"></div>
            ${[['keep', '保持打开'], ['hide', '最小化'], ['close', '退出启动器']].map(([k, l]) =>
              `<button class="seg-btn ${c.launcher_visibility === k ? 'active' : ''}" data-act="set-vis" data-val="${k}">${l}</button>`).join('')}
          </div>
        </div>
        <div class="settings-row row-between"><span style="font-size:14px;font-weight:600">启动时自动进入实时启动日志页</span><button class="ios-switch ${c.show_launch_log_on_start ? 'on' : ''}" data-act="toggle-show-log"></button></div>
        <div class="settings-row row-between"><span style="font-size:14px;font-weight:600">隐私模式（隐藏用户名）</span><button class="ios-switch ${c.privacy_mode ? 'on' : ''}" data-act="toggle-privacy"></button></div>
        <div class="settings-row row-between">
          <span style="font-size:14px;font-weight:600">界面语言</span>
          <div class="seg-control" data-seg="lang">
            <div class="seg-thumb"></div>
            <button class="seg-btn ${!en ? 'active' : ''}" data-act="set-lang" data-val="zh-CN">简体中文</button>
            <button class="seg-btn ${en ? 'active' : ''}" data-act="set-lang" data-val="en-US">English</button>
          </div>
        </div>
        <div class="settings-row row-between" style="flex-wrap:wrap;gap:8px">
          <span style="font-size:13.5px;font-weight:600">左侧导航栏显示控制</span>
          <div class="row">
            ${[['resources', '资源'], ['download', '下载'], ['skin', '皮肤'], ['lab', '实验室']].map(([k, l]) =>
              `<button class="btn-ghost ${!hidden.includes(k) ? 'active' : ''}" style="padding:5px 11px;font-size:12px" data-act="toggle-hidden-page" data-val="${k}">${l}</button>`).join('')}
          </div>
        </div>
      </div>
    </div>

    <!-- 7. Cache & Updates -->
    <div>
      <div class="settings-group-label">存储缓存与版本更新</div>
      <div class="settings-group-card">
        <div class="settings-row row-between">
          <div><div style="font-size:14px;font-weight:600">磁盘空间透视镜（Storage Lens）</div><div style="font-size:12px;color:var(--t3)">可视化分析实例 / 模组 / 存档 / 材质 / 日志占用，支持一键清理旧日志与缓存</div></div>
          <button class="btn-ghost active" data-act="open-storage-lens">${icon('hardDrive', 14)} 存储空间分析</button>
        </div>
        <div class="settings-row row-between">
          <div><div style="font-size:14px;font-weight:600">磁盘图标与临时缓存</div><div style="font-size:12px;color:var(--t3)">当前占用 ${(S.cacheBytes / (1024 * 1024)).toFixed(2)} MB</div></div>
          <button class="btn-ghost" data-act="clear-cache">一键清理缓存</button>
        </div>
        <div class="settings-row col" style="align-items:stretch;gap:10px">
          <div class="row-between" style="flex-wrap:wrap;gap:8px">
            <div>
              <div style="font-size:14px;font-weight:600">Tsuru Launcher v2.0.4（Rust + Tauri v2）</div>
              <div style="font-size:12px;color:var(--t3)">${S.updateResult ? (S.updateResult.is_newer ? `发现新版本 ${esc(S.updateResult.latest_tag)}${S.updateResult.asset_size_bytes ? ` · ${(S.updateResult.asset_size_bytes / (1024 * 1024)).toFixed(2)} MB` : ''}` : `已是最新版本 (${esc(S.updateResult.latest_tag)})`) : '通过 GitHub Releases SemVer 检测更新，支持 SHA-256 校验一键热更'}</div>
            </div>
            <div class="row" style="flex-wrap:wrap">
              ${S.updateResult?.is_newer && S.updateResult?.exe_download_url ? `<button class="btn-primary" style="padding:6px 14px;font-size:12px" data-act="apply-app-update" ${S.updateDownloading ? 'disabled' : ''}>${icon('shield', 13)} ${S.updateDownloading ? '校验下载中...' : '一键安全热更'}</button>` : ''}
              ${S.updateResult?.is_newer ? `<button class="btn-ghost" style="padding:6px 12px;font-size:12px" data-act="open-url" data-url="${esc(S.updateResult.html_url)}">Release 页面</button>` : ''}
              <button class="btn-ghost" data-act="check-updates" ${S.updateChecking || S.updateDownloading ? 'disabled' : ''}>${S.updateChecking ? '检查中...' : '检查更新'}</button>
            </div>
          </div>
          ${S.updateDownloading && S.updateProgress ? `<div class="inset-card col" style="padding:10px 13px;gap:6px">
            <div class="row-between" style="font-size:11.5px;color:var(--t2)">
              <span>${esc(S.updateProgress.stage || '正在下载更新...')}</span>
              <span class="mono" style="color:var(--accent);font-weight:700">${S.updateProgress.percent || 0}%${S.updateProgress.total_mb > 0 ? ` (${S.updateProgress.downloaded_mb.toFixed(1)}/${S.updateProgress.total_mb.toFixed(1)} MB)` : ''}</span>
            </div>
            <div class="update-prog-track"><div class="update-prog-fill" style="width:${S.updateProgress.percent || 0}%"></div></div>
          </div>` : ''}
          ${S.updateResult?.is_newer && S.updateResult?.notes ? `<div class="inset-card" style="padding:10px 13px;font-size:11.5px;color:var(--t2);white-space:pre-wrap;max-height:110px;overflow-y:auto;line-height:1.55">${esc(S.updateResult.notes)}</div>` : ''}
        </div>
      </div>
    </div>
  </div>`;
}
