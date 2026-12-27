import React, { useEffect, useRef, useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { X, Plus } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import {
  copyTextNoFocus,
  isTauriRuntime,
  saveConfigToHost,
  startWindowDrag,
} from "../hooks/useTauriBridge";
import { tactileSound } from "../utils/tactileSound";

const IS_MAC =
  typeof navigator !== "undefined" && /Mac|iPhone|iPad/i.test(navigator.platform || navigator.userAgent);

const HOTKEY_OPTS = IS_MAC
  ? [
      { id: "RightCommand", cap: "右Cmd" },
      { id: "RightOption", cap: "右Opt" },
      { id: "F2", cap: "F2" },
      { id: "RightCtrl", cap: "右Ctrl" },
      { id: "CapsLock", cap: "Caps" },
    ]
  : [
      { id: "RightAlt", cap: "右Alt" },
      { id: "F2", cap: "F2" },
      { id: "LeftAlt", cap: "左Alt" },
      { id: "RightCtrl", cap: "右Ctrl" },
      { id: "CapsLock", cap: "Caps" },
    ];

const PALETTES = {
  light: {
    base: ["#ffffff", "#f9f6f1", "#eae4dc", "#d6cec5"] as const,
    blobs: [
      "rgba(142, 174, 224, 0.46)",
      "rgba(190, 184, 214, 0.36)",
      "rgba(232, 202, 186, 0.44)",
      "rgba(156, 206, 198, 0.34)",
    ],
    caustic: ["rgba(164, 186, 224, 0.34)", "rgba(224, 202, 188, 0.18)"] as const,
    fresnel: ["#d2e0f6", "#e4dce8", "#f0dfd3"] as const,
    ring: "rgba(150, 174, 214, 0.42)",
    spark: "#d6d0c8",
    eye: "rgba(38, 40, 48, 0.84)",
    waveA: "rgba(96, 114, 148, 0.82)",
    waveB: "rgba(170, 162, 152, 0.62)",
  },
  dark: {
    // V1 Apple Liquid Obsidian Onyx (纯黑亮面曜石玻璃 · 绝无紫光、绝无脏灰!)
    base: ["#22252d", "#13151b", "#0a0b0f", "#040507"] as const,
    blobs: [
      "rgba(255, 255, 255, 0.24)",
      "rgba(196, 208, 226, 0.22)",
      "rgba(148, 163, 184, 0.18)",
      "rgba(255, 255, 255, 0.14)",
    ],
    caustic: ["rgba(200, 212, 228, 0.22)", "rgba(90, 100, 118, 0.10)"] as const,
    fresnel: ["rgba(255, 255, 255, 0.68)", "rgba(190, 200, 214, 0.32)", "rgba(255, 255, 255, 0.14)"] as const,
    ring: "rgba(226, 232, 240, 0.36)",
    spark: "#e2e8f0",
    eye: "rgba(248, 250, 252, 0.96)",
    waveA: "rgba(245, 247, 250, 0.92)",
    waveB: "rgba(148, 163, 184, 0.56)",
  },
};

const N_VERTS = 16;

interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  size: number;
  color: string;
}

