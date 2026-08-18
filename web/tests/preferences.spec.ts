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
      settings: {
        ...preferences.settings,
        box: { seconds: 8n, cycles: 2 },
        equal: { seconds: 6n, cycles: 4 },
      },
      plain: false,
      plainOverride: false,
    },
    storage,
  );

  expect(loadPreferences(storage)).toEqual({
    pattern: "equal",
    settings: {
      box: { seconds: 8n, cycles: 2 },
      equal: { seconds: 6n, cycles: 4 },
      "four-seven-eight": { seconds: 4n, cycles: 3 },
    },
    plain: false,
    plainOverride: false,
  });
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
    settings: {
      box: { seconds: 1n, cycles: 9 },
      equal: { seconds: 5n, cycles: 3 },
      "four-seven-eight": { seconds: 2n ** 64n - 1n, cycles: 1 },
    },
    plain: false,
    plainOverride: false,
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

test("reduced-motion defaults to Plain until a saved override is present", () => {
  const storage = new MemoryStorage();

  expect(defaultPreferences(true).plain).toBe(true);
  expect(loadPreferences(storage, true).plain).toBe(true);

  savePreferences(
    { ...defaultPreferences(true), plain: false, plainOverride: true },
    storage,
  );
  expect(loadPreferences(storage, true).plain).toBe(false);
});

test("does not persist an untouched system Plain default as an override", () => {
  const storage = new MemoryStorage();

  savePreferences(defaultPreferences(true), storage);

  expect(loadPreferences(storage, false).plain).toBe(false);
  expect(loadPreferences(storage, false).plainOverride).toBe(false);
});
