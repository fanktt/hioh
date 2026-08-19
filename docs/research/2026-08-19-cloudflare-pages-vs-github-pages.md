# Cloudflare Pages 發佈步驟與 GitHub Pages 比較（2026-08-19）

## 結論

`hioh` 目前沒有非搬不可的理由。現行 GitHub Pages 已用官方 artifact flow，`main` 合併後只建置一次 `web/dist` 再部署；對公開、純靜態、程式碼本來就在 GitHub 的小型專案而言，維持現況的認知成本和憑證面都最低。以目前公開 repository、標準 GitHub-hosted runner、沒有 Functions 與 custom domain 的條件估算，GitHub Pages 與 Cloudflare Pages 的**平台託管月費都可為 US$0**；遷移不會直接省下託管費。現況可由 [`.github/workflows/pages.yml`](../../.github/workflows/pages.yml)、[`web/package.json`](../../web/package.json) 與兩份既有決策 [ADR 0001](../adr/0001-host-static-web-experience-in-this-repository.md)、[ADR 0002](../adr/0002-separate-pr-verification-from-pages-delivery.md) 直接確認；費用依據詳見下節。

Cloudflare Pages 的明確優勢是每個 branch/PR 的原生 preview URL、可用 Cloudflare Access 保護 preview、靜態資產請求免費且不限量，以及 dashboard 可即時切回舊 production deployment。若這些能力是實際需求，建議採 **Direct Upload + 現有 GitHub Actions build**，而不是把 Rust/Wasm toolchain 搬進 Cloudflare 的 Git build：Cloudflare 的 build image 支援表列有 Node.js/pnpm 等工具，未列 Rust、`wasm-pack` 或 `wasm-bindgen-cli`，而本專案 `pnpm build` 必須先建 Rust WebAssembly。因此，Direct Upload 能重用已經固定版本、cache 並驗證過的 build pipeline，風險較低。[Cloudflare build image](https://developers.cloudflare.com/pages/configuration/build-image/)、[Direct Upload with CI](https://developers.cloudflare.com/pages/how-to/use-direct-upload-with-continuous-integration/)。

如果目標主要是「每個 PR 都自動取得 preview」，Cloudflare 的 **Git integration** 反而比較省事；代價是需要為 Cloudflare build environment 新增並維護 Rust/Wasm bootstrap script，而且會在既有 PR CI 之外再做一次 production build。

## 本專案的部署輸入

- 網站是無後端的 Vite + TypeScript + Rust/Wasm 靜態站；build command 是 `pnpm --dir web build`，輸出目錄是 `web/dist`。[`web/package.json`](../../web/package.json)、[`crates/web/Cargo.toml`](../../crates/web/Cargo.toml)。
- `vite.config.ts` 的 base 預設為 `./`，只有設定 `HIOH_BASE_PATH` 時才覆寫；現行 GitHub Pages workflow 使用 `/hioh/`，因為 project site 位於 `https://fanktt.github.io/hioh/`。[`web/vite.config.ts`](../../web/vite.config.ts)、[`.github/workflows/pages.yml`](../../.github/workflows/pages.yml)。
- Cloudflare production `*.pages.dev`、preview hash/branch alias、custom domain 都可能位於不同 hostname 的根路徑；因此遷移時以預設 `./` 最可攜，或明確用 `HIOH_BASE_PATH=/`。不要延用 `/hioh/`，否則瀏覽器會要求不存在的 `/hioh/*` 資產。這是由本專案 Vite 設定與 Cloudflare URL 模型推導出的結論；Cloudflare 的 production、hash 與 branch alias 形式見 [Preview deployments](https://developers.cloudflare.com/pages/configuration/preview-deployments/)。

## 費用與免費額度（截至 2026-08-19）

### 本專案最可能的每月帳單

| 部署方式 | 平台託管 | Build / deploy | `hioh` 目前的預期月費 |
| --- | --- | --- | --- |
| 現行 GitHub Pages | 公開 repository 可用 GitHub Free；Pages 沒有另收靜態流量費，而是有 100 GB/月的 soft bandwidth limit。[Pages availability](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages)、[Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits) | 公開 repository 的 Actions usage 免費，標準 GitHub-hosted runner 免費且不限分鐘；Pages artifact 預設只保留 1 天。[Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions)、[`upload-pages-artifact` input](https://github.com/actions/upload-pages-artifact/blob/main/action.yml) | **US$0/月**。 |
| Cloudflare Pages Git integration | 在 Cloudflare Free 下，純靜態 Pages 沒有另一筆 hosting subscription；靜態資產 requests 免費且不限量。[Cloudflare plans](https://www.cloudflare.com/plans/)、[Pages pricing](https://developers.cloudflare.com/pages/functions/pricing/) | Free account plan 每月 500 builds、同時 1 build；由 Cloudflare 建置，不使用 GitHub Actions 分鐘。[Pages limits](https://developers.cloudflare.com/pages/platform/limits/)、[Git integration](https://developers.cloudflare.com/pages/get-started/git-integration/) | **US$0/月**；但仍有本報告前述 Rust/Wasm build image 維護成本。 |
| Cloudflare Pages Direct Upload | 同上，純靜態託管 **US$0/月**。[Pages pricing](https://developers.cloudflare.com/pages/functions/pricing/) | Build 與 Wrangler upload 都跑在 GitHub Actions；因 `hioh` 是公開 repository，Actions usage 免費，標準 runner 免費且不限分鐘。Direct Upload 上傳的是預先建好的 assets，不使用 Cloudflare 的 Git build。[Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions)、[Direct Upload](https://developers.cloudflare.com/pages/get-started/direct-upload/) | **US$0/月**；不再建立 Pages deployment artifact，但仍保留 workflow cache。 |

這裡的 US$0 是**平台託管與目前 CI 用法**，不是承諾任何情況都零帳單。它不含網域註冊／續約、付費 Cloudflare zone plan、額外 Actions/Packages storage、larger runner、Pages Functions/Workers，或其他加購服務；也不做會隨匯率與發卡費用變動的新台幣換算。

### Cloudflare Pages：靜態站、build 與 Functions 分開算

- 純靜態 Pages 沒有一個必須另購的「Pages hosting plan」：無論 Cloudflare 免費或付費方案，沒有叫用 Functions 的 static asset requests 都免費且不限量。[Pages pricing](https://developers.cloudflare.com/pages/functions/pricing/)。Cloudflare 官網另列整體 zone/application-services 的 Free / Pro / Business 方案，月繳標價為 **US$0 / US$25 / US$250**，Pro、Business 年繳折算分別為 US$20/月與 US$200/月；它們涵蓋 DNS、CDN、安全與支援等更廣的服務，是選配的 Cloudflare zone plan，**不是使用 Pages 靜態託管的必要訂閱**，因此 `hioh` 的成本估算不計入 Pro 或 Business。[Cloudflare plans](https://www.cloudflare.com/plans/)。
- Pages limits 文件仍依 Cloudflare account plan 名稱列 Git integration 的 build 額度：Free **500/月、同時 1 個**，Pro **5,000/月、同時 5 個**，Business **20,000/月、同時 20 個**，每次最多 20 分鐘。[Pages limits](https://developers.cloudflare.com/pages/platform/limits/)。這是 Cloudflare 收到 Git push 後執行的 build；Direct Upload 則明確要求先在外部完成 build，再上傳成品，因此成本落在所選 CI（本報告建議的 GitHub Actions）而不是 Cloudflare build runner。[Direct Upload](https://developers.cloudflare.com/pages/get-started/direct-upload/)。
- `hioh` 目前沒有 Pages Functions，所以不會產生 Functions 費用。若未來加入，invocation 會與同帳號 Workers 共用額度：Workers Free 是 **100,000 requests/日**、每次 10 ms CPU；Workers Paid 最低 **US$5/月**，含每月 1,000 萬 requests 與 3,000 萬 CPU ms，超額分別為每 100 萬 requests US$0.30、每 100 萬 CPU ms US$0.02。靜態資產若沒有叫用 Function，仍免費且不限量。[Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/)、[Pages Functions pricing](https://developers.cloudflare.com/pages/functions/pricing/)。

### GitHub Pages 與 Actions：公開／私有 repository 的差別

- GitHub Pages 對 GitHub Free 個人與組織的**公開 repository**可用；**私有 repository**則要 GitHub Pro、Team、Enterprise Cloud 或 Enterprise Server。換句話說，`hioh` 維持公開時是 **US$0/月**；若個人 repository 改 private，GitHub Pro 是 **US$4/月**，組織方案則以 Team **US$4/user/月**或 Enterprise Cloud **US$21/user/月起**計費，Enterprise Server 需依企業授權報價。這些是整個 GitHub account/organization plan 的價格，不是 Pages request 費。[GitHub Pages availability](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages)、[GitHub plan pricing](https://github.com/pricing)、[GitHub Pro pricing](https://docs.github.com/en/get-started/learning-about-github/faq-about-changes-to-githubs-plans)。
- 標準 GitHub-hosted runner 對公開 repository 以及 GitHub Pages workflow 都免費；larger runners 一律付費。若是一般 private repository workflow，方案內每月 Actions 分鐘為 Free **2,000**、Pro **3,000**、Free organization **2,000**、Team **3,000**、Enterprise Cloud **50,000**；超過方案額度的 baseline Linux runner 為 **US$0.006/分鐘**。[Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions)、[Included usage](https://docs.github.com/en/billing/reference/product-usage-included)。因此若未來 repository 改 private，現行 GitHub Pages workflow 的標準 runner 仍屬 Pages 免費用途；Cloudflare Direct Upload workflow 則會成為一般 private-repo Actions 用量，而 Cloudflare Git integration 不會使用 GitHub runner。
- GitHub 的 Actions billing 文件把下列額度與超額收費明確放在 **private repositories** 的計費範圍：artifact storage 依方案為 Free **500 MB**、Pro **1 GB**、Free organization **500 MB**、Team **2 GB**、Enterprise Cloud **50 GB**，並與 GitHub Packages storage 共用；超額 shared storage 為 **US$0.25/GB-month**。每個 repository 的 Actions cache 另有 **10 GB** 額度，超額為 **US$0.07/GB-month**。[Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions/)。同一文件稱公開 repository 使用標準 GitHub-hosted runner 的 Actions usage 免費，因此**不把目前公開 `hioh` 的 artifact/cache 算成預期帳單**。若日後改 private，才應以上述額度、帳號下其他 artifacts/Packages 及 caches 合計評估。現行 `upload-pages-artifact` 預設只保留 artifact **1 天**；Direct Upload 不需要這個 Pages artifact，但現有 Rust 與 pnpm cache 仍會占用 cache storage。[`upload-pages-artifact` input](https://github.com/actions/upload-pages-artifact/blob/main/action.yml)。

### Custom domain、DNS 與 TLS

- 兩邊提供的 `*.pages.dev` / `*.github.io` 預設網址不需要另買網域。若使用 custom domain，**網域註冊與續約**是 registrar 的外部成本，依 TLD 與 registrar 而異；兩個 hosting 選項都不會替你買下網域，因此本報告不虛構單一月費或新台幣價格。GitHub 文件明確要求使用「你擁有的」domain；Cloudflare Pages 也要求把 apex zone 加入 Cloudflare，或從既有 DNS provider 將 subdomain CNAME 指向 Pages。[GitHub custom domains](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages)、[Cloudflare custom domains](https://developers.cloudflare.com/pages/configuration/custom-domains/)。
- Cloudflare Free 已含 DNS 與 Universal SSL；Cloudflare 會免費、自動簽發並續期憑證。[Cloudflare plans](https://www.cloudflare.com/plans/)、[Universal SSL](https://developers.cloudflare.com/ssl/edge-certificates/universal-ssl/)。GitHub Pages 對正確設定的 custom domain 支援 HTTPS，收到有效憑證後會自動部署，官方設定流程沒有額外的 Pages TLS 收費項目。[GitHub HTTPS](https://docs.github.com/en/pages/getting-started-with-github-pages/securing-your-github-pages-site-with-https)。若在任一平台選擇付費 DNS、進階憑證或其他 registrar 服務，則是獨立加購，不能算成 Pages 必要成本。

## 路線一：Git integration

這條路最適合想要 Cloudflare 自動接管 build、production deploy 與 PR preview 的情境。Cloudflare 支援連接 GitHub/GitLab 的 public 或 private repository；production branch 的 push 更新 production，其餘 branch 建 preview。[Git integration guide](https://developers.cloudflare.com/pages/get-started/git-integration/)。

### 一次性設定

1. 先在 repository 新增一個可重現的 Cloudflare build script。它至少要安裝/驗證 Rust toolchain、`wasm32-unknown-unknown`、`wasm-pack 0.15.0`、`wasm-bindgen-cli 0.2.127`，再執行 frozen pnpm install 與 `pnpm --dir web build`。不要只把多行安裝命令藏在 dashboard，否則版本與變更不會被 code review。Cloudflare v3 image 目前提供 Node.js 22 與可用 `PNPM_VERSION` 選擇的 pnpm，但官方支援表未列 Rust/Wasm 工具。[Build image](https://developers.cloudflare.com/pages/configuration/build-image/)。
2. Cloudflare dashboard → **Workers & Pages** → **Create application** → **Pages** → **Connect to Git**，安裝/授權 Cloudflare GitHub App，選 `fanktt/hioh`。Cloudflare 會用此整合部署並在 PR 顯示 preview/status。[Git integration guide](https://developers.cloudflare.com/pages/get-started/git-integration/)、[GitHub integration](https://developers.cloudflare.com/pages/configuration/git-integration/github-integration/)。
3. 設定：
   - Project name：例如 `hioh`，網址會是 `hioh.pages.dev`；若名稱已被使用會帶隨機字元。
   - Production branch：`main`。
   - Framework preset：None。
   - Root directory：repository root。這能讓 build 同時存取 `web/` 與 workspace 的 `crates/web`、`crates/core`；Cloudflare 說 root directory 是 build command 的起點，monorepo 未指定時預設為 repository root。[Build configuration](https://developers.cloudflare.com/pages/configuration/build-configuration/)。
   - Build command：剛新增的 repository build script。
   - Build output directory：`web/dist`。
   - Environment variables：至少固定 `NODE_VERSION=22`、`PNPM_VERSION=11.5.0`；`HIOH_BASE_PATH=./` 可省略，或明確設 `/`。Cloudflare 也會自動注入 `CF_PAGES_BRANCH`、`CF_PAGES_COMMIT_SHA`、`CF_PAGES_URL`。[Build configuration](https://developers.cloudflare.com/pages/configuration/build-configuration/)。
4. 選 **Save and Deploy**；完成後檢查 production URL、commit、build log 與 deployment history。[Git integration guide](https://developers.cloudflare.com/pages/get-started/git-integration/)。
5. Settings → Build → **Build cache** 可啟用 project-wide cache；官方會自動 cache pnpm 的 `.pnpm-store`，但沒有宣稱會 cache Cargo registry/target，所以 Rust cache 行為必須實測，不能假設和現行 `Swatinem/rust-cache` 相同。[Build caching](https://developers.cloudflare.com/pages/configuration/build-caching/)。
6. 用 Build watch paths 排除純文件變更，或只包含 `web/*`、`crates/web/*`、`crates/core/*`、Cargo manifests/lockfile 及 build scripts；Cloudflare 預設 repository 任一檔案變更都會觸發 build。[Build watch paths](https://developers.cloudflare.com/pages/configuration/build-watch-paths/)。

### Preview 與 production gate

Git integration 預設會替非 production branch 建 preview，GitHub PR 會拿到持續更新的獨立 URL；**fork PR 不會建立 preview URL**。hash deployment URL 是不可變版本，branch alias 永遠指向該 branch 最新 deployment；preview 預設公開並帶 `X-Robots-Tag: noindex`。[Preview deployments](https://developers.cloudflare.com/pages/configuration/preview-deployments/)、[GitHub integration](https://developers.cloudflare.com/pages/configuration/git-integration/github-integration/)。

這個 repo 的 ADR 0002 要求 PR 完整 CI 是品質閘門，而 delivery 不重跑完整驗證。Cloudflare Git integration 應只把 build status 當額外訊號，仍以現有 required CI 和 branch protection 阻止不合格變更進 `main`；Cloudflare production branch 只設 `main`。Git integration 本身會自動 build branch，不能直接「提升」現有 GitHub Pages artifact。

## 路線二：Direct Upload / Wrangler（本專案較推薦）

Direct Upload 是把已建好的資料夾交給 Pages，官方定位就是整合自有 build platform 或本機 upload。可用 Wrangler 或 dashboard drag-and-drop；Wrangler 接受資料夾，drag-and-drop 接受資料夾或 zip。[Direct Upload](https://developers.cloudflare.com/pages/get-started/direct-upload/)。

### 第一次從本機建立與發佈

```bash
# 在 repository root；先完成 README 所列 Rust/Wasm/pnpm prerequisites
pnpm --dir web install --frozen-lockfile
pnpm --dir web build

npx wrangler pages project create
# project: hioh（或另一個可用名稱）
# production branch: main

npx wrangler pages deploy web/dist --project-name=hioh --branch=main
```

`web/vite.config.ts` 沒有收到 `HIOH_BASE_PATH` 時會使用 `./`，適合同一 artifact 跑在 production、hash preview 和 branch alias。Wrangler production deploy 會出現在 `<project>.pages.dev`；指定非 production branch 時會建立 `<branch>.<project>.pages.dev` preview alias。[Direct Upload](https://developers.cloudflare.com/pages/get-started/direct-upload/)。

若只想人工試站，也可在 dashboard 選 **Create application → Get started → Drag and drop your files**，上傳 `web/dist`；但日常 release 應走 CI，以免本機未提交內容或不同 tool version 成為 production。Drag-and-drop 單次上限 1,000 files，Wrangler 為 20,000 files，兩者單檔上限均為 25 MiB。[Direct Upload limits](https://developers.cloudflare.com/pages/get-started/direct-upload/#limits)。

### 接到現有 GitHub Actions

1. 在 Cloudflare 建一枚最小權限 API token：Account → Cloudflare Pages → Edit，取得 account ID。[Direct Upload with CI](https://developers.cloudflare.com/pages/how-to/use-direct-upload-with-continuous-integration/)。
2. GitHub repository Actions secrets 新增 `CLOUDFLARE_API_TOKEN` 與 `CLOUDFLARE_ACCOUNT_ID`；官方範例也是使用這兩個名稱。[Direct Upload with CI](https://developers.cloudflare.com/pages/how-to/use-direct-upload-with-continuous-integration/)。
3. 複製現行 `.github/workflows/pages.yml` 的 build job，保留固定 SHA 的 actions、Rust target/cache、pnpm、Wasm tools、frozen install；把 `HIOH_BASE_PATH: /hioh/` 改成 `./`（或移除），保留 `pnpm build`。
4. 將 GitHub 專用的 `upload-pages-artifact` 與 `deploy-pages` job 換成 Cloudflare 官方文件示範的 `cloudflare/wrangler-action`（實作時同樣 pin 到審查過的完整 commit SHA），核心 command 為：

   ```yaml
   - name: Deploy to Cloudflare Pages
     uses: cloudflare/wrangler-action@v3 # 實作時 pin full SHA
     with:
       apiToken: ${{ secrets.CLOUDFLARE_API_TOKEN }}
       accountId: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
       command: pages deploy web/dist --project-name=hioh --branch=main
       gitHubToken: ${{ secrets.GITHUB_TOKEN }}
   ```

   Cloudflare 的官方 CI 指南使用同一 action/command，並要求 `contents: read`、`deployments: write` 讓 action 建 GitHub Deployment。[Direct Upload with CI](https://developers.cloudflare.com/pages/how-to/use-direct-upload-with-continuous-integration/)。
5. 只在 `push: main` 部署 production，維持 ADR 0002 的「PR 完整驗證、main 只 build/deploy」邊界。若另做 preview workflow，使用 `--branch=<branch>`；不要讓 production secret 出現在執行不受信任 fork code 的 job。
6. 第一版先以另一個 workflow 名稱平行部署到 `*.pages.dev`，實際驗證字型、Wasm 載入、鍵盤操作、直接刷新與 cache headers；確認後才切 custom domain/README，最後停用 GitHub Pages workflow，避免一開始就失去既有 production。

要注意 project 類型的不可逆性：Direct Upload project 之後不能直接改成 Git integration，必須另建 project；Git-integrated project雖不能改變類型，但可關掉自動部署後改用 Wrangler。Cloudflare 明載這兩個方向的限制。[Git integration guide](https://developers.cloudflare.com/pages/get-started/git-integration/)、[Direct Upload](https://developers.cloudflare.com/pages/get-started/direct-upload/)。

## Custom domain 與存取控制

Cloudflare dashboard 的 Pages project → **Custom domains** → **Set up a domain**：

- Apex（如 `example.com`）必須把該 zone 放在同一 Cloudflare account 並把 nameservers 指向 Cloudflare。
- Subdomain（如 `hioh.example.com`）不要求整個 zone 在 Cloudflare，可在既有 DNS provider 建 CNAME 指向 Pages site。

來源：[Cloudflare custom domains](https://developers.cloudflare.com/pages/configuration/custom-domains/)。

GitHub Pages 同樣支援 apex 與 subdomain；subdomain 用 CNAME，apex 可用 A、ALIAS 或 ANAME，GitHub 建議先驗證 domain 避免 takeover。[GitHub custom domains](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages)、[Verifying a custom domain](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/verifying-your-custom-domain-for-github-pages)。

Cloudflare preview 預設公開，可在 Pages Settings → General 啟用 Access policy，要求使用者驗證；這個一鍵設定只保護 preview，不會同時保護 production `*.pages.dev` 或 custom domain。[Preview access](https://developers.cloudflare.com/pages/configuration/preview-deployments/#customize-preview-deployments-access)。GitHub Pages 的 private site access control 則限 GitHub Enterprise Cloud organization 的 private/internal repository project sites，一般 Pages 即使來源 repository 是 private 也不等於網站是 private。[GitHub Pages visibility](https://docs.github.com/en/enterprise-cloud@latest/pages/getting-started-with-github-pages/changing-the-visibility-of-your-github-pages-site)。

## 實務比較

| 面向 | Cloudflare Pages | GitHub Pages | 對 `hioh` 的影響 |
| --- | --- | --- | --- |
| 現成整合 | GitHub/GitLab Git integration，或 Wrangler/Direct Upload。[來源](https://developers.cloudflare.com/pages/get-started/) | repository branch 或 GitHub Actions artifact workflow。[來源](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages) | 目前 GitHub flow 已完成；遷移會新增 Cloudflare account/token/App。 |
| 目前平台月費 | Free 靜態 hosting 為 US$0，static asset requests 免費且不限量；Functions 另計 Workers。[來源](https://developers.cloudflare.com/pages/functions/pricing/) | 公開 repository 可用 GitHub Free；公開 repository 的標準 Actions runner 免費且不限分鐘。[Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages)、[Actions](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) | 兩者預期都是 US$0；遷移本身不省託管費。 |
| Rust/Wasm build | 官方 build image 表未列 Rust/Wasm；Git integration 要自行 bootstrap。[來源](https://developers.cloudflare.com/pages/configuration/build-image/) | GitHub Actions 可自行安裝工具；本 repo 已完成固定版本與 cache。 | Direct Upload 重用現況最穩。 |
| 預設 URL/base | `<project>.pages.dev` production；hash 與 branch preview 各有 hostname，通常根路徑。[來源](https://developers.cloudflare.com/pages/configuration/preview-deployments/) | project site 為 `/<repository>/`，目前是 `/hioh/`。[來源](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages) | Cloudflare 要移除 `HIOH_BASE_PATH=/hioh/`。 |
| PR preview | Git integration 對同 repo PR 原生建立；fork PR 除外。[來源](https://developers.cloudflare.com/pages/configuration/git-integration/github-integration/) | 官方 Pages flow以 production environment/artifact deployment 為核心，沒有對等的每 PR Pages preview 功能；要自行另建環境/服務。 | 若常做 UI review，Cloudflare 最有價值的差異。 |
| Preview 保護 | 可用 Cloudflare Access；預設公開。[來源](https://developers.cloudflare.com/pages/configuration/preview-deployments/) | 私密發佈/access control 限 Enterprise Cloud organization 條件。[來源](https://docs.github.com/en/enterprise-cloud@latest/pages/getting-started-with-github-pages/changing-the-visibility-of-your-github-pages-site) | 內部展示 Cloudflare 較直接。 |
| Rollback | Dashboard 可立即把任一成功的舊 production deployment 設回 production；preview 不能當 target。[來源](https://developers.cloudflare.com/pages/configuration/rollbacks/) | 本 repo 現行 runbook 是 revert `main` 再重新部署，deployment metadata 與 source 一致。[ADR 0002](../adr/0002-separate-pr-verification-from-pages-delivery.md) | Cloudflare 操作較快；但之後仍應 revert source，避免 live 與 `main` 長期分岔。 |
| 靜態流量 | 免費與付費方案的 static asset requests 都免費且不限量；Functions 另計 Workers quota。[來源](https://developers.cloudflare.com/pages/functions/pricing/) | soft bandwidth limit 100 GB/月。[來源](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits) | `hioh` 現階段流量很小，差異未必有實益。 |
| Build/deploy limits | Free：每月 500 builds、同時 1 build、20 分鐘 timeout；20,000 files、單檔 25 MiB、100 projects/account、preview deployments 不限數。[來源](https://developers.cloudflare.com/pages/platform/limits/) | published site ≤1 GB、deployment 10 分鐘 timeout、soft 10 builds/hour（custom Actions flow 不適用）、soft 100 GB/月。[來源](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits) | 兩者都遠高於本專案需求；Cloudflare Git build 的 Rust bootstrap 必須留意 20 分鐘。 |
| Custom domain | Apex zone 必須由同一 Cloudflare account 管；外部 DNS 的 subdomain 可 CNAME。[來源](https://developers.cloudflare.com/pages/configuration/custom-domains/) | Apex/subdomain 都可由支援的 DNS records 指向 GitHub Pages。[來源](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site) | 若 DNS 已在 Cloudflare，Cloudflare setup 最順；否則 GitHub 對 apex 較中立。 |
| 平台範圍 | 可再加 Pages Functions/Workers、Access、headers/redirects。[來源](https://developers.cloudflare.com/pages/) | 定位是 HTML/CSS/JS 靜態託管，且官方限制不允許拿來當主要商業交易/SaaS hosting。[來源](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits) | 現在純靜態不需要 Functions；未來若加 edge API，Cloudflare 擴充路徑較短。 |

## 建議決策與遷移驗收

目前建議是 **維持 GitHub Pages**。只有出現以下至少一項真實需求時再搬：PR preview 成為 UI review 必要流程、需要 Access 保護 preview、預期超過 GitHub soft bandwidth limit，或準備導入 Cloudflare Workers/Functions。

若決定搬遷：

1. 先寫一份 superseding ADR，取代 ADR 0001 的 hosting 選擇，但保留 ADR 0002 的 CI/CD 責任邊界。
2. 選 Direct Upload，另建 `hioh.pages.dev` project；沿用 GitHub Actions 的 build job，只替換 deploy adapter。
3. 在 `*.pages.dev` 驗證 production 與至少一個 branch preview，確認 JS/CSS/Wasm 全部 200、完整 Playwright acceptance path 可通過，且 URL 沒有 `/hioh/` 殘留。
4. 演練一次 Cloudflare rollback，再把 source revert 流程寫進 runbook。
5. 若有 custom domain，先加到 Cloudflare 並驗證 TLS；DNS 切換後保留舊 GitHub deployment 一小段觀察期，再停掉 GitHub Pages workflow。
6. 更新 README 的 published URL 與 deployment 說明。不要同時維護兩個正式網址，避免使用者、搜尋引擎與 issue 回報分散。

若選 Git integration，先用實際 cold/warm build 證明 Rust/Wasm bootstrap 都能在 20 分鐘內可靠完成，並驗證 build cache 是否真的涵蓋 Cargo；未驗證前不要關閉現行 Pages workflow。

## 主要官方來源

- Cloudflare：[Plans](https://www.cloudflare.com/plans/)、[Git integration](https://developers.cloudflare.com/pages/get-started/git-integration/)、[Direct Upload](https://developers.cloudflare.com/pages/get-started/direct-upload/)、[Direct Upload with CI](https://developers.cloudflare.com/pages/how-to/use-direct-upload-with-continuous-integration/)、[Preview deployments](https://developers.cloudflare.com/pages/configuration/preview-deployments/)、[Limits](https://developers.cloudflare.com/pages/platform/limits/)、[Pages pricing](https://developers.cloudflare.com/pages/functions/pricing/)、[Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/)、[Custom domains](https://developers.cloudflare.com/pages/configuration/custom-domains/)、[Universal SSL](https://developers.cloudflare.com/ssl/edge-certificates/universal-ssl/)、[Rollbacks](https://developers.cloudflare.com/pages/configuration/rollbacks/)。
- GitHub：[Plans](https://github.com/pricing)、[What is GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages)、[Custom workflows](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages)、[Limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits)、[Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions)、[Actions included usage](https://docs.github.com/en/billing/reference/product-usage-included)、[Custom domains](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages)、[HTTPS](https://docs.github.com/en/pages/getting-started-with-github-pages/securing-your-github-pages-site-with-https)、[Site visibility](https://docs.github.com/en/enterprise-cloud@latest/pages/getting-started-with-github-pages/changing-the-visibility-of-your-github-pages-site)。
