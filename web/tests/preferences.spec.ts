import { expect, test } from "@playwright/test";
import {
  PREFERENCES_STORAGE_KEY,
  defaultPreferences,
  loadPreferences,
  savePreferences,
  type StorageLike,
} from "../src/preferences";

class MemoryStorage implements StorageLike {
  value: string | null = null;

  getItem(key: string): string | null {
    expect(key).toBe(PREFERENCES_STORAGE_KEY);
    return this.value;
  }

  setItem(key: string, value: string): void {
    expect(key).toBe(PREFERENCES_STORAGE_KEY);
    this.value = value;
  }
}

test("preferences round-trip the selected pattern and every pattern setting", () => {
  const storage = new MemoryStorage();
  const preferences = defaultPreferences();

  savePreferences(
    {
      pattern: "equal",
      sound: true,
      settings: {
        ...preferences.settings,
        box: { seconds: 8n, cycles: 2 },
        equal: { seconds: 6n, cycles: 4 },
      },
    },
    storage,
  );

  expect(loadPreferences(storage)).toEqual({
    pattern: "equal",
    sound: true,
    settings: {
      box: { seconds: 8n, cycles: 2 },
      equal: { seconds: 6n, cycles: 4 },
      "four-seven-eight": { seconds: 4n, cycles: 12 },
    },
  });
});

test("preferences normalize an invalid sound value to off", () => {
  const storage = new MemoryStorage();
  storage.value = JSON.stringify({
    pattern: "box",
    sound: "yes",
    settings: {},
  });

  const loaded = loadPreferences(storage);
  expect(loaded.sound).toBe(false);
  expect(loaded).toEqual(defaultPreferences());
});

test("preferences recover from malformed and out-of-range storage", () => {
  const storage = new MemoryStorage();
  storage.value = JSON.stringify({
    pattern: "not-a-pattern",
    settings: {
      box: { seconds: 0, cycles: 100 },
      equal: { seconds: 2.5, cycles: "many" },
      "four-seven-eight": { seconds: Number.MAX_VALUE, cycles: -2 },
    },
  });

  expect(loadPreferences(storage)).toEqual({
    pattern: "box",
    sound: false,
    settings: {
      box: { seconds: 1n, cycles: 99 },
      equal: { seconds: 5n, cycles: 12 },
      "four-seven-eight": { seconds: 2n ** 64n - 1n, cycles: 1 },
    },
  });

  storage.value = "not json";
  expect(loadPreferences(storage)).toEqual(defaultPreferences());
});

test("storage failures do not prevent safe defaults", () => {
  const storage: StorageLike = {
    getItem: () => {
      throw new Error("storage unavailable");
    },
    setItem: () => {
      throw new Error("storage unavailable");
    },
  };

  expect(loadPreferences(storage)).toEqual(defaultPreferences());
  expect(() => savePreferences(defaultPreferences(), storage)).not.toThrow();
});

test("legacy stored Plain values do not affect loaded preferences", () => {
  const storage = new MemoryStorage();
  storage.value = JSON.stringify({
    pattern: "box",
    settings: {},
    plain: true,
    plainOverride: true,
  });

  expect(loadPreferences(storage)).toEqual(defaultPreferences());
});
