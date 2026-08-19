# GitHub Pages CI/CD Implementation Plan

**Goal:** Restore GitHub Actions Pages deployment while reducing the merge-to-live critical path from the previous 7–8 minutes to an initial target of under 3 minutes on a warm cache and under 5 minutes on a cold cache, measured across at least five deployments.

**Architecture:** Keep pull-request validation and production delivery in separate workflows. PR CI remains the complete quality gate. A `main`-only Pages workflow builds the Web/Wasm artifact exactly once and passes it to a permission-isolated deploy job. Production never promotes a PR artifact, reruns native release checks, verifies CDN contents, or runs Playwright on the normal deployment path.

**Primary research:** [`docs/research/2026-08-19-github-pages-ci-cd.md`](../../research/2026-08-19-github-pages-ci-cd.md)

---

## Confirmed decisions

Confirmed with the maintainer during the design interview on 2026-08-19.

| Concern | Decision |
|---|---|
| Pages source | GitHub Actions artifact deployment, not `gh-pages` |
| PR gate | Full Rust, Wasm, web build, and Playwright validation |
| Production build | Rebuild the exact `main` SHA once; do not promote PR artifacts |
| Wasm tools | Fixed-version prebuilt `wasm-pack` and `wasm-bindgen-cli`; no source `cargo install` |
| Rust dependencies | Rust/Cargo cache keyed by toolchain and workspace inputs |
| Node dependencies | Keep pnpm store caching through setup-node; do not cache `node_modules` |
| Deploy permissions | Only the deploy job gets `pages: write` and `id-token: write` |
| Deployment success | Trust the Pages deployment status returned by `actions/deploy-pages`; do not put CDN content checks on the critical path |
| Rollback | Revert `main` and let normal CD deploy the revert commit |
| Delivery trigger | Deploy automatically after a required-check PR merges to `main` |
| Main protection | Require PRs and CI; routine direct pushes and bypasses are not allowed |
| Action trust | Reviewed third-party Actions are allowed when pinned to full commit SHAs and maintained through Dependabot |
| Optimization priority | Minimize merge-to-live latency; PR CI may remain longer because it owns the complete quality gate |
| Production smoke | Run Playwright only during the two cutover validation deployments; normal deployments rely on PR E2E plus `deploy-pages` |
| Cutover | Add and observe Actions deployment first; remove the legacy publisher in a second PR after two successful deployments |
| Rollback rehearsal | Perform one harmless deployment followed by a revert and verify both deployments |
| Emergency changes | Even urgent production fixes use an expedited PR and required CI; direct pushes to `main` are not a release path |
| Cutover performance gate | Remove the legacy publisher after at least two correct deployments and only if every observed warm run is below five minutes; target a five-run warm median below three minutes |
| Action updates | Let Dependabot open weekly GitHub Actions update PRs; review and merge them manually after CI |
| Merge freshness | Required-check PRs must be up to date with `main`; a merge queue is unnecessary at current concurrency |
| Manual redeploy | Keep an input-free `workflow_dispatch` that rebuilds and deploys the selected current `main`, never an arbitrary SHA |
| Legacy branch | Delete remote `gh-pages` only after Actions cutover, timing acceptance, and rollback rehearsal all succeed |
| Cutover browser check | Run the existing Playwright smoke locally against the public Pages URL for the two cutover validations |

## Target workflow

```text
pull_request
    -> ci.yml: full quality gate
         -> required branch check

push main / manual rerun of current main
    -> deploy-pages.yml: build job
         -> Web/Wasm production build once
         -> Pages artifact
    -> deploy-pages.yml: deploy job
         -> github-pages environment
         -> official Pages deployment
         -> GitHub Pages deployment status
```

## File map

| File | Change |
|---|---|
| `.github/workflows/ci.yml` | Add prebuilt Wasm tools and Rust caching; retain complete PR checks |
| `.github/workflows/deploy-pages.yml` | Add main-only build and permission-isolated Pages deploy jobs |
| `web/package.json` | If needed, expose commands that make build and E2E ownership explicit without rebuilding accidentally |
| `scripts/verify.sh` | Keep local full verification aligned with PR CI; remove assumptions that publishing is local |
| `scripts/publish-pages.sh` | Remove after the Actions deployment has completed a successful cutover |
| `tests/publishing.rs` | Remove legacy local-publisher tests after cutover |
| `README.md` | Document automatic deployment, observability, manual rerun, and revert-first rollback |

---

## Phase 1: Establish the gate and baseline

- [ ] Configure a repository ruleset for `main`: require pull requests and the existing CI check; disallow routine direct pushes and bypasses.
- [ ] Require branches to be up to date with `main` before merging; do not introduce merge queue complexity for the current low-concurrency repository.
- [ ] Document an expedited-PR incident path; emergency fixes still pass the same required CI and never use direct `main` pushes.
- [ ] Confirm Pages source is set to **GitHub Actions** and the `github-pages` environment only permits `main` deployments.
- [ ] Record step timings from the last available Actions deployment, or run one controlled baseline on a temporary branch/workflow if historical logs are unavailable.
- [ ] Define measurements: total workflow duration, Wasm tool setup, dependency restore, Web/Wasm build, artifact upload, and Pages deployment; keep the one-time cutover browser check separate.

