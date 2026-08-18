import { expect, test } from "@playwright/test";

let publishedNavigation = 0;

function appUrl(path: string): string {
  const publishedCommit = process.env.HIOH_PUBLISHED_COMMIT;
  if (!publishedCommit) {
    return path;
  }

  const separator = path.includes("?") ? "&" : "?";
  const publishedRun = process.env.HIOH_PUBLISHED_RUN ?? "local";
  publishedNavigation += 1;
  return `${path}${separator}hioh_commit=${encodeURIComponent(
    publishedCommit,
  )}&hioh_run=${encodeURIComponent(publishedRun)}&hioh_navigation=${publishedNavigation}`;
}

test("starts the default Box Session and returns to the menu after completion", async ({
  page,
}) => {
  await page.goto(appUrl("./?test=1"));

  const status = page.locator("#app-status");
  await expect(page.locator(".xterm")).toBeVisible();
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(status).toContainText("Box Breathing");

  await page.locator(".xterm").click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Enter");

  await expect(status).toHaveAttribute("data-screen", "session");
  await expect(status).toContainText("Breathing");
  await expect(status).toHaveAttribute("data-screen", "summary", { timeout: 10_000 });
  await expect(status).toContainText("Session complete");
  await expect(status).toContainText("Total active time");

  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(status).toContainText("Box Breathing");
});

test("does not focus the terminal input when the mobile menu loads", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(appUrl("./?test=1"));

  const status = page.locator("#app-status");
  const terminalInput = page.locator(".xterm-helper-textarea");
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(terminalInput).not.toBeFocused();

  await page.getByRole("button", { name: "Down", exact: true }).click();
  await expect(terminalInput).not.toBeFocused();
});

test("uses reduced motion as the default for an accessible Plain Session", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto(appUrl("./?test=1"));

  const status = page.locator("#app-status");
  await expect(status).toContainText("Plain: On");
  await expect(page.locator(".xterm-accessibility")).toBeAttached();
  await expect(page.locator(".xterm-helper-textarea")).toHaveAttribute(
    "aria-label",
    "hioh breathing trainer terminal",
  );

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-render-mode", "plain");
  await expect(status).toHaveAttribute("data-progress-format", "ascii");
  await expect(status).toContainText("Breathing: Inhale");
  await expect(status).toContainText("Hold after inhale", { timeout: 2_000 });
  await expect(status).toContainText("Hold after exhale", { timeout: 2_000 });

  const terminalText = await page.locator(".xterm-rows").innerText();
  expect(terminalText).toMatch(/[-#]{4,}/);
  expect(terminalText).not.toMatch(/[\u2800-\u28ff]/);
  const hasColoredOutput = await page.evaluate(() =>
    [...document.querySelectorAll("#terminal .xterm-rows span")].some((element) =>
      element.getAttribute("style")?.includes("color"),
    ),
  );
  expect(hasColoredOutput).toBe(false);

  await page.keyboard.press("q");
});

test("a saved Plain override wins over the reduced-motion system default", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto(appUrl("./?test=1"));

  const status = page.locator("#app-status");
  await expect(status).toContainText("Plain: On");
  await page.locator(".xterm").click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowLeft");
  await expect(status).toContainText("Plain: Off");

  await page.reload();
  await expect(status).toContainText("Plain: Off");
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-render-mode", "animated");
  await page.keyboard.press("q");
});

test("uses virtual controls to navigate the menu and start a session", async ({
  page,
}) => {
  await page.goto(appUrl("./?test=1"));

  const status = page.locator("#app-status");
  const controls = page.locator("#virtual-controls");
  for (const [name, arrow] of [
    ["Up", "↑"],
    ["Down", "↓"],
    ["Left", "←"],
    ["Right", "→"],
  ]) {
    const button = controls.getByRole("button", { name, exact: true });
    await expect(button).toBeVisible();
    await expect(button).toContainText(arrow);
  }
  for (const name of ["Enter", "Escape"]) {
    await expect(controls.getByRole("button", { name, exact: true })).toBeVisible();
  }
  await expect(controls.locator("#session-controls")).toBeHidden();

  await controls.getByRole("button", { name: "Right", exact: true }).click();
  await expect(status).toContainText("Equal Breathing");
  await controls.getByRole("button", { name: "Down", exact: true }).click();
  await controls.getByRole("button", { name: "Right", exact: true }).click();
  await controls.getByRole("button", { name: "Down", exact: true }).click();
  await controls.getByRole("button", { name: "Right", exact: true }).click();
  await expect(status).toContainText("4 Cycles");

  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "session");
  await expect(controls.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
  await expect(controls.locator("#menu-controls")).toBeHidden();
  await controls.getByRole("button", { name: "Quit", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "summary");

  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "menu");
  await controls.getByRole("button", { name: "Escape", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "exited");
  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "menu");
});

