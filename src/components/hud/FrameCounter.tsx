"use client";

/* A small frame counter in the corner. Added for SUVAT, December 2026. Not part of LibreCorsa. */
import React, { useEffect, useRef } from "react";
import { frameMeter } from "@/lib/render/frame-meter";

export const FrameCounter: React.FC = () => {
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const t = setInterval(() => {
      const r = frameMeter.now?.read();
      const e = box.current;
      if (!e || !r) return;
      // Just the number while it is smooth; when it isn't, what each frame costs (ms) says where the time goes
      const c = document.querySelector("canvas");
      e.textContent = r.fps > 56 ? `${Math.round(r.fps)} fps` : `${Math.round(r.fps)} fps  gpu ${r.chip === null ? "?" : r.chip.toFixed(0)}  cpu ${r.code.toFixed(0)}  worst ${r.worst.toFixed(0)}  ${c?.width ?? 0}x${c?.height ?? 0}`;
    }, 500);
    return () => clearInterval(t);
  }, []);
  return <div ref={box} className="suvat-fps" aria-hidden="true" />;
};
