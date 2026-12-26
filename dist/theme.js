// 1:1 Port of WPF ThemeService.cs algorithmic HSL iOS 26 Liquid Glass palette generator!

export const ACCENT_PRESETS = [
  { key: 'green',    name: '翡玉绿', hex: '#10B981' },
  { key: 'obsidian', name: '曜石黑', hex: '#18181B' },
  { key: 'blue',     name: '钴海蓝', hex: '#3B82F6' },
  { key: 'violet',   name: '鸢尾紫', hex: '#8B5CF6' },
  { key: 'cyan',     name: '青黛碧', hex: '#14B8A6' },
  { key: 'orange',   name: '琥珀橙', hex: '#F97316' },
  { key: 'rose',     name: '绯樱粉', hex: '#EC4899' },
  { key: 'amber',    name: '流光金', hex: '#F59E0B' },
];

export function parseHex(hex) {
  const clean = (hex || '').trim().replace(/^#/, '');
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return null;
  return [
    parseInt(clean.slice(0, 2), 16),
    parseInt(clean.slice(2, 4), 16),
    parseInt(clean.slice(4, 6), 16),
  ];
}

export function rgbToHsl(r, g, b) {
  r /= 255; g /= 255; b /= 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  let h = 0, s = 0, l = (max + min) / 2;
  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    switch (max) {
      case r: h = ((g - b) / d + (g < b ? 6 : 0)) * 60; break;
      case g: h = ((b - r) / d + 2) * 60; break;
      default: h = ((r - g) / d + 4) * 60; break;
    }
  }
  return [h, s * 100, l * 100];
}

export function hslToRgb(h, s, l) {
  h = ((h % 360) + 360) % 360;
  s = Math.max(0, Math.min(100, s)) / 100;
  l = Math.max(0, Math.min(100, l)) / 100;
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
  const m = l - c / 2;
  let r = 0, g = 0, b = 0;
  if (h < 60) [r, g, b] = [c, x, 0];
  else if (h < 120) [r, g, b] = [x, c, 0];
  else if (h < 180) [r, g, b] = [0, c, x];
  else if (h < 240) [r, g, b] = [0, x, c];
  else if (h < 300) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  return [Math.round((r + m) * 255), Math.round((g + m) * 255), Math.round((b + m) * 255)];
}

const rgba = ([r, g, b], a = 1) => `rgba(${r}, ${g}, ${b}, ${a.toFixed(3)})`;
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));

