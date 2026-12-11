import { provideTelemetry } from "../api/registry.ts";
import { RecordingTelemetry } from "../api/telemetry.ts";

// Injected, so a test can read spans without intercepting globals.
provideTelemetry(() => new RecordingTelemetry());
