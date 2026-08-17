import { expect, test } from "@playwright/test";
import { adjustMenu, createMenuState, moveMenuFocus } from "../src/menu";

test("menu state moves focus and adjusts session values without a terminal", () => {
  let state = createMenuState();

  expect(state.pattern).toBe("Box");
  expect(state.focus).toBe("pattern");

  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("seconds");
  state = adjustMenu(state, 1);
  expect(state.seconds).toBe(5);

  state = moveMenuFocus(state, "next");
  expect(state.focus).toBe("cycles");
  state = adjustMenu(state, 1);
  expect(state.cycles).toBe(4);

  state = moveMenuFocus(state, "previous");
  expect(state.focus).toBe("seconds");
});
