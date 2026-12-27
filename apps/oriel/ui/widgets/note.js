"use strict";
// A sticky note: one note, saved as you type to note.json beside the settings (note.rs). It's kept
// here rather than in the tile, as tiles are built again whenever the dashboard is shown or its
// layout changes. It's only ever put in a text box, never in HTML.
{
const { register, el, refs, setText } = Oriel;
const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);

const PAUSE_MS = 500;    // save once the typing pauses this long
const AT_MOST_MS = 3000; // or this long after the first unsaved letter
const RETRY_MS = 5000;
const SAVED_MS = 3000;   // how long the tile says "Saved"

// A copy in the page's storage of what the file doesn't have yet, so nothing is lost if saving
// fails, or Oriel stops, before it does.
const DRAFT_KEY = "oriel.note.draft";
const draft = {
  get() { try { return localStorage.getItem(DRAFT_KEY); } catch { return null; } },
  set(s) { try { localStorage.setItem(DRAFT_KEY, s); } catch {} },
  clear() { try { localStorage.removeItem(DRAFT_KEY); } catch {} },
};

let text = "";       // the note
let saved = "";      // what the file has
let state = "new";   // "new" | "loading" | "ready" | "unread": the file is there but can't be read
let failed = false;  // the last save didn't work
let saving = false;
let since = 0;       // when the first unsaved letter was typed, or 0
let savedAt = 0;
let timer = 0;
let tiles = [];

async function load() {
  if (state === "loading" || state === "ready") return;
  state = "loading";
  try {
    const file = String((await invoke("load_note")) ?? "").replace(/\r\n?/g, "\n"); // as a text box has them
    const kept = draft.get();
    saved = file;
    text = kept ?? file;
    state = "ready";
    if (text !== saved) later(0);
    else draft.clear();
  } catch (e) {
    // Not an empty note: typing into one would save over whatever is in the file.
    console.warn("couldn't read the note", e);
    state = "unread";
    setTimeout(load, RETRY_MS);
  }
  show();
}

function later(ms) {
  clearTimeout(timer);
  timer = setTimeout(save, ms);
}
async function save() {
  clearTimeout(timer);
  if (state !== "ready" || saving || text === saved) return;
  saving = true;
  const sent = text;
  try {
    await invoke("save_note", { text: sent });
    saved = sent;
    savedAt = Date.now();
    failed = false;
    since = 0;
    if (text === saved) draft.clear();
  } catch (e) {
    console.warn("couldn't save the note", e);
    failed = true;
  }
  saving = false;
  if (text !== saved) later(failed ? RETRY_MS : PAUSE_MS); // typed meanwhile, or try again
  show();
}
function typed(s) {
  text = s;
  draft.set(s);
  since ||= Date.now();
  if (!failed) later(Math.max(0, Math.min(PAUSE_MS, since + AT_MOST_MS - Date.now())));
  show();
}
document.addEventListener("visibilitychange", () => { if (document.hidden) save(); });

// ---- drawing -----------------------------------------------------------------------
function show() {
  tiles = tiles.filter(t => t.root.isConnected); // the page was built again
  for (const t of tiles) draw(t);
}
function draw(t) {
  const { box } = t;
  if (box.value !== text) { // typed on another page's note, or just loaded
    box.value = text;
    fit(t);
  }
  box.readOnly = state !== "ready";
  box.placeholder = state === "unread" ? "Your note is still in its file, but Windows won't let Oriel read it." : state === "ready" ? "Type a note. It saves itself." : "";
  const bad = state === "unread" ? "Can't open the note" : failed ? "Not saved, trying again" : "";
  t.bad.hidden = !bad;
  setText(t.bad, bad);
  setText(t.sub, bad || state !== "ready" ? "" : text !== saved ? "Saving…" : Date.now() - savedAt < SAVED_MS ? "Saved" : "");
}

/** The biggest writing the whole note fits in, so a short one can be read from across the desk. */
const SIZES = [3.5, 2.8, 2.3, 1.9, 1.55, 1.3, 1.1];
function fit({ box }) {
  const w = box.clientWidth, h = box.clientHeight;
  if (!w || !h) return; // on a page that isn't showing
  for (const rem of SIZES) {
    if (rem * Oriel.fontPx * 8 > w && rem !== SIZES.at(-1)) continue; // so narrow that words would break
    box.style.fontSize = `${rem}rem`;
    if (box.scrollHeight <= h) break;
  }
}

register("note", {
  name: "Sticky note",
  description: "A note to type into. It saves as you go, on this PC only",
  color: "warn",
  create() {
    const t = refs(el(`
      <article class="tile sticky">
        <header><h2>Note</h2><span class="sub" data-k="sub"></span><span class="chip warn" data-k="bad" hidden></span></header>
        <textarea data-k="box" aria-label="Note" maxlength="100000" spellcheck="false" autocomplete="off"></textarea>
      </article>`));
    const { box } = t;
    box.addEventListener("input", () => {
      fit(t);
      typed(box.value);
    });
    box.addEventListener("blur", save);
    box.addEventListener("keydown", e => {
      if (e.key !== "Escape") return;
      e.stopPropagation(); // or Escape also closes the settings
      box.blur();
    });
    new ResizeObserver(() => fit(t)).observe(box);
    tiles.push(t);
    draw(t);
    load();
    return { root: t.root, update: () => draw(t) };
  },
});
}
