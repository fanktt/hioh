export const PHASE_FLASH_MS = 600;

export function phaseLabelStyleCode(phaseElapsedMs: number): string {
  // Negative or non-finite elapsed time must not trigger the flash.
  if (!(phaseElapsedMs > 0 && phaseElapsedMs < PHASE_FLASH_MS)) {
    return "90";
  }

  const t = phaseElapsedMs / PHASE_FLASH_MS;
  const glow = Math.sin(t * Math.PI);
  return glow > 0.3 ? "97;1" : "90";
}
