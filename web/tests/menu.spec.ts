import { expect, test } from "@playwright/test";
import {
  MAX_CYCLES,
  MAX_SECONDS,
  adjustMenu,
  createMenuState,
  menuPreferences,
  moveMenuFocus,
  selectPattern,
} from "../src/menu";
import { defaultPreferences } from "../src/preferences";

test("menu state selects every pattern and keeps per-pattern settings", () => {
  let state = createMenuState();

  expect(state.pattern).toBe("box");
  expect(state.focus).toBe("pattern");

  state = selectPattern(state, 1);
  expect(state.pattern).toBe("equal");
  expect(state.settings.equal).toEqual({ seconds: 5n, cycles: 12 });

  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("seconds");
  state = adjustMenu(state, 1);
  expect(state.settings.equal.seconds).toBe(6n);

  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("cycles");
  state = adjustMenu(state, 1);
  expect(state.settings.equal.cycles).toBe(13);

  state = moveMenuFocus(state, "previous");
  state = moveMenuFocus(state, "previous");
  expect(state.focus).toBe("pattern");

  state = selectPattern(state, 1);
  expect(state.pattern).toBe("four-seven-eight");
  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("cycles");
  state = selectPattern(state, -1);
  expect(state.pattern).toBe("equal");
  expect(state.settings.equal).toEqual({ seconds: 6n, cycles: 13 });

  state = selectPattern(state, -1);
  expect(state.pattern).toBe("box");
  expect(state.settings.box).toEqual({ seconds: 4n, cycles: 12 });
});

test("menu values follow native bounds and fixed patterns skip duration", () => {
  let state = createMenuState();

  state = {
    ...state,
    focus: "seconds",
    settings: {
      ...state.settings,
      box: { seconds: 1n, cycles: 1 },
    },
  };
  state = adjustMenu(state, -1);
  expect(state.settings.box.seconds).toBe(1n);
  state = {
    ...state,
    settings: {
      ...state.settings,
      box: { seconds: MAX_SECONDS, cycles: MAX_CYCLES },
    },
  };
  state = adjustMenu(state, 1);
  expect(state.settings.box.seconds).toBe(MAX_SECONDS);

  state = { ...state, focus: "cycles" };
  state = adjustMenu(state, 1);
  expect(state.settings.box.cycles).toBe(MAX_CYCLES);
  state = adjustMenu(state, -1);
  expect(state.settings.box.cycles).toBe(MAX_CYCLES - 1);

  state = { ...state, focus: "pattern" };
  state = selectPattern(state, 1);
  state = selectPattern(state, 1);
  expect(state.pattern).toBe("four-seven-eight");
  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("cycles");
});

test("menu toggles sound on and off and carries it into preferences", () => {
  let state = createMenuState({ ...defaultPreferences(), sound: true });

  expect(state.sound).toBe(true);
  state = moveMenuFocus(state, "next");
  state = moveMenuFocus(state, "next");
  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("sound");

  state = adjustMenu(state, 1);
  expect(state.sound).toBe(true);
  state = adjustMenu(state, -1);
  expect(state.sound).toBe(false);
  state = adjustMenu(state, -1);
  expect(state.sound).toBe(false);

  expect(menuPreferences(state).sound).toBe(false);
});

test("menu exposes pattern, duration, cycle, and sound fields", () => {
  let state = createMenuState();

  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("seconds");
  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("cycles");
  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("sound");
  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("sound");

  state = { ...state, pattern: "four-seven-eight" };
  state = moveMenuFocus(state, "previous");
  expect(state.focus).toBe("cycles");
  state = moveMenuFocus(state, "previous");
  expect(state.focus).toBe("pattern");
});
