import { expect, test } from "@playwright/test";

test("starts the default Box Session and returns to the menu after completion", async ({
  page,
}) => {
  await page.goto("./?test=1");

  const status = page.locator("#app-status");
  await expect(page.locator(".xterm")).toBeVisible();
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(status).toContainText("Box Breathing");

  await page.locator(".xterm").click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Enter");

  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toContainText("Starting Box Breathing in");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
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
  await page.goto("./?test=1");

  const status = page.locator("#app-status");
  const terminalInput = page.locator(".xterm-helper-textarea");
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(terminalInput).not.toBeFocused();

  await page.getByRole("button", { name: "Down", exact: true }).click();
  await expect(terminalInput).not.toBeFocused();
});

test("desktop menu hides virtual controls", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.goto("./?test=1");
  await expect(page.locator("#app-status")).toHaveAttribute("data-screen", "menu");

  const controls = page.locator("#virtual-controls");
  await expect(controls).toBeHidden();

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(page.locator("#app-status")).toHaveAttribute("data-screen", "session", {
    timeout: 10_000,
  });
  await expect(controls).toBeHidden();
});

test("responsive breakpoint toggles virtual controls without reload", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.goto("./?test=1");
  const status = page.locator("#app-status");
  const controls = page.locator("#virtual-controls");
  await expect(controls).toBeHidden();

  await page.setViewportSize({ width: 600, height: 800 });
  await expect(controls).toBeVisible();

  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await expect(controls.getByRole("button", { name: "Pause", exact: true })).toBeVisible();

  await page.setViewportSize({ width: 1280, height: 720 });
  await expect(controls).toBeHidden();

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "summary");
});

test("mobile menu arranges virtual controls in two intuitive rows", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("./?test=1");
  await expect(page.locator("#app-status")).toHaveAttribute("data-screen", "menu");

  const layout = await page.evaluate(() => {
    return [...document.querySelectorAll("#menu-controls .control-button")]
      .map((button) => ({
        key: button.getAttribute("data-key"),
        top: Math.round(button.getBoundingClientRect().top),
        left: Math.round(button.getBoundingClientRect().left),
      }))
      .sort((a, b) => a.top - b.top || a.left - b.left);
  });

  expect(layout.map((item) => item.key)).toEqual([
    "ArrowUp",
    "Enter",
    "ArrowLeft",
    "ArrowDown",
    "ArrowRight",
  ]);
});

test("uses virtual controls to navigate the menu and start a session", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("./?test=1");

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
  await expect(controls.getByRole("button", { name: "Enter", exact: true })).toBeVisible();
  await expect(controls.getByRole("button", { name: "Escape", exact: true })).toBeHidden();
  await expect(controls.locator("#session-controls")).toBeHidden();

  await controls.getByRole("button", { name: "Right", exact: true }).click();
  await expect(status).toContainText("Equal Breathing");
  await controls.getByRole("button", { name: "Down", exact: true }).click();
  await controls.getByRole("button", { name: "Right", exact: true }).click();
  await controls.getByRole("button", { name: "Down", exact: true }).click();
  await controls.getByRole("button", { name: "Right", exact: true }).click();
  await expect(status).toContainText("4 Cycles");

  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await expect(controls.getByRole("button", { name: "Pause", exact: true })).toBeVisible();
  await expect(controls.locator("#menu-controls")).toBeHidden();
  await controls.getByRole("button", { name: "Quit", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "summary");

  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "menu");
});

test("selects 4-7-8 and restores saved settings at the menu after reload", async ({
  page,
}) => {
  await page.goto("./?test=1");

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
  await expect(status).toHaveAttribute("data-screen", "countdown");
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
  await page.goto("./?test=1");
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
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
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("./");

  const status = page.locator("#app-status");
  const controls = page.locator("#virtual-controls");
  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });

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
  await page.goto("./?test=1");
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await page.keyboard.press("i");
  await expect(status).toContainText("infinite");
  await page.waitForTimeout(3_500);
  await expect(status).toHaveAttribute("data-screen", "session");

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "summary");
  await expect(status).toContainText("Session ended");
});

test("hiding the page pauses until the user resumes", async ({ page }) => {
  await page.goto("./?test=1");
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });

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
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("./");

  const status = page.locator("#app-status");
  const controls = page.locator("#virtual-controls");
  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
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
  await page.goto("./?test=1");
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
  await page.goto("./?test=1");
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });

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

test("shows a three-second countdown before the session starts", async ({ page }) => {
  await page.goto("./?test=1");
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toContainText("Starting Box Breathing in 3");
  await expect(status).toContainText("Preview");
  await expect(status).toContainText("Exhale");
  await expect(status).toContainText("Inhale(4) - Hold(4) - Exhale(4) - Hold(4)");

  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
});

test("cancels the countdown and returns to the exited screen", async ({ page }) => {
  await page.goto("./?test=1");
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "countdown");

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "exited");
  await expect(status).toContainText("hioh exited");
});

test("hides the terminal cursor on every screen including when focused", async ({ page }) => {
  await page.goto("./?test=1");

  await page.locator(".xterm").click();
  const cursor = page.locator(".xterm-cursor");
  await expect(cursor).toHaveCount(1);
  await expect(cursor).toHaveCSS("display", "none");

  await page.keyboard.press("Enter");
  const status = page.locator("#app-status");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await expect(cursor).toHaveCSS("display", "none");

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "summary");
  await expect(cursor).toHaveCSS("display", "none");

  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(cursor).toHaveCSS("display", "none");

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "exited");
  await expect(cursor).toHaveCSS("display", "none");
});

test("renders full-screen updates atomically without contentless frames", async ({ page }) => {
  await page.goto("./?test=1");
  const status = page.locator("#app-status");
  await expect(status).toHaveAttribute("data-screen", "menu");

  await page.evaluate(() => {
    ((window as unknown as Record<string, unknown>).__hiohWriteLog as string[]).length = 0;
  });

  await page.locator(".xterm").click();
  for (let i = 0; i < 20; i++) {
    await page.keyboard.press(i % 2 === 0 ? "ArrowDown" : "ArrowUp");
  }

  await page.waitForTimeout(200);

  const violations = await page.evaluate(() => {
    const log = (window as unknown as Record<string, unknown>).__hiohWriteLog as string[];
    return log
      .filter((entry) => entry.includes("\x1b[2J\x1b[H"))
      .filter((entry) => entry.replace("\x1b[2J\x1b[H", "").trim().length === 0);
  });

  expect(violations).toEqual([]);
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(status).not.toContainText("starting in");
});

test("reports phase flash state on the active session screen", async ({ page }) => {
  await page.goto("./?test=1");
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });

  await expect(status).toHaveAttribute("data-phase-flash", /^(true|false)$/);
  await page.keyboard.press("q");
});

test("active session shows no numeric percentage", async ({ page }) => {
  await page.goto("./?test=1");
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });

  const rowsText = await page.locator(".xterm-rows").textContent();
  expect(rowsText).not.toMatch(/\d+%/);
  expect(rowsText).toMatch(/for \d+s/);
  await expect(status).toHaveAttribute("data-progress-width", /^[1-9]\d*$/);

  await page.keyboard.press("q");
});
