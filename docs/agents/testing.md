# Testing

- Add integration tests under `tests/` for user-visible behavior and pure helper logic.
- Name tests after the expected behavior, for example `hold_empty_stays_sparse_without_center_cluster` or `up_down_move_focus_and_left_right_adjust`.
- Rendering tests should assert structural behavior such as bar length, density, direction reversal, and phase-specific hold behavior rather than exact frames for every progress value.
- Menu and session tests should exercise pure state helpers instead of relying on an actual terminal whenever possible.
- Run web e2e tests with `./scripts/verify.sh`, or with `HIOH_BASE_PATH=/hioh/ pnpm --dir web test:e2e` when running Playwright directly. The verify script builds `web/dist` with that base path baked in; a preview server started without `HIOH_BASE_PATH=/hioh/` serves fallback HTML for assets, and Playwright's `reuseExistingServer` will happily reuse such a stale server, so make sure port 4173 is free of mismatched servers.
- xterm.js flushes terminal writes to the DOM asynchronously (requestAnimationFrame), so never decide the next keypress from an immediately re-read `.xterm-rows` snapshot. Issue each navigation keypress explicitly and follow it with a retrying assertion (`expect(locator).toContainText(...)`), or assert the synchronous `#app-status` element.
