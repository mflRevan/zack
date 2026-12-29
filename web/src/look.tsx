import { ThemeProvider, themeFromPreset } from "@zonsh/ui";
import { createContext, useCallback, useContext, useLayoutEffect, useMemo, useState } from "react";
import { LOOK_KEY, type Look, lookById, lookCss, lookDesigns } from "./looks";

// One stylesheet with every look's variables, keyed by [data-look]; added before React renders.
if (!document.getElementById("zack-looks")) {
  const style = Object.assign(document.createElement("style"), { id: "zack-looks", textContent: lookCss() });
  document.head.appendChild(style);
}

interface LookCtx {
  look: Look;
  setLook: (id: string) => void;
}

/**
 * What index.html's boot script needs to paint the chosen look before the app runs: the design's
 * name and the preset's stylesheet. zon's ThemeProvider applies both from effects, a frame late.
 */
const BOOT_KEY = "zack-look-boot";
function writeBoot(look: Look) {
  try {
    const design = typeof look.design === "string" ? look.design : look.design.name;
    localStorage.setItem(BOOT_KEY, JSON.stringify({ id: look.id, design, css: themeFromPreset(look.preset).css }));
  } catch {
    // Storage full or blocked: the look still applies, just a frame later.
  }
}

const Ctx = createContext<LookCtx | null>(null);
export const useLook = () => useContext(Ctx)!;

/** Applies the chosen look: zon preset + design through ThemeProvider, the rest as <html> attributes. */
export function LookProvider({ children }: { children: React.ReactNode }) {
  const [id, setId] = useState(() => localStorage.getItem(LOOK_KEY));
  const look = lookById(id);

  useLayoutEffect(() => {
    document.documentElement.setAttribute("data-look", look.id);
    // zon's own preset stylesheet is in place from here on; the boot copy would outlive a switch.
    document.getElementById("zack-boot")?.remove();
    writeBoot(look);
  }, [look]);

  const setLook = useCallback((next: string) => {
    localStorage.setItem(LOOK_KEY, next);
    setId(next);
  }, []);

  const value = useMemo(() => ({ look, setLook }), [look, setLook]);
  return (
    <Ctx.Provider value={value}>
      <ThemeProvider preset={look.preset} design={look.design} designChoices={lookDesigns}>
        {children}
      </ThemeProvider>
    </Ctx.Provider>
  );
}
