import { readFileSync } from "node:fs";
import { initSync } from "../src/wasm/hioh_web";

let ready = false;

// Unit specs run in Node, where the browser's async `init()` cannot fetch the
// module, so they load the built wasm synchronously before using the shared
// core (for example the Audio Cue design).
export function initWasmForTests(): void {
  if (ready) {
    return;
  }
  const module = readFileSync(new URL("../src/wasm/hioh_web_bg.wasm", import.meta.url));
  initSync({ module });
  ready = true;
}
