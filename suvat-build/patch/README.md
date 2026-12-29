<p align="center">
  <img src="public/branding/mark.svg" width="84" alt="">
</p>

<h1 align="center">SUVAT</h1>

<p align="center">
  <b>A-Level mechanics from the driver's seat.</b><br>
  Drive an F1-style car. See the formula for what it's doing, with the car's own numbers under the letters.
</p>

<p align="center">
  <a href="https://suvat-gp.vercel.app"><b>Play it in your browser</b></a>
  &nbsp;·&nbsp;
  <a href="#play-it"><b>Get it on Xbox</b></a>
</p>

![Braking for a corner with v² = u² + 2as on screen](docs/photos/braking.jpg)

## The maths

You drive, and the formula follows what the car is doing.

| When you… | You see |
|---|---|
| launch from the grid | v = u + at |
| hit the brakes | v² = u² + 2as |
| put your foot down | F = ma, or T − D = ma |
| lean on the tyres | F = μR, or \|v\| = √(x² + y²) |
| climb or drop a hill | mg sin θ |
| lift off | −D = ma |

Every number is the car's own, live. Pause to hide one of them and work it out yourself, or to turn the formulas off.

| | |
|---|---|
| ![Launching from the grid](docs/photos/launch.jpg) | ![Cornering, with the size of the velocity vector](docs/photos/cornering.jpg) |
| ![Flat out on the straight](docs/photos/straight.jpg) | ![The main menu](docs/photos/menu.jpg) |

## Play it

**Phone or computer:** open [suvat-gp.vercel.app](https://suvat-gp.vercel.app). On a phone, hold it sideways and pick tilt or slider steering.

**Xbox, in Dev Mode:**

1. Download [`SUVAT-1.0.2.msix`](https://github.com/ZakEdwardsCode/suvat/raw/main/download/SUVAT-1.0.2.msix).
2. Add it in the Xbox Device Portal and install it. It doesn't need any other files.
3. In Dev Home, highlight SUVAT, press View, choose **View details** and set **App type** to **Game**.

| Controller | |
|---|---|
| RT / LT | throttle / brake |
| Left stick | steer |
| Menu | pause |
| Y, while paused | formulas on, one number hidden, or off |

The Xbox app is new and hasn't been widely tested on real consoles yet.

## Built on LibreCorsa

The racing game underneath is [LibreCorsa](https://github.com/librecorsa/librecorsa), an open-source racing sim by Alp Yalay and its contributors: the driving, the graphics, the menus, the AI races and the career are theirs. SUVAT is a separate, changed version, and LibreCorsa's maker hasn't approved or sponsored it.

What's different here (December 2026, from LibreCorsa's commit `b83382c4cd762ff324942222e5995e6dc1baed1c`):

- The formulas: [`FormulaStrip.tsx`](src/components/hud/FormulaStrip.tsx), [`formula-brain.ts`](src/lib/formula-brain.ts) and [`suvat.css`](src/app/suvat.css)
- The Xbox app: [`xbox/`](xbox/README.md)
- A new name and mark, and speeds that start in mph
- LibreCorsa's website, phone apps, launcher, server and docs site aren't in this copy
- The LC25 car is out, and engine sounds that had no licence were swapped for ones LibreCorsa made itself

[`suvat-build/build.mjs`](suvat-build/build.mjs) makes the game's changes from LibreCorsa's code, so you can see each one.

## Run it yourself

```
npm install
npm run dev
```

## Licences

- **Code:** GNU AGPL, version 3 or later ([LICENSE](LICENSE)). If you put a changed version online, you have to share its source too.
- **RISE Motordrome**, the circuit: by Alp Yalay (LibreCorsa), https://librecorsa.org, [CC BY-NC-SA 4.0](public/tracks/rwanda_official/LICENSE.md). Not changed. **Non-commercial only.**
- **The car:** "F1 2026 concept" by Qvist Designs, CC BY 4.0, as adapted by LibreCorsa.
- Everything else is in [CREDITS.md](CREDITS.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
