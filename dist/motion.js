// ═══════════════════════════════════════════════════════════════════════════
//  Tsuru Motion Engine — 1:1 Port of WPF:
//    · Services/Animation/SpringEase.cs      (2nd-order damped harmonic spring)
//    · Services/Animation/AxolotlMotion.cs   (exact durations & bezier curves)
//    · Services/Animation/PageTransition.cs  (host dip, page enter, crossfade, stagger)
//    · Services/Animation/LiquidGlassAssist.cs (specular + refraction rim + inertia scroll)
//    · Controls/SegmentedIndicator.cs        (FLIP spring pill + volume-preserving jelly)
// ═══════════════════════════════════════════════════════════════════════════

// Exact analytical solution from SpringEase.cs:87-107
export function evalSpring(t, zeta = 0.73, omega = 13.0) {
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  const raw = (u) => {
    const decay = Math.exp(-zeta * omega * u);
    if (zeta >= 0.999) return 1 - decay * (1 + omega * u);
    const root = Math.sqrt(1 - zeta * zeta);
    const wd = omega * root;
    const sc = zeta / root;
    return 1 - decay * (Math.cos(wd * u) + sc * Math.sin(wd * u));
  };
  const end = raw(1) || 1;
  return Math.max(-0.35, Math.min(1.35, raw(t) / end));
}

// Generate Chromium CSS linear(...) timing function from SpringEase.cs!
export function makeSpringLinearCss(zeta, omega, steps = 28) {
  const pts = [];
  for (let i = 0; i <= steps; i++) {
    const t = i / steps;
    pts.push(evalSpring(t, zeta, omega).toFixed(4));
  }
  return `linear(${pts.join(', ')})`;
}

export const SPRING_STD = makeSpringLinearCss(0.82, 11.2, 28);     // AxolotlMotion.LiquidSpring
export const SPRING_SNAPPY = makeSpringLinearCss(0.73, 13.0, 28);  // AxolotlMotion.LiquidSpringSnappy
export const SPRING_BOUNCY = makeSpringLinearCss(0.66, 10.6, 28);  // AxolotlMotion.LiquidSpringBouncy

export const EASE_STD = 'cubic-bezier(0.25, 0.1, 0.25, 1.0)';
export const EASE_IN_OUT = 'cubic-bezier(0.4, 0.0, 0.2, 1.0)';
export const EASE_OUT = 'cubic-bezier(0.0, 0.0, 0.2, 1.0)';
export const EASE_IN = 'cubic-bezier(0.4, 0.0, 1.0, 1.0)';
export const EASE_SIDEBAR = 'cubic-bezier(0.22, 1.0, 0.36, 1.0)';
export const EASE_OVERSHOOT = 'cubic-bezier(0.15, 1.4, 0.64, 0.96)';
export const EASE_POPUP_IN = 'cubic-bezier(0.51, 1.08, 0.35, 1.15)';
export const EASE_POPUP_OUT = 'cubic-bezier(0.68, -0.17, 0.23, 0.11)';

export function installSpringCssVars() {
  const r = document.documentElement.style;
  r.setProperty('--spring-std', SPRING_STD);
  r.setProperty('--spring-snappy', SPRING_SNAPPY);
  r.setProperty('--spring-bouncy', SPRING_BOUNCY);
}

// ── 1. Left Nav Rail Slider (Exact MainWindow.xaml.cs:350-475!) ──────────────
// Uses TranslateY (270ms LiquidSpringSnappy) + centroid volume-preserving squash/stretch.
// Interruptible mid-flight from current live visual top — NEVER stutters!
let navSliderAnimMove = null;
let navSliderAnimScale = null;
let navSliderTargetTop = null;

