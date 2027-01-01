// zack's website: a static page built from the app's own look and components (see src/page.tsx).
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { zonThemeScript } from "@zonsh/ui/vite";
import { type Plugin, defineConfig } from "vite";
import { titanium } from "../src/theme.ts";
import { lichtIconsPure } from "../vite.config.ts";

const root = import.meta.dirname;

// The release the download buttons point at, as `gh release view --json tagName,publishedAt,assets` prints it
// (the Pages workflow writes the file). Without it they lead to the releases page.
const release = resolve(root, "release.json");

// Where the site is served. The workflow takes both from the repository's Pages settings, so a
// custom domain set there needs no change here.
const base = `${process.env.SITE_BASE ?? ""}/`;
const url = `${process.env.SITE_URL ?? "https://mflrevan.github.io/zack"}/`;

const absoluteUrls: Plugin = {
  name: "site-urls",
  transformIndexHtml: (html) => html.replaceAll("%SITE%", url),
};

export default defineConfig({
  root,
  base,
  plugins: [
    lichtIconsPure,
    react(),
    tailwindcss(),
    // Geist is the body face, so only the Licht cuts this page sets are preloaded.
    zonThemeScript({ preset: titanium, preloadFonts: ["LichtSerif-Light", "LichtMono-Regular"] }),
    absoluteUrls,
  ],
  define: { __RELEASE__: existsSync(release) ? readFileSync(release, "utf-8") : "null" },
  server: { port: 5174 },
  build: { target: "es2022", outDir: resolve(root, "dist"), emptyOutDir: true },
});
