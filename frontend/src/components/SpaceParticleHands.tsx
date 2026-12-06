"use client";

import { useEffect, useRef } from "react";

interface SpaceParticleHandsProps {
  /** White hands on black/transparent mask image */
  maskSrc?: string;
  /** Scroll progress 0 (assembled hands) -> 1 (dissolved into AI agent network) */
  scrollProgress?: number;
  /** "hands" samples maskSrc; "wave" renders flowing stardust ribbon */
  variant?: "hands" | "wave";
  className?: string;
}

type Particle = {
  x: number;
  y: number;
  ox: number;
  oy: number;
  nx: number;
  ny: number;
  vx: number;
  vy: number;
  r: number;
  alpha: number;
  phase: number;
  speed: number;
  drift: number;
  colorIdx: number;
};

const PALETTE_RGB = [
  "255, 255, 255", // crisp white
  "201, 212, 255", // soft periwinkle-lavender
  "232, 211, 176", // warm champagne gold
  "159, 176, 216", // cool cosmic slate-blue
];

const NETWORK_NODES: [number, number][] = [
  [0.18, 0.30],
  [0.30, 0.22],
  [0.34, 0.48],
  [0.24, 0.68],
  [0.44, 0.34],
  [0.50, 0.60],
  [0.58, 0.24],
  [0.64, 0.46],
  [0.60, 0.74],
  [0.74, 0.30],
  [0.78, 0.56],
  [0.86, 0.40],
];

const NETWORK_EDGES: [number, number][] = [
  [0, 1],
  [0, 2],
  [1, 4],
  [2, 3],
  [2, 4],
  [2, 5],
  [4, 6],
  [4, 7],
  [5, 7],
  [5, 8],
  [6, 9],
  [7, 9],
  [7, 10],
  [8, 10],
  [9, 11],
  [10, 11],
];

