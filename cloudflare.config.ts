import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "rune-smudge",
    compatibilityDate: "2026-12-16",
    domains: ["smudge.christianrotzoll.com"],
    workersDev: false,
    previewUrls: false,
  },
});
