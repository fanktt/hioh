# GitHub Pages CI/CD 研究與建議（2026-08-19）

## 結論

建議恢復 GitHub Actions deployment，但不要恢復舊版「合併後重新跑整套驗證，再部署」的單一大 job。比較符合目前 GitHub Pages 官方流程、也最適合本專案的做法是：

1. `ci.yml` 專責 pull request 的完整品質閘門。
2. `deploy-pages.yml` 在 `main` push 時，只為該 `main` SHA 產生一次 production web build，將同一份 `web/dist` 當成 Pages artifact 傳給獨立的 deploy job。
3. 使用 Rust/Cargo 與 pnpm dependency cache；`wasm-pack`、`wasm-bindgen-cli` 改裝預編譯且版本固定的 release binary，不在每次 runner 上用 `cargo install` 從原始碼編譯。
4. deploy job 使用 `github-pages` environment、最小權限、單一 concurrency group，並以包含 `github.sha` 的線上 marker 驗證 CDN 真的已切到本次版本。
5. rollback 定義成 revert `main` 後重新部署；`workflow_dispatch` 第一版只用來重跑目前的 `main`，避免 workflow provenance 與實際 checkout 內容不一致。

這個設計直接移除舊流程中最浪費時間的三件事：兩次從原始碼安裝 Rust CLI、部署時重跑 native Rust 的 fmt/test/clippy/release build、部署後重跑整套 Playwright。實際耗時仍應以 Actions step timing 驗證，不應在實作前承諾固定分鐘數；但 warm cache 時的 critical path 應主要只剩 Wasm release build、Vite build、artifact upload 與 Pages deployment。

## 現況與舊版慢在哪裡

這是對 repository 內容的直接觀察：

- 現在 `.github/workflows/ci.yml` 只在 `pull_request` 執行，並且每次用 `cargo install` 編譯 `wasm-pack 0.15.0` 和 `wasm-bindgen-cli 0.2.127`；pnpm store 有 cache，但 Cargo registry/git/`target` 沒有 cache。
- 現在發佈改由本機 `scripts/publish-pages.sh` 建 `gh-pages` branch，不是 GitHub Pages 官方 artifact deployment。
- 舊的 `deploy-pages.yml`（commit `cf51fe1`）在 `main` push 後重跑 fmt、全部 Rust tests、Clippy、native release build、兩個 Wasm test builds、production web build、完整 Playwright，然後才部署；部署後又跑完整 Playwright。
- `scripts/verify.sh` 內的 `pnpm test:e2e` 自己會再次執行 `pnpm build`。若 workflow 在它前後另有 build，容易無意間重建 Wasm。

所以 7–8 分鐘不是 `actions/deploy-pages` 本身造成，而是把 CI 與 CD 的責任疊在同一條部署 critical path，加上每台 ephemeral runner 都從 source 編譯兩個 CLI。

## 官方 Pages artifact deployment