This branch protection is the reason production CD can omit fmt, native tests, Clippy, native release build, and full Playwright after merge.

## Phase 2: Speed up PR CI without weakening it

- [ ] Replace both `cargo install` steps with a fixed-version prebuilt installer and verify the reported versions.
- [ ] Add Rust caching after Rust toolchain setup. Use separate cache intent keys for native CI and Web/Wasm work; let PR caches remain PR-scoped and never treat cache contents as trusted output.
- [ ] Retain pnpm's lockfile-keyed store cache and `pnpm install --frozen-lockfile`; do not add a second cache for the same store.
- [ ] Preserve the current complete checks required by `AGENTS.md`: formatting, workspace tests, Clippy with warnings denied, and release build.
- [ ] Preserve Wasm target checks and the complete Playwright suite on pull requests.
- [ ] Ensure `pnpm build` occurs only once on the E2E path. If command composition is unclear, split `test:e2e` into an explicit production build followed by a no-build Playwright command.

Acceptance:

- A fresh runner succeeds with empty caches.
- A second run reports useful Rust and pnpm restores.
- No Actions log contains source compilation of `wasm-pack` or `wasm-bindgen-cli`.
- The required PR checks are no weaker than today.

## Phase 3: Add the Pages artifact workflow

- [ ] Add `.github/workflows/deploy-pages.yml` with triggers for `push` to `main` and an input-free `workflow_dispatch` that redeploys the current workflow SHA.
- [ ] Set workflow default permission to `contents: read` and concurrency group to `pages-production` with `cancel-in-progress: false`; preserve an active deployment while allowing GitHub to replace an obsolete pending run with the newest one.
- [ ] In the build job, checkout the exact `github.sha`, configure Pages, install fixed tool versions, restore caches, install pnpm dependencies, and run only the production Web/Wasm build.
- [ ] Derive the Vite project base path from `actions/configure-pages` output instead of hardcoding `/hioh/` in multiple places.
- [ ] Upload exactly `web/dist` through `actions/upload-pages-artifact`.
- [ ] Add a separate deploy job with `needs: build`, the `github-pages` environment, and only `pages: write` plus `id-token: write` permissions.
- [ ] Deploy using `actions/deploy-pages`; do not checkout or execute repository code in this privileged job.

Acceptance:

- The production artifact is built once per run.
- Build code never executes in the job holding Pages write permission.
- Deployment success is the `actions/deploy-pages` result; CDN propagation is not measured on the critical path.
- A newer `main` push does not interrupt an active deployment; obsolete pending work is replaced, and the newest successful SHA is eventually live.

## Phase 4: Cut over from the legacy publisher

- [ ] First merge the new workflow while retaining the local publisher code for one cutover cycle, but mark it unavailable after Pages source changes to GitHub Actions; running it would switch the repository back to legacy branch publishing.
- [ ] Complete one successful Actions deployment and run the existing Playwright smoke locally against the public Pages URL.
- [ ] Complete at least a second deployment with a warm cache and compare timings with the baseline; every observed warm deployment must be correct and below five minutes before legacy removal.
- [ ] Remove `scripts/publish-pages.sh`, its Rust integration tests, and the README instructions for authenticated local publishing.
- [ ] Stop using the `gh-pages` branch as the Pages source, then delete the remote branch as a separate explicitly confirmed maintenance action only after cutover, timing acceptance, and rollback rehearsal succeed.
- [ ] Update `scripts/verify.sh` and README so local verification and production deployment have separate, accurate responsibilities.

## Phase 5: Rollback and observability

- [ ] Document rollback as: identify the bad `main` commit, revert it, merge/push the revert, and observe the normal Pages workflow.
- [ ] Exercise one rollback with a harmless visible test change, rerun the existing Playwright smoke locally against the public URL, and confirm deployment history plus Git history identify the revert commit.
- [ ] Keep all production Playwright work out of the normal deployment workflow. Use it only for the two cutover validation deployments; add recurring monitoring later only in response to a demonstrated hosting risk.
- [ ] Observe at least five deployments and record cold/warm timings and cache hit rates in the PR or follow-up issue.
- [ ] Add weekly Dependabot updates for GitHub Actions; require human review and normal CI rather than auto-merge.

Do not add sccache, a custom runner image, cross-workflow PR artifact promotion, or browser caching in the first iteration. Those add maintenance or trust complexity and should only be reconsidered if five-run measurements miss the targets.

## Required validation before merge

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

Also validate workflow syntax, inspect the action permission scopes, run the full web E2E suite locally, and use the cutover Pages runs plus local production smoke to confirm the generated base path before removing the legacy publisher.
