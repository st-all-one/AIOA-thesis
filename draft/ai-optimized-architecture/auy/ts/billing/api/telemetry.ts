import type { Telemetry } from "./contracts.ts";

export class RecordingTelemetry implements Telemetry {
  readonly spans: string[] = [];
  readonly events: string[] = [];
  readonly fields: Array<Record<string, unknown>> = [];

  span<T>(name: string, fn: () => T): T {
    this.spans.push(name);
    return fn();
  }

  logEvent(name: string, fields: Record<string, unknown> = {}): void {
    this.events.push(name);
    this.fields.push(fields);
  }
}