GitHub 官方 custom workflow 是 `configure-pages` → `upload-pages-artifact` → `deploy-pages`。官方文件也示範把 build 與 deploy 做成同一個 workflow 的兩個 job，以 `needs: build` 串接；deploy job 需要 `pages: write`、`id-token: write`，並應指向 `github-pages` environment。來源：[Using custom workflows with GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)、[`actions/deploy-pages` README](https://github.com/actions/deploy-pages/blob/main/README.md)。

建議結構：

```yaml
name: Deploy Pages

on:
  push:
    branches: [main]
  workflow_dispatch:

permissions:
  contents: read

concurrency:
  group: pages-production
  cancel-in-progress: false

jobs:
  build:
    runs-on: ubuntu-latest
    permissions:
      contents: read
    steps:
      # checkout github.sha, configure toolchains/caches, pnpm build
      # write web/dist/deployment.json containing source SHA and run ID
      # actions/upload-pages-artifact(path: web/dist)

  deploy:
    needs: build
    runs-on: ubuntu-latest
    permissions:
      pages: write
      id-token: write
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - id: deployment
        uses: actions/deploy-pages@v4
      # bounded retry: fetch deployment.json and require expected SHA
```

實作時使用官方文件當時列出的 stable major，或更嚴格地 pin 到已審查的完整 commit SHA。GitHub 說完整 SHA 是 action 真正不可變的引用方式；tag 較方便但可能被移動。來源：[Secure use reference](https://docs.github.com/en/actions/reference/security/secure-use)。

### Artifact 格式與 job 邊界

`actions/upload-pages-artifact` 會把靜態目錄包成 Pages 需要的 artifact。官方 action 預設名稱為 `github-pages`、預設只保留 1 天；tar 不可有 symbolic/hard links，Pages 官方支援上限是 1 GB。來源：[`actions/upload-pages-artifact` README](https://github.com/actions/upload-pages-artifact/blob/main/README.md)。

Build job 只拿 `contents: read`；會執行 repository 內的 Rust/Node build code。Deploy job 不 checkout、不執行 repository code，只部署 build job 上傳的 artifact，因此即使 build dependency 有問題，寫入 Pages 的權限也不會同時暴露在那個 job。`deploy-pages` 的 OIDC token帶 ref/job 脈絡，由 Pages API 檢查 workflow 是否允許部署。來源：[`actions/deploy-pages` security/OIDC 說明](https://github.com/actions/deploy-pages/blob/main/README.md#security-considerations)。

`configure-pages` 會輸出 `base_url`、`origin` 與 `base_path`；應以這些 outputs 產生 Vite 的 `HIOH_BASE_PATH` 和線上驗證 URL，避免把 `/hioh/`、`https://fanktt.github.io` 永久寫死。來源：[`actions/configure-pages` action.yml](https://github.com/actions/configure-pages/blob/main/action.yml)。Repository Settings → Pages 要先把 Source 設成 **GitHub Actions**；`enablement: true` 需要比一般 `GITHUB_TOKEN` 更高的權限，沒有必要每次部署都做。來源：[`configure-pages` input 說明](https://github.com/actions/configure-pages/blob/main/action.yml)、[Configuring a publishing source](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site)。

### Permissions、environment、concurrency

- Workflow 預設 `contents: read`；只在 deploy job 提升為 `pages: write`、`id-token: write`。這符合官方 Pages minimum permissions。來源：[GitHub Pages custom workflow](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)。
- `github-pages` environment 限定只有 default branch 可 deploy；若要全自動 CD，不設 required reviewer，因為 reviewer 會把每次 deployment 變成人工 gate。Environment 可以限制 branch、要求 approval、延後或套用 protection rule。來源：[Deployment environments](https://docs.github.com/en/actions/concepts/workflows-and-actions/deployment-environments)、[Deployments and environments](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments)。
- 使用固定的 `pages-production` concurrency group，並保留 `cancel-in-progress: false`。此專案的 production 是單一槽位；GitHub 會保留一個 running 與一個 pending run，較新的 pending run會取代舊 pending run，但不會中斷已開始的 production deployment。這可避免取消輪詢時遠端 Pages deployment 仍繼續造成狀態不清，同時仍會收斂到最新 main。來源：[Control workflow concurrency](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency)。

## Cache 設計

GitHub 清楚區分 cache 和 artifact：cache 是可丟棄、可重新產生的 dependency/intermediate data；artifact 是 job 產物以及 job 間傳遞/部署的內容。不要把 `web/dist` 當 cache，也不要把 cache hit 當成發佈來源。來源：[Dependency caching](https://docs.github.com/en/actions/concepts/workflows-and-actions/dependency-caching)、[Workflow artifacts](https://docs.github.com/en/actions/concepts/workflows-and-actions/workflow-artifacts)。

### Cargo/Rust

推薦 `Swatinem/rust-cache`，放在 Rust toolchain 設定之後：

```yaml
- uses: Swatinem/rust-cache@v2
  with:
    shared-key: web
    cache-bin: "false"
    save-if: ${{ github.ref == 'refs/heads/main' }}
```

此 action cache `~/.cargo` 的 registry/cache/git dependencies 與 `target` 中的 dependency build outputs，key 會納入 rustc、Cargo manifests/lockfiles、toolchain/config 和 Rust/Cargo 相關環境變數；會清掉 workspace crates與 incremental artifacts，並可在 lockfile 改變時 fallback 到先前 cache。`shared-key` 讓不同 job 名稱共用相同用途的 cache，`save-if` 可限制只有 trusted `main` run 寫入。來源：[`Swatinem/rust-cache` README](https://github.com/Swatinem/rust-cache/blob/master/README.md)。

這裡設 `cache-bin: false`，因為 Rust CLI 改成每次抓小型預編譯 binary，沒有必要把可執行檔混進 dependency cache。若不接受第三方 Rust cache action，也可直接用 `actions/cache`，key 至少包含 runner OS/arch、rustc/toolchain、`Cargo.lock`、所有 `Cargo.toml`、`.cargo/config.toml`；restore key 只能作為加速，任何 miss 都必須能完整重建。GitHub cache 比對順序是 exact key → partial key → restore keys，cache miss 仍會繼續執行並在成功後保存。來源：[Dependency caching reference](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching)。

Cargo workspace 本來就共用根目錄 `Cargo.lock` 和根 `target`，所以目前單一 workspace cache 路徑合理。來源：[Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)。

### pnpm

目前 `pnpm/action-setup` + `actions/setup-node` 的方向正確：

```yaml
- uses: pnpm/action-setup@v4
  with:
    version: 11.5.0
- uses: actions/setup-node@v6
  with:
    node-version: 22
    cache: pnpm
    cache-dependency-path: web/pnpm-lock.yaml
- run: pnpm --dir web install --frozen-lockfile
```

`setup-node` 以 dependency file hash 建 cache key，cache 的是 package manager global data，不是 `node_modules`。來源：[`actions/setup-node` caching 說明](https://github.com/actions/setup-node/blob/main/README.md#caching-global-packages-data)。pnpm 11 也已有新的官方 `pnpm/setup`，可同一步設定 pnpm、Node runtime、pnpm store cache 與 install；現階段可先保留 repository 已使用且熟悉的兩-action 組合，避免把部署改善與 toolchain migration 綁在一起。來源：[`pnpm/setup` README](https://github.com/pnpm/setup/blob/main/README.md)。

不要同時用 `setup-node cache: pnpm` 和另一個 `actions/cache` cache 同一個 pnpm store；這沒有額外收益，還會重複 restore/save。

### Cache 安全性

Cache 內容沒有簽章，restore 後應視為不受信任；不可 cache token/secrets。PR 可以讀 base branch cache，而 PR run 建立的 cache scoped 到 `refs/pull/.../merge`，不能被 `main` 或其他 PR restore。GitHub也限制低信任 trigger 對 default-branch cache 的寫入。來源：[Dependency caching reference：scope 與 security](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching)。

因此本專案採「main 寫、PR 讀」最容易說清楚：deploy/main build 保存 Rust cache；PR CI restore，但不保存到 shared main cache。所有 action 最好 pin 完整 SHA，並用 Dependabot 更新 GitHub Actions versions。

## 避免每次 `cargo install`

`cargo install` 是從 source build Rust binary；Cargo 官方文件也說 crates.io/git install 預設使用臨時 target directory，只有另外設 `CARGO_TARGET_DIR` 才能 reuse CI build artifacts。即使 cache registry，編譯 `wasm-pack`/`wasm-bindgen-cli` 仍可能是大頭。來源：[Cargo `install`](https://doc.rust-lang.org/stable/cargo/commands/cargo-install.html)。

推薦用 `taiki-e/install-action` 抓 upstream GitHub Releases 的預編譯 binary，明確固定兩個 tool 版本並禁用 fallback：

```yaml
- uses: taiki-e/install-action@v2
  with:
    tool: wasm-pack@0.15.0,wasm-bindgen-cli@0.2.127
    fallback: none
```

該 action 的 supported-tools manifest 明列兩者都從 GitHub Releases 安裝到 Cargo bin，支援 Linux/macOS/Windows；預設會檢查 SHA-256。來源：[`taiki-e/install-action` README](https://github.com/taiki-e/install-action)、[`TOOLS.md`](https://github.com/taiki-e/install-action/blob/main/TOOLS.md)。實作時仍應 pin action 自身完整 commit SHA，並保留 `wasm-pack --version` / `wasm-bindgen --version` 驗證。

這與 upstream 能力一致：wasm-pack 官方提供 Unix installer、npm/yarn 預編譯安裝與 source `cargo install` 三種方式；wasm-bindgen 官方也提供 release download，不只 `cargo install`。來源：[wasm-pack installer](https://wasm-bindgen.github.io/wasm-pack/installer/)、[`wasm-bindgen` README](https://github.com/rustwasm/wasm-bindgen#install-wasm-bindgen-cli)。

替代方案是 dedicated `actions/cache` 保存 `$CARGO_HOME/bin` 加 `.crates.toml/.crates2.json`，key 只包含 OS/arch、Rust host 和兩個精確 tool versions；exact miss 才執行 `cargo install --version ... --locked`。Warm run 會快，但 cold cache 仍會回到 source compile，而且 cache executable 的安全審查較麻煩，因此不列為首選。

專案現在的 `wasm:build` 使用 `--mode no-install`，所以 CI 必須事先提供版本相符的 `wasm-bindgen`。wasm-pack 的 normal mode 會先找本機正確版本，再嘗試下載 prebuilt wasm-bindgen，最後才 fallback 到 `cargo install`；但明確安裝與版本檢查比較可預測。來源：[wasm-pack install implementation](https://github.com/wasm-bindgen/wasm-pack/blob/master/src/install/mod.rs)、[wasm-pack build mode](https://wasm-bindgen.github.io/wasm-pack/book/commands/build.html#mode)。

## PR CI 與 deploy 應如何拆

### 建議責任邊界

`ci.yml`（`pull_request`，未來若使用 merge queue再加入 `merge_group`）：

- `cargo fmt --check`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`
- Wasm target test builds
- production `pnpm build`
- 完整 Playwright suite
- `permissions: contents: read`
- PR concurrency，以 PR number/ref 分組並取消過時 run

`deploy-pages.yml`（`push` to `main`）：

- checkout exact `github.sha`
- 設定 Pages metadata/toolchains/caches
- `pnpm install --frozen-lockfile`
- **只執行一次** `HIOH_BASE_PATH=... pnpm --dir web build`
- 寫 provenance marker、upload Pages artifact
- 獨立 deploy job 部署同一 artifact
- 線上 marker 驗證

Deploy workflow 不再跑 fmt、native test、Clippy、native release binary，也不跑完整 Playwright。這個前提必須由 branch protection/ruleset 保證 `main` 只接收通過 CI 的 PR，且不要允許任意 bypass。GitHub 的 required status checks 可阻止未通過檢查的 PR merge；strict 模式或 merge queue 可確保測的是包含最新 base 的結果。來源：[About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)。

如果 repository 仍允許直接 push `main`，則不可假設 PR CI 已通過。兩個選擇：禁止直接 push（推薦），或讓 CI 也監聽 `push: main`，並讓 Pages deploy 等該 SHA 的 CI；後者會把完整驗證重新放回 deployment latency。

### 為什麼 deploy 的 build/deploy job 同 workflow，但 PR CI 是另一 workflow

GitHub 官方推薦 Pages build 與 deploy job 在同一 workflow 用 `needs` 相連；`deploy-pages` 的實作只在「本 workflow run」尋找指定 artifact，並把 `github.sha` 當 `pages_build_version` 送到 Pages API。來源：[Pages custom workflow](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)、[`deploy-pages` artifact lookup/API client](https://github.com/actions/deploy-pages/blob/main/src/internal/api-client.js)。

跨 workflow 下載 artifact 技術上可行，但要提供 token 與 run ID。來源：[Store and share data with workflow artifacts](https://docs.github.com/en/actions/tutorials/store-and-share-data#downloading-artifacts-during-a-workflow-run)。然而把 PR artifact promote 到 production 有兩個邊界：

1. `pull_request` 預設 checkout `refs/pull/<n>/merge`，`GITHUB_SHA` 是 PR merge ref 的 merge commit，不一定等於實際落在 `main` 的 commit（尤其 squash/rebase merge）。來源：[Events that trigger workflows：pull_request](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request)。
2. 用 privileged `workflow_run` 接 PR artifact 必須把 artifact 當不可信；GitHub明確警告 untrusted code/artifact 與 `workflow_run` 可造成 cache poisoning 或意外取得 write token/secrets。來源：[Events that trigger workflows：workflow_run](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_run)、[Secure use reference](https://docs.github.com/en/actions/reference/security/secure-use)。

因此這個小型專案不值得為省一次 main SHA 的 Wasm build而引入 artifact promotion。可靠的邊界是：PR artifact 只證明 PR；production artifact 在 `main` push workflow build 一次，然後同 run deploy。

## 驗證、provenance 與 rollback

### 部署成功不能只看 HTTP 200

`deploy-pages` 會建立 Pages deployment、輪詢 deployment status，並輸出 `page_url`；它送出的 payload 包含 artifact ID、`pages_build_version`（`github.sha`）與 OIDC token。來源：[`actions/deploy-pages` action inputs/outputs](https://github.com/actions/deploy-pages/blob/main/action.yml)、[`deploy-pages` API client](https://github.com/actions/deploy-pages/blob/main/src/internal/api-client.js)。這比 legacy branch push + 任意 HTTP 200 更能表示平台已完成本次 deployment。

仍建議在 build 後建立：

```json
{
  "source_sha": "${GITHUB_SHA}",
  "run_id": "${GITHUB_RUN_ID}",
  "run_attempt": "${GITHUB_RUN_ATTEMPT}"
}
```

放到 `web/dist/deployment.json`。Deploy success 後用 `${page_url}/deployment.json?run=${run_id}` bounded retry，解析並要求 `source_sha` 等於預期值；不相等就讓 workflow 失敗。這是本研究基於官方 deployment output 的實作建議：它直接解決 CDN 還在回舊版但 HTTP 200 的問題。

完整 Playwright suite 留在 PR CI。若仍需要 production 行為監測，可新增獨立、非 deployment critical path 的 `deployment_status` workflow，只跑一個 session-start smoke。Playwright 官方示範在 deployment success 後測部署 URL；其 CI 文件也說 browser cache 通常不划算，因為 restore 時間接近下載時間且 Linux system dependencies 不能 cache。來源：[Playwright CI：On deployment / Caching browsers](https://playwright.dev/docs/ci)。不要讓 production smoke 失敗只印 warning；要嘛它是 required signal 並失敗，要嘛明確定義成非阻塞 monitor。

### Provenance

GitHub 的 deployment history 會顯示 environment 的目前/歷史 deployments、關聯 commit、workflow logs、URL、branch/PR 與狀態。來源：[Viewing deployment history](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/view-deployment-history)。搭配 `deployment.json`，可從線上頁面追到 SHA，再從 deployment history 追到 workflow 與 artifact。

GitHub artifact upload 也會產生 SHA-256 digest，download action 會自動驗證 digest。來源：[Store and share data with workflow artifacts：Validating artifacts](https://docs.github.com/en/actions/tutorials/store-and-share-data#validating-artifacts)。此站是靜態網站，不建議預設再加 artifact attestation：GitHub 自己建議 attest 可執行 binary/package，而非頻繁測試 build 或單一文件/圖片。若未來網站 artifact 被提供給其他系統下載執行，再考慮 `actions/attest`。來源：[Artifact attestations](https://docs.github.com/en/actions/concepts/security/artifact-attestations#when-to-generate-attestations)。

### Rollback

GitHub Pages 官方文件與 actions 沒有提供等同 Kubernetes「把 active revision 指回上一版」的即時 rollback 按鈕；這是根據上述官方 deployment/action 介面的研究判讀。可靠 rollback 應是一個新的 Pages deployment：

- 錯誤版本：revert 導致問題的 `main` commit，讓正常 CD 從新的 `main` SHA 重建、upload、deploy，歷史最清楚。第一版不接受任意 checkout SHA，因為 `deploy-pages` 的 `pages_build_version` 取自 workflow 的 `github.sha`；任意 checkout 會讓平台 deployment metadata 和實際內容指向不同版本。
- 不直接沿用舊 Pages artifact：`upload-pages-artifact` 預設 retention 只有 1 天，而且 reproducibility 比「希望舊 artifact 尚未過期」可靠。

GitHub workflow re-run 會沿用原 event 的同一個 `GITHUB_SHA`/`GITHUB_REF`，可作為短期重新部署手段；但 workflow 最多只可在原 run 後 30 天內 rerun，所以不應是唯一 rollback runbook。來源：[Re-running workflows and jobs](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs)。

## 方案比較

| 方案 | 作法 | 速度 | 可靠性／複雜度 | 判斷 |
| --- | --- | --- | --- | --- |
| A. PR CI + main artifact CD（推薦） | PR 跑全套；main 只 build web；同一 Pages workflow 內 build artifact → deploy；預編譯 tools + Rust/pnpm caches | warm path 最短；仍為 exact main SHA build 一次 | 權限與責任清楚，符合 GitHub 官方 Pages 模式；需正確 branch protection | **採用** |
| B. 單一 workflow 同時服務 PR/push | 同一 YAML 在 PR build/test，在 push build/deploy，以 conditions 控制 | 與 A 接近 | 少一個檔案，但 permissions/conditions、artifact naming 與 required check 較容易混淆 | 可行，但不如 A 易讀 |
| C. Promote PR artifact | PR build dist；merge 後跨 workflow 找 artifact、驗 SHA、轉成 Pages artifact再 deploy | 理論上省 main Wasm build | PR merge-ref 不等於 production SHA；需要 token/run ID、`workflow_run` 安全處理與 artifact retention | **不建議** |

若完全不接受 `taiki-e/install-action`，A 仍可採用，只把 tools 改成 dedicated tool cache + conditional `cargo install`；warm run 快，但 cold run較慢，且要自行維護 cache key/版本驗證。

## 建議落地順序與驗收

1. 在 repository Settings 將 Pages Source 設為 GitHub Actions，建立/確認 `github-pages` environment 只允許 `main`。
2. 建 branch protection/ruleset：必須 PR、CI required checks、禁止 bypass；高併發時加入 strict up-to-date 或 merge queue。
3. 新增 `deploy-pages.yml`：官方 artifact flow、build/deploy job 分權、concurrency、dynamic Pages base path。
4. 導入預編譯 pinned Wasm tools，並在 log 驗證 versions。
5. 導入 Rust cache（main-only save）與既有 pnpm store cache；確認 cold/warm cache 都能 build。
6. 將 web script 拆成不重複建置的命令，例如 `build`、`test:e2e:no-build`，確保 Pages artifact就是測過/產生的那一份 `dist`。
7. 建 `deployment.json` 並把線上 SHA check 設成 fatal；完整 production Playwright若保留，移到 `deployment_status` monitor。
8. 加不帶 ref input 的 `workflow_dispatch` 以便重跑目前 `main`，並文件化 revert-first rollback runbook。
9. 連續觀察至少 5 次 run 的 step timing、cache hit/miss、artifact size、Pages deployment time；以資料決定是否還需要 Playwright headless-shell 或更細的 Rust job/cache調整。

驗收條件：

- PR failure 絕不 deployment。
- main 的 Pages artifact只 build 一次，deploy job不 checkout或執行 repo code。
- `wasm-pack` / `wasm-bindgen-cli` 安裝步驟不出現 source compilation。
- warm main run 的 Rust 與 pnpm cache均有有效 restore；cold cache 仍能完整成功。
- 線上 `deployment.json.source_sha` 等於該 deployment 的 expected SHA。
- 新 main push 不會中斷已開始的 deployment；過時的 pending run會被較新 pending run取代，最後再部署最新成功 main run。
- 已演練一次 revert rollback，且 deployment history 能追到新的 revert commit、workflow log 與正確的線上來源 SHA。
