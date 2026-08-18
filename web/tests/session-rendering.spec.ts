import { expect, test } from "@playwright/test";
import {
  PLAIN_RENDER_INTERVAL_MS,
  shouldRenderPlainSession,
} from "../src/session-rendering";

test("plain sessions wait one second between running updates", () => {
  expect(
    shouldRenderPlainSession(0, PLAIN_RENDER_INTERVAL_MS - 1, "", "running"),
  ).toBe(false);
  expect(
    shouldRenderPlainSession(0, PLAIN_RENDER_INTERVAL_MS, "", "running"),
  ).toBe(true);
});

test("plain sessions render actions and terminal states immediately", () => {
  expect(shouldRenderPlainSession(900, 901, "pause", "paused")).toBe(true);
  expect(shouldRenderPlainSession(900, 901, "resize", "running")).toBe(true);
  expect(shouldRenderPlainSession(900, 901, "", "paused")).toBe(false);
  expect(shouldRenderPlainSession(900, 901, "", "completed")).toBe(true);
  expect(shouldRenderPlainSession(900, 901, "", "quit")).toBe(true);
});