export function animateNavSlider(slider, activeBtn, animate = true) {
  if (!slider || !activeBtn) return;
  const rail = slider.parentElement;
  if (!rail) return;

  const railRect = rail.getBoundingClientRect();
  const btnRect = activeBtn.getBoundingClientRect();
  const newTop = btnRect.top - railRect.top;
  const newH = btnRect.height || 54;

  // Read CURRENT live visual top (even mid-animation!)
  const curVisualTop = slider.getBoundingClientRect().top - railRect.top;
  const first = navSliderTargetTop === null;

  if (navSliderAnimMove) { try { navSliderAnimMove.cancel(); } catch (_) {} navSliderAnimMove = null; }
  if (navSliderAnimScale) { try { navSliderAnimScale.cancel(); } catch (_) {} navSliderAnimScale = null; }

  slider.style.top = `${newTop}px`;
  slider.style.height = `${newH}px`;
  slider.style.transform = '';
  navSliderTargetTop = newTop;

  if (first) {
    // NavRail.vue:114 initial fade-in: 250ms cubic-bezier(0.5,0,0.2,1) delay 50ms
    slider.animate([{ opacity: 0 }, { opacity: 1 }], {
      duration: 250, delay: 50, easing: 'cubic-bezier(0.5, 0, 0.2, 1)', fill: 'both',
    });
    return;
  }

  const fromY = curVisualTop - newTop;
  if (!animate || Math.abs(fromY) < 0.5) return;

  // MainWindow.xaml.cs:437-470 exact 270ms LiquidSpringSnappy + centroid stretch/squash
  const distFactor = Math.max(0.35, Math.min(1.0, Math.abs(fromY) / 160));
  const stretchY = 1.0 + 0.08 * distFactor;
  const squashX = 1.0 - 0.05 * distFactor;

  navSliderAnimMove = slider.animate(
    [
      { transform: `translateY(${fromY}px)` },
      { transform: 'translateY(0px)' },
    ],
    { duration: 270, easing: SPRING_SNAPPY, composite: 'replace' }
  );
  navSliderAnimScale = slider.animate(
    [
      { scale: '1 1', offset: 0 },
      { scale: `${squashX.toFixed(4)} ${stretchY.toFixed(4)}`, offset: 95 / 270, easing: EASE_OUT },
      { scale: '1.015 0.985', offset: 195 / 270, easing: EASE_IN_OUT },
      { scale: '1 1', offset: 1, easing: EASE_OUT },
    ],
    { duration: 270, fill: 'none' }
  );
}

// ── 2. Universal FLIP Segmented Indicator (Exact Controls/SegmentedIndicator.cs!) ──
// Remembers previous pill position by [data-seg] key so EVERY horizontal AND vertical
// segmented indicator slides with 240ms LiquidSpringSnappy + volume-preserving liquid jelly!
const segRectMemory = new Map();

export function rememberSegPositions(root = document) {
  root.querySelectorAll('[data-seg]').forEach((ctrl) => {
    const key = ctrl.dataset.seg;
    const thumb = ctrl.querySelector(':scope > .seg-thumb');
    if (!key || !thumb) return;
    const ctrlRect = ctrl.getBoundingClientRect();
    const tRect = thumb.getBoundingClientRect();
    const sx = ctrl.offsetWidth > 0 ? (ctrlRect.width / ctrl.offsetWidth) || 1 : 1;
    const sy = ctrl.offsetHeight > 0 ? (ctrlRect.height / ctrl.offsetHeight) || 1 : 1;
    if (tRect.width > 1 && tRect.height > 1) {
      segRectMemory.set(key, {
        left: (tRect.left - ctrlRect.left) / sx,
        top: (tRect.top - ctrlRect.top) / sy,
        width: tRect.width / sx,
        height: tRect.height / sy,
      });
    }
  });
}

