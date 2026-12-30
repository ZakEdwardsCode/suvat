/*
 * SUVAT on the Xbox: joins the game to the app around it. Loaded before the game's own code.
 * SPDX-License-Identifier: AGPL-3.0-or-later
 */
(() => {
  const app = window.chrome && window.chrome.webview;
  const store = { get(k) { try { return localStorage.getItem(k); } catch { return null; } }, set(k, v) { try { localStorage.setItem(k, v); } catch { /* nothing to do */ } } };

  // ---- Graphics: the best there is, and never lowered without being asked. Only a crash of the graphics chip's own
  // process (the app then adds ?drop=1 and up) makes it lighter, for that one start; the choice before it comes back after
  const SAVE = "bugesera.settings.v1";
  const KEPT = "suvat.graphics";
  const BEST = { quality: "high", renderScale: 1, autoQuality: false, autoQualityMinScale: 1, fpsCap: 0 };
  const STEPS = [
    null,
    { quality: "medium", renderScale: 1 },
    { quality: "medium", renderScale: 0.8 },
    { quality: "low", renderScale: 1, sharpLow: false },
    { quality: "low", renderScale: 0.75, sharpLow: false },
    { quality: "low", renderScale: 0.5, sharpLow: false },
  ];
  const step = Math.min(5, Number(new URLSearchParams(location.search).get("drop")) || 0);
  const parsed = (k) => { try { const v = JSON.parse(store.get(k)); return v && typeof v === "object" ? v : null; } catch { return null; } };
  const save = parsed(SAVE) || { device: "controller" };
  // Before 1.0.4 the app lowered them by itself and saved that: put right once
  if (store.get("suvat.best") !== "1") { save.graphics = { ...save.graphics, ...BEST }; store.set("suvat.best", "1"); store.set(KEPT, "null"); }
  const kept = parsed(KEPT);
  if (kept) save.graphics = kept;
  store.set(KEPT, step ? JSON.stringify(save.graphics) : "null");
  if (step) save.graphics = { ...save.graphics, ...STEPS[step] };
  store.set(SAVE, JSON.stringify(save));
  store.set("bugesera.onboarded", "1");

  // The files are already on the console: a second, saved copy would only go stale at the next update
  if ("serviceWorker" in navigator) ServiceWorkerContainer.prototype.register = () => Promise.reject(new Error("not used in the app"));
  // Blurring what is behind a panel that is 84% solid can't be seen, but makes the chip redo that part of the screen every frame
  const css = document.createElement("style");
  css.textContent = "*,*::before,*::after{backdrop-filter:none!important}";
  document.head.appendChild(css);
  // There is no browser to open a link in
  window.open = () => null;

  if (!app) return;

  // ---- The controller, read by the app straight from the console
  const BITS = [4, 8, 16, 32, 1024, 2048, 0, 0, 2, 1, 4096, 8192, 64, 128, 256, 512];
  const pads = [null, null, null, null];
  const real = navigator.getGamepads ? navigator.getGamepads.bind(navigator) : () => [];
  let live = false;
  const n = (v) => Math.max(0, Math.min(1000, Math.round((v || 0) * 1000)));
  const actuator = {
    type: "dual-rumble",
    effects: ["dual-rumble", "trigger-rumble"],
    playEffect(type, p) {
      app.postMessage(`r ${n(p.strongMagnitude)} ${n(p.weakMagnitude)} ${n(p.leftTrigger)} ${n(p.rightTrigger)} ${Math.round(p.duration || 0)}`);
      return Promise.resolve("complete");
    },
    reset() { app.postMessage("r 0 0 0 0 0"); return Promise.resolve("complete"); },
  };
  const tell = (name, pad) => { const e = new Event(name); Object.defineProperty(e, "gamepad", { value: pad }); window.dispatchEvent(e); };
  app.addEventListener("message", (m) => {
    const list = m.data && m.data.pads;
    if (!list) return;
    for (let i = 0; i < 4; i++) {
      const r = list[i];
      if (!r) { if (pads[i]) { const was = pads[i]; pads[i] = null; was.connected = false; tell("gamepaddisconnected", was); } continue; }
      if (r.some((v) => Math.abs(v) > 2500 || (v && v === r[0]))) live = true;
      const lt = r[1] / 10000; const rt = r[2] / 10000;
      const buttons = BITS.map((b, k) => { const value = k === 6 ? lt : k === 7 ? rt : r[0] & b ? 1 : 0; return { pressed: value > 0.12, touched: value > 0, value }; });
      buttons.push({ pressed: false, touched: false, value: 0 });
      const isNew = !pads[i];
      pads[i] = { id: "Xbox Wireless Controller (STANDARD GAMEPAD Vendor: 045e Product: 0b13)", index: i, connected: true, mapping: "standard", timestamp: performance.now(), axes: [r[3] / 10000, -r[4] / 10000, r[5] / 10000, -r[6] / 10000], buttons, vibrationActuator: actuator };
      if (isNew) tell("gamepadconnected", pads[i]);
    }
  });
  // The app's reading once it has seen one; until then, whatever the engine itself can see
  navigator.getGamepads = () => { if (live) return pads.slice(); const r = Array.from(real() || []); return r.some(Boolean) ? r : pads.slice(); };
  // The console also turns the pad into key presses; the game would hear every button twice
  for (const t of ["keydown", "keyup", "keypress"]) window.addEventListener(t, (e) => { if (e.keyCode >= 195 && e.keyCode <= 218) { e.preventDefault(); e.stopImmediatePropagation(); } }, true);
  window.addEventListener("contextmenu", (e) => e.preventDefault());
  app.postMessage("ready");
})();
