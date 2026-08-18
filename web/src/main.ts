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
import { patternPreview } from "./patterns";
import { loadPreferences, savePreferences } from "./preferences";
import { phaseLabelStyleCode } from "./session-rendering";
import init, { WebSession } from "./wasm/hioh_web";
import "./style.css";

type Screen = "menu" | "countdown" | "session" | "summary" | "exited";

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

type CountdownState = {
  startedAt: number;
  remaining: number;
};

const START_DELAY_SECONDS = 3;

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
  cursorBlink: false,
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

if (testMode) {
  const originalWrite = terminal.write.bind(terminal);
  const writeLog: string[] = [];
  terminal.write = (data: string | Uint8Array) => {
    writeLog.push(typeof data === "string" ? data : "[binary]");
    originalWrite(data);
  };
  (window as unknown as Record<string, unknown>).__hiohWriteLog = writeLog;
}

const fitAddon = new FitAddon();
terminal.loadAddon(fitAddon);
terminal.open(terminalElement);
terminal.textarea?.setAttribute("aria-label", "hioh breathing trainer terminal");
fitAddon.fit();

let screen: Screen = "menu";
let countdown: CountdownState | null = null;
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
    delete appStatus.dataset.phaseFlash;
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

function renderScreen(lines: string[]): void {
  terminal.write(`\x1b[2J\x1b[H${lines.join("\r\n")}\r\n`);
}

function style(text: string, code: string): string {
  return `\x1b[${code}m${text}\x1b[0m`;
}

function renderMenu(): void {
  screen = "menu";
  const focus = menuState.focus;
  const option = patternOption(menuState.pattern);
  const settings = currentPatternSettings(menuState);
  const field = (name: MenuField, label: string, value: string): string => {
    const active = focus === name;
    return `${active ? style(">", "36;1") : " "} ${active ? style(label, "36;1") : label}: ${active ? style(value, "37;1") : value}`;
  };

  renderScreen([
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
  updateVirtualControls();
}

function renderCountdown(): void {
  screen = "countdown";
  if (!countdown) {
    return;
  }

  const option = patternOption(menuState.pattern);
  const settings = currentPatternSettings(menuState);
  const preview = patternPreview(menuState.pattern, settings.seconds);

  renderScreen([
    "",
    style("  h i o h", "36;1"),
    style("  breathing in terminal", "90"),
    "",
    style(`  Preview  ${preview}`, "90"),
    style(`  Exhale, starting in ${countdown.remaining}...`, "90"),
    "",
    style("  Press q to cancel", "90"),
    "",
  ]);
  setStatus(
    `Starting ${option.label} Breathing in ${countdown.remaining}. Preview: ${preview}. Exhale to prepare.`,
    "countdown",
  );
  updateVirtualControls();
}

function progressBarWidth(): number {
  return Math.max(1, Math.min(54, terminal.cols - 4));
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
    progressBar: activeSession.progress_bar(progressBarWidth()),
  };
}

function renderSession(view: SessionView): void {
  const remainingSeconds = Math.ceil(view.remainingMs / 1_000);
  const progressPercent = Math.round(view.progress * 100);
  const cycleLabel = view.infinite
    ? `${view.cycle}/∞`
    : `${view.cycle}/${view.totalCycles}`;
  const phaseLabel = `${view.phaseLabel} for ${remainingSeconds}s`;
  const stateLabel = view.status === "paused" ? "Paused" : "Breathing";

  renderScreen([
    "",
    style("  h i o h", "36;1"),
    style(`  ${stateLabel}  ·  ${view.patternLabel} Breathing`, "90"),
    "",
    `  Phase: ${style(phaseLabel, phaseLabelStyleCode(view.phaseElapsedMs))}`,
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
  appStatus.dataset.progressWidth = String(view.progressBar.length);
  appStatus.dataset.renderMode = "animated";
  appStatus.dataset.progressFormat = "braille";
  appStatus.dataset.phaseFlash = String(
    phaseLabelStyleCode(view.phaseElapsedMs) !== "90",
  );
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
  const completed = view.status === "completed";
  const title = completed ? "Session complete." : "Session ended.";
  renderScreen([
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
  renderScreen([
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

function startCountdown(): void {
  countdown = { startedAt: performance.now(), remaining: START_DELAY_SECONDS };
  renderCountdown();
}

function startSession(): void {
  const settings = currentPatternSettings(menuState);
  session = new WebSession(menuState.pattern, settings.cycles, settings.seconds.toString());
  sessionStartedAt = performance.now();
  screen = "session";
  lastSessionView = null;
  lastSessionRenderAt = 0;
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
  const view = readSessionView(session);
  renderSessionState(view, hostTimeMs);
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
    startCountdown();
    return;
  } else if (key.toLowerCase() === "q" || key === "Escape") {
    renderExited();
    return;
  }
  renderMenu();
}

function handleCountdownKey(key: string): void {
  if (key.toLowerCase() === "q" || key === "Escape") {
    countdown = null;
    renderExited();
  }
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
  } else if (screen === "countdown") {
    renderCountdown();
  } else if (screen === "session" && session) {
    const hostTimeMs = (performance.now() - sessionStartedAt) * timeScale;
    const view = readSessionView(session);
    renderSessionState(view, hostTimeMs);
  } else if (screen === "summary" && lastSessionView) {
    renderSummary(lastSessionView);
  } else if (screen === "exited") {
    renderExited();
  }
}

function handleAppKey(key: string, ctrlKey = false): void {
  if (screen === "menu") {
    handleMenuKey(key);
  } else if (screen === "countdown") {
    handleCountdownKey(key);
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
  if (screen === "countdown" && countdown) {
    const elapsed = (now - countdown.startedAt) * timeScale;
    const remaining = START_DELAY_SECONDS - Math.floor(elapsed / 1_000);
    if (remaining <= 0) {
      countdown = null;
      startSession();
    } else if (remaining !== countdown.remaining) {
      countdown.remaining = remaining;
      renderCountdown();
    }
  } else if (screen === "session") {
    advanceSession(now);
  }
  window.requestAnimationFrame(frame);
}

async function bootstrap(): Promise<void> {
  setStatus("Loading hioh…", "loading");
  try {
    await init();
    renderMenu();
    window.requestAnimationFrame(frame);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    renderScreen(["", style("  hioh could not load", "31;1"), "", `  ${message}`, ""]);
    setStatus(`hioh could not load: ${message}`, "loading");
  }
}

void bootstrap();