export function syncSegmentedThumbs(animate = true, root = document) {
  root.querySelectorAll('[data-seg]').forEach((ctrl) => {
    const key = ctrl.dataset.seg;
    const thumb = ctrl.querySelector(':scope > .seg-thumb');
    const active = ctrl.querySelector('.seg-btn.active, .res-nav-btn.active, .vs-tab-btn.active, .filter-chip.active');
    if (!thumb || !active) {
      if (thumb) {
        if (animate && thumb.style.opacity === '1') {
          thumb.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 140, easing: EASE_OUT, fill: 'forwards' });
        }
        thumb.style.opacity = '0';
        thumb.dataset.ready = '0';
        if (key) segRectMemory.delete(key);
      }
      return;
    }

    const ctrlRect = ctrl.getBoundingClientRect();
    const actRect = active.getBoundingClientRect();
    const scaleX = ctrl.offsetWidth > 0 ? (ctrlRect.width / ctrl.offsetWidth) || 1 : 1;
    const scaleY = ctrl.offsetHeight > 0 ? (ctrlRect.height / ctrl.offsetHeight) || 1 : 1;
    const newL = (actRect.left - ctrlRect.left) / scaleX;
    const newT = (actRect.top - ctrlRect.top) / scaleY;
    const newW = actRect.width / scaleX;
    const newH = actRect.height / scaleY;
    if (newW < 1 || newH < 1) return;

    // Live position (prefer currently visible thumb on same DOM element, else memory map)
    let prev = null;
    if (thumb.dataset.ready === '1') {
      const curR = thumb.getBoundingClientRect();
      if (curR.width > 1 && curR.height > 1) {
        prev = {
          left: (curR.left - ctrlRect.left) / scaleX,
          top: (curR.top - ctrlRect.top) / scaleY,
          width: curR.width / scaleX,
          height: curR.height / scaleY,
        };
      }
    } else if (key && segRectMemory.has(key)) {
      prev = segRectMemory.get(key);
    }

    // Cancel any running WAAPI animations on this thumb cleanly
    thumb.getAnimations().forEach((a) => a.cancel());

    // Place baseline at new target immediately
    thumb.style.opacity = '1';
    thumb.style.left = `${newL}px`;
    thumb.style.top = `${newT}px`;
    thumb.style.width = `${newW}px`;
    thumb.style.height = `${newH}px`;
    thumb.dataset.ready = '1';

    if (key) segRectMemory.set(key, { left: newL, top: newT, width: newW, height: newH });

    if (!animate || !prev) return;

    const fromX = prev.left - newL;
    const fromY = prev.top - newT;
    const travel = Math.max(Math.abs(fromX), Math.abs(fromY));
    const sizeChanged = Math.abs(prev.width - newW) > 0.5 || Math.abs(prev.height - newH) > 0.5;
    if (travel < 0.5 && !sizeChanged) return;

    // Exact SegmentedIndicator.cs:611-651: 240ms LiquidSpringSnappy + volume-preserving liquid morph!
    const dur = 240;
    thumb.animate(
      [
        {
          transform: `translate(${fromX}px, ${fromY}px)`,
          width: `${prev.width}px`,
          height: `${prev.height}px`,
        },
        {
          transform: 'translate(0px, 0px)',
          width: `${newW}px`,
          height: `${newH}px`,
        },
      ],
      { duration: dur, easing: SPRING_SNAPPY }
    );

    if (travel > 8) {
      const horiz = Math.abs(fromX) >= Math.abs(fromY);
      const stretch = Math.min(1.09, 1.03 + travel * 0.0004);
      const squash = 1 / Math.sqrt(stretch);
      const sx = horiz ? stretch : squash;
      const sy = horiz ? squash : stretch;
      thumb.animate(
        [
          { scale: '1 1', offset: 0 },
          { scale: `${sx.toFixed(4)} ${sy.toFixed(4)}`, offset: 0.28, easing: EASE_OUT },
          { scale: '1 1', offset: 1, easing: SPRING_SNAPPY },
        ],
        { duration: dur }
      );
    }
  });
}

// ── 3. Page Switch Host Dip + Overlapped Enter (Exact PageTransition.cs:454-688) ──
export function playHostDip(hostEl) {
  if (!hostEl) return;
  hostEl.getAnimations().forEach((a) => a.cancel());
  // Exact HostDipOpacity = 0.86 over 240ms (120ms down + 120ms up, EaseInOut)
  hostEl.animate(
    [
      { opacity: 1, offset: 0 },
      { opacity: 0.86, offset: 0.5, easing: EASE_IN_OUT },
      { opacity: 1, offset: 1, easing: EASE_IN_OUT },
    ],
    { duration: 240 }
  );
}

export function playPageEnter(pageEl, isForward = true) {
  if (!pageEl) return;
  pageEl.getAnimations().forEach((a) => a.cancel());
  const yFrom = isForward ? 24 : -24;
  // Exact AxolotlMotion: opacity 200ms ease + translateY ±24px->0 260ms SidebarEase
  pageEl.animate([{ opacity: 0 }, { opacity: 1 }], {
    duration: 200, easing: EASE_STD, fill: 'both',
  });
  pageEl.animate(
    [{ transform: `translateY(${yFrom}px)` }, { transform: 'translateY(0px)' }],
    { duration: 260, easing: EASE_SIDEBAR, fill: 'both' }
  );
}

