import { expect, test } from "@playwright/test";
import { PHASE_FLASH_MS, phaseLabelStyleCode } from "../src/session-rendering";

test("phase label style flashes for the first 600 ms and returns to subdued", () => {
  expect(phaseLabelStyleCode(0)).toBe("90");
  expect(phaseLabelStyleCode(150)).toBe("97;1");
  expect(phaseLabelStyleCode(300)).toBe("97;1");
  expect(phaseLabelStyleCode(450)).toBe("97;1");
  expect(phaseLabelStyleCode(PHASE_FLASH_MS - 1)).toBe("90");
  expect(phaseLabelStyleCode(PHASE_FLASH_MS)).toBe("90");
  expect(phaseLabelStyleCode(PHASE_FLASH_MS + 100)).toBe("90");
});
