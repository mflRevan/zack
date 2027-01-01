import { createHash } from "node:crypto";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { zonThemeScript } from "@zonsh/ui/vite";
import { type Plugin, defineConfig } from "vite";
import { preset } from "./src/theme.ts";

// licht-icons builds each icon with a factory call at module level; without a PURE annotation
// the bundler keeps all of them. Mark the calls pure so only the icons we import ship.
// (Worth fixing upstream in licht-icons.) The website's config uses it, too.
export const lichtIconsPure: Plugin = {
  name: "licht-icons-pure",
  transform(code, id) {
    if (/licht-icons[\\/]react\.js$/.test(id)) return code.replaceAll(" = make(", " = /*#__PURE__*/ make(");
  },
};

// The page's content security policy: scripts only from zack (the two inline boot scripts by hash),
// requests only to zack. A mail's <iframe srcdoc> inherits it on top of its own, stricter one, so
// images, styles, fonts and media from the web stay possible here: "Load images" needs them.
const web = "https: http:";
const csp: Plugin = {
  name: "zack-csp",
  apply: "build",
  transformIndexHtml: {
    order: "post",
    handler(html) {
      const inline = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(
        // Browsers read line ends as \n before hashing, whatever the checkout wrote.
        (m) => `'sha256-${createHash("sha256").update(m[1]!.replace(/\r\n?/g, "\n")).digest("base64")}'`,
      );
      const policy = [
        "default-src 'self'",
        `script-src 'self' ${inline.join(" ")}`,
        "connect-src 'self'",
        `style-src 'self' 'unsafe-inline' ${web}`,
        `img-src 'self' data: blob: cid: ${web}`,
        `font-src 'self' data: ${web}`,
        `media-src 'self' data: blob: ${web}`,
        "object-src 'none'",
        "base-uri 'self'",
        "form-action 'self'",
      ].join("; ");
      return html.replace(/<meta charset="UTF-8" \/>/, (m) => `${m}\n    <meta http-equiv="Content-Security-Policy" content="${policy}" />`);
    },
  },
};

// `pnpm dev` proxies the API to a running `zack serve` (default port 7333).
export default defineConfig({
  plugins: [lichtIconsPure, react(), tailwindcss(), zonThemeScript({ preset }), csp],
  server: {
    port: 5173,
    proxy: { "/api": `http://127.0.0.1:${process.env.ZACK_PORT ?? 7333}` },
  },
  build: { target: "es2022", chunkSizeWarningLimit: 900 },
});
