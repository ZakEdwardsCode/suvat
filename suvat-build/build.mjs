// Builds SUVAT: takes the last November 2026 release of LibreCorsa that carried its own circuit, and makes our changes to
// it. Run with DIR=path to use a checkout you already have. Output: public/ (the site) with source.tar.gz in it.
import { execFileSync as run } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
const HERE = import.meta.dirname;
const COMMIT = 'b83382c4cd762ff324942222e5995e6dc1baed1c';
const W = process.env.DIR ?? path.join(HERE, 'work');
const sh = (c, a, o = {}) => run(c, a, { cwd: W, stdio: 'inherit', ...o });
if (!process.env.DIR) {
  fs.mkdirSync(W, { recursive: true });
  sh('git', ['init', '-q']); sh('git', ['fetch', '-q', '--depth', '1', 'https://github.com/librecorsa/librecorsa.git', COMMIT]); sh('git', ['checkout', '-q', 'FETCH_HEAD']);
}
const P = (f) => path.join(W, f);
const rd = (f) => fs.readFileSync(P(f), 'utf8'); const wr = (f, s) => { fs.mkdirSync(path.dirname(P(f)), { recursive: true }); fs.writeFileSync(P(f), s); };
const rm = (...f) => f.forEach((x) => fs.rmSync(P(x), { recursive: true, force: true }));
const edit = (f, ...pairs) => { let s = rd(f); for (const [a, b] of pairs) { const n = s.replace(a, b); if (n === s) throw new Error(`${f}: nothing to change for ${a}`); s = n; } wr(f, s); };
const files = (d) => fs.readdirSync(P(d), { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(`${d}/${e.name}`) : [`${d}/${e.name}`]));

// 1. Only the game: LibreCorsa's own website, press kit and app downloads are its business, not ours
rm(...['about', 'account', 'admin', 'cars', 'circuits', 'download', 'feed.xml', 'kit', 'press', 'privacy', 'stats', 'support', 'sitemap.ts', 'robots.ts', 'build.json', '.well-known', 'opengraph-image.jpg', 'opengraph-image.alt.txt', 'twitter-image.jpg', 'twitter-image.alt.txt'].map((x) => `src/app/${x}`), 'public/press', 'public/home', 'public/branding', 'public/favicon.ico', 'public/.well-known', 'public/_headers');
// The LC25's body is a real team's car; its engine sound is LibreCorsa's own work. The other two banks came from mods with
// no licence, so the LC26 gets the LC25's
rm('public/lc26/audio', 'public/cars/f12026/audio');
for (const d of ['public/lc26/audio', 'public/cars/f12026/audio']) fs.cpSync(P('public/cars/lc25/audio'), P(d), { recursive: true });
rm('public/cars/lc25');
edit('src/lib/hosted-content.ts', ['new Set(["lc26", "lc25"])', 'new Set(["lc26"])']);

