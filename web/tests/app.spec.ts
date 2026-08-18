import { expect, test } from "@playwright/test";

test("starts the default Box Session and returns to the menu after completion", async ({
  page,
}) => {
  await page.goto("/?test=1");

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

test("selects 4-7-8 and restores saved settings at the menu after reload", async ({
  page,
}) => {
  await page.goto("/?test=1");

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
  await page.goto("/?test=1");
  const status = page.locator("#app-status");

  await page.locator(".xterm").click();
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

test("toggles infinite cycles and keeps the session running until quit", async ({
  page,
}) => {
  await page.goto("/?test=1");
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
  await page.goto("/?test=1");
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

test("exiting from the menu shows an exited state and restarts on Enter", async ({
  page,
}) => {
  await page.goto("/?test=1");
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
  await page.goto("/?test=1");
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
