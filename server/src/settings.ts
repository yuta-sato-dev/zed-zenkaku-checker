import { ALL_KINDS, type Kind } from "./detect.js";

export type Severity = "error" | "warning" | "information" | "hint";

export interface Settings {
  severity: Severity;
  kinds: readonly Kind[];
}

export const DEFAULT_SETTINGS: Settings = {
  severity: "warning",
  kinds: ALL_KINDS,
};

const SEVERITIES: readonly Severity[] = ["error", "warning", "information", "hint"];

/**
 * 外部入力(settings.json 由来)を安全に Settings へ変換する。
 * 不正な値は黙って既定値にフォールバックする。
 */
export function parseSettings(raw: unknown): Settings {
  if (typeof raw !== "object" || raw === null) return DEFAULT_SETTINGS;
  const obj = raw as Record<string, unknown>;

  const severity = SEVERITIES.find((s) => s === obj["severity"]) ?? DEFAULT_SETTINGS.severity;

  let kinds: readonly Kind[] = DEFAULT_SETTINGS.kinds;
  if (Array.isArray(obj["kinds"])) {
    kinds = ALL_KINDS.filter((k) => (obj["kinds"] as unknown[]).includes(k));
  }

  return { severity, kinds };
}
