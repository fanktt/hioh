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
import { shouldRenderPlainSession } from "./session-rendering";
import init, { WebSession } from "./wasm/hioh_web";
import wasmUrl from "./wasm/hioh_web_bg.wasm?url";
import "./style.css";

type Screen = "menu" | "session" | "summary" | "exited";

type SessionView = {
  plain: boolean;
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
const menuControlsElement = document.querySelector<HTMLDivElement>("#menu-controls");
const sessionControlsElement = document.querySelector<HTMLDivElement>("#session-controls");
const sessionPauseButton = document.querySelector<HTMLButtonElement>("#session-pause");
const sessionInfiniteButton = document.querySelector<HTMLButtonElement>("#session-infinite");
const virtualControlButtons = document.querySelectorAll<HTMLButtonElement>(
  "#virtual-controls [data-key]",
);

if (
  !terminalElement ||
  !statusElement ||
  !menuControlsElement ||
  !sessionControlsElement ||
  !sessionPauseButton ||
  !sessionInfiniteButton
) {
  throw new Error("hioh web shell is missing its terminal elements");
}

const appStatus = statusElement;
const menuControls = menuControlsElement;
const sessionControls = sessionControlsElement;
const pauseButton = sessionPauseButton;
const infiniteButton = sessionInfiniteButton;

const testMode = new URLSearchParams(window.location.search).has("test");
const timeScale = testMode ? 20 : 1;
let menuState: MenuState = createMenuState(loadPreferences());

const terminal = new Terminal({
  convertEol: true,
  cursorBlink: !menuState.plain,
  cursorStyle: "bar",
  fontSize: 16,
  lineHeight: 1.35,
  rows: 24,
  screenReaderMode: true,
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
terminal.textarea?.setAttribute("aria-label", "hioh breathing trainer terminal");
fitAddon.fit();

let screen: Screen = "menu";
let session: WebSession | null = null;
let sessionStartedAt = 0;
let lastSessionView: SessionView | null = null;
let lastSessionRenderAt = 0;
let fitFrame: number | null = null;

function setStatus(message: string, nextScreen: Screen | "loading"): void {
  appStatus.dataset.screen = nextScreen;
  appStatus.textContent = message;
  if (nextScreen !== "session") {
    delete appStatus.dataset.progressWidth;
    delete appStatus.dataset.renderMode;
    delete appStatus.dataset.progressFormat;
  }
}

function updateVirtualControls(): void {
  const sessionIsActive = screen === "session" && session !== null;
  menuControls.hidden = sessionIsActive;
  sessionControls.hidden = !sessionIsActive;
  if (!sessionIsActive || !session) {
    return;
  }

  const paused = session.status() === "paused";
  const pauseLabel = paused ? "Resume" : "Pause";
  pauseButton.textContent = pauseLabel;
  pauseButton.setAttribute("aria-label", pauseLabel);
  infiniteButton.setAttribute("aria-pressed", String(session.infinite()));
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
  terminal.options.cursorBlink = !menuState.plain;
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
    field("plain", "Plain", menuState.plain ? "On" : "Off"),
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
  const displaySummary = menuState.plain ? "Plain: On" : "Plain: Off";
  setStatus(
    `Hioh menu ready. ${option.label} Breathing Pattern selected. ${settingSummary}. ${displaySummary}.`,
    "menu",
  );
  updateVirtualControls();
}

function progressBarWidth(): number {
  return Math.max(1, Math.min(54, terminal.cols - 4));
}

function readSessionView(activeSession: WebSession, plain: boolean): SessionView {
  return {
    plain,
    status: activeSession.status(),
    patternLabel: activeSession.pattern_label(),
    cycle: activeSession.cycle(),
    totalCycles: activeSession.total_cycles(),
    infinite: activeSession.infinite(),
    phaseLabel: plain
      ? activeSession.accessible_phase_label()
      : activeSession.phase_label(),
    phaseSeconds: activeSession.phase_seconds(),
    phaseElapsedMs: activeSession.phase_elapsed_ms(),
    remainingMs: activeSession.remaining_ms(),
    progress: activeSession.progress(),
    activeElapsedMs: activeSession.active_elapsed_ms(),
    progressBar: plain
      ? activeSession.plain_progress_bar(progressBarWidth())
      : activeSession.progress_bar(progressBarWidth()),
  };
}

function renderSession(view: SessionView): void {
  terminal.options.cursorBlink = !view.plain;
  clearTerminal();
  const remainingSeconds = Math.ceil(view.remainingMs / 1_000);
  const progressPercent = Math.round(view.progress * 100);
  const cycleLabel = view.infinite
    ? `${view.cycle}/${view.plain ? "inf" : "∞"}`
    : `${view.cycle}/${view.totalCycles}`;
  const phaseLabel = `${view.phaseLabel} for ${remainingSeconds}s`;
  const stateLabel = view.status === "paused" ? "Paused" : "Breathing";
  const decorate = (text: string, code: string): string =>
    view.plain ? text : style(text, code);

  writeLines([
    "",
    decorate("  h i o h", "36;1"),
    decorate(`  ${stateLabel}  ·  ${view.patternLabel} Breathing`, "90"),
    "",
    `  Phase: ${decorate(phaseLabel, "37;1")}`,
    `  Cycle: ${decorate(cycleLabel, "36;1")}`,
    "",
    `  ${decorate(view.progressBar, "36")}`,
    `  ${decorate(`${progressPercent}%`, "90")}`,
    "",
    view.status === "paused"
      ? decorate("  Press p to resume from inhale   i infinite   q quit", "90")
      : decorate("  Press p to pause   i infinite   q quit", "90"),
    "",
  ]);
  setStatus(
    `${stateLabel}: ${view.phaseLabel}, cycle ${cycleLabel}${view.infinite ? " (infinite)" : ""}`,
    "session",
  );
  appStatus.dataset.progressWidth = String(view.progressBar.length);
  appStatus.dataset.renderMode = view.plain ? "plain" : "animated";
  appStatus.dataset.progressFormat = view.plain ? "ascii" : "braille";
  updateVirtualControls();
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
  updateVirtualControls();
}

function renderExited(): void {
  screen = "exited";
  session = null;
  lastSessionView = null;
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
  updateVirtualControls();
}

function restartApp(): void {
  menuState = createMenuState(loadPreferences());
  lastSessionView = null;
  renderMenu();
}

function startSession(): void {
  const settings = currentPatternSettings(menuState);
  session = new WebSession(menuState.pattern, settings.cycles, settings.seconds.toString());
  sessionStartedAt = performance.now();
  screen = "session";
  lastSessionView = null;
  lastSessionRenderAt = 0;
  terminal.options.cursorBlink = !menuState.plain;
  renderSession(readSessionView(session, menuState.plain));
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
  const view = readSessionView(session, menuState.plain);
  const shouldRender =
    !menuState.plain ||
    shouldRenderPlainSession(lastSessionRenderAt, hostTimeMs, action, view.status);
  if (shouldRender) {
    renderSessionState(view, hostTimeMs);
  }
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

function handleSessionKey(key: string, ctrlKey = false): void {
  if (!session) {
    return;
  }
  const normalizedKey = key.toLowerCase();
  const action =
    ctrlKey && normalizedKey === "c"
      ? "quit"
      : normalizedKey === "q"
        ? "quit"
        : !ctrlKey && normalizedKey === "p"
          ? "pause"
          : !ctrlKey && normalizedKey === "i"
            ? "infinite"
            : "";
  if (!action) {
    return;
  }
  applySessionAction(action);
}

function renderSessionState(view: SessionView, renderedAt: number | null = null): void {
  lastSessionView = view;
  if (renderedAt !== null) {
    lastSessionRenderAt = renderedAt;
  }
  renderSession(view);
  if (view.status === "completed" || view.status === "quit") {
    renderSummary(view);
  }
}

function renderCurrentScreen(): void {
  if (screen === "menu") {
    renderMenu();
  } else if (screen === "session" && session) {
    const hostTimeMs = (performance.now() - sessionStartedAt) * timeScale;
    const view = readSessionView(session, menuState.plain);
    if (
      !menuState.plain ||
      shouldRenderPlainSession(lastSessionRenderAt, hostTimeMs, "resize", view.status)
    ) {
      renderSessionState(view, hostTimeMs);
    }
  } else if (screen === "summary" && lastSessionView) {
    renderSummary(lastSessionView);
  } else if (screen === "exited") {
    renderExited();
  }
}

function handleAppKey(key: string, ctrlKey = false): void {
  if (screen === "menu") {
    handleMenuKey(key);
  } else if (screen === "session") {
    handleSessionKey(key, ctrlKey);
  } else if (screen === "summary" && key === "Enter") {
    renderMenu();
  } else if (screen === "exited" && key === "Enter") {
    restartApp();
  }
}

for (const button of virtualControlButtons) {
  button.addEventListener("click", () => {
    const key = button.dataset.key;
    if (key) {
      handleAppKey(key);
    }
  });
}

terminal.onKey(({ domEvent }) => {
  domEvent.preventDefault();
  domEvent.stopPropagation();
  handleAppKey(domEvent.key, domEvent.ctrlKey);
});

document.addEventListener("keydown", (domEvent) => {
  if (domEvent.defaultPrevented) {
    return;
  }
  domEvent.preventDefault();
  handleAppKey(domEvent.key, domEvent.ctrlKey);
});

function scheduleTerminalFit(): void {
  if (fitFrame !== null) {
    return;
  }
  fitFrame = window.requestAnimationFrame(() => {
    fitFrame = null;
    fitAddon.fit();
    renderCurrentScreen();
  });
}

window.addEventListener("resize", scheduleTerminalFit);
window.addEventListener("orientationchange", scheduleTerminalFit);
window.visualViewport?.addEventListener("resize", scheduleTerminalFit);
window.visualViewport?.addEventListener("scroll", scheduleTerminalFit);
const resizeObserver = new ResizeObserver(scheduleTerminalFit);
resizeObserver.observe(terminalElement);

document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "hidden" && session?.status() === "running") {
    applySessionAction("pause");
  } else if (document.visibilityState === "visible") {
    scheduleTerminalFit();
  }
});

function frame(now: number): void {
  advanceSession(now);
  window.requestAnimationFrame(frame);
}

async function bootstrap(): Promise<void> {
  setStatus("Loading hioh…", "loading");
  try {
    const navigationId =
      new URLSearchParams(window.location.search).get("hioh_navigation") ?? "boot";
    const wasmBuildUrl = `${wasmUrl}?hioh_build=${encodeURIComponent(
      __HIOH_BUILD_ID__,
    )}&hioh_navigation=${encodeURIComponent(navigationId)}`;
    await init(wasmBuildUrl);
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
