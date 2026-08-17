export const patternOptions = [
  {
    id: "box",
    label: "Box",
    phases: "inhale - hold - exhale - hold",
    description: "All four phases, equal duration",
    usesDuration: true,
    defaultSeconds: 4,
    defaultCycles: 3,
  },
  {
    id: "equal",
    label: "Equal",
    phases: "inhale - exhale",
    description: "Simple in-and-out rhythm",
    usesDuration: true,
    defaultSeconds: 5,
    defaultCycles: 3,
  },
  {
    id: "four-seven-eight",
    label: "4-7-8",
    phases: "inhale - hold - exhale",
    description: "Fixed timing; relax & sleep",
    usesDuration: false,
    defaultSeconds: 4,
    defaultCycles: 3,
  },
] as const;

export type BreathingPattern = (typeof patternOptions)[number]["id"];
export type PatternOption = (typeof patternOptions)[number];

export function patternOption(pattern: BreathingPattern): PatternOption {
  return patternOptions.find((option) => option.id === pattern) ?? patternOptions[0];
}
