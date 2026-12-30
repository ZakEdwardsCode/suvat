/*
 * Frames a second, and what each one costs: the game's own code (ms) and the graphics chip (ms, where the browser can
 * time it). Added for SUVAT, December 2026. Not part of LibreCorsa.
 */
interface TimerExt { TIME_ELAPSED_EXT: number; GPU_DISJOINT_EXT: number }

export class FrameMeter {
  private readonly ext: TimerExt | null;
  private readonly waiting: WebGLQuery[] = [];
  private readonly spare: WebGLQuery[] = [];
  private open: WebGLQuery | null = null;
  private frames = 0;
  private drawn = 0;
  private code = 0;
  private chip = 0;
  private chipCount = 0;
  private since = 0;
  private startedAt = 0;
  private worst = 0;
  private last = 0;

  constructor(private readonly gl: WebGL2RenderingContext) {
    this.ext = gl.getExtension("EXT_disjoint_timer_query_webgl2") as TimerExt | null;
  }

  begin(): void {
    this.startedAt = performance.now();
    // One frame in four is timed on the chip: enough for an average, and it costs nothing
    if (!this.ext || this.frames++ % 4 || this.waiting.length > 6) return;
    this.open = this.spare.pop() ?? this.gl.createQuery();
    if (this.open) this.gl.beginQuery(this.ext.TIME_ELAPSED_EXT, this.open);
  }

  end(drew: boolean): void {
    const now = performance.now();
    if (this.open && this.ext) {
      this.gl.endQuery(this.ext.TIME_ELAPSED_EXT);
      this.waiting.push(this.open);
      this.open = null;
    }
    while (this.ext && this.waiting.length) {
      const q = this.waiting[0];
      if (!this.gl.getQueryParameter(q, this.gl.QUERY_RESULT_AVAILABLE)) break;
      this.waiting.shift();
      const ns = this.gl.getQueryParameter(q, this.gl.QUERY_RESULT) as number;
      if (!this.gl.getParameter(this.ext.GPU_DISJOINT_EXT) && ns > 0) { this.chip += ns / 1e6; this.chipCount++; }
      this.spare.push(q);
    }
    if (!drew) return;
    if (this.last) this.worst = Math.max(this.worst, now - this.last);
    this.last = now;
    this.code += now - this.startedAt;
    this.drawn++;
  }

  /** The averages since last asked, or null when there is nothing to say yet */
  read(): { fps: number; code: number; chip: number | null; worst: number } | null {
    const now = performance.now();
    const span = now - this.since;
    const n = this.drawn;
    const out = n && this.since && span < 3000 ? { fps: (n * 1000) / span, code: this.code / n, chip: this.chipCount ? this.chip / this.chipCount : null, worst: this.worst } : null;
    this.since = now;
    this.drawn = this.code = this.chip = this.chipCount = this.worst = 0;
    return out;
  }
}

/** The one driving now */
export const frameMeter: { now: FrameMeter | null } = { now: null };
