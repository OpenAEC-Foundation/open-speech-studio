/** One live capture, one processing segment, plus the final drain on Stop. */
export class MeetingSession<T> {
  state: "idle" | "starting" | "recording" | "finishing" = "idle";
  pending: Promise<void> | null = null;
  private readonly io: {
    start(): Promise<void>; segment(): Promise<T>; stop(): Promise<T>;
    result(value: T): void; error(error: unknown): void;
  };
  constructor(io: MeetingSession<T>["io"]) { this.io = io; }
  async start() {
    if (this.state !== "idle") throw new Error("Recording is already active or finalizing");
    this.state = "starting";
    try { await this.io.start(); this.state = "recording"; }
    catch (error) { this.state = "idle"; throw error; }
  }
  capture(): Promise<boolean> {
    if (this.state !== "recording" || this.pending) return Promise.resolve(false);
    this.pending = this.io.segment().then(value => this.io.result(value), error => this.io.error(error)).finally(() => { this.pending = null; });
    return this.pending.then(() => true);
  }
  async stop() {
    if (this.state !== "recording") return;
    this.state = "finishing";
    // Close capture immediately, even when the previous segment is still busy.
    const final = this.io.stop().then(value => ({ ok: true as const, value }), error => ({ ok: false as const, error }));
    try {
      await this.pending;
      const result = await final;
      if (!result.ok) throw result.error;
      this.io.result(result.value);
    } finally { this.state = "idle"; }
  }
}
