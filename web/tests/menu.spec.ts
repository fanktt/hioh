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

test("menu state selects every pattern and keeps per-pattern settings", () => {
  let state = createMenuState();

  expect(state.pattern).toBe("box");
  expect(state.focus).toBe("pattern");

  state = selectPattern(state, 1);
  expect(state.pattern).toBe("equal");
  expect(state.settings.equal).toEqual({ seconds: 5n, cycles: 3 });

  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("seconds");
  state = adjustMenu(state, 1);
  expect(state.settings.equal.seconds).toBe(6n);

  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("cycles");
  state = adjustMenu(state, 1);
  expect(state.settings.equal.cycles).toBe(4);

  state = moveMenuFocus(state, "previous");
  state = moveMenuFocus(state, "previous");
  expect(state.focus).toBe("pattern");

  state = selectPattern(state, 1);
  expect(state.pattern).toBe("four-seven-eight");
  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("cycles");
  state = selectPattern(state, -1);
  expect(state.pattern).toBe("equal");
  expect(state.settings.equal).toEqual({ seconds: 6n, cycles: 4 });

  state = selectPattern(state, -1);
  expect(state.pattern).toBe("box");
  expect(state.settings.box).toEqual({ seconds: 4n, cycles: 3 });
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

test("menu exposes a persistent Plain preference", () => {
  let state = createMenuState();

  state = moveMenuFocus(state, "next");
  state = moveMenuFocus(state, "next");
  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("plain");
  expect(state.plain).toBe(false);
  expect(state.plainOverride).toBe(false);

  state = adjustMenu(state, 1);
  expect(state.plain).toBe(true);
  expect(state.plainOverride).toBe(true);
  expect(menuPreferences(state).plain).toBe(true);

  state = adjustMenu(state, -1);
  expect(state.plain).toBe(false);
});
