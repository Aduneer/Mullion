"use strict";
// Shutter's window: a house whose windows are Windows' nags. Click one to close or open it.
{
const T = window.__TAURI__;
const invoke = (cmd, args) => T.core.invoke(cmd, args);
const $ = id => document.getElementById(id);
const scene = $("scene");

// An app's window, not a web page: no browser menu, and none of its keys.
document.addEventListener("contextmenu", e => e.preventDefault());
document.addEventListener("keydown", e => {
  const k = e.key.toLowerCase();
  if (k === "escape") { panel("diary", false); panel("paint", false); }
  if (["f5", "f7", "f12", "browserback", "browserforward"].includes(k) || (e.ctrlKey && ["r", "f", "g", "p", "u", "j", "+", "-", "=", "0"].includes(k))) e.preventDefault();
}, true);
document.addEventListener("wheel", e => { if (e.ctrlKey) e.preventDefault(); }, { passive: false });

// What each nag is called, what it says and its buttons. The words are Shutter's own version of
// what Windows says there.
const NAGS = {
  "finish-setup": ["Finish setting up", "Let’s finish setting up your PC!", ["Continue", "Remind me in 3 days"]],
  "tips": ["Tips and suggestions", "Did you know? You have a PC. Tap to learn more", ["Got it", "Got it"]],
  "start-recommendations": ["Apps in Start", "You might like this app you’ve never heard of", ["Get it"]],
  "start-account": ["Account reminders", "Your account needs a tiny bit of attention", ["Fix now", "Later"]],
  "settings-suggestions": ["Offers in Settings", "Looking for a setting? How about a subscription?", ["Try free"]],
  "settings-notifications": ["Account notices", "One more thing about your account…", ["See more"]],
  "explorer-offers": ["Cloud offers", "Your files would love it in the cloud", ["Upgrade", "Not now"]],
  "phone": ["Link your phone", "Does your phone know about your PC?", ["Introduce them"]],
  "welcome": ["Welcome page", "Welcome back! Here’s what’s new since Tuesday", ["Next", "Next"]],
  "backup": ["Back up your PC", "Your PC isn’t backed up. Still. Again.", ["Back up", "Later"]],
  "lock-tips": ["Lock screen facts", "Fun fact: this is a mountain", ["Like what you see?"]],
  "silent-apps": ["Self-installing apps", "Surprise! We picked some apps for you", ["Oh"]],
};
// The suite's palettes. The Default one's shutters are grey-blue (shutter.css).
const PALETTES = [
  ["oriel", "Default", "#56758c"], ["catppuccin", "Catppuccin", "#cba6f7"], ["nord", "Nord", "#88c0d0"],
  ["gruvbox", "Gruvbox", "#8ec07c"], ["rose-pine", "Rosé Pine", "#c4a7e7"], ["solarized", "Solarized", "#2aa198"],
];
const LIGHT = [["auto", "Auto"], ["dark", "Dark"], ["light", "Light"]];
const name = id => NAGS[id]?.[0] ?? id;
const esc = s => String(s ?? "").replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
const month = t => new Date(t * 1000).toLocaleDateString("en", { month: "long" });
const times = n => n === 1 ? "once" : n === 2 ? "twice" : `${n} times`;

const fit = () => { scene.style.zoom = Math.min(innerWidth / 920, innerHeight / 720); };
addEventListener("resize", fit);

let state = null, busy = false;

const dark = matchMedia("(prefers-color-scheme: dark)");
function applyLook() {
  const { theme, palette } = state?.look ?? { theme: "auto", palette: "oriel" };
  const root = document.documentElement;
  root.dataset.palette = palette;
  root.dataset.mode = theme === "auto" ? (dark.matches ? "dark" : "light") : theme;
}
dark.addEventListener("change", applyLook);

// In a word or two, how it is; and in full, for whoever points at it.
function how(r) {
  if (r.left === "you") return ["You opened it", "You turned it back on in Settings, so Shutter leaves it alone."];
  if (r.left === "fight") return ["Windows insists", "Windows turned it back on more than three times in an hour, so Shutter stopped arguing."];
  if (r.open) return ["Open", ""];
  if (r.shut && r.count) return [`Closed ${r.count + 1}×`, `Windows has reopened it ${times(r.count)} since ${month(r.since)}.`];
  return r.shut ? ["Closed", ""] : ["Already off", "It was off before Shutter. Remind me never keeps it that way."];
}

function build() {
  const win = (r, i) => {
    const [title, says, buttons] = NAGS[r.id];
    return `<button class="nag" role="switch" data-id="${r.id}" style="--i:${(i * 5) % 12}" aria-label="${esc(title)}: keep closed">
      <div class="pane"><div class="room"></div><div class="card"><b>${esc(says)}</b><span>${buttons.map((b, j) => `<i class="${j ? "" : "yes"}">${esc(b)}</i>`).join("")}</span></div>
        <div class="slats">${Array.from({ length: 8 }, (_, n) => `<u style="--n:${n}"></u>`).join("")}</div></div>
      <span class="sill"></span><div class="name"><b>${esc(title)}</b><small><em></em></small></div></button>`;
  };
  $("sure").innerHTML = state.nags.map((r, i) => r.sure ? win(r, i) : "").join("");
  $("hope").innerHTML = state.nags.map((r, i) => r.sure ? "" : win(r, i)).join("");
  $("version").textContent = `Shutter ${state.version}, one of Mullion’s apps`;
  // The same sky every time.
  let x = 7; const rnd = () => (x = (x * 16807) % 2147483647) / 2147483647;
  $("stars").innerHTML = Array.from({ length: 70 }, () => { const s = 0.8 + rnd() * 1.5; return `<i style="left:${(rnd() * 100).toFixed(1)}%;top:${(rnd() * 72).toFixed(1)}%;width:${s.toFixed(1)}px;height:${s.toFixed(1)}px;--d:${(1.5 + rnd() * 4).toFixed(1)}s"></i>`; }).join("");
}

const SAY = {
  again: e => `Windows turned “${name(e.id)}” back on. Shutter closed it again.${e.count > 1 ? ` ${times(e.count).replace(/^./, c => c.toUpperCase())} so far.` : ""}`,
  away: e => `“${name(e.id)}” was back on when Shutter started. Closed again.`,
  you: e => `You turned “${name(e.id)}” back on in Settings. Shutter leaves it open.`,
  fight: e => `Windows really wants “${name(e.id)}”. Shutter stopped arguing.`,
};

function draw(problem) {
  applyLook();
  for (const r of state.nags) {
    const el = document.querySelector(`[data-id="${r.id}"]`), [word, full] = how(r);
    el.classList.toggle("open", r.open);
    el.classList.toggle("shut", !r.open);
    el.classList.toggle("left", !!r.left && r.open);
    el.setAttribute("aria-checked", !r.open);
    el.title = full;
    el.querySelector("em").textContent = word;
    el.querySelector("small").dataset.do = r.open ? "Close" : "Open";
  }
  const open = state.nags.filter(r => r.open).length, kept = state.nags.every(r => r.shut);
  scene.classList.toggle("quiet", !open);
  scene.classList.toggle("kept", kept);
  $("lede").textContent = problem ? `That didn’t work: ${problem}` : !open ? "All quiet. Windows has nothing to add."
    : open === 1 ? "Windows has one more thing to say." : open < 4 ? `Windows still has ${open} things to say.` : "Windows would like a word. Several, in fact.";
  $("back").hidden = !state.nags.some(r => r.touched);
  // Mullion, when it runs Shutter, starts it; and its look for every app stands in for Shutter's.
  $("auto").hidden = state.mullion;
  $("auto").setAttribute("aria-checked", state.autostart);
  $("open-paint").hidden = state.shared_look;
  if (state.shared_look) panel("paint", false);
  document.querySelectorAll("#paint button").forEach(b => b.setAttribute("aria-pressed", state.look[b.dataset.key] === b.dataset.value));
  const day = t => new Date(t * 1000).toLocaleString("en-GB", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }).replace(",", "");
  const log = state.log.filter(e => SAY[e.kind]).reverse();
  $("latest").textContent = log.length ? SAY[log[0].kind](log[0]) : "Nothing yet. If Windows opens one again, it’s written down here.";
  $("pages").innerHTML = log.map(e => `<p><time>${day(e.t)}</time>${esc(SAY[e.kind](e))}</p>`).join("") || "<p>Dear diary, nothing happened today. It was lovely.</p>";
}

