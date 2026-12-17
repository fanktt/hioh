import { expect, test } from "@playwright/test";

test("menu shows a persisted Sound field defaulting to off", async ({ page }) => {
  await page.goto("./?test=1");
  const status = page.locator("#app-status");
  const rows = page.locator(".xterm-rows");
  await page.locator(".xterm").click();
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(rows).toContainText("Sound: off");

  for (let i = 0; i < 3; i++) {
    await page.keyboard.press("ArrowDown");
  }
  await page.keyboard.press("ArrowRight");
  await expect(rows).toContainText("Sound: on");
  await page.keyboard.press("ArrowLeft");
  await expect(rows).toContainText("Sound: off");
  await page.keyboard.press("ArrowRight");
  await expect(rows).toContainText("Sound: on");

  await page.reload();
  await page.locator(".xterm").click();
  await expect(status).toHaveAttribute("data-screen", "menu");
  for (let i = 0; i < 3; i++) {
    await page.keyboard.press("ArrowDown");
  }
  await expect(rows).toContainText("Sound: on");
});

test("plays audio cues on phase transitions when sound is on", async ({ page }) => {
  await installRecordingAudioContext(page);
  await page.goto("./?test=1");
  const status = page.locator("#app-status");
  await page.locator(".xterm").click();
  for (let i = 0; i < 3; i++) {
    await page.keyboard.press("ArrowDown");
  }
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Enter");

  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await expect
    .poll(async () =>
      page.evaluate(
        () => ((window as unknown as Record<string, string[]>).__hiohCueLog).length,
      ),
    )
    .toBeGreaterThanOrEqual(5);

  const { cues, audio } = await readAudioState(page);
  expect(cues.slice(0, 5)).toEqual(["inhale", "hold", "exhale", "hold", "inhale"]);
  expect(audio.created).toBe(1);
  // Every cue schedules at least one noise layer (the exhale has four).
  expect(audio.sources.length).toBeGreaterThan(cues.length);
  const first = audio.sources[0];
  expect(first.filterType).toBe("lowpass");
  expect(first.fromHz).toBe(240);
  // The closing pitch and the peak level drift a little on every play.
  expect(first.toHz).toBeGreaterThan(720 / 1.1);
  expect(first.toHz).toBeLessThan(720 * 1.1);
  // One envelope per layer: it peaks at or just under the layer gain and
  // ends in silence.
  expect(first.gainRamps).toHaveLength(2);
  expect(first.gainRamps[0]).toBeGreaterThan(0.2 * 0.85);
  expect(first.gainRamps[0]).toBeLessThanOrEqual(0.2 + 1e-6);
  expect(first.gainRamps[1]).toBe(0);
  expect(first.startOffset).toBeGreaterThanOrEqual(0);
  // All layers share one wash bus instead of building one per layer.
  expect(audio.convolvers).toBe(1);

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "summary");
  await page.waitForTimeout(400);
  const afterQuit = await readAudioState(page);
  expect(afterQuit.cues.length).toBe(cues.length);
  expect(afterQuit.audio.sources.length).toBe(audio.sources.length);
});

test("plays the end chime once when a session completes naturally", async ({ page }) => {
  await installRecordingAudioContext(page);
  await page.goto("./?test=1");
  const status = page.locator("#app-status");
  const rows = page.locator(".xterm-rows");
  await expect(status).toHaveAttribute("data-screen", "menu", { timeout: 30_000 });
  await expect(status).toContainText("4s; 12 Cycles");
  await page.locator(".xterm").click();

  // Box navigates Pattern -> Duration -> Cycles -> Sound. Each press is
  // followed by a retrying assertion, so the test waits for xterm's async
  // screen flush instead of racing ahead of it.
  await expect(rows).toContainText(/>\s*Pattern:/);
  await page.keyboard.press("ArrowDown");
  await expect(rows).toContainText(/>\s*Duration:/);
  await page.keyboard.press("ArrowDown");
  await expect(rows).toContainText(/>\s*Cycles:\s*12(?!\d)/);

  for (let i = 0; i < 11; i++) {
    await page.keyboard.press("ArrowLeft");
  }
  await expect(status).toContainText("4s; 1 Cycles");

  await page.keyboard.press("ArrowDown");
  await expect(rows).toContainText(/>\s*Sound:\s*off/);
  await page.keyboard.press("ArrowRight");
  await expect(rows).toContainText(/>\s*Sound:\s*on/);
  await page.keyboard.press("Enter");

  await expect(status).toHaveAttribute("data-screen", "summary", { timeout: 10_000 });
  await expect(status).toContainText("Session complete");
  await page.waitForTimeout(200);

  const { cues, audio } = await readAudioState(page);
  expect(cues[cues.length - 1]).toBe("end-chime");
  expect(cues.filter((cue) => cue === "end-chime")).toHaveLength(1);
  // The chime is the C-major pad: three soft sine tones.
  expect(audio.oscillators.length).toBe(3);
  for (const oscillator of audio.oscillators) {
    expect(oscillator.type).toBe("sine");
    expect(oscillator.gain).toBe(0.09);
    expect(oscillator.gainRamps).toEqual([0.09, 0.0001]);
  }
  expect(audio.oscillators.map((oscillator) => oscillator.fromHz)).toEqual([
    261.63, 329.63, 392.0,
  ]);
});

