"use strict";
// A focus timer: 25 minutes of focus, then a 5 minute break, then it waits for you.
// What's kept is when the time is up, not how much has gone by, so it's right after the dashboard
// was hidden, the page slept or Oriel restarted. Every tile shows the same timer.
{
const { register, el, refs, setHTML, setText } = Oriel;

const MIN = 60_000;
const LEN = { focus: 25 * MIN, break: 5 * MIN };
const KEY = "oriel.focus"; // in the page's storage, like the page on screen: it isn't a setting

const ICONS = {
  play: `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5v14l11-7Z"/></svg>`,
  pause: `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 5h3v14H7ZM14 5h3v14h-3Z"/></svg>`,
};
const RESET = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4v5h5"/><path d="M4.6 9A8 8 0 1 1 4 13"/></svg>`;

const today = t => new Date(t).toDateString();
/** 1500000 -> "25:00". Rounded up, so it starts on 25:00 and reaches 0:00 when the time is up. */
function clock(ms) {
  const s = Math.max(0, Math.ceil(ms / 1000));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

// ---- the timer ---------------------------------------------------------------------
// end: when the time is up, while it runs. left: what's left, while it doesn't.
// done: rounds of focus finished on `day`. rested: a break has just run out.
const READY = { phase: "focus", end: null, left: LEN.focus, rested: false };
let st = { ...READY, day: "", done: 0 };
try {
  const was = JSON.parse(localStorage.getItem(KEY));
  if (was && LEN[was.phase]) {
    const num = (v, or) => (Number.isFinite(v) ? v : or);
    st = {
      phase: was.phase, end: num(was.end, null), left: Math.max(0, Math.min(LEN[was.phase], num(was.left, LEN[was.phase]))),
      rested: was.rested === true, day: String(was.day), done: num(was.done, 0),
    };
  }
} catch {}
function set(change) {
  Object.assign(st, change);
  try { localStorage.setItem(KEY, JSON.stringify(st)); } catch {}
}

/** What's left. Never more than a whole round, even if the PC's clock was set back. */
const left = () => (st.end == null ? st.left : Math.max(0, Math.min(LEN[st.phase], st.end - Date.now())));

/** Move on from whatever has run out: the break starts when the focus ended, not when someone looked. */
function catchUp() {
  while (st.end != null && Date.now() >= st.end) {
    if (st.phase === "focus") {
      const day = today(st.end);
      set({ phase: "break", end: st.end + LEN.break, day, done: day === st.day ? st.done + 1 : 1 });
    } else {
      set({ ...READY, rested: true });
    }
  }
}

function toggle() {
  catchUp();
  if (st.end != null) set({ left: left(), end: null });
  else set({ end: Date.now() + st.left, rested: false });
  drawAll();
}
function reset() {
  set(READY);
  drawAll();
}

// ---- drawing -----------------------------------------------------------------------
// A second hand of its own, as samples can be up to 10 seconds apart. It only goes while the timer
// does and the page is on screen; a sample or the page coming back starts it again.
let tiles = [];
let timer = 0;
function drawAll() {
  clearTimeout(timer);
  catchUp();
  tiles = tiles.filter(t => t.root.isConnected); // the page was built again
  for (const t of tiles) draw(t);
  if (st.end != null && tiles.length && !document.hidden) timer = setTimeout(drawAll, (left() % 1000) + 20);
}
document.addEventListener("visibilitychange", () => { if (!document.hidden) drawAll(); });

function draw(t) {
  const ms = left(), len = LEN[st.phase];
  const running = st.end != null;
  const idle = !running && st.phase === "focus" && ms === len;
  const state = running ? "running" : idle ? "idle" : "paused";
  t.root.dataset.phase = st.phase;
  t.root.dataset.state = state;

  setText(t.time, clock(ms));
  setText(t.what, idle ? (st.rested ? "Break's over" : "Ready") : st.phase === "focus" ? "Focus" : "Break");
  setText(t.until, running
    ? `until ${new Date(st.end).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}`
    : idle ? "then a 5 min break" : "Paused");
  setText(t.done, st.done && st.day === today(Date.now()) ? `${st.done} done today` : "");

  // One segment a minute. The coloured ring shows through a mask that covers what's left.
  const n = len / MIN, gap = n * 0.0085;
  const ring = `${n}|${ms}`;
  if (t.ring !== ring) {
    t.ring = ring;
    for (const c of [t.track, t.arc]) {
      c.setAttribute("pathLength", n);
      c.setAttribute("stroke-dasharray", `${1 - gap} ${gap}`);
      c.setAttribute("stroke-dashoffset", -gap / 2);
    }
    t.rest.setAttribute("stroke-dasharray", `${ms / len} 2`);
    t.rest.setAttribute("stroke-dashoffset", ms / len - 1);
  }

  const verb = running ? "Pause" : idle ? "Start" : "Resume";
  setHTML(t.go, `${running ? ICONS.pause : ICONS.play}<span>${verb}</span>`);
  const back = st.phase === "break" ? "Skip the break" : "Reset";
  t.reset.title = back;
  t.reset.setAttribute("aria-label", back);
  t.reset.hidden = idle;
}

let made = 0;
register("focus", {
  name: "Focus timer",
  description: "25 minutes of focus, then a 5 minute break, on a ring you can read from across the desk",
  color: "gpu",
  create() {
    const id = `focus-rest-${++made}`;
    const t = refs(el(`
      <article class="tile focus">
        <header><h2>Focus</h2><span class="sub" data-k="done"></span></header>
        <div class="fbox"><div class="fin">
          <div class="fring" data-k="face">
            <svg viewBox="0 0 100 100" aria-hidden="true">
              <mask id="${id}" maskUnits="userSpaceOnUse" x="0" y="0" width="100" height="100"><circle data-k="rest" cx="50" cy="50" r="46" pathLength="1" stroke="#fff"/></mask>
              <circle class="track" data-k="track" cx="50" cy="50" r="46"/>
              <g mask="url(#${id})"><circle class="arc" data-k="arc" cx="50" cy="50" r="46"/></g>
            </svg>
            <div class="ftext" role="timer">
              <span class="fwhat" data-k="what"></span>
              <span class="ftime" data-k="time"></span>
              <span class="funtil" data-k="until"></span>
            </div>
          </div>
          <div class="fctl">
            <button type="button" class="fgo" data-k="go"></button>
            <button type="button" class="freset" data-k="reset">${RESET}</button>
          </div>
        </div></div>
      </article>`));
    t.go.addEventListener("click", toggle);
    t.face.addEventListener("click", toggle); // the whole ring is an easy target on a touch screen
    t.reset.addEventListener("click", () => {
      reset();
      t.go.focus({ preventScroll: true }); // the button just clicked is gone
    });
    tiles.push(t);
    catchUp();
    draw(t);
    return { root: t.root, update: drawAll };
  },
});
}
