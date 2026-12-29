/*
 * Which formula fits what the car is doing, and its numbers. Added for SUVAT, December 2026.
 *
 * Every line is true of the car as it is driven. With air resistance a real car's acceleration isn't constant, so `a` in
 * the suvat lines is the average since the line began, which is the value that makes them exact.
 */
export interface Term { sym: string; sup?: string; sub?: string; val?: string; /** the number to work out */ ask?: boolean; op?: boolean }
export interface Formula { id: string; about: string; terms: Term[]; /** finished: held on screen for a moment with every number shown */ done: boolean }
export interface CarNow {
  speedMs: number; throttle: number; brake: number; longitudinalG: number; lateralG: number; dragN: number; downforceN: number;
  wheelLoadsN: readonly number[]; slopePercent: number; headingErrorRad: number; offTrack: boolean; gear: number;
}
type Kind = "brake" | "launch" | "corner" | "vector" | "pull" | "top" | "coast" | "slope" | "fly";

const g = 9.8;
const op = (sym: string): Term => ({ sym, op: true });
const n0 = (v: number) => v.toFixed(0).replace(/^-0$/, "0").replace("-", "\u2212");
const n1 = (v: number) => v.toFixed(1).replace(/^-0\.0$/, "0.0").replace("-", "\u2212");
const kN = (v: number) => `${n1(v / 1000)} kN`;

const HOLD_S = 1.4;
/** a line stays at least this long, so the letters can be read */
const MIN_S = 1.1;

export class FormulaBrain {
  private kind: Kind | null = null;
  private want: Kind | null = null;
  private wantS = 0;
  private age = 0;
  private hold = 0;
  private u = 0;
  private s = 0;
  private seq = 0;
  private corners = 0;
  private pulls = 0;
  private lon = 0;
  private lat = 0;
  private load = 0;
  private slope = 0;
  private held: Formula | null = null;
  private out: Formula | null = null;
  private air = 0;
  private yaw = 0;
  /** seconds the slope line has had lately: it takes turns, or a long hill would show nothing else */
  private hill = 0;

  private pick(c: CarNow): Kind | null {
    const v = c.speedMs;
    if (this.air > 0.25 && v > 15) return "fly";
    if (c.brake > 0.12 && v > 4) return "brake";
    if (v < 1.5) return c.throttle > 0.1 ? "launch" : null;
    if (this.kind === "launch" && c.throttle > 0.3 && v < 45) return "launch";
    if (Math.abs(this.lat) > 1.1 && v > 10) return this.kind === "corner" || this.kind === "vector" ? this.kind : this.corners % 2 ? "vector" : "corner";
    if (c.throttle > 0.4) {
      if (Math.abs(this.slope) > 4 && v > 10 && this.hill < 4) return "slope";
      return Math.abs(this.lon) < 0.16 && v > 60 ? "top" : "pull";
    }
    if (c.throttle < 0.05 && v > 8) return "coast";
    return this.kind;
  }

  update(c: CarNow, mass: number, dt: number): Formula | null {
    const k = 1 - Math.exp(-dt * 7);
    this.lon += (c.longitudinalG - this.lon) * k;
    this.lat += (c.lateralG - this.lat) * k;
    this.slope += (c.slopePercent - this.slope) * (1 - Math.exp(-dt * 2));
    const load = c.wheelLoadsN[0] + c.wheelLoadsN[1] + c.wheelLoadsN[2] + c.wheelLoadsN[3];
    this.load += (load - this.load) * k;
    this.air = load < 200 ? this.air + dt : 0;
    this.yaw += (c.lateralG * 9.81 * dt) / Math.max(c.speedMs, 4);
    this.s += c.speedMs * dt;
    this.age += dt;
    this.hill = this.kind === "slope" ? this.hill + dt : this.hill >= 4 ? (this.age > 12 ? 0 : this.hill) : this.hill;

    const now = this.pick(c);
    if (now !== this.kind) {
      if (now === this.want) this.wantS += dt; else { this.want = now; this.wantS = 0; }
      // braking and launching come up at once: they are the ones worth watching from the start
      const quick = now === "brake" || now === "launch" || now === "fly";
      if (quick || (this.wantS > 0.25 && this.age > MIN_S)) this.start(now, c);
    } else { this.want = now; this.wantS = 0; }

    if (this.hold > 0) {
      this.hold -= dt;
      if (this.kind !== "brake" && this.kind !== "launch" && this.kind !== "fly" && this.held) return this.held;
    }
    if (!this.kind) return null;
    this.out = this.line(this.kind, c, mass);
    return this.out;
  }

