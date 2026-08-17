export type MenuField = "pattern" | "seconds" | "cycles";
export type MenuFocusDirection = "next" | "previous";

export type MenuState = Readonly<{
  pattern: "Box";
  seconds: number;
  cycles: number;
  focus: MenuField;
}>;

const menuFields: readonly MenuField[] = ["pattern", "seconds", "cycles"];

export function createMenuState(): MenuState {
  return {
    pattern: "Box",
    seconds: 4,
    cycles: 3,
    focus: "pattern",
  };
}

export function moveMenuFocus(
  state: MenuState,
  direction: MenuFocusDirection,
): MenuState {
  const currentIndex = menuFields.indexOf(state.focus);
  const nextIndex =
    direction === "next"
      ? Math.min(currentIndex + 1, menuFields.length - 1)
      : Math.max(currentIndex - 1, 0);
  return { ...state, focus: menuFields[nextIndex] };
}

export function adjustMenu(state: MenuState, direction: 1 | -1): MenuState {
  if (state.focus === "seconds") {
    return {
      ...state,
      seconds: Math.max(1, Math.min(60, state.seconds + direction)),
    };
  }
  if (state.focus === "cycles") {
    return {
      ...state,
      cycles: Math.max(1, Math.min(9, state.cycles + direction)),
    };
  }
  return state;
}
