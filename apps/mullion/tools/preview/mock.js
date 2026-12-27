// Loaded into the settings page by serve.py, before ui/settings.js: stands in for Tauri with
// made-up apps, so the page can be worked on (and photographed) without building anything.
//
// URL options, all optional:
//   mode=dark|light (otherwise Windows' own)  off=Lintel (turned off)  missing=Oriel (not installed)
//   welcome=1 (the first time, before Start)  update=1 (a newer Mullion is out; 2: downloading it)
//   look=nord (the same look for every app, in that palette)  old=Bay (an older version than Mullion's)
//   blocked=Bay (Windows wouldn't start it)  new=Apron (an update brought it: off, and new)
(() => {
  const q = new URLSearchParams(location.search);
  if (q.get("mode")) {
    const dark = q.get("mode") === "dark";
    const real = window.matchMedia.bind(window);
    window.matchMedia = query => query.includes("prefers-color-scheme")
      ? { matches: query.includes("dark") === dark, addEventListener() {} }
      : real(query);
  }
  const list = n => (q.get(n) || "").split(",").filter(Boolean);
  const off = new Set(list("off")), missing = new Set(list("missing")), old = new Set(list("old")), blocked = new Set(list("blocked")), fresh = new Set(list("new"));
  fresh.forEach(n => off.add(n));
  let autostart = true, welcomed = q.get("welcome") !== "1", checkUpdates = true;
  let look = { on: !!q.get("look"), theme: "auto", palette: q.get("look") || "oriel", glass: false };
  const updates = q.get("update")
    ? { checking: false, installing: q.get("update") === "2", downloaded: q.get("update") === "2" ? 0.42 : null, checked: Date.now() / 1000 - 600, can_install: true,
        newer: { version: "1.2.0", page: "#", notes: "**Sash**: windows snap to halves, thirds and quarters.\n\nMore below." } }
    : { checking: false, installing: false, checked: Date.now() / 1000 - 600, can_install: true, newer: null };
  // getting=Apron: Get it partway through downloading; portable=1: not from the installer.
  if (q.get("getting")) updates.getting = { app: q.get("getting"), downloaded: 0.42, error: null };
  if (q.get("portable")) updates.can_install = false;
  const APPS = [
    ["Oriel", "A command centre for your second screen", true],
    ["Lintel", "A menu bar along the top of the screen", false],
    ["Fanlight", "Search and launch on Alt+Space", true],
    ["Bay", "Every open window at once, on Win+Ctrl+Up", true],
    ["Sash", "Windows snapped into place, on Ctrl+Alt+arrows", true],
    ["Mitre", "Hot corners: push the pointer into a corner", true],
    ["Apron", "A dock along the bottom of the screen", true],
    ["Shutter", "Windows’ nags, closed and kept closed", true],
  ];
  const apps = icons => APPS.map(([name, about, shows]) => {
    const installed = !missing.has(name), on = !off.has(name);
    const a = { name, about, shows, installed, on, running: installed && on && !blocked.has(name), blocked: installed && on && blocked.has(name), new: fresh.has(name), version: installed ? (old.has(name) ? "0.3.0" : "0.4.1") : null };
    if (icons && installed) a.icon = `/icons/${name.toLowerCase()}.png`;
    return a;
  });
  const commands = {
    hello: () => ({ apps: apps(true), icon: "/icons/mullion.png", autostart, welcomed, check_updates: checkUpdates, updates, look, version: "1.2.0", settings_path: String.raw`C:\Users\you\AppData\Roaming\Mullion\settings.json` }),
    apps: () => apps(false),
    set_app: ({ name, on }) => { (on ? off.delete(name) : off.add(name)); if (on) fresh.delete(name); return apps(false); },
    welcome: ({ off: picked }) => { off.clear(); picked.forEach(n => off.add(n)); welcomed = true; },
    set_autostart: ({ enabled }) => (autostart = enabled),
    set_check_updates: ({ on }) => (checkUpdates = on),
    set_look: ({ look: l }) => (look = l),
    open_page: () => null,
  };
  window.__TAURI__ = {
    core: { invoke: async (cmd, args = {}) => (commands[cmd] ?? (() => null))(args) },
    event: { listen: async () => () => {} },
  };
})();
