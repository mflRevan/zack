import { type ThemePreset, normalizeThemePreset, zonThemePreset } from "@zonsh/ui/theme";

type Settings = ThemePreset["settings"];
type Shape = ThemePreset["shape"];

/**
 * A zon preset from a few settings: greys tinted toward a metal (`tint`, `tintHue`), a primary
 * that takes at most a hint of colour (`accent`, `accentHue`), the page `ground`, and the shape.
 * Plain module (no React), so the Vite config can import it too.
 */
export function metal(settings: Partial<Settings>, shape: Partial<Shape> = {}): ThemePreset {
  return normalizeThemePreset({
    ...zonThemePreset,
    settings: { ...zonThemePreset.settings, ...settings },
    shape: { ...zonThemePreset.shape, ...shape },
    seeds: { base: settings.tint !== undefined, theme: settings.accent !== undefined, accent: false },
    pinned: { light: {}, dark: {} },
  });
}

/** The default look's theme ("Graphite"): zon's greys at zon's own (roomier) density. */
export const preset = metal({ tint: 0.002, tintHue: 250 }, { controlHeight: 38, corners: 1 });