// 2. Our name and mark, theirs credited
wr('src/app/page.tsx', 'export { default, metadata } from "./play/page";\n');
let site = rd('src/lib/site.ts');
site = site.replace('"https://librecorsa.org").replace', '"https://suvat-gp.vercel.app").replace').replace('SITE_NAME = "LibreCorsa"', 'SITE_NAME = "SUVAT"').replace(/SITE_TITLE = ".*?"/, 'SITE_TITLE = "SUVAT: A-Level mechanics from the driver\u2019s seat"').replace(/SITE_DESCRIPTION =\s*".*?"/, 'SITE_DESCRIPTION =\n  "Drive an F1-style car and see the mechanics as it happens: suvat, friction, F = ma and vectors, with the car\u2019s own numbers. Based on LibreCorsa."').replace(/TAKEDOWN_URL = `.*?`/, 'TAKEDOWN_URL = "https://github.com/ZakEdwardsCode"');
wr('src/lib/site.ts', site + '\n/** This version\'s whole source */\nexport const SOURCE_URL = "https://github.com/ZakEdwardsCode/suvat";\n');
const MARK = '<rect width="64" height="64" rx="14" fill="#11131a"/><path d="M9 47C20 13 44 13 55 47" fill="none" stroke="#f3f5f7" stroke-width="5" stroke-linecap="round" stroke-dasharray=".1 8.4"/><path d="M7 53h50" stroke="#cf0" stroke-width="5" stroke-linecap="round"/>';
const svg = (inner, bg = '') => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">${bg}${inner}</svg>`;
wr('public/branding/mark.svg', svg(MARK));
wr('src/components/ui/LibreCorsaLogo.tsx', `import React from "react";
// Changed for SUVAT: this file drew LibreCorsa's logo. It keeps its name so nothing that uses it has to change
export type LogoTone = "on-dark" | "on-light" | "mono";
export interface LibreCorsaLogoProps { variant?: "full" | "compact" | "mark"; size?: "sm" | "md" | "lg"; className?: string; subtitle?: string; tone?: LogoTone }
export interface LibreCorsaMarkProps { className?: string; title?: string; tone?: LogoTone; detail?: "auto" | "full" | "small" }
export const LibreCorsaMark: React.FC<LibreCorsaMarkProps> = ({ className = "h-10 w-10", title = "SUVAT" }) => (
  <svg viewBox="0 0 64 64" className={className} {...(title ? { role: "img", "aria-label": title } : { "aria-hidden": true })}>${MARK.replace(/stroke-(\w)(\w+)/g, (_, a, b) => `stroke${a.toUpperCase()}${b}`)}</svg>
);
const S = { sm: ["h-8 w-8", "1.55rem"], md: ["h-11 w-11", "2.1rem"], lg: ["h-[clamp(2.75rem,min(13vw,12vh),4rem)] w-[clamp(2.75rem,min(13vw,12vh),4rem)]", "clamp(2.2rem,min(11vw,10vh),3.6rem)"] } as const;
export const LibreCorsaLogo: React.FC<LibreCorsaLogoProps> = ({ variant = "full", size, className = "" }) => {
  if (variant === "mark") return <LibreCorsaMark className={className || "h-10 w-10"} />;
  const [m, f] = S[size ?? (variant === "compact" ? "sm" : "md")];
  return (
    <div translate="no" dir="ltr" data-toast-avoid="" className={\`inline-flex max-w-full items-center gap-3 select-none \${className}\`}>
      <LibreCorsaMark className={\`\${m} shrink-0\`} title="" />
      <span className="suvat-word" style={{ fontSize: f }} role="img" aria-label="SUVAT">suvat</span>
    </div>
  );
};
`);
rm('src/components/ui/logo');
edit('src/app/layout.tsx', [/authors: \[.*?\],\n\s*creator: ".*?",/s, 'authors: [{ name: "Zak Edwards" }, { name: "Alp Yalay (LibreCorsa)", url: "https://librecorsa.org" }],'], [/, types: \{ "application\/rss\+xml".*?\] \}/s, ''], [/icons: \{.*?\n  \},\n\};/s, 'icons: { icon: [{ url: withBasePath("/branding/mark.svg"), type: "image/svg+xml" }], apple: [{ url: withBasePath("/branding/icon-192.png") }] },\n};'], [/const AUTHOR = \{.*?const jsonLd = .*?;\n/s, 'const jsonLd = { "@context": "https://schema.org", "@type": "VideoGame", name: SITE_NAME, description: SITE_DESCRIPTION, license: "https://www.gnu.org/licenses/agpl-3.0.html", isBasedOn: REPO_URL };\n'], [/import \{ AUTHOR_PROFILES.*?\} from "@\/lib\/site";/, 'import { REPO_URL, SITE_DESCRIPTION, SITE_NAME, SITE_TITLE, SITE_URL } from "@/lib/site";\nimport "@fontsource/stix-two-text/600-italic.css";\nimport "./suvat.css";']);
edit('src/app/manifest.ts', [/icons: \[.*?\n    \],/s, 'icons: [{ src: withBasePath("/branding/icon-192.png"), sizes: "192x192", type: "image/png" }, { src: withBasePath("/branding/icon-512.png"), sizes: "512x512", type: "image/png" }],']);
edit('src/app/play/page.tsx', ['Play LibreCorsa: free open-source racing simulator in your browser', 'SUVAT: A-Level mechanics from the driver\u2019s seat']);
// The words. Where a line is about LibreCorsa's maker, its modders or its rules it goes on saying LibreCorsa
const THEIRS = /^(own|ownButton|hint|label|creatorDetail|ogDetail|supporterDetail|supporterMonthlyDetail|original|originalDetail|hudBody|contentRules|modderSaidYes\w+|notesProofPlaceholder|blocked\w+|addModText)$/;
for (const f of files('src/i18n/messages').filter((x) => x.endsWith('.json'))) {
  const walk = (o) => { for (const k of Object.keys(o)) { if (typeof o[k] === 'object' && o[k]) walk(o[k]); else if (typeof o[k] === 'string' && k === 'gameBy') o[k] = 'Based on LibreCorsa by <name>{maker}</name>'; else if (typeof o[k] === 'string' && !THEIRS.test(k)) o[k] = o[k].replaceAll('LibreCorsa', 'SUVAT'); } };
  const j = JSON.parse(rd(f)); walk(j); wr(f, JSON.stringify(j, null, 2) + '\n');
}
edit('src/i18n/messages/en/menu.json', [/("credits": \{\s*"intro": )".*?"/, '$1"SUVAT shows you the mechanics of a car while you drive it. It is by Zak Edwards, made with Claude, and built on LibreCorsa, an open-source racing sim by Alp Yalay and its contributors. LibreCorsa\'s maker hasn\'t approved or sponsored this version. Powered by LibreCorsa: librecorsa.org"'], [/"builtWith": ".*?"/, '"builtWith": "Built with Next.js, React, Three.js and Tailwind CSS. Free software under the GNU AGPL v3.0 or later, with no warranty. RISE Motordrome is by Alp Yalay (LibreCorsa), CC BY-NC-SA 4.0, unchanged. The car is by Qvist Designs, CC BY 4.0. Both are for non-commercial use here."']);
edit('src/lib/track-data.ts', ['name: "LibreCorsa #26",', 'name: "SUVAT #98",'], ['team: "LibreCorsa",\n    primary: "#ccff00"', 'team: "SUVAT",\n    primary: "#ccff00"'], [/title: "LIBRECORSA"/g, 'title: "SUVAT"'], [/(primary: "#ccff00",\s*secondary: "#11131a",\s*accent: "#ff2a3c",\s*number: )"26"/, '$1"98"']);
edit('src/lib/render/f1-livery-painter.ts', ['"LIBRECORSA"', '"SUVAT"']);
edit('src/components/menu/RequestPanel.tsx', ['https://github.com/librecorsa/librecorsa', 'https://github.com/ZakEdwardsCode/suvat']);
edit('src/components/menu/TitleMenu.tsx', ['["press", t("press"), withBasePath("/press")],', '["source", "Source code", SOURCE_URL],'], ['["privacy", t("privacy"), withBasePath("/privacy")],', '["librecorsa", "Powered by LibreCorsa", "https://librecorsa.org"],'], ['["github", "GitHub", REPO_URL],', ''], ['withBasePath("/support")', '"https://librecorsa.org/support"'], [/import \{([^}]*)REPO_URL([^}]*)\} from "@\/lib\/site";/, 'import {$1REPO_URL, SOURCE_URL$2} from "@/lib/site";']);
edit('src/components/LibreCorsaSimulator.tsx', [/withBasePath\("\/support/, '("https://librecorsa.org/support'],
  // 3. The formulas
  [/(\n\s*)(\{phase === "driving" \|\| hudEditing \? \(\n\s*<F1TelemetryHud)/, '$1{phase === "driving" && session ? <FormulaStrip getTelemetry={session.getTelemetry} paused={paused} /> : null}$1{phase === "driving" ? <FrameCounter /> : null}$1$2'],
  [/\nimport /, '\nimport { FormulaStrip } from "@/components/hud/FormulaStrip";\nimport { FrameCounter } from "@/components/hud/FrameCounter";\nimport ']);
fs.copyFileSync(path.join(HERE, 'patch/FormulaStrip.tsx'), P('src/components/hud/FormulaStrip.tsx'));
fs.copyFileSync(path.join(HERE, 'patch/formula-brain.ts'), P('src/lib/formula-brain.ts'));
for (const f of ['less-waste.ts', 'frame-meter.ts']) fs.copyFileSync(path.join(HERE, 'patch', f), P(`src/lib/render/${f}`));
fs.copyFileSync(path.join(HERE, 'patch/FrameCounter.tsx'), P('src/components/hud/FrameCounter.tsx'));
// The same picture for less work, and a frame counter (less-waste.ts, frame-meter.ts)
edit('src/lib/drive-session.ts',
  ['\nimport ', '\nimport { nextShadowTurn, restFarShadows } from "@/lib/render/less-waste";\nimport { FrameMeter, frameMeter } from "@/lib/render/frame-meter";\nimport '],
  ['          postFx.render(drawDtS);', '          nextShadowTurn(camera);\n          postFx.render(drawDtS);'],
  ['    const builtCircuit = buildCircuitScene(track);', '    restFarShadows(env.sunLight);\n    const builtCircuit = buildCircuitScene(track);'],
  ['    renderer.setAnimationLoop(sessionPerf ? timedAnimate : animate);', '    const meter = new FrameMeter(renderer.getContext() as WebGL2RenderingContext);\n    frameMeter.now = meter;\n    const run = sessionPerf ? timedAnimate : animate;\n    renderer.setAnimationLoop((nowMs: number) => {\n      if (gpuLost) return run(nowMs);\n      meter.begin();\n      try { run(nowMs); } finally { meter.end(lastDrawMs === nowMs); }\n    });']);
// The cars' reflections film one side of the world every other frame instead of every frame
edit('src/lib/render/car-reflection-probe.ts', ['this.quality === "medium" ? 3 : 1;', 'this.quality === "medium" ? 3 : 2;']);
fs.copyFileSync(path.join(HERE, 'patch/suvat.css'), P('src/app/suvat.css'));
fs.copyFileSync(path.join(HERE, 'patch/car-thumb.webp'), P('public/lc26/thumbs/librecorsa.webp'));
// mph from the start
edit('src/lib/settings/units.ts', ['speed: "kmh"', 'speed: "mph"']); edit('src/lib/settings/interface-settings.ts', ['units: { speed: "kmh"', 'units: { speed: "mph"']);

// Only the game is type-checked: LibreCorsa's own checks also cover the pages taken out above
{ const t = JSON.parse(rd('tsconfig.json')); t.exclude = [...(t.exclude ?? []), 'scripts', 'cloudflare', 'docs-site', 'apple', 'launcher', 'android']; wr('tsconfig.json', JSON.stringify(t, null, 2) + '\n'); }

// 4. Say what this is
wr('README.md', fs.readFileSync(path.join(HERE, 'patch/README.md'), 'utf8'));
wr('CREDITS.md', `> **SUVAT** (December 2026) is a changed version of LibreCorsa, by Zak Edwards. It is taken from LibreCorsa's commit ${COMMIT}. What was changed is listed in README.md. The rest of this file is LibreCorsa's own, and covers more than this copy carries.\n\n${rd('CREDITS.md')}`);
for (const f of ['build.mjs', 'patch', 'vercel.json', 'package.json']) if (fs.existsSync(path.join(HERE, f))) fs.cpSync(path.join(HERE, f), P(`suvat-build/${f}`), { recursive: true });

if (!process.env.DIR || process.env.FULL) {
  sh('npm', ['ci', '--no-audit', '--no-fund']); sh('npm', ['i', '--no-audit', '--no-fund', '@fontsource/stix-two-text@5.2.8', 'sharp@0.34.4']);
  const sharp = `const s=require('sharp'),fs=require('fs');const b=fs.readFileSync('public/branding/mark.svg');for(const n of [192,512])s(b,{density:n*1.2}).resize(n,n).png().toFile('public/branding/icon-'+n+'.png')`;
  sh('node', ['-e', sharp]);
  sh('npx', ['next', 'build']);
  sh('node', ['scripts/site/build-offline-manifest.mjs']);
  const OUT = path.join(HERE, 'public'); fs.rmSync(OUT, { recursive: true, force: true }); fs.cpSync(P('out'), OUT, { recursive: true });
  sh('tar', ['czf', path.join(OUT, 'source.tar.gz'), '--exclude=./node_modules', '--exclude=./.git', '--exclude=./.next', '--exclude=./out', '--exclude=./docs/media', '--exclude=./*.tsbuildinfo', '.']);
}
