import path from "node:path";
import { defineConfig } from "@rsbuild/core";
import { pluginReact } from "@rsbuild/plugin-react";
import { pluginPwa } from "#pwa";

export default defineConfig({
  plugins: [pluginReact(), pluginPwa({ serverPaths: ["/api", "/health", "/.well-known"] })],
  html: {
    title: "Inkspace",
    // How the apps recognize a server (`packages/native/src/shell.rs`).
    meta: {
      "application-name": "Inkspace",
      "theme-color-light": {
        name: "theme-color",
        content: "#f4f5f9",
        media: "(prefers-color-scheme: light)",
      },
      "theme-color-dark": {
        name: "theme-color",
        content: "#14151a",
        media: "(prefers-color-scheme: dark)",
      },
    },
    favicon: "./public/favicon.ico",
    appIcon: { icons: [{ src: "./public/apple-touch-icon.png", size: 180 }] },
    tags: [
      { tag: "link", attrs: { rel: "manifest", href: "/manifest.webmanifest" } },
      { tag: "link", attrs: { rel: "icon", type: "image/svg+xml", href: "favicon.svg" } },
    ],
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
