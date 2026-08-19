# Separate pull request verification from Pages delivery

Hioh will treat required pull request CI as the complete quality gate and keep the `main` GitHub Pages workflow focused on building one WebAssembly web artifact and deploying it through the official Pages artifact flow. Pull requests must be up to date and cannot routinely bypass CI; in return, delivery does not repeat native tests, release builds, or Playwright, because the previous combined workflow took 7–8 minutes and made verification work—not Pages deployment—the production critical path.