// ── 4. Overlapped Content Crossfade (Home Minimal⇄Grid, Skin Tabs, Lab Enter/Exit, VS Tabs) ──
// Exact PageTransition.PlayContentSwitch:
//   outgoing: 150ms ease fade-out (overlapped!)
//   incoming: 250ms overshoot scale(0.95->1) + translateY(±16px->0) + opacity(0->1)
export function playContentCrossfade(container, newHtml, opts = {}) {
  if (!container) return;
  const {
    offsetY = 16,
    fromScale = 0.95,
    enterMs = 250,
    leaveMs = 150,
    easing = EASE_OVERSHOOT,
    fadeOnlyOut = true,
  } = opts;

  // Snapshot previous visible content into an absolute overlay ghost so it fades out cleanly
  const prevChild = container.firstElementChild;
  let ghost = null;
  if (prevChild) {
    const cs = getComputedStyle(container);
    if (cs.position === 'static') container.style.position = 'relative';
    ghost = prevChild.cloneNode(true);
    // Strip iframes/ids from ghost (including root) so we never duplicate WebGL contexts or element IDs
    ghost.removeAttribute('id');
    ghost.querySelectorAll('iframe, [id]').forEach((n) => {
      if (n.tagName === 'IFRAME') n.remove();
      else n.removeAttribute('id');
    });
    ghost.style.position = 'absolute';
    ghost.style.inset = '0';
    ghost.style.pointerEvents = 'none';
    ghost.style.zIndex = '0';
    ghost.style.margin = '0';
    ghost.scrollTop = prevChild.scrollTop || 0;
  }

  container.innerHTML = newHtml;
  const incoming = container.firstElementChild;

  if (ghost) {
    container.appendChild(ghost);
    const outKf = fadeOnlyOut
      ? [{ opacity: 1 }, { opacity: 0 }]
      : [{ opacity: 1, transform: 'translateY(0px) scale(1)' }, { opacity: 0, transform: `translateY(${offsetY > 0 ? -10 : 10}px) scale(0.97)` }];
    const outAnim = ghost.animate(outKf, { duration: leaveMs, easing: EASE_STD, fill: 'forwards' });
    outAnim.onfinish = () => ghost.remove();
    setTimeout(() => { if (ghost.isConnected) ghost.remove(); }, leaveMs + 80);
  }

  if (incoming) {
    incoming.style.position = incoming.style.position || 'relative';
    incoming.style.zIndex = '1';
    incoming.animate([{ opacity: 0 }, { opacity: 1 }], {
      duration: Math.min(200, enterMs), easing: EASE_STD,
    });
    incoming.animate(
      [
        { transform: `translateY(${offsetY}px) scale(${fromScale})` },
        { transform: 'translateY(0px) scale(1)' },
      ],
      { duration: enterMs, easing }
    );
  }
}

// ── 5. Staggered Items In (Exact ResourcesPage.xaml.cs:434 & PageTransition.cs:744) ──
// First N items (max 8): 40ms step, capped 200ms, 220ms ease, translateY(-8px -> 0) + opacity 0->1
export function playStagger(container, { selector = null, maxItems = 8, stepMs = 40, capMs = 200, itemMs = 220, offsetY = -8 } = {}) {
  if (!container) return;
  const nodes = selector ? Array.from(container.querySelectorAll(selector)) : Array.from(container.children);
  const limit = Math.min(maxItems, nodes.length);
  for (let i = 0; i < limit; i++) {
    const el = nodes[i];
    if (!el || el.nodeType !== 1) continue;
    const delay = Math.min(i * stepMs, capMs);
    el.getAnimations().forEach((a) => a.cancel());
    el.animate(
      [
        { opacity: 0, transform: `translateY(${offsetY}px)` },
        { opacity: 1, transform: 'translateY(0px)' },
      ],
      { duration: itemMs, delay, easing: EASE_STD, fill: 'backwards' }
    );
  }
}