// Exact WCAG linearized relative luminance (matching WPF ThemeService.PerceivedLuminance!)
function perceivedLuminance([r, g, b]) {
  const lin = (v) => {
    const x = v / 255;
    return x <= 0.03928 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}

export function applyTheme(cfg, osAccentHex = null) {
  const mode = (cfg.theme_mode || 'dark').toLowerCase();
  const isLight = mode === 'light';
  const isOled = mode === 'oled';
  const glassT = clamp(cfg.glass_transparency ?? 0.5, 0, 1);

  // Exact ThemeService.cs:207 alphaFactor curve
  const alphaFactor = glassT <= 0.5
    ? 1.14 - (glassT / 0.5) * 0.14
    : 1.00 - ((glassT - 0.5) / 0.5) * 0.34;
  const sa = (base, min = 0.30, max = 0.96) => clamp(base * alphaFactor, min, max);

  let accentHex = '#10B981';
  if (cfg.follow_system_accent && osAccentHex) {
    accentHex = osAccentHex;
  } else if (cfg.accent_color === 'custom' && parseHex(cfg.custom_accent_hex)) {
    accentHex = cfg.custom_accent_hex;
  } else {
    const found = ACCENT_PRESETS.find((p) => p.key === (cfg.accent_color || 'green').toLowerCase());
    accentHex = found ? found.hex : (parseHex(cfg.accent_color) ? cfg.accent_color : '#10B981');
  }

  const rgb = parseHex(accentHex) || [16, 185, 129];
  const [ah, asat, al] = rgbToHsl(...rgb);
  const isMono = asat < 12;

  let accentMain, accentHover, accentLight, btnTop, btnMid, btnBot, btnHoverTop, btnHoverBot, btnPress, btnBorder, btnRim, btnFg, btnShadow;
  if (isMono) {
    if (isLight) {
      accentMain = [0x18, 0x18, 0x1B];
      accentHover = [0x27, 0x27, 0x2A];
      accentLight = [0x52, 0x52, 0x5B];
      btnTop = [0x2A, 0x2A, 0x30];
      btnMid = [0x18, 0x18, 0x1B];
      btnBot = [0x0D, 0x0D, 0x10];
      btnHoverTop = [0x37, 0x37, 0x3F];
      btnHoverBot = [0x1B, 0x1B, 0x20];
      btnPress = [0x09, 0x09, 0x0C];
      btnBorder = 'rgba(9, 9, 11, 0.86)';
      btnRim = 'rgba(255, 255, 255, 0.30)';
      btnFg = '#FFFFFF';
      btnShadow = 'rgba(9, 9, 11, 0.24)';
    } else {
      accentMain = [0xF4, 0xF4, 0xF5];
      accentHover = [0xFF, 0xFF, 0xFF];
      accentLight = [0xFF, 0xFF, 0xFF];
      btnTop = [0xFF, 0xFF, 0xFF];
      btnMid = [0xF2, 0xF4, 0xF7];
      btnBot = [0xE2, 0xE6, 0xEC];
      btnHoverTop = [0xFF, 0xFF, 0xFF];
      btnHoverBot = [0xF0, 0xF4, 0xF9];
      btnPress = [0xD6, 0xDC, 0xE4];
      btnBorder = 'rgba(255, 255, 255, 0.82)';
      btnRim = 'rgba(255, 255, 255, 0.88)';
      btnFg = '#0B0D12';
      btnShadow = 'rgba(0, 0, 0, 0.36)';
    }
  } else {
    // Exact ThemeService.cs:259-282 satin jewelry tone ramp
    const textL = isLight ? clamp(al, 34, 44) : clamp(Math.max(al, 54), 52, 68);
    const textSat = clamp(asat, 52, 90);
    accentMain = hslToRgb(ah, textSat, textL);
    accentHover = hslToRgb(ah, Math.min(textSat * 1.04, 96), Math.min(textL + 6, 76));
    accentLight = hslToRgb(ah, Math.max(textSat - 10, 36), Math.min(textL + 16, 84));

    const isCool = ah >= 205 && ah <= 295;
    const btnL = isCool
      ? (isLight ? clamp(al, 46, 56) : clamp(al, 50, 58))
      : (isLight ? clamp(al, 35, 41) : clamp(al, 37, 43));
    const btnSat = clamp(asat, 62, 86);
    btnTop = hslToRgb(ah, Math.max(btnSat - 3, 45), Math.min(btnL + 4.0, 74));
    btnMid = hslToRgb(ah, btnSat, btnL);
    btnBot = hslToRgb(ah, Math.min(btnSat + 3, 94), Math.max(btnL - 4.2, 22));
    btnHoverTop = hslToRgb(ah, Math.min(btnSat + 2, 95), Math.min(btnL + 6.5, 78));
    btnHoverBot = hslToRgb(ah, Math.min(btnSat + 4, 96), Math.max(btnL - 1.5, 24));
    btnPress = hslToRgb(ah, btnSat, Math.max(btnL - 5.2, 22));
    btnBorder = isLight
      ? rgba(hslToRgb(ah, btnSat, Math.max(btnL - 10, 18)), 0.16)
      : rgba(hslToRgb(ah, Math.max(btnSat - 6, 40), Math.min(btnL + 18, 86)), 0.42);
    btnRim = isLight ? 'rgba(255, 255, 255, 0.44)' : 'rgba(255, 255, 255, 0.34)';
    btnFg = perceivedLuminance(btnMid) > 0.46 ? '#0B0F14' : '#FFFFFF';
    btnShadow = rgba(btnMid, isLight ? 0.26 : 0.34);
  }

  const root = document.documentElement.style;
  document.body.classList.toggle('mode-light', isLight);
  document.body.classList.toggle('mode-dark', !isLight && !isOled);
  document.body.classList.toggle('mode-oled', isOled);
  document.body.classList.toggle('monochrome', isMono);
  document.body.classList.toggle('specular-on', cfg.enable_specular_highlight !== false);

  if (isLight) {
    // 1:1 WPF ThemeService.cs LightMode — luminous pure icy-white shell over crisp cool-frost canvas!
    root.setProperty('--shell-bg', `linear-gradient(180deg, rgba(255, 255, 255, ${sa(0.91, 0.64)}), rgba(249, 251, 254, ${sa(0.87, 0.58)}))`);
    root.setProperty('--canvas-bg', `linear-gradient(180deg, rgba(238, 242, 247, ${sa(0.76, 0.46)}), rgba(233, 238, 244, ${sa(0.72, 0.42)}))`);
    root.setProperty('--glass-light', `linear-gradient(180deg, rgba(255, 255, 255, ${sa(0.88, 0.58)}), rgba(249, 251, 254, ${sa(0.82, 0.52)}))`);
    root.setProperty('--glass-card', `linear-gradient(180deg, rgba(255, 255, 255, ${sa(0.93, 0.66)}), rgba(251, 253, 255, ${sa(0.88, 0.60)}))`);
    root.setProperty('--glass-strong', `linear-gradient(180deg, rgba(255, 255, 255, ${sa(0.97, 0.76)}), rgba(247, 250, 254, ${sa(0.93, 0.70)}))`);
    root.setProperty('--glass-modal', 'rgba(255, 255, 255, 0.96)');
    root.setProperty('--glass-border', 'rgba(15, 23, 42, 0.068)');
    root.setProperty('--glass-border-hover', rgba(accentMain, 0.36));
    root.setProperty('--glass-top-rim', 'rgba(255, 255, 255, 0.96)');
    root.setProperty('--top-sheen', 'linear-gradient(180deg, rgba(255, 255, 255, 0.42), rgba(255, 255, 255, 0.10) 50%, rgba(255, 255, 255, 0))');
    root.setProperty('--card-shadow', '0 4px 16px rgba(15, 23, 42, 0.048)');
    root.setProperty('--card-shadow-sm', '0 2px 8px rgba(15, 23, 42, 0.036)');
    root.setProperty('--surface-input', 'rgba(229, 235, 243, 0.76)');
    root.setProperty('--chip-bg', 'rgba(226, 232, 240, 0.72)');
    root.setProperty('--chip-hover', 'rgba(214, 223, 234, 0.92)');
    root.setProperty('--surface-hover', 'rgba(15, 23, 42, 0.048)');
    root.setProperty('--surface-pill', 'rgba(15, 23, 42, 0.042)');
    root.setProperty('--divider', 'rgba(15, 23, 42, 0.065)');
    root.setProperty('--scrim-bg', 'rgba(246, 248, 251, 0.62)');
    root.setProperty('--t1', '#141922');
    root.setProperty('--t2', '#3C4653');
    root.setProperty('--t3', '#586373');
    root.setProperty('--t4', '#7C8796');
    root.setProperty('--danger', '#D64545');
    root.setProperty('--danger-bg', 'rgba(214, 69, 69, 0.11)');
    root.setProperty('--warning', '#B26A00');
    root.setProperty('--warning-bg', 'rgba(178, 106, 0, 0.12)');
    root.setProperty('--success', '#17874B');
    root.setProperty('--info', '#1F6FB2');
    root.setProperty('--info-bg', 'rgba(31, 111, 178, 0.12)');
    root.setProperty('--specular-color', rgba(accentMain, 0.13));
    root.setProperty('--specular-rim', rgba(accentMain, 0.52));
    root.setProperty('--splash-bg', `linear-gradient(135deg, #F6F8FB, #EEF2F7 52%, #E8EEF5)`);
    root.setProperty('--splash-wm', rgba(accentMain, 0.10));
    root.setProperty('--splash-track', 'rgba(30, 41, 59, 0.14)');
    root.setProperty('--splash-glow', rgba(accentMain, 0.22));
    root.setProperty('--ambient-grad', `linear-gradient(135deg, ${rgba(accentLight, 0.10)}, rgba(148, 184, 232, 0.04) 55%, ${rgba(accentMain, 0.07)})`);
  } else {
    // 1:1 WPF ThemeService.cs Dark / OLED Mode — deep velvety translucent glass with luminous wallpaper glow!
    const baseShell = isOled ? [12, 14, 18] : [26, 31, 41];
    const baseCanvas = isOled ? [4, 6, 9] : [15, 18, 23];
    const baseCard = isOled ? [18, 22, 29] : [30, 36, 47];
    root.setProperty('--shell-bg', `linear-gradient(180deg, ${rgba(baseShell, sa(isOled ? 0.80 : 0.76, 0.48))}, ${rgba(baseShell, sa(isOled ? 0.74 : 0.70, 0.42))})`);
    root.setProperty('--canvas-bg', `linear-gradient(180deg, ${rgba(baseCanvas, sa(isOled ? 0.76 : 0.68, 0.38))}, ${rgba(baseCanvas, sa(isOled ? 0.70 : 0.62, 0.34))})`);
    root.setProperty('--glass-light', `linear-gradient(180deg, ${rgba(baseCard, sa(0.68, 0.42))}, ${rgba(baseCard, sa(0.58, 0.36))})`);
    root.setProperty('--glass-card', `linear-gradient(180deg, ${rgba(baseCard, sa(0.80, 0.50))}, ${rgba(baseCard, sa(0.72, 0.44))})`);
    root.setProperty('--glass-strong', `linear-gradient(180deg, ${rgba(baseCard, sa(0.90, 0.64))}, ${rgba(baseShell, sa(0.86, 0.60))})`);
    root.setProperty('--glass-modal', isOled ? 'rgba(14, 17, 22, 0.96)' : 'rgba(24, 29, 38, 0.94)');
    root.setProperty('--glass-border', isOled ? 'rgba(255, 255, 255, 0.095)' : 'rgba(255, 255, 255, 0.09)');
    root.setProperty('--glass-border-hover', rgba(accentMain, 0.44));
    root.setProperty('--glass-top-rim', isOled ? 'rgba(255, 255, 255, 0.11)' : 'rgba(255, 255, 255, 0.15)');
    root.setProperty('--top-sheen', 'linear-gradient(180deg, rgba(255, 255, 255, 0.14), rgba(255, 255, 255, 0.04) 50%, rgba(255, 255, 255, 0))');
    root.setProperty('--card-shadow', '0 10px 28px rgba(0, 0, 0, 0.32)');
    root.setProperty('--card-shadow-sm', '0 4px 14px rgba(0, 0, 0, 0.20)');
    root.setProperty('--surface-input', 'rgba(232, 237, 242, 0.095)');
    root.setProperty('--chip-bg', 'rgba(255, 255, 255, 0.075)');
    root.setProperty('--chip-hover', 'rgba(255, 255, 255, 0.135)');
    root.setProperty('--surface-hover', 'rgba(255, 255, 255, 0.075)');
    root.setProperty('--surface-pill', 'rgba(255, 255, 255, 0.055)');
    root.setProperty('--divider', 'rgba(255, 255, 255, 0.08)');
    root.setProperty('--scrim-bg', isOled ? 'rgba(0, 0, 0, 0.72)' : 'rgba(12, 15, 20, 0.52)');
    root.setProperty('--t1', '#E8EDF2');
    root.setProperty('--t2', '#C3CCD6');
    root.setProperty('--t3', '#94A0AC');
    root.setProperty('--t4', '#6B7681');
    root.setProperty('--danger', '#F87171');
    root.setProperty('--danger-bg', 'rgba(248, 113, 113, 0.16)');
    root.setProperty('--warning', '#FACC15');
    root.setProperty('--warning-bg', 'rgba(250, 204, 21, 0.16)');
    root.setProperty('--success', '#4ADE80');
    root.setProperty('--info', '#38BDF8');
    root.setProperty('--info-bg', 'rgba(56, 189, 248, 0.15)');
    root.setProperty('--specular-color', 'rgba(255, 255, 255, 0.11)');
    root.setProperty('--specular-rim', rgba(accentLight, 0.56));
    root.setProperty('--splash-bg', isOled ? 'linear-gradient(135deg, #07090C, #0A0D12 52%, #000000)' : `linear-gradient(135deg, #10181C, #10151C 52%, #0B0E14)`);
    root.setProperty('--splash-wm', 'rgba(255, 255, 255, 0.075)');
    root.setProperty('--splash-track', 'rgba(255, 255, 255, 0.16)');
    root.setProperty('--splash-glow', rgba(accentMain, 0.24));
    root.setProperty('--ambient-grad', `linear-gradient(135deg, ${rgba(accentMain, 0.08)}, rgba(56, 189, 248, 0.04) 55%, ${rgba(accentMain, 0.06)})`);
  }

  root.setProperty('--accent', rgba(accentMain, 1));
  root.setProperty('--accent-rgb', `${accentMain[0]}, ${accentMain[1]}, ${accentMain[2]}`);
  root.setProperty('--accent-hover', rgba(accentHover, 1));
  root.setProperty('--accent-soft', rgba(accentMain, isLight ? 0.12 : 0.17));
  root.setProperty('--accent-border', rgba(accentMain, isLight ? 0.34 : 0.40));
  root.setProperty('--btn-bg', `linear-gradient(180deg, ${rgba(btnTop, 1)}, ${rgba(btnMid, 1)} 50%, ${rgba(btnBot, 1)})`);
  root.setProperty('--btn-bg-hover', `linear-gradient(180deg, ${rgba(btnHoverTop, 1)}, ${rgba(btnMid, 1)} 50%, ${rgba(btnHoverBot, 1)})`);
  root.setProperty('--btn-bg-press', rgba(btnPress, 1));
  root.setProperty('--btn-border', btnBorder);
  root.setProperty('--btn-rim', btnRim);
  root.setProperty('--btn-fg', btnFg);
  root.setProperty('--btn-shadow', btnShadow);

  // Exact WPF MainWindow.xaml:663 BackgroundOpacity = scrim opacity (higher = dimmer wallpaper)
  root.setProperty('--bg-opacity', String(clamp(cfg.background_opacity ?? 0.40, 0.05, 0.92)));
  root.setProperty('--bg-blur', `${Math.round(clamp(cfg.background_blur ?? 0, 0, 48))}px`);
  root.setProperty('--glass-blur', `${Math.round(14 + glassT * 18)}px`);
}