async function act(cmd, args) {
  let problem;
  try { await invoke(cmd, args); } catch (e) { problem = e; }
  state = await invoke("hello");
  draw(problem);
  return !problem;
}

$("house").addEventListener("click", e => {
  const id = e.target.closest(".nag")?.dataset.id;
  if (id && !busy) act(state.nags.find(r => r.id === id).open ? "close" : "open", { id });
});

// Along the house, one after another. It keeps the ones that were off already, too.
$("never").addEventListener("click", async () => {
  if (busy) return;
  busy = true;
  for (const r of state.nags.filter(r => !r.shut)) {
    if (!await act("close", { id: r.id })) break;
    if (r.open) await new Promise(f => setTimeout(f, 140));
  }
  busy = false;
});
$("back").addEventListener("click", () => { if (!busy) act("restore"); });
$("auto").addEventListener("click", () => act("set_autostart", { enabled: !state.autostart }));

// The diary and the paint each open from their button, and close at a click anywhere else.
function panel(id, up) {
  $(id).classList.toggle("up", up);
  $(id).inert = !up;
  $(`open-${id}`).setAttribute("aria-expanded", up);
}
document.addEventListener("click", e => {
  for (const id of ["diary", "paint"]) {
    if (e.target.closest(`#open-${id}`)) panel(id, !$(id).classList.contains("up"));
    else if (!e.target.closest(`#${id}`)) panel(id, false);
  }
});

$("pots").innerHTML = PALETTES.map(([id, title, c]) => `<button data-key="palette" data-value="${id}" title="${title}" aria-label="${title}" style="--pot:${c}"></button>`).join("");
$("light").innerHTML = LIGHT.map(([id, title]) => `<button data-key="theme" data-value="${id}">${title}</button>`).join("");
$("paint").addEventListener("click", e => {
  const b = e.target.closest("button");
  if (b) act("set_look", { look: { ...state.look, [b.dataset.key]: b.dataset.value } });
});

$("min").addEventListener("click", () => T.window.getCurrentWindow().minimize());
$("x").addEventListener("click", () => T.window.getCurrentWindow().close());

T.event.listen("changed", async () => { if (!busy) { state = await invoke("hello"); draw(); } });
(async () => {
  fit(); state = await invoke("hello"); build(); draw();
  invoke("ready");
  requestAnimationFrame(() => requestAnimationFrame(() => scene.classList.remove("still")));
})();
}
