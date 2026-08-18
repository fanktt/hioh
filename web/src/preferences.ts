import { patternOptions, type BreathingPattern } from "./patterns";

export const PREFERENCES_STORAGE_KEY = "hioh.menu.preferences";
export const MAX_CYCLES = 9;
export const MAX_SECONDS = 2n ** 64n - 1n;

export type { BreathingPattern } from "./patterns";

export type PatternSettings = Readonly<{
  seconds: bigint;
  cycles: number;
}>;

export type MenuPreferences = Readonly<{
  pattern: BreathingPattern;
  settings: Readonly<Record<BreathingPattern, PatternSettings>>;
  plain: boolean;
  plainOverride: boolean;
}>;

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

export function defaultPreferences(
  reducedMotion = prefersReducedMotion(),
): MenuPreferences {
  return {
    pattern: "box",
    settings: defaultSettings(),
    plain: reducedMotion,
    plainOverride: false,
  };
}

export function normalizePreferences(
  value: unknown,
  reducedMotion = prefersReducedMotion(),
): MenuPreferences {
  const defaults = defaultPreferences(reducedMotion);
  if (!isRecord(value)) {
    return defaults;
  }

  const settingsValue = isRecord(value.settings) ? value.settings : {};
  const plainValue = typeof value.plain === "boolean" ? value.plain : undefined;
  const plainOverride =
    plainValue !== undefined &&
    (typeof value.plainOverride === "boolean" ? value.plainOverride : true);
  return {
    pattern: isBreathingPattern(value.pattern) ? value.pattern : defaults.pattern,
    settings: normalizeAllSettings(settingsValue, defaults.settings),
    plain: plainOverride && plainValue !== undefined ? plainValue : defaults.plain,
    plainOverride,
  };
}

export function loadPreferences(
  storage?: StorageLike,
  reducedMotion = prefersReducedMotion(),
): MenuPreferences {
  const target = storage ?? browserStorage();
  if (!target) {
    return defaultPreferences(reducedMotion);
  }

  try {
    const encoded = target.getItem(PREFERENCES_STORAGE_KEY);
    if (!encoded) {
      return defaultPreferences(reducedMotion);
    }
    return normalizePreferences(JSON.parse(encoded) as unknown, reducedMotion);
  } catch {
    return defaultPreferences(reducedMotion);
  }
}

export function savePreferences(
  preferences: MenuPreferences,
  storage?: StorageLike,
): void {
  const target = storage ?? browserStorage();
  if (!target) {
    return;
  }

  try {
    const normalized = normalizePreferences(preferences);
    const encoded = {
      pattern: normalized.pattern,
      settings: serializeAllSettings(normalized.settings),
      ...(normalized.plainOverride ? { plain: normalized.plain } : {}),
    };
    target.setItem(
      PREFERENCES_STORAGE_KEY,
      JSON.stringify(encoded),
    );
  } catch {
    // A denied or unavailable localStorage must not interrupt a session.
  }
}

function normalizeSettings(value: unknown, fallback: PatternSettings): PatternSettings {
  const candidate = isRecord(value) ? value : {};
  return {
    seconds: normalizeSeconds(candidate.seconds, fallback.seconds),
    cycles: clampInteger(candidate.cycles, fallback.cycles, 1, MAX_CYCLES),
  };
}

function defaultSettings(): Record<BreathingPattern, PatternSettings> {
  const settings = {} as Record<BreathingPattern, PatternSettings>;
  for (const option of patternOptions) {
    settings[option.id] = {
      seconds: BigInt(option.defaultSeconds),
      cycles: option.defaultCycles,
    };
  }
  return settings;
}

function normalizeAllSettings(
  value: Record<string, unknown>,
  fallbacks: Readonly<Record<BreathingPattern, PatternSettings>>,
): Record<BreathingPattern, PatternSettings> {
  const settings = {} as Record<BreathingPattern, PatternSettings>;
  for (const option of patternOptions) {
    settings[option.id] = normalizeSettings(value[option.id], fallbacks[option.id]);
  }
  return settings;
}

function serializeSettings(settings: PatternSettings): Record<string, string | number> {
  return { seconds: settings.seconds.toString(), cycles: settings.cycles };
}

function serializeAllSettings(
  settings: Readonly<Record<BreathingPattern, PatternSettings>>,
): Record<string, Record<string, string | number>> {
  const serialized = {} as Record<string, Record<string, string | number>>;
  for (const option of patternOptions) {
    serialized[option.id] = serializeSettings(settings[option.id]);
  }
  return serialized;
}

function normalizeSeconds(value: unknown, fallback: bigint): bigint {
  let candidate: bigint;
  if (typeof value === "bigint") {
    candidate = value;
  } else if (typeof value === "number") {
    if (!Number.isFinite(value) || !Number.isInteger(value)) {
      return fallback;
    }
    try {
      candidate = BigInt(value);
    } catch {
      return fallback;
    }
  } else if (typeof value === "string" && /^-?\d+$/.test(value)) {
    try {
      candidate = BigInt(value);
    } catch {
      return fallback;
    }
  } else {
    return fallback;
  }
  return clampBigInt(candidate, 1n, MAX_SECONDS);
}

function clampBigInt(value: bigint, minimum: bigint, maximum: bigint): bigint {
  return value < minimum ? minimum : value > maximum ? maximum : value;
}

function clampInteger(
  value: unknown,
  fallback: number,
  minimum: number,
  maximum: number,
): number {
  if (typeof value !== "number" || !Number.isFinite(value) || !Number.isInteger(value)) {
    return fallback;
  }
  return Math.min(maximum, Math.max(minimum, value));
}

function isBreathingPattern(value: unknown): value is BreathingPattern {
  return (
    typeof value === "string" &&
    patternOptions.some((option) => option.id === value)
  );
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function browserStorage(): StorageLike | null {
  if (typeof window === "undefined") {
    return null;
  }
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

export function prefersReducedMotion(): boolean {
  return (
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}
