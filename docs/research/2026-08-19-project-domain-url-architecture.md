# 多專案網址架構：`hioh.fankt.io` 或 `fankt.io/hioh`（2026-08-19）

## 結論

若 `fankt.io` 是個人主站，而 `hioh` 與其他網站各自有 repository、build、release 與未來可能不同的 hosting provider，建議把**實際應用程式**放在 `hioh.fankt.io`。subdomain 能直接對應一個獨立 GitHub Pages 或 Cloudflare Pages project，不需要先讓主站接住 `/hioh/*` 再轉送；它也讓瀏覽器把主站與應用程式視為不同 origin，預設隔離 JavaScript 存取、Web Storage 與 IndexedDB。GitHub Pages 官方也把 custom subdomain 描述成可獨立客製的不同網站區段。[GitHub custom domains](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages)、[MDN same-origin policy](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy)。

建議的最終拓撲是：

```text
fankt.io                    個人首頁與作品索引
fankt.io/projects/hioh      hioh 的介紹、設計背景與文章
hioh.fankt.io               可操作的 hioh 網站
project-b.fankt.io          另一個可獨立部署的專案
```

`fankt.io/hioh` 並不是較差的網址；在以下條件同時成立時，它反而最簡單：主站與所有 project sites 都由同一 GitHub user／organization 的 GitHub Pages 提供、接受 project 名稱就是 path、希望維持單一 origin，而且不需要把專案獨立搬到其他 provider。GitHub Pages 對這個組合有原生繼承規則，不必另外寫 reverse proxy。[GitHub：跨多個 repository 使用 custom domain](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages#using-a-custom-domain-across-multiple-repositories)。

## 決策表

| 判斷面向 | `hioh.fankt.io` | `fankt.io/hioh` |
| --- | --- | --- |
| 專案獨立部署 | 自然；hostname 可直接綁定個別 Pages project | 若不是 GitHub Pages 的 user-site 繼承，需要由 `fankt.io` 的 origin、共同 build 或 router 提供該 path |
| 搬換 hosting provider | 通常改該 subdomain 的 DNS 與平台綁定即可 | 必須保留 apex front door，再路由 `/hioh/*` |
| 瀏覽器邊界 | 與 `fankt.io` 不同 origin；Web Storage／IndexedDB 預設分離 | 與 `fankt.io` 同 origin；主站與專案腳本處於同一安全邊界 |
| 共用前端 storage／同源 API | 需要明確設計 CORS、訊息傳遞或登入流程 | 最直接，因為 path 不影響 origin |
| Cookie | 可用 host-only cookie 隔離；若刻意設 `Domain=fankt.io`，cookie 仍可送到 subdomain | 同 host；仍可用 `Path` 限縮 cookie，但不能把 path 當成與 origin 等價的安全邊界 |
| Google crawling／ranking | Google 沒有偏好 | Google 沒有偏好 |
| Google 搜尋結果 site name | subdomain 可有自己的 site name | subdirectory 不能有獨立 site name |
| 本 repo 的 build base | `/` 或目前 Vite 預設 `./` | `/hioh/`，正是目前 workflow 的值 |
| 最適合 | 多個獨立產品／repo／provider | 同一主站體系、同一 origin，或 GitHub Pages user-site + project-sites |

Google 明確表示 subfolder 與 subdomain 在 crawling、indexing、ranking 上沒有偏好，應選最容易組織與管理者；因此本建議是部署與安全邊界的判斷，不是聲稱 subdomain 有 SEO 排名加成。[Google crawling and indexing FAQ](https://developers.google.com/search/help/crawling-index-faq#subdomains-or-subdirectories)。

## GitHub Pages：兩種網址都支援，但機制不同

### 方案 A：`fankt.io/hioh` 由 user site 自動繼承

GitHub Pages 分成兩類：

- user／organization site 的 repository 必須叫 `<owner>.github.io`，每個 account 一個，預設網址是 `https://<owner>.github.io/`；
- project site 每個 repository 可有一個，預設網址是 `https://<owner>.github.io/<repository>/`。

這是 GitHub 官方的 site model。[What is GitHub Pages?](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages#types-of-github-pages-sites)。

套到此案例：

```text
fanktt/fanktt.github.io  → custom domain: fankt.io
fanktt/hioh              → 不設定自己的 custom domain
```

GitHub 規定，user／organization site 設定 custom domain 後，同一 owner 底下、沒有自行設定 custom domain 的 project sites 預設會繼承該 domain。故 `hioh` 會從 `https://fanktt.github.io/hioh/` 變成 `https://fankt.io/hioh/`；若個別 project repository 設定自己的 custom domain，就會覆寫這項預設。[GitHub：跨多個 repository 使用 custom domain](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages#using-a-custom-domain-across-multiple-repositories)。

這是 GitHub Pages 特別提供的多 repository URL 映射，不代表一般 DNS 能依 `/hioh` path 選擇 provider。它也有幾個限制：主站必須是同 owner 的 user／organization Pages site；project path 由 repository 名稱決定；privately published Pages sites 不受這個 custom-domain 繼承規則影響。[GitHub custom-domain inheritance](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages#using-a-custom-domain-across-multiple-repositories)。

### 方案 B：`hioh.fankt.io` 綁到 `hioh` repository

GitHub Pages 對 custom subdomain 的官方設定流程是：

1. 先到個人帳號 **Settings → Pages** 驗證 `fankt.io`。GitHub 會要求建立指定的 DNS `TXT` record；驗證 apex 也會保護其 immediate subdomains。TXT record 應保留，才能維持 verified 狀態。[Verifying a custom domain](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/verifying-your-custom-domain-for-github-pages)。
2. 到 `fanktt/hioh` 的 **Settings → Pages → Custom domain** 填入 `hioh.fankt.io` 並儲存。應先在 GitHub 加 domain，再設定 DNS，避免 DNS 已指向 GitHub、repository 尚未認領時的 takeover 風險。若使用 custom GitHub Actions workflow，GitHub 不會建立、也不需要 `CNAME` file。[Managing a custom domain](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site#configuring-a-subdomain)。
3. 在 DNS provider 建立精確記錄：

   ```text
   Type:   CNAME
   Name:   hioh
   Target: fanktt.github.io
   ```

   GitHub 要求 target 直接指向 `<user>.github.io` 或 `<organization>.github.io`，**不可**附加 `/hioh` repository 名稱。可用 `dig hioh.fankt.io` 檢查解析結果。[Managing a custom domain](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site#configuring-a-subdomain)。
4. 憑證可用後，在 Pages 設定勾選 **Enforce HTTPS**。GitHub 表示所有 Pages sites（包含正確設定的 custom domain）都支援 HTTPS 與 HTTPS enforcement；custom domain 剛完成時選項可能要等待一段時間。[Securing Pages with HTTPS](https://docs.github.com/en/pages/getting-started-with-github-pages/securing-your-github-pages-site-with-https)、[Managing a custom domain](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site#configuring-a-subdomain)。

不要建立 `*.fankt.io` 指向 GitHub Pages 的 wildcard DNS。GitHub 明確警告 wildcard 即使在 apex 已驗證時仍可能留下 takeover 風險；應替 `hioh`、`project-b` 分別建立精確記錄。若停用 Pages 或移除 repository，也應同步移除不再使用的 DNS record。[GitHub domain verification and wildcard warning](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/verifying-your-custom-domain-for-github-pages)。

## Cloudflare Pages：subdomain 是每專案最直接的配置

Cloudflare Pages 可在每個 Pages project 的 **Custom domains → Set up a domain** 加入 `hioh.fankt.io`。若 `fankt.io` 已是同帳號管理的 Cloudflare zone，確認後會自動建立 DNS record；若 DNS 不在 Cloudflare，也可建立 `hioh.fankt.io CNAME <project>.pages.dev`。不能只手動加 CNAME 而略過 Pages dashboard 的 custom-domain association，否則 Cloudflare 文件指出會無法正確解析並可能回 `522`。[Cloudflare Pages custom domains](https://developers.cloudflare.com/pages/configuration/custom-domains/#add-a-custom-subdomain)。

Cloudflare Pages 的 custom-domain 設定以 apex 或 subdomain **hostname** 為單位，沒有把外部獨立 Pages project 直接掛成 `fankt.io/hioh` 的設定。若 apex 主站與 hioh 是兩個獨立 deployment，`fankt.io/hioh/*` 必須由某個共同入口處理，常見方法是：

- 主站 build 將 hioh 的成品一起發布到 `/hioh/`；
- `fankt.io` 的 origin／reverse proxy 依 path 轉送；
- 在 Cloudflare zone 上建立 Worker route，例如 `fankt.io/hioh/*`，由 Worker proxy 到 hioh origin。

最後一項是依 Cloudflare 官方 routing model 的直接推論：Worker Routes 會對完整 URL pattern 配對，且較具體的 path route 優先；官方例子包含 `example.com/hello/*` 與 path-based proxy。[Cloudflare Workers Routes](https://developers.cloudflare.com/workers/configuration/routing/routes/)。也就是說，subpath 架構並非不能拆成多個 provider，而是需要多維護一個 front door／router；GitHub user-site inheritance 則是平台已替特定 owner/site 組合實作好的例外。

## 瀏覽器安全與資料邊界

Origin 由 scheme、host、port 組成，path 不在其中。因此：

```text
https://fankt.io/             ┐
https://fankt.io/hioh/        ┴─ same origin

https://fankt.io/             ┐
https://hioh.fankt.io/        ┴─ different origin（host 不同）
```

同一 origin 的 scripts 可以在瀏覽器同源政策允許的範圍內彼此互動；不同 origin 的讀取通常受限，`fetch` 若需跨 origin 讀取則要由 server 明確允許 CORS。Web Storage 與 IndexedDB 也按 origin 分離。[MDN same-origin definition and cross-origin access](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy#definition_of_an_origin)。

所以 `hioh.fankt.io` 對互相獨立、依賴來源不同的專案提供較乾淨的預設邊界；`fankt.io/hioh` 則適合刻意把主站與 app 當成一個信任單位、共用 storage 或同源 API 的情況。這個隔離不是絕對的：cookie 的規則不同於 Web Storage，subdomain 可以刻意設定 parent `Domain=fankt.io` 讓 cookie 跨 subdomain；若需要隔離，應優先使用不帶 `Domain` 的 host-only cookie，並正確設定 `Secure`、`HttpOnly`、`SameSite` 等屬性。[MDN cross-origin data storage](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy#cross-origin_data_storage_access)。

## SEO、canonical 與日後搬遷

- Google 對 subdomain 與 subdirectory 的 crawling、indexing、ranking 沒有偏好，不應為了假設的 SEO 加成而選其中一種。[Google crawling FAQ](https://developers.google.com/search/help/crawling-index-faq#subdomains-or-subdirectories)。
- 若希望搜尋結果把 Hioh 視為可呈現獨立 site name 的網站，subdomain 有一項實際差異：Google 的 site name 支援 domain 與 subdomain root，但不支援 `fankt.io/hioh` 這種 subdirectory-level site。[Google site names technical guidelines](https://developers.google.com/search/docs/appearance/site-names#technical-guidelines)。
- 不要讓 `fanktt.github.io/hioh/`、`fankt.io/hioh/`、`hioh.fankt.io/` 長期同時提供相同內容而沒有明確的 preferred URL。Google 將 redirects 與 `rel="canonical"` 都視為強 canonical signal；sitemap inclusion 是較弱訊號。[Google canonical guidance](https://developers.google.com/search/docs/crawling-indexing/consolidate-duplicate-urls)。
- 若日後由一種網址搬到另一種，建立逐頁 URL mapping，以永久 redirect 導向對應新 URL，更新新站 self-canonical、內部連結與 sitemap，並測試 redirects。Google 建議 redirects 至少保留一年，從使用者角度可考慮永久保留；搬遷期間搜尋能見度可能暫時波動。[Google site-move guidance](https://developers.google.com/search/docs/crawling-indexing/site-move-with-url-changes)。

主站的 `fankt.io/projects/hioh` 應定位為作品介紹頁，而不是複製完整 app。如果介紹頁和 app 確實是不同內容，各自使用自己的 canonical；若內容高度重複，選定唯一 canonical 或 redirect，而不是只靠導覽連結暗示兩者關係。

## 對 `hioh` repository 的直接影響

目前 [`web/vite.config.ts`](../../web/vite.config.ts) 以 `HIOH_BASE_PATH` 控制 Vite `base`，未設定時是 `./`；[`pages.yml`](../../.github/workflows/pages.yml) 與 [`ci.yml`](../../.github/workflows/ci.yml) 都明確設為 `/hioh/`。這與目前 project-site URL `https://fanktt.github.io/hioh/`，以及未來使用 GitHub user-site inheritance 的 `https://fankt.io/hioh/` 相符。

各目標應採用：

| Production URL | `HIOH_BASE_PATH` | 說明 |
| --- | --- | --- |
| `https://fanktt.github.io/hioh/` | `/hioh/` | 現況 |
| `https://fankt.io/hioh/` | `/hioh/` | GitHub user-site custom-domain inheritance；現有值可保留 |
| `https://hioh.fankt.io/` | `/` 或省略以使用 `./` | app 位於 hostname root；不可繼續產生 `/hioh/*` absolute asset URLs |
| `https://hioh.pages.dev/` | `/` 或 `./` | Cloudflare Pages project root |

若確定只服務 custom subdomain，建議把 CI 與 production build 同步改成 root base，避免測試與部署使用不同路徑。若短期要用同一 artifact 同時支援多個 hostname/path，Vite 的相對 `./` 可能較可攜，但仍必須用實際 production URL 驗證 asset、Wasm、SPA navigation 與 deep link；不要只假設 build 成功就代表路徑正確。

## 費用影響

在已持有 `fankt.io` 的前提下，新增 `hioh.fankt.io` 是新增 DNS record 與 hosting custom-domain mapping，不是購買另一個註冊網域。GitHub Pages 官方把 custom subdomain 列為支援功能，Pages 可由 GitHub Free 的 public repository 使用；文件沒有列出「每個 custom subdomain」的額外 Pages 費用。[GitHub Pages availability](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages)、[GitHub supported custom domains](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages#supported-custom-domains)。

Cloudflare Pages 的純靜態 asset requests 在 Free 與 Paid plans 都免費且不限量，因此把不同靜態專案各自綁到 subdomain 不會僅因 hostname 數量產生 request 費；仍須遵守 account／project limits。若用 Worker 實作 `fankt.io/hioh/*` path proxy，request 會進入 Workers 的額度／計費模型，成本與維運面就不再等同純靜態 Pages。[Cloudflare Pages pricing](https://developers.cloudflare.com/pages/functions/pricing/)、[Cloudflare Workers Routes](https://developers.cloudflare.com/workers/configuration/routing/routes/)。

兩種架構共同可能有的費用是 `fankt.io` 本身的註冊／續約、付費 account plan、付費 CI runner、Functions／Workers 或其他選配服務；subdomain 本身通常不是需要向 registrar 另買的網域。

## 建議落地順序

1. 把 `fankt.io` 當個人主站與作品入口；先決定它要由 GitHub Pages、Cloudflare Pages 或其他 provider 提供。
2. 對獨立 app 採 `hioh.fankt.io`，主站保留 `fankt.io/projects/hioh` 介紹頁。只有在「所有網站都由同 owner 的 GitHub Pages 提供且想共用 origin」時，才優先選 `fankt.io/hioh`。
3. 若採 GitHub Pages subdomain，先驗證 `fankt.io`，再於 hioh repository 加 custom domain，最後新增精確 CNAME；不用 wildcard，憑證完成後啟用 Enforce HTTPS。
4. 把 hioh 的 production 與 CI `HIOH_BASE_PATH` 從 `/hioh/` 改成 `/`（或一致採 `./`），以實際 custom-domain URL跑 web tests。
5. 在 `fankt.io/projects/hioh` 連往 `https://hioh.fankt.io/`；替兩頁設定符合其內容的 canonical。若舊網址已有流量，保留逐頁 permanent redirects 並更新 sitemap、內部連結與 Search Console。

這個選擇不要求現在更換 GitHub Pages。`hioh.fankt.io` 可先綁 GitHub Pages，日後再以同一 hostname 搬到 Cloudflare Pages；subdomain 的價值正是讓 app 的 public URL 不必與當下 hosting provider 或 repository path 綁死。
