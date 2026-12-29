# SUVAT

**A-Level mechanics from the driver's seat.** Drive an F1-style car round a proper circuit, and the formula for what the car is doing shows quietly over the road with the car's own numbers under the letters.

Brake and you get v² = u² + 2as. Lean on the tyres and it's F = μR. Put your foot down and it's F = ma, or thrust − drag = ma. At top speed, thrust equals drag and a is nothing.

Pause to switch between **formulas on**, **one number hidden** (work it out before it's shown) and **formulas off**.

Everything else is [LibreCorsa](https://github.com/librecorsa/librecorsa), the open-source racing sim by Alp Yalay and its contributors, which this is a changed version of. It's a separate project: LibreCorsa's maker hasn't approved or sponsored it.

## What was changed (December 2026)

- Taken from LibreCorsa's commit `b83382c4cd762ff324942222e5995e6dc1baed1c` (30 November 2026).
- Added: `src/components/hud/FormulaStrip.tsx`, `src/lib/formula-brain.ts`, `src/app/suvat.css`.
- New name and mark. LibreCorsa's website, press kit, accounts pages and downloads were taken out.
- The LC25 car was taken out, and the engine sounds with no licence were swapped for the ones LibreCorsa made itself.
- Speeds start in mph.
- `suvat-build/build.mjs` makes every change from LibreCorsa's code, so you can see each one.

## Run it

```
npm install
npm run dev
```

## Licences

- **Code:** GNU AGPL, version 3 or later ([LICENSE](LICENSE)). If you put a changed version online, you have to share its source too.
- **RISE Motordrome**, the circuit: by Alp Yalay (LibreCorsa), https://librecorsa.org, [CC BY-NC-SA 4.0](public/tracks/rwanda_official/LICENSE.md). Not changed. **Non-commercial only.**
- **The car:** "F1 2026 concept" by Qvist Designs, CC BY 4.0, as adapted by LibreCorsa.
- Everything else is in [CREDITS.md](CREDITS.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
