import path from "node:path";
import { defineConfig } from "@rsbuild/core";
import { pluginReact } from "@rsbuild/plugin-react";

/** The connect page of the apps. It shares the looks of the web app and nothing else. */
export default defineConfig({
  plugins: [pluginReact()],
  html: { title: "Inkspace" },
  output: { cleanDistPath: true },
  resolve: {
    alias: {
      "@page": path.join(import.meta.dirname, "src"),
      "@web": path.join(import.meta.dirname, "../../../apps/web/src"),
    },
  },
});
