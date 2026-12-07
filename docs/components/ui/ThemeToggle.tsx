"use client";

import { useEffect, useState } from "react";

import { AppIcon } from "./AppIcon";

// The sun/moon button from the app's title bar: Ember Night ⇄ Ember Day.
// The choice is kept in localStorage; the first visit follows the system.
export function ThemeToggle() {
  const [light, setLight] = useState(false);

  useEffect(() => {
    setLight(document.documentElement.dataset.theme === "light");
  }, []);

  function flip() {
    const next = light ? "dark" : "light";
    document.documentElement.dataset.theme = next;
    localStorage.setItem("theme", next);
    setLight(!light);
  }

  return (
    <button
      type="button"
      onClick={flip}
      title={light ? "Switch to the dark theme" : "Switch to the light theme"}
      aria-label={light ? "Switch to the dark theme" : "Switch to the light theme"}
      className="flex size-9 items-center justify-center rounded-full text-muted transition-colors hover:bg-surface-hover hover:text-fg"
    >
      <AppIcon name={light ? "moon" : "sun"} className="size-[18px]" />
    </button>
  );
}

/** Runs before paint so the page never flashes the wrong theme. */
export const themeScript = `try{var t=localStorage.getItem("theme");if(!t)t=matchMedia("(prefers-color-scheme: light)").matches?"light":"dark";document.documentElement.dataset.theme=t}catch(e){}`;