test("creates no audio context when sound is off", async ({ page }) => {
  await installRecordingAudioContext(page);
  await page.goto("./?test=1");
  const status = page.locator("#app-status");
  await page.locator(".xterm").click();
  await page.keyboard.press("Enter");

  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await page.waitForTimeout(1_000);
  await expect(status).toHaveAttribute("data-screen", "session");

  const { cues, audio } = await readAudioState(page);
  expect(cues).toEqual([]);
  expect(audio.created).toBe(0);
  expect(audio.sources).toEqual([]);

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "summary");
});

test("queues no noise layers while the audio context is suspended", async ({ page }) => {
  await installRecordingAudioContext(page, { resumeBehavior: "pending" });
  await page.goto("./?test=1");
  const status = page.locator("#app-status");
  await page.locator(".xterm").click();
  for (let i = 0; i < 3; i++) {
    await page.keyboard.press("ArrowDown");
  }
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Enter");

  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await page.waitForTimeout(1_500);
  await expect(status).toHaveAttribute("data-screen", "session");

  const { cues, audio } = await readAudioState(page);
  expect(cues.length).toBeGreaterThan(0);
  expect(audio.created).toBe(1);
  expect(audio.resumeCalls).toBe(1);
  expect(audio.sources).toEqual([]);

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "summary");
});

test("keeps the session running when audio is unavailable", async ({ page }) => {
  const pageErrors: string[] = [];
  page.on("pageerror", (error) => pageErrors.push(error.message));
  await installRecordingAudioContext(page, { resumeBehavior: "reject" });
  await page.goto("./?test=1");
  const status = page.locator("#app-status");
  await page.locator(".xterm").click();
  for (let i = 0; i < 3; i++) {
    await page.keyboard.press("ArrowDown");
  }
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Enter");

  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await page.waitForTimeout(1_500);
  await expect(status).toHaveAttribute("data-screen", "session");
  await expect(status).toContainText("Breathing");

  const { cues } = await readAudioState(page);
  expect(cues.length).toBeGreaterThan(0);
  expect(pageErrors).toEqual([]);

  await page.keyboard.press("q");
  await expect(status).toHaveAttribute("data-screen", "summary");
  await expect(status).toContainText("Session ended");
});

