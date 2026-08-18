export const PLAIN_RENDER_INTERVAL_MS = 1_000;

export function shouldRenderPlainSession(
  lastRenderedAt: number,
  hostTimeMs: number,
  action: string,
  status: string,
): boolean {
  // Explicit user or layout actions may redraw immediately; animation frames use "".
  if (action !== "" || status === "completed" || status === "quit") {
    return true;
  }
  return hostTimeMs - lastRenderedAt >= PLAIN_RENDER_INTERVAL_MS;
}