test("selects 4-7-8 and restores saved settings at the menu after reload", async ({
  page,
}) => {
  await page.goto(appUrl("./?test=1"));

  const status = page.locator("#app-status");
  await page.locator(".xterm").click();
  await page.keyboard.press("ArrowRight");
  await expect(status).toContainText("Equal Breathing");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowRight");
  await expect(status).toContainText("Equal Breathing");
  await expect(status).toContainText("6s");
  await expect(status).toContainText("4 Cycles");

  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "session");
  await page.reload();

  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(status).toContainText("Equal Breathing");
  await expect(status).toContainText("6s");
  await expect(status).toContainText("4 Cycles");
  await expect(status).not.toHaveAttribute("data-screen", "session");

  await page.keyboard.press("ArrowRight");
  await expect(status).toContainText("4-7-8 Breathing");
  await expect(status).toContainText("fixed timing");
});

test("pauses and resumes from inhale in the current cycle", async ({ page }) => {
  await page.goto(appUrl("./?test=1"));
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "session");
  await expect(status).toContainText("Hold", { timeout: 2_000 });

  await page.keyboard.press("p");
  await expect(status).toContainText("Paused");
  await page.waitForTimeout(300);
  await expect(status).toContainText("Paused");

  await page.keyboard.press("p");
  await expect(status).toContainText("Breathing: Inhale");
  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "summary");
  await expect(status).toContainText("Session ended");
});

test("uses virtual controls to pause, resume, toggle infinite, and quit", async ({
  page,
}) => {
  await page.goto(appUrl("./"));

  const status = page.locator("#app-status");
  const controls = page.locator("#virtual-controls");
  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "session");

  await controls.getByRole("button", { name: "Pause", exact: true }).click();
  await expect(status).toContainText("Paused");
  await expect(controls.getByRole("button", { name: "Resume", exact: true })).toBeVisible();

  await controls.getByRole("button", { name: "Resume", exact: true }).click();
  await expect(status).toContainText("Breathing: Inhale");
  await controls.getByRole("button", { name: "Infinite", exact: true }).click();
  await expect(status).toContainText("infinite");
  await expect(controls.getByRole("button", { name: "Infinite", exact: true })).toHaveAttribute(
    "aria-pressed",
    "true",
  );

  await controls.getByRole("button", { name: "Quit", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "summary");
  await expect(status).toContainText("Session ended");
});

test("toggles infinite cycles and keeps the session running until quit", async ({
  page,
}) => {
  await page.goto(appUrl("./?test=1"));
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "session");
  await page.keyboard.press("i");
  await expect(status).toContainText("infinite");
  await page.waitForTimeout(3_500);
  await expect(status).toHaveAttribute("data-screen", "session");

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "summary");
  await expect(status).toContainText("Session ended");
});

test("hiding the page pauses until the user resumes", async ({ page }) => {
  await page.goto(appUrl("./?test=1"));
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "session");

  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      value: "hidden",
    });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect(status).toContainText("Paused");

  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      value: "visible",
    });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await page.waitForTimeout(300);
  await expect(status).toContainText("Paused");

  await page.keyboard.press("p");
  await expect(status).toContainText("Breathing: Inhale");
  await page.keyboard.press("q");
});

test("keeps virtual controls and a progress cell after a narrow session resize", async ({
  page,
}) => {
  await page.goto(appUrl("./"));

  const status = page.locator("#app-status");
  const controls = page.locator("#virtual-controls");
  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await controls.getByRole("button", { name: "Pause", exact: true }).click();
  await expect(status).toContainText("Paused");
  await expect(status).toContainText("cycle 1/3");

  await page.setViewportSize({ width: 320, height: 640 });
  await page.evaluate(() => {
    window.dispatchEvent(new Event("orientationchange"));
    window.visualViewport?.dispatchEvent(new Event("resize"));
  });

  await expect(controls).toBeVisible();
  await expect(controls.getByRole("button", { name: "Resume", exact: true })).toBeVisible();
  await expect(status).toHaveAttribute("data-screen", "session");
  await expect(status).toHaveAttribute("data-progress-width", /^[1-9]\d*$/);
  await expect(status).toContainText("cycle 1/3");

  const dimensions = await page.evaluate(() => ({
    clientWidth: document.documentElement.clientWidth,
    scrollWidth: document.documentElement.scrollWidth,
  }));
  expect(dimensions.scrollWidth).toBeLessThanOrEqual(dimensions.clientWidth + 1);

  await controls.getByRole("button", { name: "Quit", exact: true }).click();
});

test("exiting from the menu shows an exited state and restarts on Enter", async ({
  page,
}) => {
  await page.goto(appUrl("./?test=1"));
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "exited");
  await expect(status).toContainText("hioh exited");

  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(status).toContainText("Box Breathing");
});

test("matches native modifier behavior for session controls", async ({ page }) => {
  await page.goto(appUrl("./?test=1"));
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "session");

  await page.keyboard.press("Control+p");
  await expect(status).toHaveAttribute("data-screen", "session");
  await expect(status).not.toContainText("Paused");
  await page.keyboard.press("Control+i");
  await expect(status).toHaveAttribute("data-screen", "session");
  await expect(status).not.toContainText("infinite");

  await page.keyboard.press("Control+c");
  await expect(status).toHaveAttribute("data-screen", "summary");
  await expect(status).toContainText("Session ended");
});
