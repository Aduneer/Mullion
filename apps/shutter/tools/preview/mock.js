// Loaded into Shutter's window by serve.py, before its script: stands in for Tauri, with made-up
// nags, so the page can be worked on (and photographed) without touching Windows' settings.
//
// URL options, all optional:
//   mode=dark|light (otherwise Windows' own)  palette=nord  mullion=1 (started by Mullion)
//   look=1 (Mullion's look for every app)  state=mixed (some closed, with a diary)  state=quiet (all closed)
//   panel=diary|paint (open)
"use strict";
{
  const q = new URLSearchParams(location.search), at = q.get("state") ?? "start", t = Math.floor(Date.now() / 1000);
  const ids = ["finish-setup", "tips", "start-recommendations", "start-account", "settings-suggestions", "settings-notifications",
    "explorer-offers", "phone", "welcome", "backup", "lock-tips", "silent-apps"];
  // Off before Shutter, as they might be on anyone's PC.
  const off = ["start-account", "settings-notifications", "phone"];
  const fresh = () => ids.map((id, i) => ({ id, sure: i < 8, open: !off.includes(id), shut: false, touched: false, left: null, count: 0, since: null }));
  let nags = fresh(), log = [], autostart = false;
  let look = { theme: q.get("mode") || "auto", palette: q.get("palette") || "oriel" };
  const by = id => nags.find(n => n.id === id);
  const close = n => Object.assign(n, { open: false, shut: true, touched: true, left: null });
  if (at !== "start") {
    nags.forEach(close);
    Object.assign(by("tips"), { count: 3, since: t - 186000 });
    log = [{ t: t - 186000, id: "tips", kind: "again", count: 1 }, { t: t - 90000, id: "welcome", kind: "away", count: 1 }, { t: t - 40000, id: "tips", kind: "again", count: 3 }];
  }
  if (at === "mixed") {
    for (const id of ["explorer-offers", "lock-tips", "start-recommendations"]) Object.assign(by(id), { open: true, shut: false });
    by("explorer-offers").left = "you";
    log.push({ t: t - 600, id: "explorer-offers", kind: "you", count: 0 });
  }
  const commands = {
    hello: () => structuredClone({ nags, log, look, shared_look: q.get("look") === "1", autostart, mullion: q.get("mullion") === "1", version: "1.2.0" }),
    close: ({ id }) => { close(by(id)); },
    open: ({ id }) => { Object.assign(by(id), { open: true, shut: false, touched: true }); },
    restore: () => { nags = fresh(); },
    set_look: ({ look: l }) => { look = l; },
    set_autostart: ({ enabled }) => { autostart = enabled; },
  };
  window.__TAURI__ = {
    core: { invoke: async (cmd, args = {}) => (commands[cmd] ?? (() => null))(args) },
    event: { listen: async () => () => {} },
    window: { getCurrentWindow: () => ({ minimize() {}, close() {} }) },
  };
  if (q.get("panel")) addEventListener("load", () => setTimeout(() => document.getElementById(`open-${q.get("panel")}`).click(), 300));
}
