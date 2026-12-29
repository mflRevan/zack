import { createContext, useContext } from "react";

/** Lets a section send the person to another one ("set up Google sign-in" → Sign-in). */
export const SettingsNav = createContext<(section: string) => void>(() => {});
export const useSettingsNav = () => useContext(SettingsNav);
