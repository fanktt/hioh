export const patternOptions = [
  {
    id: "box",
    label: "Box",
    phases: "inhale - hold - exhale - hold",
    description: "All four phases, equal duration",
    usesDuration: true,
    defaultSeconds: 4,
    defaultCycles: 12,
  },
  {
    id: "equal",
    label: "Equal",
    phases: "inhale - exhale",
    description: "Simple in-and-out rhythm",
    usesDuration: true,
    defaultSeconds: 5,
    defaultCycles: 12,
  },
  {
    id: "four-seven-eight",
    label: "4-7-8",
    phases: "inhale - hold - exhale",
    description: "Fixed timing; relax & sleep",
    usesDuration: false,
    defaultSeconds: 4,
    defaultCycles: 12,
  },
] as const;

export type BreathingPattern = (typeof patternOptions)[number]["id"];
export type PatternOption = (typeof patternOptions)[number];

export function patternOption(pattern: BreathingPattern): PatternOption {
  return patternOptions.find((option) => option.id === pattern) ?? patternOptions[0];
}

export function patternPreview(pattern: BreathingPattern, seconds: bigint): string {
  if (pattern === "four-seven-eight") {
    return "Inhale(4) - Hold(7) - Exhale(8)";
  }

  const option = patternOption(pattern);
  return option.phases
    .split(" - ")
    .map((phase) => `${phase.charAt(0).toUpperCase() + phase.slice(1)}(${seconds})`)
    .join(" - ");
}