// ── 6. Popup / Modal / Palette / Drawer Enter & Exit (Real Reverse Exit!) ────
export function playPopupIn(overlayEl, cardEl, variant = 'modal') {
  if (!overlayEl) return;
  overlayEl.classList.remove('hidden');
  overlayEl.style.pointerEvents = 'auto';
  overlayEl.getAnimations().forEach((a) => a.cancel());

  if (variant !== 'notif') {
    overlayEl.animate([{ opacity: 0 }, { opacity: 1 }], {
      duration: variant === 'palette' ? 160 : 200,
      easing: EASE_OUT,
      fill: 'forwards',
    });
  } else {
    overlayEl.style.opacity = '1';
  }

  if (cardEl) {
    cardEl.getAnimations().forEach((a) => a.cancel());
    if (variant === 'palette') {
      // Exact CommandPaletteOverlay.xaml.cs:51-64: scale 0.94->1, translateY -14->0, 240ms LiquidSpringSnappy
      cardEl.animate(
        [
          { opacity: 0, transform: 'translateY(-14px) scale(0.94)' },
          { opacity: 1, transform: 'translateY(0px) scale(1)' },
        ],
        { duration: 240, easing: SPRING_SNAPPY, fill: 'forwards' }
      );
    } else if (variant === 'notif') {
      cardEl.animate(
        [
          { opacity: 0, transform: 'translateY(-10px) scale(0.95)' },
          { opacity: 1, transform: 'translateY(0px) scale(1)' },
        ],
        { duration: 220, easing: SPRING_SNAPPY, fill: 'forwards' }
      );
    } else {
      // Exact DownloadPage.xaml.cs:289-328 & MainWindow ShowAccountPrompt: 250ms LiquidSpringSnappy
      cardEl.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 170, easing: EASE_OUT, fill: 'forwards' });
      cardEl.animate(
        [
          { transform: 'translateY(16px) scale(0.95)' },
          { transform: 'translateY(0px) scale(1)' },
        ],
        { duration: 250, easing: SPRING_SNAPPY, fill: 'forwards' }
      );
    }
  }
}

export function playPopupOut(overlayEl, cardEl, variant = 'modal', onDone = null) {
  if (!overlayEl || overlayEl.classList.contains('hidden')) {
    onDone?.();
    return;
  }
  overlayEl.style.pointerEvents = 'none';
  const dur = variant === 'palette' ? 140 : 190;
  overlayEl.getAnimations().forEach((a) => a.cancel());

  let doneCalled = false;
  const finish = () => {
    if (doneCalled) return;
    doneCalled = true;
    overlayEl.classList.add('hidden');
    overlayEl.style.opacity = '';
    overlayEl.style.pointerEvents = '';
    onDone?.();
  };

  if (variant !== 'notif') {
    const bg = overlayEl.animate([{ opacity: 1 }, { opacity: 0 }], {
      duration: dur, easing: EASE_IN, fill: 'forwards',
    });
    bg.onfinish = finish;
  }

  if (cardEl) {
    cardEl.getAnimations().forEach((a) => a.cancel());
    const toTransform = variant === 'palette'
      ? 'translateY(-8px) scale(0.96)'
      : variant === 'notif'
        ? 'translateY(-8px) scale(0.95)'
        : 'translateY(12px) scale(0.95)';
    const ca = cardEl.animate(
      [
        { opacity: 1, transform: 'translateY(0px) scale(1)' },
        { opacity: 0, transform: toTransform },
      ],
      { duration: dur, easing: EASE_OUT, fill: 'forwards' }
    );
    if (variant === 'notif') ca.onfinish = finish;
  } else if (variant === 'notif') {
    finish();
  }

  setTimeout(finish, dur + 70);
}

export function animateRemoveCard(el, onDone) {
  if (!el) { onDone?.(); return; }
  // Exact HomePage.xaml.cs:460: 180ms EaseIn scale 1->0.94 + opacity 1->0
  const a = el.animate(
    [
      { opacity: 1, transform: 'scale(1)' },
      { opacity: 0, transform: 'scale(0.94)' },
    ],
    { duration: 180, easing: EASE_IN, fill: 'forwards' }
  );
  let called = false;
  const done = () => { if (!called) { called = true; onDone?.(); } };
  a.onfinish = done;
  setTimeout(done, 230);
}

export function pulseIn(el, ms = 200) {
  if (!el) return;
  el.animate([{ opacity: 0.15, transform: 'translateY(4px)' }, { opacity: 1, transform: 'translateY(0)' }], {
    duration: ms, easing: EASE_OUT,
  });
}

// ── 7. Dual-Layer Liquid Glass Specular Sheen + Cursor-Angle Rim (LiquidGlassAssist.cs!) ──
const SPECULAR_SEL = '.specular-card, .btn-primary, .home-float-capsule';
let activeSpecularCard = null;

