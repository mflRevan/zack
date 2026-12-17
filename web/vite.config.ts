import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { zonThemeScript } from "@zonsh/ui/vite";
import { type Plugin, defineConfig } from "vite";
import { preset } from "./src/theme.ts";

// licht-icons builds each icon with a factory call at module level; without a PURE annotation
// the bundler keeps all of them. Mark the calls pure so only the icons we import ship.
// (Worth fixing upstream in licht-icons.)
const lichtIconsPure: Plugin = {
  name: "licht-icons-pure",
  transform(code, id) {
    if (/licht-icons[\\/]react\.js$/.test(id)) return code.replaceAll(" = make(", " = /*#__PURE__*/ make(");
  },
};

// `pnpm dev` proxies the API to a running `zack serve` (default port 7333).
export default defineConfig({
  plugins: [lichtIconsPure, react(), tailwindcss(), zonThemeScript({ preset })],
  server: {
    port: 5173,
    proxy: { "/api": `http://127.0.0.1:${process.env.ZACK_PORT ?? 7333}` },
  },
  build: { target: "es2022", chunkSizeWarningLimit: 900 },
});
