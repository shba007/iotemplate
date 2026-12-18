import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig, lazyPlugins } from "vite-plus";

// `bun run dev` proxies /api to a real board: VITE_DEVICE_URL=http://192.168.1.50 bun run dev
const device = process.env.VITE_DEVICE_URL ?? "http://192.168.1.100";

// https://vite.dev/config/
export default defineConfig({
  fmt: {},
  lint: {
    jsPlugins: [{ name: "vite-plus", specifier: "vite-plus/oxlint-plugin" }],
    rules: { "vite-plus/prefer-vite-plus-imports": "error" },
    options: { typeAware: true, typeCheck: true },
  },
  plugins: lazyPlugins(() => [svelte(), tailwindcss()]),
  server: { proxy: { "/api": device } },
});