export function initLiquidSpecular(isEnabledFn) {
  let rafId = 0;
  let lastEv = null;

  const update = () => {
    rafId = 0;
    const ev = lastEv;
    if (!ev || !isEnabledFn()) return;
    const card = ev.target?.closest?.(SPECULAR_SEL);
    if (activeSpecularCard && activeSpecularCard !== card) {
      activeSpecularCard.classList.remove('spec-hover');
      activeSpecularCard = null;
    }
    if (!card) return;
    const rect = card.getBoundingClientRect();
    if (rect.width < 2 || rect.height < 2) return;
    const x = ev.clientX - rect.left;
    const y = ev.clientY - rect.top;
    const rad = Math.max(72, Math.min(220, Math.max(rect.width, rect.height) * 0.45));
    card.style.setProperty('--mx', `${x.toFixed(1)}px`);
    card.style.setProperty('--my', `${y.toFixed(1)}px`);
    card.style.setProperty('--spec-r', `${rad.toFixed(0)}px`);
    card.classList.add('spec-hover');
    activeSpecularCard = card;
  };

  document.addEventListener('pointermove', (ev) => {
    lastEv = ev;
    if (!rafId) rafId = requestAnimationFrame(update);
  }, { passive: true });

  document.addEventListener('pointerleave', () => {
    if (activeSpecularCard) {
      activeSpecularCard.classList.remove('spec-hover');
      activeSpecularCard = null;
    }
  }, { passive: true });
}

// ── 8. Exact iOS / macOS Exponential Inertia Wheel Scroll (LiquidGlassAssist.cs:292-452!) ──
// Frame-rate independent `factor = 1 - Math.exp(-16.5 * dt)` identical to WPF LiquidGlassAssist!
const scrollStates = new WeakMap();

function findScrollContainer(target, deltaY) {
  let cur = target;
  let depth = 0;
  while (cur && cur !== document.body && cur !== document.documentElement && depth++ < 32) {
    if (cur.nodeType === 1) {
      const style = getComputedStyle(cur);
      const oy = style.overflowY;
      if ((oy === 'auto' || oy === 'scroll') && cur.scrollHeight > cur.clientHeight + 2) {
        const maxScroll = cur.scrollHeight - cur.clientHeight;
        const canScroll = deltaY > 0 ? cur.scrollTop < maxScroll - 0.5 : cur.scrollTop > 0.5;
        if (canScroll) return cur;
      }
    }
    cur = cur.parentElement;
  }
  return null;
}

export function initLiquidSmoothScroll() {
  // Cancel active wheel inertia immediately when user drags a scrollbar or clicks inside a scroll container
  window.addEventListener('pointerdown', (ev) => {
    let cur = ev.target;
    let depth = 0;
    while (cur && cur !== document.body && depth++ < 32) {
      const st = scrollStates.get(cur);
      if (st && st.running) {
        st.running = false;
        st.target = cur.scrollTop;
      }
      cur = cur.parentElement;
    }
  }, { passive: true });

  window.addEventListener('wheel', (ev) => {
    if (ev.ctrlKey || ev.shiftKey || ev.defaultPrevented) return;
    // Trackpad high-frequency small deltas (<= 45px) already have native OS inertia; intercept notched mouse wheels
    if (Math.abs(ev.deltaY) < 40 && ev.deltaMode === 0) return;

    const scroller = findScrollContainer(ev.target, ev.deltaY);
    if (!scroller) return;

    let st = scrollStates.get(scroller);
    if (!st) {
      st = { target: scroller.scrollTop, running: false, lastTs: 0 };
      scrollStates.set(scroller, st);
    }
    if (!st.running) st.target = scroller.scrollTop;

    const maxScroll = Math.max(0, scroller.scrollHeight - scroller.clientHeight);
    const step = ev.deltaMode === 1 ? ev.deltaY * 34 : ev.deltaY * 0.92;
    const next = Math.max(0, Math.min(maxScroll, st.target + step));
    if (Math.abs(next - scroller.scrollTop) < 0.3 && !st.running) return;

    ev.preventDefault();
    st.target = next;

    if (!st.running) {
      st.running = true;
      st.lastTs = performance.now();
      const tick = (now) => {
        if (!scroller.isConnected) { st.running = false; return; }
        const dt = Math.max(0.001, Math.min(0.05, (now - st.lastTs) / 1000));
        st.lastTs = now;
        const maxS = Math.max(0, scroller.scrollHeight - scroller.clientHeight);
        st.target = Math.max(0, Math.min(maxS, st.target));
        const cur = scroller.scrollTop;
        const diff = st.target - cur;
        if (Math.abs(diff) < 0.45) {
          scroller.scrollTop = st.target;
          st.running = false;
          return;
        }
        // Exact LiquidGlassAssist.cs:448 damping constant: 16.5
        const factor = 1 - Math.exp(-16.5 * dt);
        scroller.scrollTop = cur + diff * factor;
        requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    }
  }, { passive: false });
}
