import { defineConfig } from "vite";

const buildId = (process.env.HIOH_BUILD_ID ?? "")
  .replace(/[^a-zA-Z0-9_-]/g, "")
  .slice(0, 12);
const buildSuffix = buildId ? `-${buildId}` : "";

export default defineConfig({
  base: process.env.HIOH_BASE_PATH ?? "./",
  define: {
    __HIOH_BUILD_ID__: JSON.stringify(buildId || "dev"),
  },
  build: {
    target: "es2022",
    rollupOptions: {
      output: {
        assetFileNames: `assets/[name]-[hash]${buildSuffix}[extname]`,
        chunkFileNames: `assets/[name]-[hash]${buildSuffix}.js`,
        entryFileNames: `assets/[name]-[hash]${buildSuffix}.js`,
      },
    },
  },
});
