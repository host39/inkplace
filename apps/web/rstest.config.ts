import { pluginReact } from "@rsbuild/plugin-react";
import { defineConfig } from "@rstest/core";

// Tests run in Node; the React plugin compiles JSX the way the app build does.
export default defineConfig({
  plugins: [pluginReact()],
  source: { assetsInclude: /\.(docx|pptx|xlsx)$/ },
  resolve: {
    alias: {
      "@wasm": new URL("./wasm", import.meta.url).pathname,
      "@web": new URL("./src", import.meta.url).pathname,
      "@contracts": new URL("../../packages/contracts/ts", import.meta.url).pathname,
    },
  },
});
