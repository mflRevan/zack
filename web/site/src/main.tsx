import "./styles.css";
import { ThemeProvider } from "@zonsh/ui";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { lookById, lookVars } from "../../src/looks";
import { Page } from "./page";

// The look's variables, which looks.css reads; <html> carries data-look="titanium".
const look = lookById("titanium");
for (const [k, v] of Object.entries(lookVars(look))) document.documentElement.style.setProperty(k, v);

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <ThemeProvider preset={look.preset} design={look.design}>
      <Page />
    </ThemeProvider>
  </StrictMode>,
);
