import path from "node:path";
import { defineConfig } from "@rsbuild/core";
import { pluginReact } from "@rsbuild/plugin-react";

export default defineConfig({
  plugins: [pluginReact()],
  html: {
    title: "Inkspace",
    // How the apps recognize a server (`packages/native/src/shell.rs`).
    meta: { "application-name": "Inkspace" },
    favicon: "./public/favicon.ico",
    appIcon: { icons: [{ src: "./public/apple-touch-icon.png", size: 180 }] },
    tags: [{ tag: "link", attrs: { rel: "icon", type: "image/svg+xml", href: "favicon.svg" } }],
  },
  server: {
    port: 4000,
  },
  source: {
    assetsInclude: /\.(docx|pptx|xlsx)$/,
  },
  resolve: {
    alias: {
      "@wasm": path.join(import.meta.dirname, "wasm"),
      "@web": path.join(import.meta.dirname, "src"),
      "@contracts": path.join(import.meta.dirname, "../../packages/contracts/ts"),
    },
  },
});
