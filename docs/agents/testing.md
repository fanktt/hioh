# Testing

- Add integration tests under `tests/` for user-visible behavior and pure helper logic.
- Name tests after the expected behavior, for example `hold_empty_stays_sparse_without_center_cluster` or `up_down_move_focus_and_left_right_adjust`.
- Rendering tests should assert structural behavior such as bar length, density, direction reversal, and phase-specific hold behavior rather than exact frames for every progress value.
- Menu and session tests should exercise pure state helpers instead of relying on an actual terminal whenever possible.