async function installRecordingAudioContext(
  page: import("@playwright/test").Page,
  options: { resumeBehavior?: "resolve" | "pending" | "reject" } = {},
): Promise<void> {
  await page.addInitScript((resumeBehavior) => {
    (window as unknown as Record<string, unknown>).__hiohAudio = {
      created: 0,
      resumeCalls: 0,
      state: "suspended",
      resumeBehavior,
      sources: [] as Array<NodeRecord>,
      oscillators: [] as Array<NodeRecord>,
      convolvers: 0,
    };
    const audioState = (
      window as unknown as {
        __hiohAudio: {
          created: number;
          resumeCalls: number;
          state: string;
          resumeBehavior: string;
          sources: Array<NodeRecord>;
          oscillators: Array<NodeRecord>;
          convolvers: number;
        };
      }
    ).__hiohAudio;
    // Oscillator + noise layers are created node-by-node, so the fake links
    // whatever is created while a node is "current" back to it.
    interface NodeRecord {
      type: string | null;
      filterType: string | null;
      fromHz: number | null;
      toHz: number | null;
      q: number | null;
      gain: number | null;
      gainRamps: number[];
      startOffset: number | null;
      startedAt: number | null;
      stoppedAt: number | null;
    }
    let current: NodeRecord | null = null;
    class FakeAudioContext {
      state: string;
      currentTime: number;
      destination: object;

      sampleRate: number;

      constructor() {
        audioState.created += 1;
        this.state = audioState.state;
        this.currentTime = 0;
        this.destination = {};
        this.sampleRate = 8000;
      }

      resume(): Promise<void> {
        audioState.resumeCalls += 1;
        if (audioState.resumeBehavior === "reject") {
          return Promise.reject(new Error("autoplay blocked"));
        }
        if (audioState.resumeBehavior === "pending") {
          return new Promise(() => {});
        }
        this.state = "running";
        return Promise.resolve();
      }

      createBuffer(_channels: number, length: number, sampleRate: number) {
        return {
          length,
          sampleRate,
          getChannelData: () => new Float32Array(length * (_channels / Math.max(_channels, 1)) || length),
        };
      }

      createBufferSource() {
        const sourceRecord: NodeRecord = {
          type: null,
          filterType: null,
          fromHz: null,
          toHz: null,
          q: null,
          gain: null,
          gainRamps: [],
          startOffset: null,
          startedAt: null,
          stoppedAt: null,
        };
        current = sourceRecord;
        audioState.sources.push(sourceRecord);
        return {
          buffer: null,
          loop: false,
          connect: () => {},
          start: (time: number, offset?: number) => {
            sourceRecord.startedAt = time;
            sourceRecord.startOffset = offset ?? null;
          },
          stop: (time: number) => {
            sourceRecord.stoppedAt = time;
          },
        };
      }

      createBiquadFilter() {
        const record = current;
        return {
          frequency: {
            setValueAtTime: (value: number) => {
              if (record) record.fromHz = value;
            },
            exponentialRampToValueAtTime: (value: number) => {
              if (record) record.toHz = value;
            },
          },
          Q: {
            set value(q: number) {
              if (record) record.q = q;
            },
          },
          set type(value: string) {
            if (record) record.filterType = value;
          },
          get type() {
            return record?.filterType ?? "";
          },
          connect: () => {},
        };
      }

      createConvolver() {
        audioState.convolvers += 1;
        return {
          buffer: null,
          connect: () => {},
        };
      }

      createOscillator() {
        const record: NodeRecord = {
          type: null,
          filterType: null,
          fromHz: null,
          toHz: null,
          q: null,
          gain: null,
          gainRamps: [],
          startOffset: null,
          startedAt: null,
          stoppedAt: null,
        };
        audioState.oscillators.push(record);
        current = record;
        return {
          get type(): OscillatorType | null {
            return record.type as OscillatorType | null;
          },
          set type(value: OscillatorType) {
            record.type = value;
          },
          frequency: {
            setValueAtTime: (value: number) => {
              record.fromHz = value;
            },
            linearRampToValueAtTime: (value: number) => {
              record.toHz = value;
            },
          },
          connect: () => {},
          start: (time: number) => {
            record.startedAt = time;
          },
          stop: (time: number) => {
            record.stoppedAt = time;
          },
        };
      }

      createGain() {
        const record = current;
        return {
          gain: {
            value: 1,
            setValueAtTime: (value: number) => {
              if (record) record.gain = value;
            },
            linearRampToValueAtTime: (value: number) => {
              if (record) record.gainRamps.push(value);
            },
            setValueCurveAtTime: (values: Float32Array) => {
              // Record the envelope as its peak and its final value.
              if (record) record.gainRamps.push(Math.max(...values), values[values.length - 1]);
            },
          },
          connect: () => {},
        };
      }
    }
    window.AudioContext = FakeAudioContext as unknown as typeof AudioContext;
  }, options.resumeBehavior ?? "resolve");
}

