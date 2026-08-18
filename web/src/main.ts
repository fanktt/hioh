import { FitAddon } from "@xterm/addon-fit";
import { Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import {
  adjustMenu,
  currentPatternSettings,
  createMenuState,
  menuPreferences,
  moveMenuFocus,
  patternOption,
  selectPattern,
  type MenuField,
  type MenuState,
} from "./menu";
import { loadPreferences, savePreferences } from "./preferences";
import init, { WebSession } from "./wasm/hioh_web";
import "./style.css";

type Screen = "menu" | "session" | "summary" | "exited";

type SessionView = {
  status: string;
  patternLabel: string;
  cycle: number;
  totalCycles: number;
  infinite: boolean;
  phaseLabel: string;
  phaseSeconds: number;
  phaseElapsedMs: number;
  remainingMs: number;
  progress: number;
  activeElapsedMs: number;
  progressBar: string;
};

const terminalElement = document.querySelector<HTMLDivElement>("#terminal");
const statusElement = document.querySelector<HTMLParagraphElement>("#app-status");

if (!terminalElement || !statusElement) {
  throw new Error("hioh web shell is missing its terminal elements");
}

const appStatus = statusElement;

const terminal = new Terminal({
  convertEol: true,
  cursorBlink: true,
  cursorStyle: "bar",
  fontSize: 16,
  lineHeight: 1.35,
  rows: 24,
  scrollback: 0,
  theme: {
    background: "#0a0f19",
    foreground: "#e8eef7",
    cursor: "#7dd3fc",
    selectionBackground: "#26415f",
    black: "#0a0f19",
    blue: "#7dd3fc",
    cyan: "#67e8f9",
    brightBlue: "#bae6fd",
    brightCyan: "#cffafe",
    brightWhite: "#ffffff",
    brightBlack: "#607086",
  },
});
const fitAddon = new FitAddon();
terminal.loadAddon(fitAddon);
terminal.open(terminalElement);
fitAddon.fit();
terminal.focus();

const testMode = new URLSearchParams(window.location.search).has("test");
const timeScale = testMode ? 20 : 1;
let menuState: MenuState = createMenuState(loadPreferences());
let screen: Screen = "menu";
let session: WebSession | null = null;
let sessionStartedAt = 0;

function setStatus(message: string, nextScreen: Screen | "loading"): void {
  appStatus.dataset.screen = nextScreen;
  appStatus.textContent = message;
}

function clearTerminal(): void {
  terminal.write("\x1b[2J\x1b[H");
}

function writeLines(lines: string[]): void {
  terminal.write(`${lines.join("\r\n")}\r\n`);
}

function style(text: string, code: string): string {
  return `\x1b[${code}m${text}\x1b[0m`;
}

function renderMenu(): void {
  screen = "menu";
  clearTerminal();
  const focus = menuState.focus;
  const option = patternOption(menuState.pattern);
  const settings = currentPatternSettings(menuState);
  const field = (name: MenuField, label: string, value: string): string => {
    const active = focus === name;
    return `${active ? style(">", "36;1") : " "} ${active ? style(label, "36;1") : label}: ${active ? style(value, "37;1") : value}`;
  };

  writeLines([
    "",
    style("  h i o h", "36;1"),
    style("  breathing in terminal", "90"),
    "",
    field("pattern", "Pattern", `< ${option.label} >`),
    style(`    ${option.phases}`, "90"),
    "",
    ...(option.usesDuration
      ? [field("seconds", "Duration", `${settings.seconds} s`)]
      : [style("  Duration: fixed 4s / 7s / 8s", "90")]),
    field("cycles", "Cycles", `${settings.cycles}`),
    "",
    style(`  ${option.description}.`, "90"),
    "",
    style("  up/down move focus   left/right adjust", "90"),
    style("  Enter start          q quit", "90"),
    "",
  ]);
  const settingSummary = option.usesDuration
    ? `${settings.seconds}s; ${settings.cycles} Cycles`
    : `fixed timing; ${settings.cycles} Cycles`;
  setStatus(
    `Hioh menu ready. ${option.label} Breathing Pattern selected. ${settingSummary}.`,
    "menu",
  );
  terminal.focus();
}

function readSessionView(activeSession: WebSession): SessionView {
  return {
    status: activeSession.status(),
    patternLabel: activeSession.pattern_label(),
    cycle: activeSession.cycle(),
    totalCycles: activeSession.total_cycles(),
    infinite: activeSession.infinite(),
    phaseLabel: activeSession.phase_label(),
    phaseSeconds: activeSession.phase_seconds(),
    phaseElapsedMs: activeSession.phase_elapsed_ms(),
    remainingMs: activeSession.remaining_ms(),
    progress: activeSession.progress(),
    activeElapsedMs: activeSession.active_elapsed_ms(),
    progressBar: activeSession.progress_bar(54),
  };
}

function renderSession(view: SessionView): void {
  clearTerminal();
  const remainingSeconds = Math.ceil(view.remainingMs / 1_000);
  const progressPercent = Math.round(view.progress * 100);
  const cycleLabel = view.infinite ? `${view.cycle}/∞` : `${view.cycle}/${view.totalCycles}`;
  const phaseLabel = `${view.phaseLabel} for ${remainingSeconds}s`;
  const stateLabel = view.status === "paused" ? "Paused" : "Breathing";

  writeLines([
    "",
    style("  h i o h", "36;1"),
    style(`  ${stateLabel}  ·  ${view.patternLabel} Breathing`, "90"),
    "",
    `  Phase: ${style(phaseLabel, "37;1")}`,
    `  Cycle: ${style(cycleLabel, "36;1")}`,
    "",
    `  ${style(view.progressBar, "36")}`,
    `  ${style(`${progressPercent}%`, "90")}`,
    "",
    view.status === "paused"
      ? style("  Press p to resume from inhale   i infinite   q quit", "90")
      : style("  Press p to pause   i infinite   q quit", "90"),
    "",
  ]);
  setStatus(
    `${stateLabel}: ${view.phaseLabel}, cycle ${cycleLabel}${view.infinite ? " (infinite)" : ""}`,
    "session",
  );
}

function formatElapsed(milliseconds: number): string {
  const totalSeconds = Math.floor(milliseconds / 1_000);
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return minutes > 0 ? `${minutes}m ${seconds}s` : `${seconds}s`;
}

function renderSummary(view: SessionView): void {
  screen = "summary";
  clearTerminal();
  const completed = view.status === "completed";
  const title = completed ? "Session complete." : "Session ended.";
  writeLines([
    "",
    style("  h i o h", "36;1"),
    "",
    style(`  ${title}`, "37;1"),
    `  Total active time: ${formatElapsed(view.activeElapsedMs)}`,
    "",
    style("  Press Enter to return to the menu", "90"),
    "",
  ]);
  setStatus(
    `${title} Total active time: ${formatElapsed(view.activeElapsedMs)}. Press Enter to return to the menu.`,
    "summary",
  );
  terminal.focus();
}

function renderExited(): void {
  screen = "exited";
  session = null;
  clearTerminal();
  writeLines([
    "",
    style("  h i o h", "36;1"),
    "",
    style("  hioh exited.", "37;1"),
    "",
    style("  Press Enter to restart", "90"),
    "",
  ]);
  setStatus("hioh exited. Press Enter to restart.", "exited");
  terminal.focus();
}

function restartApp(): void {
  menuState = createMenuState(loadPreferences());
  renderMenu();
}

function startSession(): void {
  const settings = currentPatternSettings(menuState);
  session = new WebSession(menuState.pattern, settings.cycles, settings.seconds.toString());
  sessionStartedAt = performance.now();
  screen = "session";
  renderSession(readSessionView(session));
}

function advanceSession(now: number): void {
  advanceSessionAt((now - sessionStartedAt) * timeScale, "");
}

function applySessionAction(action: string): void {
  advanceSessionAt((performance.now() - sessionStartedAt) * timeScale, action);
}

function advanceSessionAt(hostTimeMs: number, action: string): void {
  if (screen !== "session" || !session) {
    return;
  }
  session.advance_to(hostTimeMs, action);
  renderSessionState(readSessionView(session));
}

function handleMenuKey(key: string): void {
  if (key === "ArrowDown") {
    menuState = moveMenuFocus(menuState, "next");
  } else if (key === "ArrowUp") {
    menuState = moveMenuFocus(menuState, "previous");
  } else if (key === "ArrowLeft" || key === "ArrowRight") {
    const direction: 1 | -1 = key === "ArrowRight" ? 1 : -1;
    menuState =
      menuState.focus === "pattern"
        ? selectPattern(menuState, direction)
        : adjustMenu(menuState, direction);
    savePreferences(menuPreferences(menuState));
  } else if (key === "Enter") {
    savePreferences(menuPreferences(menuState));
    startSession();
    return;
  } else if (key.toLowerCase() === "q" || key === "Escape") {
    renderExited();
    return;
  }
  renderMenu();
}

function handleSessionKey(event: KeyboardEvent): void {
  if (!session) {
    return;
  }
  const key = event.key.toLowerCase();
  const action =
    event.ctrlKey && key === "c"
      ? "quit"
      : key === "q"
        ? "quit"
        : !event.ctrlKey && key === "p"
          ? "pause"
          : !event.ctrlKey && key === "i"
            ? "infinite"
          : "";
  if (!action) {
    return;
  }
  applySessionAction(action);
}

function renderSessionState(view: SessionView): void {
  renderSession(view);
  if (view.status === "completed" || view.status === "quit") {
    renderSummary(view);
  }
}

terminal.onKey(({ domEvent }) => {
  domEvent.preventDefault();
  if (screen === "menu") {
    handleMenuKey(domEvent.key);
  } else if (screen === "session") {
    handleSessionKey(domEvent);
  } else if (screen === "summary" && domEvent.key === "Enter") {
    renderMenu();
  } else if (screen === "exited" && domEvent.key === "Enter") {
    restartApp();
  }
});

window.addEventListener("resize", () => fitAddon.fit());
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "hidden" && session?.status() === "running") {
    applySessionAction("pause");
  }
});

function frame(now: number): void {
  advanceSession(now);
  window.requestAnimationFrame(frame);
}

async function bootstrap(): Promise<void> {
  setStatus("Loading hioh…", "loading");
  try {
    await init();
    renderMenu();
    window.requestAnimationFrame(frame);
  } catch (error) {
    clearTerminal();
    const message = error instanceof Error ? error.message : String(error);
    writeLines(["", style("  hioh could not load", "31;1"), "", `  ${message}`, ""]);
    setStatus(`hioh could not load: ${message}`, "loading");
  }
}

void bootstrap();
