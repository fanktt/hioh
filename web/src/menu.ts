import {
  MAX_CYCLES,
  MAX_SECONDS,
  defaultPreferences,
  type BreathingPattern,
  type MenuPreferences,
  type PatternSettings,
} from "./preferences";
import {
  patternOption,
  patternOptions,
  type PatternOption,
} from "./patterns";

export {
  MAX_CYCLES,
  MAX_SECONDS,
  type BreathingPattern,
  type MenuPreferences,
  type PatternSettings,
} from "./preferences";
export { patternOption, patternOptions, type PatternOption } from "./patterns";

export type MenuField = "pattern" | "seconds" | "cycles" | "plain";
export type MenuFocusDirection = "next" | "previous";

export type MenuState = Readonly<{
  pattern: BreathingPattern;
  settings: Readonly<Record<BreathingPattern, PatternSettings>>;
  plain: boolean;
  plainOverride: boolean;
  focus: MenuField;
}>;

export function createMenuState(
  preferences: MenuPreferences = defaultPreferences(),
): MenuState {
  return {
    pattern: preferences.pattern,
    settings: cloneSettings(preferences.settings),
    plain: preferences.plain,
    plainOverride: preferences.plainOverride,
    focus: "pattern",
  };
}

export function currentPatternSettings(state: MenuState): PatternSettings {
  return state.settings[state.pattern];
}

export function menuPreferences(state: MenuState): MenuPreferences {
  return {
    pattern: state.pattern,
    settings: cloneSettings(state.settings),
    plain: state.plain,
    plainOverride: state.plainOverride,
  };
}

export function moveMenuFocus(
  state: MenuState,
  direction: MenuFocusDirection,
): MenuState {
  const fields = fieldsFor(state.pattern);
  const focus = fields.includes(state.focus) ? state.focus : "pattern";
  const currentIndex = fields.indexOf(focus);
  const nextIndex =
    direction === "next"
      ? Math.min(currentIndex + 1, fields.length - 1)
      : Math.max(currentIndex - 1, 0);
  return { ...state, focus: fields[nextIndex] };
}

export function selectPattern(state: MenuState, direction: 1 | -1): MenuState {
  const currentIndex = patternOptions.findIndex((option) => option.id === state.pattern);
  const nextIndex =
    (currentIndex + direction + patternOptions.length) % patternOptions.length;
  const pattern = patternOptions[nextIndex].id;
  const focus = patternOption(pattern).usesDuration || state.focus !== "seconds"
    ? state.focus
    : "cycles";
  return { ...state, pattern, focus };
}

export function adjustMenu(state: MenuState, direction: 1 | -1): MenuState {
  const settings = currentPatternSettings(state);
  if (state.focus === "seconds" && patternOption(state.pattern).usesDuration) {
    const current = typeof settings.seconds === "bigint" ? settings.seconds : 1n;
    return {
      ...state,
      settings: {
        ...state.settings,
        [state.pattern]: {
          ...settings,
          seconds: clampBigInt(current + BigInt(direction), 1n, MAX_SECONDS),
        },
      },
    };
  }
  if (state.focus === "cycles") {
    const current = Number.isSafeInteger(settings.cycles) ? settings.cycles : 1;
    return {
      ...state,
      settings: {
        ...state.settings,
        [state.pattern]: {
          ...settings,
          cycles: clamp(current + direction, 1, MAX_CYCLES),
        },
      },
    };
  }
  if (state.focus === "plain") {
    return { ...state, plain: direction > 0, plainOverride: true };
  }
  return state;
}

function fieldsFor(pattern: BreathingPattern): readonly MenuField[] {
  return patternOption(pattern).usesDuration
    ? ["pattern", "seconds", "cycles", "plain"]
    : ["pattern", "cycles", "plain"];
}

function cloneSettings(
  settings: Readonly<Record<BreathingPattern, PatternSettings>>,
): Record<BreathingPattern, PatternSettings> {
  const cloned = {} as Record<BreathingPattern, PatternSettings>;
  for (const option of patternOptions) {
    cloned[option.id] = { ...settings[option.id] };
  }
  return cloned;
}

function clamp(value: number, minimum: number, maximum: number): number {
  return Math.min(maximum, Math.max(minimum, value));
}

function clampBigInt(value: bigint, minimum: bigint, maximum: bigint): bigint {
  return value < minimum ? minimum : value > maximum ? maximum : value;
}