  private start(kind: Kind | null, c: CarNow): void {
    // the end of a braking or a launch is where its sum comes out: leave it up for a moment
    if ((this.kind === "brake" || this.kind === "launch") && this.out && this.age > 0.6) { this.held = { ...this.out, terms: this.out.terms.map((t) => ({ ...t })), done: true, id: `${this.out.id}` }; this.hold = HOLD_S; }
    if (kind === "corner" || kind === "vector") { if (this.kind !== "corner" && this.kind !== "vector") this.corners++; }
    if (kind === "pull") this.pulls++;
    this.kind = kind; this.want = kind; this.wantS = 0; this.age = 0; this.u = Math.abs(c.speedMs) < 0.5 ? 0 : c.speedMs; this.s = 0; this.seq++;
    if (kind === "vector") this.yaw = 0;
  }

  private line(kind: Kind, c: CarNow, m: number): Formula {
    const v = c.speedMs; const id = `${kind}${this.seq}`; const a = this.lon * g;
    const make = (about: string, terms: Term[]): Formula => ({ id, about, terms, done: false });
    switch (kind) {
      case "brake": {
        const avg = this.s > 0.5 ? (v * v - this.u * this.u) / (2 * this.s) : a;
        return make("v squared equals u squared plus 2 a s", [{ sym: "v", sup: "2", val: n1(v) }, op("="), { sym: "u", sup: "2", val: n1(this.u) }, op("+"), op("2"), { sym: "a", val: n1(avg), ask: this.seq % 2 === 0 }, { sym: "s", val: n0(this.s), ask: this.seq % 2 === 1 }]);
      }
      case "launch": {
        const t = Math.max(this.age, 0.05);
        return make("v equals u plus a t", [{ sym: "v", val: n1(v), ask: true }, op("="), { sym: "u", val: n1(this.u) }, op("+"), { sym: "a", val: n1((v - this.u) / t) }, { sym: "t", val: n1(t) }]);
      }
      case "corner": {
        const F = m * g * Math.hypot(this.lat, this.lon);
        return make("F equals mu R", [{ sym: "F", val: kN(F) }, op("="), { sym: "\u03bc", val: (F / Math.max(this.load, 1)).toFixed(2), ask: true }, { sym: "R", val: kN(this.load) }]);
      }
      case "vector": {
        const x = v * Math.sin(this.yaw); const y = v * Math.cos(this.yaw);
        return make("speed is the size of the velocity vector", [{ sym: "|v|", val: n1(v), ask: true }, op("="), op("\u221a("), { sym: "x", sup: "2", val: n1(x) }, op("+"), { sym: "y", sup: "2", val: n1(y) }, op(")")]);
      }
      case "pull": return this.pulls % 2
        ? make("F equals m a", [{ sym: "F", val: kN(m * a), ask: true }, op("="), { sym: "m", val: n0(m) }, { sym: "a", val: n1(a) }])
        : make("thrust minus drag equals m a", [{ sym: "T", val: kN(m * a + c.dragN) }, op("\u2212"), { sym: "D", val: kN(c.dragN) }, op("="), { sym: "m", val: n0(m) }, { sym: "a", val: n1(a), ask: true }]);
      case "top": return make("thrust minus drag equals m a, and a is nearly nothing", [{ sym: "T", val: kN(m * a + c.dragN) }, op("\u2212"), { sym: "D", val: kN(c.dragN) }, op("="), { sym: "m", val: n0(m) }, { sym: "a", val: n1(a), ask: true }]);
      case "coast": return make("minus drag equals m a", [op("\u2212"), { sym: "D", val: kN(-m * a) }, op("="), { sym: "m", val: n0(m) }, { sym: "a", val: n1(a), ask: true }]);
      case "slope": {
        const th = Math.atan(this.slope / 100);
        return make("weight down the slope is m g sine theta", [{ sym: "mg", val: kN(m * g) }, { sym: "sin \u03b8", val: Math.abs(Math.sin(th)).toFixed(3) }, op("="), { sym: "W", sub: "slope", val: kN(m * g * Math.abs(Math.sin(th))), ask: true }]);
      }
      case "fly": return make("in the air", [{ sym: "s", val: n1(0.5 * g * this.air * this.air) }, op("="), op("\u00bd"), { sym: "g", val: "9.8" }, { sym: "t", sup: "2", val: n1(this.air) }]);
    }
  }
}
