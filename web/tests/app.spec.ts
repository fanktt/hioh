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