async function readAudioState(page: import("@playwright/test").Page): Promise<{
  cues: string[];
  audio: {
    created: number;
    resumeCalls: number;
    convolvers: number;
    sources: Array<{
      filterType: string | null;
      fromHz: number | null;
      toHz: number | null;
      q: number | null;
      gain: number | null;
      gainRamps: number[];
      startOffset: number | null;
    }>;
    oscillators: Array<{
      type: string | null;
      fromHz: number | null;
      toHz: number | null;
      gain: number | null;
      gainRamps: number[];
    }>;
  };
}> {
  return page.evaluate(() => {
    const state = (window as unknown as {
      __hiohCueLog: string[];
      __hiohAudio: {
        created: number;
        resumeCalls: number;
        convolvers: number;
        sources: Array<{
          filterType: string | null;
          fromHz: number | null;
          toHz: number | null;
          q: number | null;
          gain: number | null;
          gainRamps: number[];
          startOffset: number | null;
        }>;
        oscillators: Array<{
          type: string | null;
          fromHz: number | null;
          toHz: number | null;
          gain: number | null;
          gainRamps: number[];
        }>;
      };
    });
    return {
      cues: [...state.__hiohCueLog],
      audio: {
        created: state.__hiohAudio.created,
        resumeCalls: state.__hiohAudio.resumeCalls,
        convolvers: state.__hiohAudio.convolvers,
        sources: [...state.__hiohAudio.sources],
        oscillators: [...state.__hiohAudio.oscillators],
      },
    };
  });
}

test("starts the default Box Session and returns to the menu after completion", async ({
  page,
}) => {
  await page.goto("./?test=1");

  const status = page.locator("#app-status");
  await expect(page.locator(".xterm")).toBeVisible();
  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(status).toContainText("Box Breathing");
  await expect(status).toContainText("12 Cycles");

  await page.locator(".xterm").click();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Enter");

  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toContainText("Starting Box Breathing in");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await expect(status).toContainText("Breathing");
  await expect(status).toHaveAttribute("data-screen", "summary", { timeout: 15_000 });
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
  await expect(controls.getByRole("button", { name: "Infinite", exact: true })).toBeVisible();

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
        width: Math.round(button.getBoundingClientRect().width),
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
  const up = layout.find((item) => item.key === "ArrowUp");
  const down = layout.find((item) => item.key === "ArrowDown");
  expect(up).toMatchObject({ left: down?.left, width: down?.width });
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
  await expect(status).toContainText("13 Cycles");

  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });
  await expect(controls.getByRole("button", { name: "Infinite", exact: true })).toBeVisible();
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
  await expect(status).toContainText("13 Cycles");

  await page.keyboard.press("Enter");
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await page.reload();

  await expect(status).toHaveAttribute("data-screen", "menu");
  await expect(status).toContainText("Equal Breathing");
  await expect(status).toContainText("6s");
  await expect(status).toContainText("13 Cycles");
  await expect(status).not.toHaveAttribute("data-screen", "session");

  await page.keyboard.press("ArrowRight");
  await expect(status).toContainText("4-7-8 Breathing");
  await expect(status).toContainText("fixed timing");
});

test("uses virtual controls to toggle infinite and quit", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("./");

  const status = page.locator("#app-status");
  const controls = page.locator("#virtual-controls");
  await controls.getByRole("button", { name: "Enter", exact: true }).click();
  await expect(status).toHaveAttribute("data-screen", "countdown");
  await expect(status).toHaveAttribute("data-screen", "session", { timeout: 10_000 });

  await expect(controls.getByRole("button", { name: "Pause", exact: true })).toHaveCount(0);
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

test("visibility changes do not pause the session", async ({ page }) => {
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
  await expect(status).toContainText("Breathing");

  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      value: "visible",
    });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect(status).not.toContainText("Paused");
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
  await expect(status).toContainText("cycle 1/12");

  await page.setViewportSize({ width: 320, height: 640 });
  await page.evaluate(() => {
    window.dispatchEvent(new Event("orientationchange"));
    window.visualViewport?.dispatchEvent(new Event("resize"));
  });

  await expect(controls).toBeVisible();
  await expect(controls.getByRole("button", { name: "Infinite", exact: true })).toBeVisible();
  await expect(status).toHaveAttribute("data-screen", "session");
  await expect(status).toHaveAttribute("data-progress-width", /^[1-9]\d*$/);
  await expect(status).toContainText("cycle 1/12");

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

  await page.keyboard.press("p");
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