export const MoonstoneSpiritSkin: React.FC<{ dark?: boolean }> = ({ dark = false }) => {
  const config = useAppStore((s) => s.config);
  const phase = useAppStore((s) => s.phase);
  const recordingMode = useAppStore((s) => s.recordingMode);
  const partialText = useAppStore((s) => s.partialText);
  const finalText = useAppStore((s) => s.finalText);
  const lastPasted = useAppStore((s) => s.lastPasted);
  const lastGameBlocked = useAppStore((s) => s.lastGameBlocked);
  const translationText = useAppStore((s) => s.translationText);
  const lastMode = useAppStore((s) => s.lastMode);
  const promptRawText = useAppStore((s) => s.promptRawText);
  const promptTip = useAppStore((s) => s.promptTip);
  const lastError = useAppStore((s) => s.lastError);
  const dismissCommitted = useAppStore((s) => s.dismissCommitted);

  const [firstRunTip, setFirstRunTip] = useState<boolean>(() => {
    try {
      return !localStorage.getItem("sayink_onboarded_v1");
    } catch {
      return false;
    }
  });

  useEffect(() => {
    if (!firstRunTip) return;
    const t = window.setTimeout(() => {
      setFirstRunTip(false);
      try {
        localStorage.setItem("sayink_onboarded_v1", "1");
      } catch {
        // ignore
      }
    }, 6500);
    return () => window.clearTimeout(t);
  }, [firstRunTip]);

  useEffect(() => {
    if (phase !== "idle" && firstRunTip) {
      setFirstRunTip(false);
      try {
        localStorage.setItem("sayink_onboarded_v1", "1");
      } catch {
        // ignore
      }
    }
  }, [phase, firstRunTip]);

  const darkRef = useRef(dark);
  darkRef.current = dark;

  const isActive = phase !== "idle";
  const isPromptActive =
    (phase === "listening" && recordingMode === "prompt") ||
    phase === "optimizing" ||
    (phase === "committed" && lastMode === "prompt");

  const [barOpen, setBarOpen] = useState(false);
  const [moreOpen, setMoreOpen] = useState(false);
  const [barHover, setBarHover] = useState<string | null>(null);
  const [soundBounceKey, setSoundBounceKey] = useState(0);
  const [autostart, setAutostart] = useState(false);
  const [hoverSlip, setHoverSlip] = useState(false);
  const hoverSlipRef = useRef(false);
  hoverSlipRef.current = hoverSlip;
  const remainingRef = useRef(3200);
  const [enProgress, setEnProgress] = useState(100);
  const [copiedLabel, setCopiedLabel] = useState<string | null>(null);
  const [copyRipple, setCopyRipple] = useState<{ id: number; x: number; y: number } | null>(null);
  const [shimmerKey, setShimmerKey] = useState(0);

  const stageRef = useRef<HTMLDivElement | null>(null);
  const spiritCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const fxCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const waveCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const silkSlipCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const tickerRef = useRef<HTMLDivElement | null>(null);
  const orbWrapRef = useRef<HTMLDivElement | null>(null);
  const rightColRef = useRef<HTMLDivElement | null>(null);
  const barWrapRef = useRef<HTMLDivElement | null>(null);
  const textCardRef = useRef<HTMLDivElement | null>(null);
  const onboardRef = useRef<HTMLDivElement | null>(null);
  const cursorNearRef = useRef(false);
  const fxDirtyRef = useRef(false);
  const wakeRenderRef = useRef<(() => void) | null>(null);

  const phys = useRef({
    verts: Array.from({ length: N_VERTS }, () => ({ r: 0, v: 0 })),
    particles: [] as Particle[],
    flyingSpark: null as null | {
      sx: number;
      sy: number;
      ex: number;
      ey: number;
      t: number;
      color: string;
    },
    // Whole-screen global cursor target vector (-1.0 ~ 1.0)
    targetGx: 0,
    targetGy: 0,
    gx: 0,
    gy: 0,
    lastMx: 0,
    lastMy: 0,
    hopY: 0,
    hopV: 0,
    recoilX: 0,
    recoilY: 0,
    nodOffset: 0,
    blink: 0,
    nextBlink: performance.now() + 2400,
    doubleBlinkPending: false,
    lastCursorMove: performance.now(),
    glanceX: 0,
    glanceY: 0,
    nextGlance: performance.now() + 4500,
    glanceUntil: 0,
    nextYawn: performance.now() + 19000,
    yawnUntil: 0,
    expr: "normal" as
      | "normal"
      | "happy"
      | "wink"
      | "dizzy"
      | "yawn"
      | "blush"
      | "excited"
      | "listening"
      | "check"
      | "doze",
    blushAlpha: 0,
    petAccum: 0,
    lastPetSfx: 0,
    lastActivity: performance.now(),
    pokeCount: 0,
    lastPokeTime: 0,
    smoothEnergy: 0.06,
  });

  const impulseRing = (angle: number, strength: number) => {
    const vs = phys.current.verts;
    for (let i = 0; i < N_VERTS; i++) {
      const a = (i / N_VERTS) * Math.PI * 2;
      const diff = Math.atan2(Math.sin(a - angle), Math.cos(a - angle));
      vs[i].v += strength * Math.exp(-(diff * diff) / 0.55);
    }
  };

  const spawnSparks = (x: number, y: number, count: number, speedMul = 1, colorOverride?: string) => {
    for (let i = 0; i < count; i++) {
      const a = Math.random() * Math.PI * 2;
      const spd = (1.0 + Math.random() * 2.4) * speedMul;
      phys.current.particles.push({
        x,
        y,
        vx: Math.cos(a) * spd,
        vy: Math.sin(a) * spd - 0.6,
        life: 1,
        size: 1.5 + Math.random() * 2.2,
        color: colorOverride ?? (i % 2 === 0 ? "#ffffff" : (darkRef.current ? PALETTES.dark.spark : PALETTES.light.spark)),
      });
    }
  };

  // Subscribe to whole-desktop global cursor coordinates & tray toggle-control-bar event!
  useEffect(() => {
    if (!isTauriRuntime()) return;
    invoke<boolean>("get_autostart")
      .then((v) => setAutostart(v))
      .catch(() => {});

    let unlistenCursor: (() => void) | undefined;
    let unlistenBar: (() => void) | undefined;
    (async () => {
      unlistenCursor = await listen<{ dx: number; dy: number; dist: number }>("global-cursor", (e) => {
        const p = phys.current;
        p.targetGx = e.payload.dx * 10.5;
        p.targetGy = e.payload.dy * 9.5;
        p.glanceUntil = 0;
        const near = e.payload.dist < 180;
        cursorNearRef.current = near;
        const now = performance.now();
        // Only wake high-fps eye tracking when awake or cursor approaches the Pearl!
        if (p.expr !== "doze" || near) {
          if (near) {
            p.lastCursorMove = now;
            p.lastActivity = now;
            if (p.expr === "doze") {
              p.expr = "normal";
              p.hopV = -3.4;
              tactileSound.drop(1.22);
            }
            wakeRenderRef.current?.();
          } else {
            // Far cursor: gently update gaze at calm cadence without forcing 60fps GPU spin!
            p.lastCursorMove = now;
          }
        }
      });
      unlistenBar = await listen("toggle-control-bar", () => {
        tactileSound.drop(1.15);
        setBarOpen((v) => !v);
        setMoreOpen(false);
      });
    })();
    return () => {
      unlistenCursor?.();
      unlistenBar?.();
    };
  }, []);

  // React to phase changes
  useEffect(() => {
    const p = phys.current;
    p.lastActivity = performance.now();
    wakeRenderRef.current?.();
    if (phase === "listening") {
      p.expr = "listening";
      for (let i = 0; i < N_VERTS; i++) p.verts[i].v -= 2.2;
    } else if (phase === "committed") {
      p.expr = "check";
      p.nodOffset = 4.5;
      setShimmerKey((k) => k + 1);
      if (stageRef.current && orbWrapRef.current && textCardRef.current) {
        const sr = stageRef.current.getBoundingClientRect();
        const or = orbWrapRef.current.getBoundingClientRect();
        const cr = textCardRef.current.getBoundingClientRect();
        p.flyingSpark = {
          sx: or.left - sr.left + or.width / 2,
          sy: or.top - sr.top + or.height / 2,
          ex: cr.left - sr.left + cr.width * 0.45,
          ey: cr.top - sr.top + cr.height * 0.5,
          t: 0,
          color: darkRef.current ? PALETTES.dark.spark : PALETTES.light.spark,
        };
      }
    } else if (phase === "idle") {
      p.expr = "normal";
    }
  }, [phase]);

  // Hover-to-Freeze countdown (~3.2s default; hovering pauses cleanly and resumes without resetting!)
  useEffect(() => {
    if (phase !== "committed") {
      setEnProgress(100);
      return;
    }
    const total = Math.max(2000, config.en_card_duration_ms);
    remainingRef.current = total;
    setEnProgress(100);

    const iv = window.setInterval(() => {
      if (hoverSlipRef.current) return;
      remainingRef.current -= 80;
      setEnProgress(Math.max(0, (remainingRef.current / total) * 100));
      if (remainingRef.current <= 0) {
        window.clearInterval(iv);
        dismissCommitted();
      }
    }, 80);

    return () => window.clearInterval(iv);
  }, [phase, finalText, config.en_card_duration_ms, dismissCommitted]);

  // If async English translation arrives right before auto-dismiss, ensure >= 1.8s readable glance without full reset
  useEffect(() => {
    if (phase === "committed" && translationText && remainingRef.current < 1800) {
      remainingRef.current = 1800;
    }
  }, [phase, translationText]);

  // Report exact visible interactive hit-boxes to Rust via ResizeObserver + state triggers
  // (Pearl is pinned to a fixed left anchor so it NEVER jumps left/right when bar or slip opens/closes!)
  useEffect(() => {
    if (!isTauriRuntime()) return;
    const reportHitRects = () => {
      const rects: Array<{ x: number; y: number; w: number; h: number; is_circle?: boolean }> = [];
      if (orbWrapRef.current) {
        const r = orbWrapRef.current.getBoundingClientRect();
        if (r.width > 0 && r.height > 0) {
          // Exact 84px circle around the visible glowing Pearl + rim (zero miss, zero blocking outside!)
          const d = 84;
          rects.push({
            x: r.left + (r.width - d) * 0.5,
            y: r.top + (r.height - d) * 0.5,
            w: d,
            h: d,
            is_circle: true,
          });
        }
      }
      if (barOpen && barWrapRef.current) {
        const r = barWrapRef.current.getBoundingClientRect();
        if (r.width > 4 && r.height > 4) {
          rects.push({ x: r.left, y: r.top, w: r.width, h: r.height });
        }
      }
      if (isActive && textCardRef.current) {
        const r = textCardRef.current.getBoundingClientRect();
        if (r.width > 4 && r.height > 4) {
          rects.push({ x: r.left, y: r.top, w: r.width, h: r.height });
        }
      }
      if (!isActive && !barOpen && (firstRunTip || lastError) && onboardRef.current) {
        const r = onboardRef.current.getBoundingClientRect();
        if (r.width > 4 && r.height > 4) {
          rects.push({ x: r.left, y: r.top, w: r.width, h: r.height });
        }
      }
      invoke("set_hit_rects", { rects }).catch(() => {});
    };

    reportHitRects();
    const ro = new ResizeObserver(reportHitRects);
    if (orbWrapRef.current) ro.observe(orbWrapRef.current);
    if (rightColRef.current) ro.observe(rightColRef.current);
    const t1 = window.setTimeout(reportHitRects, 120);
    const t2 = window.setTimeout(reportHitRects, 360);
    const t3 = window.setTimeout(reportHitRects, 650);
    return () => {
      ro.disconnect();
      window.clearTimeout(t1);
      window.clearTimeout(t2);
      window.clearTimeout(t3);
    };
  }, [phase, isActive, barOpen, moreOpen, firstRunTip, lastError, translationText]);

  // Event-Driven Dual-Mode Scheduler (60fps rAF when active -> 8fps setTimeout calm -> 3fps setTimeout doze = ~0% GPU/CPU!)
  useEffect(() => {
    let raf = 0;
    let timer = 0;
    let disposed = false;
    let lastFrameAt = performance.now();

    const scheduleNext = (delayMs: number) => {
      if (disposed) return;
      if (delayMs <= 0) {
        raf = requestAnimationFrame(render);
      } else {
        timer = window.setTimeout(render, delayMs);
      }
    };

    const wakeNow = () => {
      if (disposed) return;
      if (timer) {
        window.clearTimeout(timer);
        timer = 0;
        if (!raf) raf = requestAnimationFrame(render);
      }
    };
    wakeRenderRef.current = wakeNow;

    const render = () => {
      raf = 0;
      timer = 0;
      if (disposed) return;
      const now = performance.now();
      const dt = Math.min(0.05, Math.max(0.004, (now - lastFrameAt) / 1000));
      lastFrameAt = now;
      const store = useAppStore.getState();
      const p = phys.current;

      const gazeSettling =
        p.expr !== "doze" && Math.hypot(p.targetGx - p.gx, p.targetGy - p.gy) > 0.15;
      const isHighActivity =
        store.phase !== "idle" ||
        cursorNearRef.current ||
        p.particles.length > 0 ||
        p.flyingSpark !== null ||
        Math.abs(p.hopY) > 0.15 ||
        Math.abs(p.hopV) > 0.15 ||
        p.blushAlpha > 0.02 ||
        (p.expr !== "doze" && p.blink > 0.05) ||
        (p.expr !== "normal" && p.expr !== "doze") ||
        now - p.lastActivity < 900;

      // 60fps ONLY when active/near/animating | 24fps gentle gaze settle | 6fps calm | 1.5fps doze (~0% GPU/CPU!)
      const nextDelay = isHighActivity
        ? 0
        : gazeSettling
          ? 42
          : p.expr === "doze"
            ? 650
            : 165;

      const t = now * 0.001;
      const talking = store.phase === "listening";

      if (store.phase === "idle" && p.expr === "normal" && now - p.lastActivity > 14000) {
        p.expr = "doze";
      }

      p.petAccum *= 0.985;
      if (p.petAccum < 0.35 && p.expr === "blush") p.expr = "normal";
      if (p.expr !== "blush") p.blushAlpha *= 0.92;

      const targetE = talking ? Math.max(0.18, store.energy) : 0.05;
      p.smoothEnergy += (targetE - p.smoothEnergy) * (talking ? 0.32 : 0.1);

      for (let i = 0; i < N_VERTS; i++) {
        const prev = p.verts[(i - 1 + N_VERTS) % N_VERTS].r;
        const next = p.verts[(i + 1) % N_VERTS].r;
        const band = store.spectrum[i] ?? 0.06;
        const drive = talking
          ? Math.sin(t * 9.0 + i * 1.15) * (0.45 + band * 1.35) * p.smoothEnergy
          : Math.sin(t * (p.expr === "doze" ? 1.1 : 2.0) + i * 0.8) * 0.14;
        const force = -0.18 * p.verts[i].r + 0.08 * (prev + next - 2 * p.verts[i].r) + drive * 0.42;
        p.verts[i].v = (p.verts[i].v + force) * 0.84;
      }
      for (let i = 0; i < N_VERTS; i++) p.verts[i].r += p.verts[i].v;

      p.hopV += 0.42;
      p.hopY += p.hopV;
      if (p.hopY > 0) {
        if (p.hopV > 2.2) {
          impulseRing(Math.PI / 2, -3.4);
          impulseRing(0, 2.3);
          impulseRing(Math.PI, 2.3);
        }
        p.hopY = 0;
        p.hopV *= -0.34;
        if (Math.abs(p.hopV) < 0.4) p.hopV = 0;
      }
      p.nodOffset *= 0.86;
      p.recoilX *= 0.86;
      p.recoilY *= 0.86;

      // Occasional organic sleepy yawn right before dozing!
      if (store.phase === "idle" && p.expr === "normal" && now > p.nextYawn && now - p.lastActivity > 9000) {
        p.expr = "yawn";
        p.yawnUntil = now + 1500;
        p.nextYawn = now + 26000 + Math.random() * 14000;
      }
      if (p.expr === "yawn" && now > p.yawnUntil) {
        p.expr = "normal";
      }

      if (p.expr === "doze") {
        p.blink = 0;
      } else {
        if (now > p.nextBlink) {
          p.blink = 1;
          if (p.doubleBlinkPending) {
            p.doubleBlinkPending = false;
            p.nextBlink = now + 2600 + Math.random() * 3400;
          } else if (Math.random() < 0.28) {
            // Lively natural double-blink!
            p.doubleBlinkPending = true;
            p.nextBlink = now + 150;
          } else {
            p.nextBlink = now + 2400 + Math.random() * 3200;
          }
        }
        p.blink *= 0.76;
      }

      // Curious idle daydream micro-glances when mouse rests still
      if (store.phase === "idle" && p.expr === "normal" && now - p.lastCursorMove > 4200 && now > p.nextGlance) {
        p.glanceX = (Math.random() < 0.5 ? -1 : 1) * (4.5 + Math.random() * 3.5);
        p.glanceY = -3.2 + Math.random() * 4.0;
        p.glanceUntil = now + 1700 + Math.random() * 1100;
        p.nextGlance = p.glanceUntil + 3200 + Math.random() * 3600;
      }

      // Compute organic gaze target: read-along with user when hovering slip, lean right when talking, else cursor/daydream
      let desiredGx = p.targetGx;
      let desiredGy = p.targetGy;
      if (hoverSlipRef.current && store.phase === "committed") {
        desiredGx = 8.6;
        desiredGy = 0.6;
      } else if (talking) {
        desiredGx = 6.2;
        desiredGy = -p.smoothEnergy * 2.2;
      } else if (now < p.glanceUntil) {
        desiredGx = p.glanceX;
        desiredGy = p.glanceY;
      }

      // Frame-rate-independent exponential spring gaze interpolation (identically silky on 60/120/144Hz!)
      const gazeAlpha = 1 - Math.exp(-16 * dt);
      p.gx += (desiredGx - p.gx) * gazeAlpha;
      p.gy += (desiredGy - p.gy) * gazeAlpha;

      const dpr = window.devicePixelRatio || 1;
      const pal = darkRef.current ? PALETTES.dark : PALETTES.light;

      // 1. Living Moonstone / Black Opal Gem Canvas
      const c = spiritCanvasRef.current;
      if (c) {
        const cw = 114;
        const ch = 114;
        // CRITICAL: Always compare rounded integer dimensions! Otherwise 125%/150% DPI (114*1.25=142.5) reallocates GPU texture EVERY frame!
        const targetW = Math.round(cw * dpr);
        const targetH = Math.round(ch * dpr);
        if (c.width !== targetW || c.height !== targetH) {
          c.width = targetW;
          c.height = targetH;
        }
        const ctx = c.getContext("2d");
        if (ctx) {
          ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
          ctx.clearRect(0, 0, cw, ch);

          // Subtle physical head-lean toward cursor / toward dialogue slip while speaking!
          const speakLean = talking ? 3.2 : hoverSlipRef.current && store.phase === "committed" ? 2.4 : 0;
          const leanX = p.expr === "doze" ? 0 : p.gx * 0.22 + speakLean + p.recoilX;
          const leanY = p.expr === "doze" ? 0 : p.gy * 0.18 + p.recoilY;
          const cx = cw / 2 + leanX;
          const dozeBreath = p.expr === "doze" ? Math.sin(t * 1.15) * 1.4 : p.expr === "yawn" ? 1.8 : 0;
          const cy =
            ch / 2 +
            leanY +
            p.hopY * 0.35 +
            (store.phase === "idle" ? Math.sin(t * 1.9) * 2.1 : 0);
          const baseR = 27.5 + dozeBreath * 0.55 + p.smoothEnergy * 5.2;

          // Ground Caustic Pool (drawn right inside small 114x114 canvas so huge 600x290 fxCanvas stays 100% idle!)
          const elev = Math.max(0.5, 1 + p.hopY / 80);
          const cRx = (26 + p.smoothEnergy * 6) * elev;
          const cRy = 7.2 * elev;
          ctx.save();
          ctx.translate(cw / 2, ch / 2 + 39);
          ctx.scale(1, cRy / cRx);
          const cg = ctx.createRadialGradient(0, 0, 1, 0, 0, cRx);
          cg.addColorStop(0, pal.caustic[0]);
          cg.addColorStop(0.6, pal.caustic[1]);
          cg.addColorStop(1, "rgba(0,0,0,0)");
          ctx.fillStyle = cg;
          ctx.beginPath();
          ctx.arc(0, 0, cRx, 0, Math.PI * 2);
          ctx.fill();
          ctx.restore();

          // Caustic Halo
          const halo = ctx.createRadialGradient(cx, cy, baseR * 0.3, cx, cy, baseR * 1.78);
          halo.addColorStop(0, pal.caustic[0]);
          halo.addColorStop(0.55, pal.caustic[1]);
          halo.addColorStop(1, "rgba(255,255,255,0)");
          ctx.fillStyle = halo;
          ctx.beginPath();
          ctx.arc(cx, cy, baseR * 1.78, 0, Math.PI * 2);
          ctx.fill();

          // Tilted Crystal Saturn Rings when speaking
          if (talking || p.smoothEnergy > 0.16) {
            for (let rIdx = 0; rIdx < 2; rIdx++) {
              ctx.save();
              ctx.translate(cx, cy);
              ctx.rotate(t * (rIdx === 0 ? 1.15 : -0.82) + rIdx * 0.9);
              ctx.strokeStyle = pal.ring;
              ctx.lineWidth = 1.15;
              ctx.beginPath();
              ctx.ellipse(
                0,
                0,
                baseR + 7 + rIdx * 4 + p.smoothEnergy * 4.5,
                baseR * 0.42 + rIdx * 3,
                0,
                0,
                Math.PI * 2
              );
              ctx.stroke();
              ctx.restore();
            }
          }

          const pts: { x: number; y: number }[] = [];
          for (let i = 0; i < N_VERTS; i++) {
            const a = (i / N_VERTS) * Math.PI * 2;
            const rad = baseR + p.verts[i].r;
            pts.push({ x: cx + Math.cos(a) * rad, y: cy + Math.sin(a) * rad });
          }
          const traceBlob = () => {
            ctx.beginPath();
            for (let i = 0; i < N_VERTS; i++) {
              const p0 = pts[i];
              const p1 = pts[(i + 1) % N_VERTS];
              const mx = (p0.x + p1.x) / 2;
              const my = (p0.y + p1.y) / 2;
              if (i === 0) {
                const pPrev = pts[N_VERTS - 1];
                ctx.moveTo((pPrev.x + p0.x) / 2, (pPrev.y + p0.y) / 2);
              }
              ctx.quadraticCurveTo(p0.x, p0.y, mx, my);
            }
            ctx.closePath();
          };

          ctx.save();
          traceBlob();
          ctx.clip();

          const bg = ctx.createRadialGradient(
            cx - baseR * 0.32 + p.gx * 0.35,
            cy - baseR * 0.36 + p.gy * 0.35,
            baseR * 0.08,
            cx,
            cy,
            baseR * 1.25
          );
          bg.addColorStop(0, pal.base[0]);
          bg.addColorStop(0.48, pal.base[1]);
          bg.addColorStop(0.84, pal.base[2]);
          bg.addColorStop(1, pal.base[3]);
          ctx.fillStyle = bg;
          ctx.fillRect(0, 0, cw, ch);

          pal.blobs.forEach((col, i) => {
            const ang = t * (talking ? 2.3 + i * 0.5 : 0.72 + i * 0.28) + i * 1.6;
            const dist = baseR * (0.28 + p.smoothEnergy * 0.24);
            const bx = cx + p.gx * 0.72 + Math.cos(ang) * dist;
            const by = cy + p.gy * 0.72 + Math.sin(ang * 1.25) * dist;
            const rg = ctx.createRadialGradient(bx, by, 1, bx, by, baseR * 0.95);
            rg.addColorStop(0, col);
            rg.addColorStop(1, "rgba(255,255,255,0)");
            ctx.fillStyle = rg;
            ctx.beginPath();
            ctx.arc(bx, by, baseR * 0.95, 0, Math.PI * 2);
            ctx.fill();
          });

          if (p.blushAlpha > 0.02) {
            const bl = ctx.createRadialGradient(cx, cy + 4, 2, cx, cy + 4, baseR * 0.88);
            bl.addColorStop(0, `rgba(244, 152, 142, ${(p.blushAlpha * 0.65).toFixed(2)})`);
            bl.addColorStop(1, "rgba(244, 152, 142, 0)");
            ctx.fillStyle = bl;
            ctx.fillRect(0, 0, cw, ch);
          }

          const spec1 = ctx.createRadialGradient(
            cx - baseR * 0.36,
            cy - baseR * 0.4,
            0.5,
            cx - baseR * 0.3,
            cy - baseR * 0.32,
            baseR * 0.55
          );
          spec1.addColorStop(0, darkRef.current ? "rgba(255,255,255,0.68)" : "rgba(255,255,255,0.96)");
          spec1.addColorStop(0.45, darkRef.current ? "rgba(200,240,255,0.18)" : "rgba(255,255,255,0.32)");
          spec1.addColorStop(1, "rgba(255,255,255,0)");
          ctx.fillStyle = spec1;
          ctx.beginPath();
          ctx.arc(cx - baseR * 0.3, cy - baseR * 0.32, baseR * 0.55, 0, Math.PI * 2);
          ctx.fill();

          const bounce = ctx.createRadialGradient(
            cx + baseR * 0.38,
            cy + baseR * 0.42,
            1,
            cx + baseR * 0.35,
            cy + baseR * 0.38,
            baseR * 0.46
          );
          bounce.addColorStop(0, darkRef.current ? "rgba(220, 226, 236, 0.20)" : "rgba(255, 244, 224, 0.44)");
          bounce.addColorStop(1, "rgba(255, 244, 224, 0)");
          ctx.fillStyle = bounce;
          ctx.beginPath();
          ctx.arc(cx + baseR * 0.35, cy + baseR * 0.38, baseR * 0.46, 0, Math.PI * 2);
          ctx.fill();

          // WHOLE-SCREEN CURSOR-TRACKING EXPRESSIVE SPIRIT EYES!
          if (store.config.eyes_enabled) {
            const ex = cx + p.gx * 0.85;
            const ey = cy + p.gy * 0.72 + p.nodOffset;
            ctx.save();
            ctx.strokeStyle = pal.eye;
            ctx.fillStyle = pal.eye;
            ctx.lineCap = "round";
            ctx.lineWidth = 1.9;

            if (p.expr === "check") {
              ctx.strokeStyle = darkRef.current ? "#f4f4f5" : "#16a34a";
              ctx.lineWidth = 2.4;
              ctx.beginPath();
              ctx.moveTo(ex - 6, ey + 0.5);
              ctx.lineTo(ex - 1.5, ey + 5);
              ctx.lineTo(ex + 7, ey - 4.5);
              ctx.stroke();
            } else if (p.expr === "wink") {
              // Playful asymmetric wink (> ◉)
              ctx.beginPath();
              ctx.moveTo(ex - 8.2, ey - 1.8);
              ctx.lineTo(ex - 3.6, ey + 0.4);
              ctx.lineTo(ex - 8.2, ey + 2.4);
              ctx.stroke();
              ctx.beginPath();
              ctx.ellipse(ex + 5.8, ey, 2.5, 4.7, 0, 0, Math.PI * 2);
              ctx.fill();
            } else if (p.expr === "dizzy") {
              // Secret 5-poke cute spinning mini-rings!
              [-5.8, 5.8].forEach((dx, idx) => {
                ctx.save();
                ctx.translate(ex + dx, ey);
                ctx.rotate(t * (idx === 0 ? 9 : -9));
                ctx.lineWidth = 1.5;
                ctx.beginPath();
                ctx.arc(0, 0, 3.3, 0.2, Math.PI * 1.65);
                ctx.stroke();
                ctx.beginPath();
                ctx.arc(0, 0, 1.3, 0, Math.PI * 2);
                ctx.fill();
                ctx.restore();
              });
            } else if (p.expr === "yawn") {
              // Sleepy soft stretched blink + tiny delicate yawn oval
              [-5.8, 5.8].forEach((dx) => {
                ctx.beginPath();
                ctx.arc(ex + dx, ey - 0.8, 3.0, Math.PI * 0.15, Math.PI * 0.85);
                ctx.stroke();
              });
              ctx.lineWidth = 1.4;
              ctx.beginPath();
              ctx.ellipse(ex, ey + 5.8, 2.2, 2.8, 0, 0, Math.PI * 2);
              ctx.stroke();
            } else if (p.expr === "happy" || p.expr === "excited" || p.expr === "blush") {
              [-5.8, 5.8].forEach((dx) => {
                ctx.beginPath();
                ctx.arc(ex + dx, ey + 1.6, 3.3, Math.PI * 1.15, Math.PI * 1.85);
                ctx.stroke();
              });
            } else if (p.expr === "doze") {
              [-5.8, 5.8].forEach((dx) => {
                ctx.beginPath();
                ctx.arc(ex + dx, ey - 0.5, 3.1, Math.PI * 0.15, Math.PI * 0.85);
                ctx.stroke();
              });
            } else {
              const gazeMag = Math.min(1, Math.hypot(p.gx, p.gy) / 10);
              const eyeH = Math.max(
                0.8,
                (p.expr === "listening" ? 5.1 : 4.4) * (1 - p.blink * 0.88)
              );
              const eyeW = (p.expr === "listening" ? 2.6 : 2.35) * (1 - gazeMag * 0.12);
              [-5.8, 5.8].forEach((dx) => {
                ctx.beginPath();
                ctx.ellipse(ex + dx, ey, eyeW, eyeH, 0, 0, Math.PI * 2);
                ctx.fill();
                if (eyeH > 2.2 && !darkRef.current) {
                  ctx.fillStyle = "rgba(255,255,255,0.92)";
                  ctx.beginPath();
                  ctx.arc(ex + dx - 0.5 + p.gx * 0.08, ey - 1.1 + p.gy * 0.06, 0.85, 0, Math.PI * 2);
                  ctx.fill();
                  ctx.fillStyle = pal.eye;
                }
              });
            }
            ctx.restore();
          }
          ctx.restore();

          // Fresnel Rim
          const rimGrad = ctx.createLinearGradient(
            cx - baseR + p.gx * 2,
            cy - baseR + p.gy * 2,
            cx + baseR - p.gx * 2,
            cy + baseR - p.gy * 2
          );
          rimGrad.addColorStop(0, darkRef.current ? pal.fresnel[0] : "rgba(255, 255, 255, 0.94)");
          rimGrad.addColorStop(0.5, pal.fresnel[1]);
          rimGrad.addColorStop(1, pal.fresnel[2]);
          traceBlob();
          ctx.strokeStyle = rimGrad;
          ctx.lineWidth = darkRef.current ? 1.25 : 1.35;
          ctx.stroke();

          // Subtle metallic silver ambient specks around dark Titanium Charcoal pearl
          if (darkRef.current) {
            for (let spIdx = 0; spIdx < 4; spIdx++) {
              const pa = t * (0.65 + spIdx * 0.18) + spIdx * 1.6;
              const pr = baseR * (1.20 + 0.10 * Math.sin(t * 1.6 + spIdx) + p.smoothEnergy * 0.22);
              ctx.fillStyle = "rgba(226, 230, 238, 0.55)";
              ctx.beginPath();
              ctx.arc(cx + Math.cos(pa) * pr, cy + Math.sin(pa) * pr, 1.15 + (spIdx % 2) * 0.45, 0, Math.PI * 2);
              ctx.fill();
            }
          }

          if (p.expr === "doze") {
            const by = cy - baseR - 4 - ((t * 14) % 16);
            const alpha = 1 - ((t * 14) % 16) / 16;
            ctx.fillStyle = `rgba(255,255,255,${(alpha * 0.85).toFixed(2)})`;
            ctx.beginPath();
            ctx.arc(cx + 12, by, 2.2 * alpha + 1, 0, Math.PI * 2);
            ctx.fill();
          }
        }
      }

      // 2. Stage FX Canvas (ONLY touched when flying spark or stardust particles exist — 0 GPU repaints at idle!)
      const hasFx = p.flyingSpark !== null || p.particles.length > 0;
      const fxc = fxCanvasRef.current;
      const stg = stageRef.current;
      if (fxc && stg && (hasFx || fxDirtyRef.current)) {
        const sw = stg.clientWidth;
        const sh = stg.clientHeight;
        if (sw > 0 && sh > 0) {
          if (fxc.width !== Math.round(sw * dpr) || fxc.height !== Math.round(sh * dpr)) {
            fxc.width = Math.round(sw * dpr);
            fxc.height = Math.round(sh * dpr);
          }
          const fctx = fxc.getContext("2d");
          if (fctx) {
            fctx.setTransform(dpr, 0, 0, dpr, 0, 0);
            fctx.clearRect(0, 0, sw, sh);

            if (p.flyingSpark) {
              const fs = p.flyingSpark;
              fs.t += 0.085;
              const u = Math.min(1, fs.t);
              const mx = (fs.sx + fs.ex) / 2;
              const my = Math.min(fs.sy, fs.ey) - 42;
              const px = (1 - u) * (1 - u) * fs.sx + 2 * (1 - u) * u * mx + u * u * fs.ex;
              const py = (1 - u) * (1 - u) * fs.sy + 2 * (1 - u) * u * my + u * u * fs.ey;
              fctx.save();
              fctx.shadowColor = fs.color;
              fctx.shadowBlur = 16;
              fctx.fillStyle = "#ffffff";
              fctx.beginPath();
              fctx.arc(px, py, 4.2 * (1 - u * 0.35), 0, Math.PI * 2);
              fctx.fill();
              fctx.restore();
              spawnSparks(px, py, 1, 0.35, fs.color);
              if (u >= 1) {
                spawnSparks(fs.ex, fs.ey, 12, 1.0);
                p.flyingSpark = null;
              }
            }

            for (let i = p.particles.length - 1; i >= 0; i--) {
              const pt = p.particles[i];
              pt.x += pt.vx;
              pt.y += pt.vy;
              pt.vx *= 0.95;
              pt.vy *= 0.95;
              pt.life -= 0.026;
              if (pt.life <= 0) {
                p.particles.splice(i, 1);
                continue;
              }
              fctx.save();
              fctx.globalAlpha = pt.life;
              fctx.fillStyle = pt.color;
              fctx.beginPath();
              fctx.arc(pt.x, pt.y, pt.size * pt.life, 0, Math.PI * 2);
              fctx.fill();
              fctx.restore();
            }
            fxDirtyRef.current = p.flyingSpark !== null || p.particles.length > 0;
          }
        }
      }

      // 3. Silky 60fps 3-Strand Liquid Harmonic Light-Strings (Leading Wave inside Slip!)
      const wc = waveCanvasRef.current;
      if (wc && store.phase === "listening") {
        const ww = 38;
        const wh = 22;
        if (wc.width !== Math.round(ww * dpr) || wc.height !== Math.round(wh * dpr)) {
          wc.width = Math.round(ww * dpr);
          wc.height = Math.round(wh * dpr);
        }
        const wctx = wc.getContext("2d");
        if (wctx) {
          wctx.setTransform(dpr, 0, 0, dpr, 0, 0);
          wctx.clearRect(0, 0, ww, wh);
          const isPrompt = store.recordingMode === "prompt";
          const amp = 2.0 + p.smoothEnergy * 7.6;
          const midY = wh / 2;

          // Three silk harmonic strings vibrating in liquid phase
          [
            {
              col: isPrompt ? "rgba(218, 146, 62, 0.94)" : pal.waveA,
              freq: 10.2,
              spd: 6.6,
              phase: 0,
              w: 1.55,
              mul: 1.0,
            },
            {
              col: isPrompt ? "rgba(244, 198, 120, 0.68)" : pal.waveB,
              freq: 7.4,
              spd: -4.8,
              phase: 1.8,
              w: 1.1,
              mul: 0.72,
            },
            {
              col: isPrompt
                ? "rgba(244, 214, 160, 0.38)"
                : darkRef.current
                  ? "rgba(255, 255, 255, 0.30)"
                  : "rgba(180, 196, 224, 0.45)",
              freq: 14.0,
              spd: 8.4,
              phase: 3.1,
              w: 0.8,
              mul: 0.45,
            },
          ].forEach((L) => {
            wctx.beginPath();
            for (let x = 0; x <= ww; x += 1) {
              const nx = x / ww;
              const env = Math.sin(nx * Math.PI);
              const envSmooth = env * env;
              const y =
                midY +
                Math.sin(nx * L.freq - t * L.spd + L.phase) * amp * L.mul * envSmooth;
              if (x === 0) wctx.moveTo(x, y);
              else wctx.lineTo(x, y);
            }
            wctx.strokeStyle = L.col;
            wctx.lineWidth = L.w;
            wctx.lineCap = "round";
            wctx.stroke();
          });

          // Tiny luminous pearl-bead riding along the crest of the primary wave!
          const bx = ww * (0.28 + 0.44 * (0.5 + 0.5 * Math.sin(t * 2.8)));
          const bnx = bx / ww;
          const benv = Math.sin(bnx * Math.PI);
          const by = midY + Math.sin(bnx * 10.2 - t * 6.6) * amp * benv * benv;
          wctx.fillStyle = darkRef.current ? "#ffffff" : "#4b5563";
          wctx.beginPath();
          wctx.arc(bx, by, 1.5, 0, Math.PI * 2);
          wctx.fill();
        }
      }

      // 4. Living Ambient Silk-Mist Flowing Gently BEHIND Typography Inside the Dialogue Slip!
      const ssc = silkSlipCanvasRef.current;
      if (ssc && store.phase !== "idle" && ssc.clientWidth > 0) {
        const sw = ssc.clientWidth;
        const sh = ssc.clientHeight;
        if (ssc.width !== Math.round(sw * dpr) || ssc.height !== Math.round(sh * dpr)) {
          ssc.width = Math.round(sw * dpr);
          ssc.height = Math.round(sh * dpr);
        }
        const sctx = ssc.getContext("2d");
        if (sctx) {
          sctx.setTransform(dpr, 0, 0, dpr, 0, 0);
          sctx.clearRect(0, 0, sw, sh);
          const mistCols = darkRef.current
            ? ["rgba(255, 255, 255, 0.06)", "rgba(186, 198, 218, 0.045)"]
            : ["rgba(148, 178, 224, 0.11)", "rgba(232, 198, 180, 0.11)"];
          mistCols.forEach((col, i) => {
            sctx.beginPath();
            const amp = (talking ? sh * 0.26 * p.smoothEnergy : 3.2) * (1 - i * 0.3);
            const baseY = sh * (0.58 + i * 0.14);
            for (let x = 0; x <= sw; x += 4) {
              const nx = x / sw;
              const env = Math.sin(nx * Math.PI);
              const y = baseY + Math.sin(nx * (5.2 + i * 2.4) - t * (2.2 + i * 0.9)) * amp * env;
              if (x === 0) sctx.moveTo(x, y);
              else sctx.lineTo(x, y);
            }
            sctx.strokeStyle = col;
            sctx.lineWidth = talking ? 2.2 : 1.3;
            sctx.stroke();
          });
        }
      }

      scheduleNext(nextDelay);
    };

    raf = requestAnimationFrame(render);
    return () => {
      disposed = true;
      wakeRenderRef.current = null;
      if (raf) cancelAnimationFrame(raf);
      if (timer) window.clearTimeout(timer);
    };
  }, []);

  const dragStartRef = useRef<{ x: number; y: number; dragged: boolean } | null>(null);

  const handleStageMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const stg = stageRef.current;
    if (!stg) return;
    const sr = stg.getBoundingClientRect();
    const p = phys.current;
    p.targetGx = ((e.clientX - sr.left) / sr.width - 0.5) * 12;
    p.targetGy = ((e.clientY - sr.top) / sr.height - 0.5) * 10;

    if (orbWrapRef.current) {
      const or = orbWrapRef.current.getBoundingClientRect();
      const ocx = or.left + or.width / 2;
      const ocy = or.top + or.height / 2;
      const dist = Math.hypot(e.clientX - ocx, e.clientY - ocy);
      const speed = Math.hypot(e.clientX - p.lastMx, e.clientY - p.lastMy);

      if (dist < 62) {
        p.lastActivity = performance.now();
        if (p.expr === "doze") {
          p.expr = "normal";
          p.hopV = -3.2;
          tactileSound.drop(1.22);
        }
        if (speed > 7) {
          const ang = Math.atan2(e.clientY - ocy, e.clientX - ocx);
          impulseRing(ang, -Math.min(3.8, speed * 0.14));
          // Gentle wind recoil away from fast swipe!
          p.recoilX = Math.max(-5, Math.min(5, -Math.cos(ang) * Math.min(4.5, speed * 0.18)));
          p.recoilY = Math.max(-5, Math.min(5, -Math.sin(ang) * Math.min(4.5, speed * 0.18)));
          p.petAccum = Math.max(0, p.petAccum - 0.15);
          if (speed > 16 && Math.random() < 0.35) {
            spawnSparks(e.clientX - sr.left, e.clientY - sr.top, 2, 0.65);
          }
        } else if (speed > 0.6 && speed <= 7 && dist < 38 && phase === "idle") {
          p.petAccum = Math.min(1, p.petAccum + 0.06);
          if (p.petAccum > 0.65) {
            p.expr = "blush";
            p.blushAlpha = Math.min(1, p.blushAlpha + 0.12);
            const now = performance.now();
            if (now - p.lastPetSfx > 750) {
              p.lastPetSfx = now;
              tactileSound.purr();
              spawnSparks(or.left - sr.left + or.width / 2, or.top - sr.top + 26, 4, 0.7, "#f7b2a6");
            }
          }
        }
      }
    }
    p.lastMx = e.clientX;
    p.lastMy = e.clientY;
  };

  const handleOrbPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if ((e.target as HTMLElement).closest(".sat-btn")) return;
    if (e.button !== 0) return;
    dragStartRef.current = { x: e.clientX, y: e.clientY, dragged: false };
  };

  const handleOrbPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!dragStartRef.current) return;
    const d = Math.hypot(e.clientX - dragStartRef.current.x, e.clientY - dragStartRef.current.y);
    if (d > 5 && !dragStartRef.current.dragged) {
      dragStartRef.current.dragged = true;
      // Native Win32 120Hz drag handles Windows desktop directly; macOS & browser preview use startWindowDrag()
      if (!isTauriRuntime() || IS_MAC) {
        startWindowDrag();
      }
    }
  };

  const handleOrbPointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    const info = dragStartRef.current;
    dragStartRef.current = null;
    if (!info || info.dragged) return;

    const p = phys.current;
    const now = performance.now();
    p.pokeCount = now - p.lastPokeTime < 850 ? p.pokeCount + 1 : 1;
    p.lastPokeTime = now;

    if (orbWrapRef.current && stageRef.current) {
      const or = orbWrapRef.current.getBoundingClientRect();
      const sr = stageRef.current.getBoundingClientRect();
      const ang = Math.atan2(e.clientY - (or.top + or.height / 2), e.clientX - (or.left + or.width / 2));
      impulseRing(ang, -5.2);
      impulseRing(ang + Math.PI / 2, 3.4);
      impulseRing(ang - Math.PI / 2, 3.4);
      const sx = or.left - sr.left + or.width / 2;
      const sy = or.top - sr.top + or.height / 2;

      if (p.pokeCount >= 5) {
        // Secret 5-poke dizzy-blush wobble easter egg!
        tactileSound.clink(5);
        p.expr = "dizzy";
        p.blushAlpha = 0.95;
        p.recoilX = 4.5;
        spawnSparks(sx, sy, 16, 1.2, "#f7b2a6");
        for (let i = 0; i < N_VERTS; i++) p.verts[i].v += (i % 2 === 0 ? 5.0 : -4.2);
        p.pokeCount = 0;
        setTimeout(() => {
          if (useAppStore.getState().phase === "idle" && phys.current.expr === "dizzy") {
            phys.current.expr = "normal";
          }
        }, 1650);
      } else if (p.pokeCount === 3) {
        // 3-poke joyous spring jump + harp arpeggio + stardust!
        tactileSound.harp();
        p.hopV = -8.2;
        p.expr = "excited";
        spawnSparks(sx, sy, 22, 1.45);
        for (let i = 0; i < N_VERTS; i++) p.verts[i].v += i % 2 === 0 ? 4.2 : -2.1;
        setTimeout(() => {
          if (useAppStore.getState().phase === "idle" && phys.current.expr === "excited") {
            phys.current.expr = "normal";
          }
        }, 1200);
      } else if (p.pokeCount === 2) {
        // 2-poke playful wink!
        tactileSound.drop(1.24);
        p.hopV = -2.6;
        p.expr = "wink";
        spawnSparks(sx, sy, 8, 0.95);
        setTimeout(() => {
          if (useAppStore.getState().phase === "idle" && phys.current.expr === "wink") {
            phys.current.expr = "normal";
          }
        }, 850);
      } else {
        // 1-poke happy smile!
        tactileSound.drop(1.06);
        p.expr = "happy";
        spawnSparks(sx, sy, 6, 0.85);
        setTimeout(() => {
          if (useAppStore.getState().phase === "idle" && phys.current.expr === "happy") {
            phys.current.expr = "normal";
          }
        }, 720);
      }
    }
  };

  const handleCardSpecular = (e: React.PointerEvent<HTMLDivElement>) => {
    const r = e.currentTarget.getBoundingClientRect();
    e.currentTarget.style.setProperty("--mx", `${e.clientX - r.left}px`);
    e.currentTarget.style.setProperty("--my", `${e.clientY - r.top}px`);
  };

  const handleCopyWithRipple = async (
    e: React.MouseEvent<HTMLElement>,
    text: string,
    label = "已复制"
  ) => {
    e.stopPropagation();
    if (!text) return;
    tactileSound.chime();
    await copyTextNoFocus(text);
    const card = textCardRef.current;
    if (card) {
      const r = card.getBoundingClientRect();
      setCopyRipple({ id: Date.now(), x: e.clientX - r.left, y: e.clientY - r.top });
    }
    // Delighted pearl reaction: happy wink + celebratory micro-hop + stardust!
    const p = phys.current;
    p.hopV = -3.6;
    p.expr = "happy";
    if (stageRef.current) {
      const sr = stageRef.current.getBoundingClientRect();
      // 5 stardust motes bloom right from the user's click spot!
      spawnSparks(e.clientX - sr.left, e.clientY - sr.top, 6, 0.9);
      if (orbWrapRef.current) {
        const or = orbWrapRef.current.getBoundingClientRect();
        spawnSparks(or.left - sr.left + or.width / 2, or.top - sr.top + or.height / 2, 7, 0.9);
      }
    }
    setTimeout(() => {
      if (phys.current.expr === "happy") phys.current.expr = "normal";
    }, 880);

    setCopiedLabel(label);
    setTimeout(() => setCopiedLabel(null), 1150);
  };

  const displayZh = phase === "committed" ? finalText : partialText;
  const hasSecondary =
    phase === "committed" &&
    ((lastMode === "prompt" && Boolean(promptTip)) ||
      (lastMode !== "prompt" && config.enable_translation && Boolean(translationText)));

  // Auto-scroll horizontal live speech ticker to latest words (box NEVER expands!)
  useEffect(() => {
    if (tickerRef.current) {
      tickerRef.current.scrollLeft = tickerRef.current.scrollWidth;
    }
  }, [displayZh]);

  const toggleAutostart = async () => {
    const next = !autostart;
    tactileSound.tick();
    setAutostart(next);
    if (isTauriRuntime()) {
      await invoke("set_autostart", { enabled: next }).catch(() => {});
    }
  };

  const toggleBar = () => {
    tactileSound.drop(barOpen ? 0.86 : 1.18);
    phys.current.nodOffset = 3.5;
    setBarOpen((v) => !v);
    setMoreOpen(false);
  };

  const cycleHotkey = () => {
    tactileSound.tick();
    const idx = HOTKEY_OPTS.findIndex((k) => k.id === config.ptt_hotkey);
    const next = HOTKEY_OPTS[(idx + 1) % HOTKEY_OPTS.length];
    saveConfigToHost({ ptt_hotkey: next.id });
  };

  const currentKeyCap =
    HOTKEY_OPTS.find((k) => k.id === config.ptt_hotkey)?.cap ?? config.ptt_hotkey;

  return (
    <div
      ref={stageRef}
      onPointerMove={handleStageMove}
      className="relative w-full h-full flex items-center justify-start pl-[16px] overflow-visible"
    >
      <canvas ref={fxCanvasRef} className="pointer-events-none absolute inset-0 w-full h-full z-20" />

      <div className="relative z-10 flex items-center justify-start gap-2">
        {/* Living Pearl: Pinned to fixed anchor (NEVER jumps left/right!). Left-click = drag/play; RIGHT-CLICK = menu! */}
        <div
          ref={orbWrapRef}
          onPointerDown={handleOrbPointerDown}
          onPointerMove={handleOrbPointerMove}
          onPointerUp={handleOrbPointerUp}
          onContextMenu={(e) => {
            e.preventDefault();
            toggleBar();
          }}
          className="relative w-[114px] h-[114px] shrink-0 flex items-center justify-center cursor-grab active:cursor-grabbing"
        >
          <canvas ref={spiritCanvasRef} className="w-[114px] h-[114px]" />
        </div>

        {/* Right Side Column: Vivid Tactile Control Strip + Exclusive Living Silk Dialogue Slip */}
        <div ref={rightColRef} className="flex flex-col items-start gap-2">
          <AnimatePresence>
            {barOpen && (
              <motion.div
                ref={barWrapRef}
                initial={{ opacity: 0, width: 0, x: -16 }}
                animate={{ opacity: 1, width: "auto", x: 0 }}
                exit={{ opacity: 0, width: 0, x: -12 }}
                transition={{ type: "spring", stiffness: 360, damping: 28 }}
                className="overflow-visible flex flex-col items-start gap-1.5"
              >
                {/* Primary Vivid 40px Frosted Strip with Gliding Hover Spotlight Pill & Animated Micro-Icons */}
                <div
                  onPointerMove={handleCardSpecular}
                  onMouseLeave={() => setBarHover(null)}
                  className={`spec-host relative h-[40px] px-2 rounded-full flex items-center gap-0.5 text-[12px] whitespace-nowrap ${
                    dark ? "bar-glass-dark text-zinc-200" : "bar-glass-light text-[#1f1e1c]"
                  }`}
                >
                  <div className="spec-rim" />

                  {/* 1. Rotating Yin-Yang Pearl Skin Switch */}
                  <button
                    onMouseEnter={() => setBarHover("skin")}
                    onClick={() => {
                      tactileSound.drop(dark ? 1.16 : 0.92);
                      for (let i = 0; i < N_VERTS; i++) phys.current.verts[i].v += i % 2 === 0 ? 3.2 : -1.8;
                      saveConfigToHost({ skin: dark ? "moonstone" : "stark", palette: "moonstone" });
                    }}
                    className="relative z-10 h-[30px] px-2.5 rounded-full flex items-center gap-1.5 font-medium tracking-wide cursor-pointer"
                    title="切换皮肤"
                  >
                    {barHover === "skin" && (
                      <motion.span
                        layoutId="bar-hover-pill"
                        transition={{ type: "spring", stiffness: 460, damping: 32 }}
                        className={`absolute inset-0 rounded-full -z-10 ${
                          dark ? "bg-white/[0.10]" : "bg-black/[0.06]"
                        }`}
                      />
                    )}
                    <motion.span
                      animate={{ rotate: dark ? 180 : 0 }}
                      transition={{ type: "spring", stiffness: 300, damping: 22 }}
                      className="w-3 h-3 rounded-full border shrink-0"
                      style={{
                        background: dark
                          ? "linear-gradient(135deg, #3c404d 0%, #07080b 100%)"
                          : "linear-gradient(135deg, #ffffff 0%, #dcd4c8 100%)",
                        borderColor: dark ? "rgba(255,255,255,0.42)" : "rgba(28,25,22,0.18)",
                        boxShadow: dark
                          ? "inset 0 1px 1px rgba(255,255,255,0.35)"
                          : "inset 0 1px 1px #ffffff",
                      }}
                    />
                    <span>{dark ? "曜石" : "月光"}</span>
                  </button>

                  <span className={`w-[1px] h-3 mx-0.5 ${dark ? "bg-white/12" : "bg-black/10"}`} />

                  {/* 2. Living Mini-Eye Toggle (eyelid literally opens & shuts!) */}
                  <button
                    onMouseEnter={() => setBarHover("eyes")}
                    onClick={() => {
                      tactileSound.tick();
                      phys.current.blink = 1;
                      saveConfigToHost({ eyes_enabled: !config.eyes_enabled });
                    }}
                    className={`relative z-10 h-[30px] px-2.5 rounded-full flex items-center gap-1.5 cursor-pointer transition-colors ${
                      config.eyes_enabled
                        ? dark
                          ? "text-white"
                          : "text-[#1f1e1c]"
                        : dark
                          ? "text-zinc-500"
                          : "text-[#a09a90]"
                    }`}
                  >
                    {barHover === "eyes" && (
                      <motion.span
                        layoutId="bar-hover-pill"
                        transition={{ type: "spring", stiffness: 460, damping: 32 }}
                        className={`absolute inset-0 rounded-full -z-10 ${
                          dark ? "bg-white/[0.10]" : "bg-black/[0.06]"
                        }`}
                      />
                    )}
                    <svg viewBox="0 0 16 12" className="w-3.5 h-3 overflow-visible">
                      {config.eyes_enabled ? (
                        <>
                          <path
                            d="M1.5 6 C4 2, 12 2, 14.5 6 C12 10, 4 10, 1.5 6 Z"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="1.35"
                          />
                          <circle cx="8" cy="6" r="2" fill="currentColor" />
                        </>
                      ) : (
                        <path
                          d="M2 5.5 C5 9, 11 9, 14 5.5"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth="1.4"
                          strokeLinecap="round"
                        />
                      )}
                    </svg>
                    <span>灵瞳</span>
                  </button>

                  {/* 3. Bilingual Translation Toggle */}
                  <button
                    onMouseEnter={() => setBarHover("tr")}
                    onClick={() => {
                      tactileSound.tick();
                      saveConfigToHost({ enable_translation: !config.enable_translation });
                    }}
                    className={`relative z-10 h-[30px] px-2.5 rounded-full flex items-center gap-1.5 cursor-pointer transition-colors ${
                      config.enable_translation
                        ? dark
                          ? "text-white"
                          : "text-[#1f1e1c]"
                        : dark
                          ? "text-zinc-500"
                          : "text-[#a09a90]"
                    }`}
                  >
                    {barHover === "tr" && (
                      <motion.span
                        layoutId="bar-hover-pill"
                        transition={{ type: "spring", stiffness: 460, damping: 32 }}
                        className={`absolute inset-0 rounded-full -z-10 ${
                          dark ? "bg-white/[0.10]" : "bg-black/[0.06]"
                        }`}
                      />
                    )}
                    <span className="font-editorial italic text-[11px] leading-none opacity-85">
                      Aa
                    </span>
                    <span>译文</span>
                  </button>

                  {/* 4. Living 3-Bar Sound Toggle (playfully bounces on click!) */}
                  <button
                    onMouseEnter={() => setBarHover("sfx")}
                    onClick={() => {
                      const next = !config.sound_enabled;
                      saveConfigToHost({ sound_enabled: next });
                      setSoundBounceKey((k) => k + 1);
                      if (next) setTimeout(() => tactileSound.chime(), 25);
                    }}
                    className={`relative z-10 h-[30px] px-2.5 rounded-full flex items-center gap-1.5 cursor-pointer transition-colors ${
                      config.sound_enabled
                        ? dark
                          ? "text-white"
                          : "text-[#1f1e1c]"
                        : dark
                          ? "text-zinc-500"
                          : "text-[#a09a90]"
                    }`}
                  >
                    {barHover === "sfx" && (
                      <motion.span
                        layoutId="bar-hover-pill"
                        transition={{ type: "spring", stiffness: 460, damping: 32 }}
                        className={`absolute inset-0 rounded-full -z-10 ${
                          dark ? "bg-white/[0.10]" : "bg-black/[0.06]"
                        }`}
                      />
                    )}
                    <span key={soundBounceKey} className="flex items-end gap-[1.5px] h-2.5">
                      {[5, 9, 6].map((h, idx) => (
                        <motion.span
                          key={idx}
                          animate={
                            config.sound_enabled
                              ? { height: [h, Math.min(11, h + 3), h] }
                              : { height: 2.5 }
                          }
                          transition={{ duration: 0.34, delay: idx * 0.05 }}
                          className="w-[1.5px] rounded-full bg-current"
                        />
                      ))}
                    </span>
                    <span>微音</span>
                  </button>

                  <span className={`w-[1px] h-3 mx-0.5 ${dark ? "bg-white/12" : "bg-black/10"}`} />

                  {/* Rotating + More Toggle */}
                  <button
                    onMouseEnter={() => setBarHover("more")}
                    onClick={() => {
                      tactileSound.tick();
                      setMoreOpen((v) => !v);
                    }}
                    className={`relative z-10 h-[30px] px-2 rounded-full flex items-center gap-1 cursor-pointer transition-colors ${
                      moreOpen
                        ? dark
                          ? "text-white font-medium"
                          : "text-black font-medium"
                        : dark
                          ? "text-zinc-400 hover:text-zinc-100"
                          : "text-[#7a756c] hover:text-black"
                    }`}
                  >
                    {barHover === "more" && (
                      <motion.span
                        layoutId="bar-hover-pill"
                        transition={{ type: "spring", stiffness: 460, damping: 32 }}
                        className={`absolute inset-0 rounded-full -z-10 ${
                          dark ? "bg-white/[0.10]" : "bg-black/[0.06]"
                        }`}
                      />
                    )}
                    <motion.span
                      animate={{ rotate: moreOpen ? 45 : 0 }}
                      transition={{ type: "spring", stiffness: 360, damping: 24 }}
                      className="inline-flex"
                    >
                      <Plus className="w-3 h-3" />
                    </motion.span>
                    <span>更多</span>
                  </button>

                  <button
                    onClick={toggleBar}
                    title="收起"
                    className={`relative z-10 w-6 h-6 rounded-full flex items-center justify-center cursor-pointer transition ${
                      dark
                        ? "text-zinc-500 hover:text-white hover:bg-white/10"
                        : "text-[#9c968c] hover:text-black hover:bg-black/6"
                    }`}
                  >
                    <X className="w-3 h-3" />
                  </button>
                </div>

                {/* Clean Secondary Pill Strip inside 更多 */}
                <AnimatePresence>
                  {moreOpen && (
                    <motion.div
                      initial={{ opacity: 0, y: -5, scale: 0.96 }}
                      animate={{ opacity: 1, y: 0, scale: 1 }}
                      exit={{ opacity: 0, y: -4, scale: 0.96 }}
                      transition={{ type: "spring", stiffness: 400, damping: 28 }}
                      className={`h-[34px] px-3.5 rounded-full flex items-center gap-3 text-[11.5px] whitespace-nowrap ${
                        dark ? "bar-glass-dark text-zinc-300" : "bar-glass-light text-[#4e4a43]"
                      }`}
                    >
                      <button
                        onClick={cycleHotkey}
                        title="切换快捷键"
                        className={`cursor-pointer transition active:scale-95 ${
                          dark ? "hover:text-white" : "hover:text-black"
                        }`}
                      >
                        按键·{currentKeyCap}
                      </button>

                      <span className={`w-[1px] h-2.5 ${dark ? "bg-white/14" : "bg-black/10"}`} />

                      <button
                        onClick={() => {
                          tactileSound.tick();
                          saveConfigToHost({ game_guard_enabled: !config.game_guard_enabled });
                        }}
                        title="游戏时仅显示，不粘贴"
                        className={`flex items-center gap-1.5 cursor-pointer transition active:scale-95 ${
                          config.game_guard_enabled
                            ? dark
                              ? "text-white"
                              : "text-[#1f1e1c]"
                            : dark
                              ? "text-zinc-500"
                              : "text-[#9a948a]"
                        }`}
                      >
                        <span
                          className="w-1.5 h-1.5 rounded-full"
                          style={{
                            background: config.game_guard_enabled
                              ? dark
                                ? "#ffffff"
                                : "#1f1e1c"
                              : dark
                                ? "rgba(255,255,255,0.16)"
                                : "rgba(28,25,22,0.16)",
                          }}
                        />
                        护盾
                      </button>

                      <span className={`w-[1px] h-2.5 ${dark ? "bg-white/14" : "bg-black/10"}`} />

                      <button
                        onClick={toggleAutostart}
                        title="开机自动启动"
                        className={`flex items-center gap-1.5 cursor-pointer transition active:scale-95 ${
                          autostart
                            ? dark
                              ? "text-white"
                              : "text-[#1f1e1c]"
                            : dark
                              ? "text-zinc-500"
                              : "text-[#9a948a]"
                        }`}
                      >
                        <span
                          className="w-1.5 h-1.5 rounded-full"
                          style={{
                            background: autostart
                              ? dark
                                ? "#ffffff"
                                : "#1f1e1c"
                              : dark
                                ? "rgba(255,255,255,0.16)"
                                : "rgba(28,25,22,0.16)",
                          }}
                        />
                        自启
                      </button>
                    </motion.div>
                  )}
                </AnimatePresence>
              </motion.div>
            )}
          </AnimatePresence>

          {/* Gentle First-Run Onboarding Whisper OR Error Notice (Never nags again once seen!) */}
          <AnimatePresence>
            {!isActive && !barOpen && (firstRunTip || lastError) && (
              <motion.div
                ref={onboardRef}
                initial={{ opacity: 0, x: -10, scale: 0.96 }}
                animate={{ opacity: 1, x: 0, scale: 1 }}
                exit={{ opacity: 0, x: 10, scale: 0.96 }}
                transition={{ type: "spring", stiffness: 340, damping: 28 }}
                onClick={() => {
                  setFirstRunTip(false);
                  try {
                    localStorage.setItem("sayink_onboarded_v1", "1");
                  } catch {
                    // ignore
                  }
                }}
                className={`px-3.5 py-2 text-[12px] cursor-pointer max-w-[280px] ${
                  dark ? "washi-slip-dark text-zinc-300" : "washi-slip text-[#4e4a43]"
                }`}
              >
                {lastError
                  ? lastError
                  : `按住 ${currentKeyCap} 说话 · 右键打开设置`}
              </motion.div>
            )}
          </AnimatePresence>

        {/* COMPACT FIXED-WIDTH NON-EXPANDING LIQUID-CRYSTAL SLIP (w-[280px] ALWAYS!) */}
        <AnimatePresence>
          {isActive && (
            <motion.div
              layout
              drag={phase === "committed" ? "x" : false}
              dragConstraints={{ left: -8, right: 200 }}
              dragElastic={0.2}
              whileDrag={{ rotate: 1.8, scale: 0.985 }}
              onDragEnd={(_, info) => {
                if (info.offset.x > 64) {
                  tactileSound.drop(0.75);
                  dismissCommitted();
                }
              }}
              initial={{ opacity: 0, x: -12, scale: 0.94 }}
              animate={{ opacity: 1, x: 0, scale: 1 }}
              exit={{ opacity: 0, x: 22, rotate: 2, scale: 0.94 }}
              transition={{
                layout: { type: "spring", stiffness: 320, damping: 28 },
                default: { type: "spring", stiffness: 360, damping: 30 },
              }}
              onMouseEnter={() => setHoverSlip(true)}
              onMouseLeave={() => setHoverSlip(false)}
              className="w-[280px] shrink-0"
            >
              <motion.div
                layout
                ref={textCardRef}
                onPointerMove={handleCardSpecular}
                className={`spec-host relative px-4 py-2.5 overflow-hidden transition-transform duration-200 hover:-translate-y-[1.5px] ${
                  dark ? "washi-slip-dark" : "washi-slip"
                }`}
              >
                {/* Living 60fps Ambient Silk-Mist Flowing Gently Behind Typography */}
                <canvas
                  ref={silkSlipCanvasRef}
                  className="pointer-events-none absolute inset-0 w-full h-full"
                />
                {/* Top Whisper-Thin Lunar Breathing Filament when listening */}
                {phase === "listening" && (
                  <div
                    className="pointer-events-none absolute top-0 left-5 right-5 h-[1px] rounded-full opacity-75"
                    style={{
                      background: dark
                        ? "linear-gradient(90deg, transparent, rgba(255,255,255,0.55), transparent)"
                        : "linear-gradient(90deg, transparent, rgba(130,156,196,0.55), transparent)",
                    }}
                  />
                )}
                <div className="spec-rim" />
                {phase === "committed" && <div key={shimmerKey} className="champagne-shimmer" />}
                {copyRipple && (
                  <span
                    key={copyRipple.id}
                    className="ink-ripple"
                    style={{ left: copyRipple.x, top: copyRipple.y }}
                  />
                )}

                <div className="relative z-10">
                  {/* Primary Row: STRICTLY 1 SLIM LINE — 3-Strand Liquid Wave + Auto-Scrolling Feathered Ticker */}
                  <div className="flex items-center gap-2.5 h-[22px]">
                    {phase === "listening" ? (
                      <canvas
                        ref={waveCanvasRef}
                        className="shrink-0 w-[38px] h-[22px] block"
                      />
                    ) : (
                      <span
                        className={`shrink-0 w-1.5 h-1.5 rounded-full transition-all duration-300 ${
                          isPromptActive
                            ? "bg-[#c2823a]"
                            : phase === "committed"
                              ? lastPasted
                                ? dark
                                  ? "bg-zinc-200"
                                  : "bg-[#6b8e78]"
                                : "bg-[#b89a6a]"
                              : dark
                                ? "bg-zinc-400 animate-pulse"
                                : "bg-[#8aaee0] animate-pulse"
                        }`}
                      />
                    )}

                    {phase === "optimizing" ? (
                      <span
                        className={`text-[12.5px] tracking-wide truncate flex-1 ${
                          dark ? "text-amber-300/90" : "text-[#8d6738]"
                        }`}
                      >
                        正在润色词句…
                      </span>
                    ) : hasSecondary ? (
                      <p
                        onClick={(e) =>
                          handleCopyWithRipple(
                            e,
                            lastMode === "prompt" && promptRawText ? promptRawText : displayZh,
                            lastMode === "prompt" ? "已复制原话" : "已复制原文"
                          )
                        }
                        title="点击复制"
                        className={`text-[11.5px] truncate cursor-pointer transition flex-1 ${
                          dark
                            ? "text-zinc-400/75 hover:text-zinc-200"
                            : "text-[#989186] hover:text-[#57524b]"
                        }`}
                      >
                        {displayZh}
                      </p>
                    ) : displayZh ? (
                      <div
                        ref={tickerRef}
                        onClick={(e) => handleCopyWithRipple(e, displayZh)}
                        className={`flex-1 min-w-0 overflow-hidden whitespace-nowrap cursor-pointer ${
                          displayZh.length > 13 ? "ticker-fade" : ""
                        }`}
                      >
                        <span
                          className={`inline-block text-[13.5px] font-normal tracking-[0.015em] ${
                            dark ? "text-zinc-100" : "text-[#1d1c1a]"
                          }`}
                        >
                          {displayZh}
                        </span>
                      </div>
                    ) : (
                      <span
                        className={`text-[12.5px] tracking-wide truncate flex-1 ${
                          dark ? "text-zinc-400/80" : "text-[#9b958b]"
                        }`}
                      >
                        {recordingMode === "prompt" ? "随口说你的想法…" : "倾听中…"}
                      </span>
                    )}

                    {copiedLabel && (
                      <motion.span
                        initial={{ opacity: 0, x: 4 }}
                        animate={{ opacity: 1, x: 0 }}
                        exit={{ opacity: 0 }}
                        className={`shrink-0 text-[10px] tracking-wider ${
                          dark ? "text-zinc-200" : "text-[#6b8e78]"
                        }`}
                      >
                        {copiedLabel}
                      </motion.span>
                    )}

                    {phase === "committed" && lastGameBlocked && !copiedLabel && (
                      <span className="shrink-0 text-[10px] text-amber-500/80">只读</span>
                    )}
                  </div>

                  {/* Secondary Quiet Line with Signature Brush-Stroke Divider */}
                  <AnimatePresence>
                    {hasSecondary && (
                      <motion.div
                        initial={{ opacity: 0, y: 3 }}
                        animate={{ opacity: 1, y: 0 }}
                        exit={{ opacity: 0, y: -2 }}
                        transition={{ duration: 0.26, ease: [0.22, 1, 0.36, 1] }}
                      >
                        {/* Signature Calligraphic Ink-Stroke Divider with Tiny Center Diamond */}
                        <div className="my-2 flex items-center gap-2">
                          <motion.span
                            initial={{ scaleX: 0 }}
                            animate={{ scaleX: 1 }}
                            transition={{ duration: 0.38, ease: [0.22, 1, 0.36, 1] }}
                            style={{ transformOrigin: "left" }}
                            className={`flex-1 h-[1px] ${
                              dark
                                ? "bg-gradient-to-r from-white/18 via-white/10 to-transparent"
                                : "bg-gradient-to-r from-black/12 via-black/6 to-transparent"
                            }`}
                          />
                          <span
                            className={`w-[3px] h-[3px] rotate-45 shrink-0 ${
                              dark ? "bg-white/30" : "bg-black/20"
                            }`}
                          />
                          <motion.span
                            initial={{ scaleX: 0 }}
                            animate={{ scaleX: 1 }}
                            transition={{ duration: 0.38, ease: [0.22, 1, 0.36, 1] }}
                            style={{ transformOrigin: "right" }}
                            className={`w-10 h-[1px] ${
                              dark
                                ? "bg-gradient-to-l from-transparent to-white/12"
                                : "bg-gradient-to-l from-transparent to-black/8"
                            }`}
                          />
                        </div>

                        {lastMode === "prompt" ? (
                          <p
                            onClick={(e) => handleCopyWithRipple(e, finalText, "已复制提示词")}
                            title="点击复制"
                            className={`text-[12px] leading-relaxed line-clamp-2 cursor-pointer transition ${
                              dark
                                ? "text-amber-200/85 hover:text-amber-100"
                                : "text-[#453d33] hover:text-[#1d1c1a]"
                            }`}
                          >
                            {promptTip}
                          </p>
                        ) : (
                          <p
                            onClick={(e) => handleCopyWithRipple(e, translationText, "已复制")}
                            title="点击复制"
                            className={`group/en font-editorial italic text-[13.2px] leading-snug line-clamp-2 cursor-pointer transition ${
                              dark
                                ? "text-zinc-200/92 hover:text-white"
                                : "text-[#24221e] hover:text-black"
                            }`}
                          >
                            <span className="bg-[length:0%_1px] group-hover/en:bg-[length:100%_1px] bg-left-bottom bg-no-repeat transition-[background-size] duration-300 pb-[1px] bg-gradient-to-r from-current to-current">
                              {translationText}
                            </span>
                          </p>
                        )}
                      </motion.div>
                    )}
                  </AnimatePresence>
                </div>

                {/* Hair-thin 1px optical ink-fade countdown thread (brightens softly when paused on hover!) */}
                {phase === "committed" && (
                  <div
                    className={`absolute bottom-0 left-3.5 right-3.5 h-[1px] overflow-hidden ${
                      dark ? "bg-white/[0.06]" : "bg-black/[0.04]"
                    }`}
                  >
                    <div
                      className="h-full"
                      style={{
                        width: `${enProgress}%`,
                        background: hoverSlip
                          ? dark
                            ? "rgba(255, 255, 255, 0.52)"
                            : "rgba(28, 25, 22, 0.42)"
                          : isPromptActive
                            ? "rgba(194, 130, 58, 0.48)"
                            : dark
                              ? "rgba(255, 255, 255, 0.24)"
                              : "rgba(28, 25, 22, 0.18)",
                        transition: "width 80ms linear, background 200ms ease",
                      }}
                    />
                  </div>
                )}
              </motion.div>
            </motion.div>
          )}
        </AnimatePresence>
        </div>
      </div>
    </div>
  );
};