function createRng(seed: number) {
  let a = seed >>> 0;
  return function next() {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function SpaceParticleHands({
  maskSrc = "/hands-mask.png",
  scrollProgress = 0,
  variant = "hands",
  className = "",
}: SpaceParticleHandsProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const scrollTargetRef = useRef(scrollProgress);

  useEffect(() => {
    scrollTargetRef.current = Math.max(0, Math.min(1, scrollProgress));
  }, [scrollProgress]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const prefersReducedMotion =
      typeof window !== "undefined" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches;

    let rafId = 0;
    let width = 0;
    let height = 0;
    let dpr = 1;
    let particles: Particle[] = [];
    let stars: { x: number; y: number; r: number; phase: number }[] = [];
    const mouse = { x: -9999, y: -9999 };
    let smoothedScroll = scrollTargetRef.current;
    let isVisible = true;
    let tabVisible = !document.hidden;
    let maskImage: HTMLImageElement | null = null;

    const isMobile = window.innerWidth < 768;
    const rng = createRng(variant === "wave" ? 91026 : 42026);

    const buildStars = () => {
      const starCount = isMobile ? 32 : 70;
      stars = Array.from({ length: starCount }, () => ({
        x: rng(),
        y: rng(),
        r: 0.55 + rng() * 1.05,
        phase: rng() * Math.PI * 2,
      }));
    };

    const buildWaveParticles = () => {
      const count = isMobile ? 1200 : 3200;
      const cx = width * 0.52;
      const cy = height * 0.52;
      const baseR = Math.min(width, height) * 0.21;

      particles = Array.from({ length: count }, () => {
        const theta = rng() * Math.PI * 2;
        // Exponential radial falloff outside the hollow event horizon (black hole / "0" void)
        const radialOffset = Math.pow(rng(), 2.2) * (baseR * 1.45);
        const rOrbit = baseR + radialOffset;
        // Slight vertical elongation so the hollow void evokes both a black hole & "0"
        const rx = rOrbit * 0.94;
        const ry = rOrbit * 1.06;

        const px = cx + Math.cos(theta) * rx;
        const py = cy + Math.sin(theta) * ry;
        const nearHorizon = radialOffset < baseR * 0.16;

        return {
          x: px,
          y: py,
          ox: px,
          oy: py,
          nx: rx,
          ny: ry,
          vx: 0,
          vy: 0,
          r: nearHorizon ? 0.8 + rng() * 1.2 : 0.6 + rng() * 0.9,
          alpha: nearHorizon ? 0.58 + rng() * 0.40 : 0.16 + rng() * 0.42,
          phase: theta,
          speed: (0.08 + rng() * 0.16) * (baseR / Math.max(20, rOrbit)),
          drift: 1.4 + rng() * 2.8,
          colorIdx: nearHorizon ? (rng() < 0.65 ? 0 : 2) : rng() < 0.45 ? 1 : 3,
        };
      });
    };

    const sampleMaskParticles = (img: HTMLImageElement) => {
      if (width < 2 || height < 2) return;
      const count = isMobile ? 4200 : 9600;

      // Preserve mask aspect ratio and keep hands clear of left hero copy (desktop) and top copy (mobile)
      const desktop = width >= 960;
      const boxW = desktop ? width * 0.50 : width * 0.92;
      const boxH = desktop ? height * 0.62 : height * 0.36;
      const aspect = (img.naturalWidth || 980) / (img.naturalHeight || 345);

      let drawW = boxW;
      let drawH = drawW / aspect;
      if (drawH > boxH) {
        drawH = boxH;
        drawW = drawH * aspect;
      }

      const offsetX = desktop
        ? width * 0.47 + (boxW - drawW) * 0.5
        : (width - drawW) * 0.5;
      const offsetY = desktop
        ? (height - drawH) * 0.48
        : height * 0.60 + (boxH - drawH) * 0.35;

      const sampleW = Math.max(64, Math.floor(drawW));
      const sampleH = Math.max(64, Math.floor(drawH));

      const off = document.createElement("canvas");
      off.width = sampleW;
      off.height = sampleH;
      const octx = off.getContext("2d");
      if (!octx) return;

      octx.drawImage(img, 0, 0, sampleW, sampleH);
      const { data } = octx.getImageData(0, 0, sampleW, sampleH);

      const isWhite = (x: number, y: number) => {
        if (x < 0 || y < 0 || x >= sampleW || y >= sampleH) return false;
        const i = (y * sampleW + x) * 4;
        const brightness = (data[i] + data[i + 1] + data[i + 2]) / 3;
        return brightness > 128 && data[i + 3] > 128;
      };

      const edgePts: [number, number][] = [];
      const fillPts: [number, number][] = [];
      const step = isMobile ? 2 : 1;

      for (let y = 0; y < sampleH; y += step) {
        for (let x = 0; x < sampleW; x += step) {
          if (!isWhite(x, y)) continue;
          const onEdge =
            !isWhite(x - 2, y) ||
            !isWhite(x + 2, y) ||
            !isWhite(x, y - 2) ||
            !isWhite(x, y + 2);
          if (onEdge) {
            edgePts.push([offsetX + x, offsetY + y]);
          } else {
            fillPts.push([offsetX + x, offsetY + y]);
          }
        }
      }

      if (edgePts.length === 0 && fillPts.length === 0) return;

      particles = Array.from({ length: count }, (_, idx) => {
        // Airy, organic sampling with vertical feathering so the hands flow like loose dust rather than a drawn outline
        const useEdge =
          edgePts.length > 0 && (fillPts.length === 0 || rng() < 0.10);
        const pool = useEdge ? edgePts : fillPts;
        const [rawX, rawY] = pool[(rng() * pool.length) | 0];
        const isFreeDrifter = rng() < 0.26;
        const spreadX = isFreeDrifter ? 14 : useEdge ? 6 : 4;
        const spreadY = isFreeDrifter ? 28 : useEdge ? 11 : 7;
        const ox = rawX + (rng() - 0.5) * spreadX;
        const oy = rawY + (rng() - 0.5) * spreadY;

        const node = NETWORK_NODES[idx % NETWORK_NODES.length];
        const clusterR = (rng() < 0.25 ? 0.042 : 0.015) * Math.sqrt(rng());
        const clusterA = rng() * Math.PI * 2;

        return {
          x: ox + (rng() - 0.5) * 110,
          y: oy + (rng() - 0.5) * 130,
          ox,
          oy,
          nx: (node[0] + Math.cos(clusterA) * clusterR) * width,
          ny: (node[1] + Math.sin(clusterA) * clusterR) * height,
          vx: 0,
          vy: 0,
          r: isFreeDrifter ? 0.55 + rng() * 0.95 : 0.65 + rng() * 1.1,
          alpha: isFreeDrifter
            ? 0.14 + rng() * 0.34
            : 0.28 + rng() * 0.54,
          phase: rng() * Math.PI * 2,
          speed: 0.45 + rng() * 1.15,
          drift: isFreeDrifter ? 11 + rng() * 16 : 3.5 + rng() * 5.5,
          colorIdx: (rng() * PALETTE_RGB.length) | 0,
        };
      });
    };

    const resize = () => {
      const rect = canvas.getBoundingClientRect();
      width = Math.max(1, rect.width);
      height = Math.max(1, rect.height);
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.floor(width * dpr);
      canvas.height = Math.floor(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

      if (variant === "wave") {
        buildWaveParticles();
      } else if (maskImage && maskImage.complete && maskImage.naturalWidth > 0) {
        sampleMaskParticles(maskImage);
      }
    };

    buildStars();
    resize();
    window.addEventListener("resize", resize);

    if (variant === "hands") {
      const img = new Image();
      img.src = maskSrc;
      maskImage = img;
      img.onload = () => {
        sampleMaskParticles(img);
        if (prefersReducedMotion) {
          renderFrame(performance.now());
        }
      };
    }

    const observer = new IntersectionObserver(
      (entries) => {
        isVisible = entries[0]?.isIntersecting ?? true;
      },
      { threshold: 0.02 },
    );
    observer.observe(canvas);

    const onVis = () => {
      tabVisible = !document.hidden;
    };
    document.addEventListener("visibilitychange", onVis);

    const onMove = (e: MouseEvent) => {
      const r = canvas.getBoundingClientRect();
      const mx = e.clientX - r.left;
      const my = e.clientY - r.top;
      if (mx >= 0 && my >= 0 && mx <= r.width && my <= r.height) {
        mouse.x = mx;
        mouse.y = my;
      } else {
        mouse.x = -9999;
        mouse.y = -9999;
      }
    };
    window.addEventListener("mousemove", onMove, { passive: true });

    const startTime = performance.now();

    const renderFrame = (now: number) => {
      const elapsed = (now - startTime) * 0.001;
      smoothedScroll +=
        (scrollTargetRef.current - smoothedScroll) *
        (prefersReducedMotion ? 1 : 0.09);
      const sp = smoothedScroll;

      ctx.clearRect(0, 0, width, height);

      // 1. Subtle distant stars
      for (const s of stars) {
        const twinkle = 0.12 + 0.18 * Math.sin(elapsed * 0.9 + s.phase);
        ctx.fillStyle = `rgba(244, 246, 251, ${twinkle.toFixed(3)})`;
        ctx.fillRect(s.x * width, s.y * height, s.r, s.r);
      }

      // 2. Network arcs when scrolled (sp > 0.25)
      if (variant === "hands" && sp > 0.25) {
        const netAlpha = Math.min(1, (sp - 0.25) / 0.55);
        ctx.lineWidth = 1;
        ctx.strokeStyle = `rgba(111, 134, 247, ${(0.22 * netAlpha).toFixed(3)})`;
        for (const [a, b] of NETWORK_EDGES) {
          const ax = NETWORK_NODES[a][0] * width;
          const ay = NETWORK_NODES[a][1] * height;
          const bx = NETWORK_NODES[b][0] * width;
          const by = NETWORK_NODES[b][1] * height;
          const mx = (ax + bx) * 0.5;
          const my = (ay + by) * 0.5 - 24;
          ctx.beginPath();
          ctx.moveTo(ax, ay);
          ctx.quadraticCurveTo(mx, my, bx, by);
          ctx.stroke();
        }
      }

      // 3. Spring-physics & mouse-repelled stardust particles
      const easeSp = sp * sp * (3 - 2 * sp);
      const holeCx = width * 0.52;
      const holeCy = height * 0.52;

      for (const p of particles) {
        let targetX = p.ox + (p.nx - p.ox) * easeSp;
        let targetY = p.oy + (p.ny - p.oy) * easeSp;

        if (variant === "wave") {
          // Orbit smoothly around the hollow black-hole / "0" void
          const angle = p.phase + (prefersReducedMotion ? 0 : elapsed * p.speed);
          targetX = holeCx + Math.cos(angle) * p.nx;
          targetY = holeCy + Math.sin(angle) * p.ny;
        }

        if (prefersReducedMotion) {
          p.x = targetX;
          p.y = targetY;
        } else {
          // Loose, flowing motion — especially vertically — so particles breathe and drift freely
          const amp = p.drift * (variant === "wave" ? 1 : 1 + easeSp * 2.2);
          const waveRipple =
            variant === "hands" ? Math.sin(elapsed * 0.55 + p.ox * 0.012) * 7.5 : 0;
          const floatX = Math.cos(elapsed * p.speed + p.phase) * amp;
          const floatY =
            Math.sin(elapsed * p.speed * 0.8 + p.phase * 1.3) * (amp * 2.1) +
            waveRipple -
            (p.drift > 9 ? 4.5 : 0);

          const pullX = variant === "hands" ? 0.020 : 0.036;
          const pullY = variant === "hands" ? 0.013 : 0.036;
          p.vx += (targetX + floatX - p.x) * pullX;
          p.vy += (targetY + floatY - p.y) * pullY;

          // Push away from cursor
          const dx = p.x - mouse.x;
          const dy = p.y - mouse.y;
          const d2 = dx * dx + dy * dy;
          if (d2 < 80 * 80) {
            const d = Math.sqrt(d2) || 1;
            const f = (1 - d / 80) * 2.1;
            p.vx += (dx / d) * f;
            p.vy += (dy / d) * f;
          }

          p.vx *= 0.88;
          p.vy *= 0.88;
          p.x += p.vx;
          p.y += p.vy;
        }

        const shimmer = 0.72 + 0.28 * Math.sin(elapsed * 2.0 + p.phase);
        const alpha = p.alpha * shimmer;
        ctx.fillStyle = `rgba(${PALETTE_RGB[p.colorIdx]}, ${alpha.toFixed(3)})`;
        ctx.fillRect(p.x, p.y, p.r, p.r);
      }
    };

    if (prefersReducedMotion) {
      renderFrame(performance.now());
    } else {
      const tick = (now: number) => {
        if (isVisible && tabVisible) {
          renderFrame(now);
        }
        rafId = requestAnimationFrame(tick);
      };
      rafId = requestAnimationFrame(tick);
    }

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener("resize", resize);
      window.removeEventListener("mousemove", onMove);
      observer.disconnect();
      document.removeEventListener("visibilitychange", onVis);
    };
  }, [maskSrc, variant]);

  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      className={`w-full h-full block pointer-events-none ${className}`}
    />
  );
}
