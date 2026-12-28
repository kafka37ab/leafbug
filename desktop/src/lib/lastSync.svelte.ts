import { listen } from "@tauri-apps/api/event";

let at = $state(typeof localStorage === "undefined" ? 0 : Number(localStorage.getItem("lastSync")) || 0);

export function markSynced() {
  at = Date.now();
  localStorage.setItem("lastSync", String(at));
}

export const lastSync = () => {
  if (!at) return "Not synced yet";
  const then = new Date(at);
  const now = new Date();
  const time = then.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" }).replace(":", ".");
  const midnight = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const days = Math.round((midnight(now) - midnight(then)) / 86400000);
  const date = then.toLocaleDateString("en-GB", {
    day: "numeric",
    month: "long",
    year: then.getFullYear() === now.getFullYear() ? undefined : "numeric",
  });
  const day = days === 0 ? "today" : days === 1 ? "yesterday" : date;
  return `Last synced ${day} at ${time}`;
};

// Mac: what the iPad is doing right now.
let state = $state("waiting");
let watchdog: ReturnType<typeof setTimeout> | undefined;
let ended = 0;
export const syncState = () => state;

function set(next: string) {
  clearTimeout(watchdog);
  state = next;
  // silence in the middle of a sync means the iPad is gone
  if (next === "syncing") watchdog = setTimeout(() => set("failed"), 30000);
  else ended = Date.now();
}

if (typeof window !== "undefined") {
  listen<string>("sync-state", (e) => {
    if (e.payload === "syncing" && Date.now() - ended < 3000) return;
    set(e.payload);
  });
  listen("synced", () => {
    set("done");
    markSynced();
  });
}
