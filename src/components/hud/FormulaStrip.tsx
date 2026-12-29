"use client";

/*
 * Mechanics, over the driving. Reads the car's telemetry and shows the one formula that fits what the car is doing now,
 * with the car's own numbers under the letters. It never touches the car.
 *
 * Added for SUVAT, December 2026. Not part of LibreCorsa.
 */
import React, { useEffect, useRef, useState } from "react";
import type { CarTelemetry } from "@/types/f1";
import { FormulaBrain, type Term } from "@/lib/formula-brain";
import { connectedPads } from "@/lib/input/device-input";
import { PadGlyph } from "@/components/ui/prompts/PadGlyph";

export type FormulaMode = "shown" | "hidden-number" | "off";
/** The LC26 without its fuel (lc26-data.ts) */
const DRY_KG = 768;
const KEY = "suvat.formulas";
const NEXT: Record<FormulaMode, FormulaMode> = { shown: "hidden-number", "hidden-number": "off", off: "shown" };
const LABEL: Record<FormulaMode, string> = { shown: "Formulas on", "hidden-number": "One number hidden", off: "Formulas off" };

const read = (): FormulaMode => {
  try {
    const v = localStorage.getItem(KEY);
    if (v === "off" || v === "hidden-number") return v;
  } catch { /* private window */ }
  return "shown";
};

export const FormulaStrip: React.FC<{ getTelemetry: () => CarTelemetry | undefined; paused: boolean }> = ({ getTelemetry, paused }) => {
  const [mode, setMode] = useState<FormulaMode>(read);
  const [terms, setTerms] = useState<{ id: string; list: Term[]; title: string } | null>(null);
  const vals = useRef<(HTMLSpanElement | null)[]>([]);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (mode === "off" || paused) return;
    const brain = new FormulaBrain();
    let raf = 0;
    let last = performance.now();
    let id = "";
    const loop = (now: number) => {
      raf = requestAnimationFrame(loop);
      const dt = Math.min(0.2, (now - last) / 1000);
      if (dt < 0.045) return;
      last = now;
      const t = getTelemetry();
      if (!t) return;
      const f = brain.update(t, DRY_KG + t.fuelKg, dt);
      if ((f?.id ?? "") !== id) {
        id = f?.id ?? "";
        setTerms(f ? { id, list: f.terms.map((x) => ({ ...x })), title: f.about } : null);
      }
      if (!f) return;
      // the letters on screen are still the last formula's until React has drawn this one's
      if (box.current?.dataset.id !== f.id) return;
      f.terms.forEach((x, i) => {
        const e = vals.current[i];
        if (!e) return;
        const hide = mode === "hidden-number" && x.ask && !f.done;
        const v = hide ? "?" : x.val ?? "";
        if (e.textContent !== v) e.textContent = v;
      });
      box.current.dataset.done = f.done ? "1" : "";
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, [mode, paused, getTelemetry]);

  const cycle = () => {
    const m = NEXT[mode];
    setMode(m);
    setTerms(null);
    try { localStorage.setItem(KEY, m); } catch { /* as above */ }
  };

  // on a controller (an Xbox has nothing else) Y changes it while paused
  const [pad, setPad] = useState(false);
  const press = useRef(cycle);
  useEffect(() => { press.current = cycle; });
  useEffect(() => {
    if (!paused) return;
    let raf = 0;
    let was = true;
    const loop = () => {
      raf = requestAnimationFrame(loop);
      const pads = connectedPads();
      setPad(pads.length > 0);
      const now = pads.some((q) => q.buttons[3]?.pressed);
      if (now && !was) press.current();
      was = now;
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, [paused]);

  return (
    <>
      {mode !== "off" && terms && !paused ? (
        <div ref={box} data-id={terms.id} className="suvat-strip" role="img" aria-label={terms.title}>
          {terms.list.map((x, i) => (
            <span key={`${terms.id}${i}`} className={`suvat-term${x.op ? " op" : ""}${x.ask ? " ask" : ""}`}>
              <span>{x.sym}{x.sub ? <sub>{x.sub}</sub> : null}{x.sup ? <sup>{x.sup}</sup> : null}</span>
              <span className="suvat-val" ref={(e) => { vals.current[i] = e; }}>{mode === "hidden-number" && x.ask ? "?" : x.val}</span>
            </span>
          ))}
        </div>
      ) : null}
      {paused ? (
        <button type="button" className="suvat-toggle" onClick={cycle}>{pad ? <PadGlyph button="y" /> : null}{LABEL[mode]}</button>
      ) : null}
    </>
  );
};
