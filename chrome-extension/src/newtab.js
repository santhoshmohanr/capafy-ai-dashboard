const $ = (id) => document.getElementById(id);
const store = {
  get(k, d) { try { const v = localStorage.getItem(k); return v === null ? d : JSON.parse(v); } catch { return d; } },
  set(k, v) { try { localStorage.setItem(k, JSON.stringify(v)); } catch {} },
};
function h(tag, props = {}, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === "class") el.className = v;
    else if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (v !== undefined && v !== null && v !== false) el.setAttribute(k, v === true ? "" : v);
  }
  for (const c of kids.flat()) if (c != null) el.append(c);
  return el;
}
function toast(text, kind = "") {
  const t = h("div", { class: "toast " + kind }, text);
  $("toasts").append(t);
  setTimeout(() => t.remove(), 3200);
}
const tryJson = (s) => { if (typeof s !== "string") return s; try { return JSON.parse(s); } catch { return s; } };
const fmtMs = (ms) => (ms < 1000 ? `${ms} ms` : `${(ms / 1000).toFixed(1)} s`);
function stepText(s) {
  const r = tryJson(s.result), o = r && typeof r === "object" ? r : null;
  if (s.kind === "plan") return `Plan: ${s.tool || "tool"}${o?.action ? " · " + o.action : ""}`;
  if (s.kind === "verify") return `Verify: ${o?.message || "checked"}`;
  const out = o?.output ?? o;
  const m = out && typeof out === "object" ? (out.message || "") : String(out ?? "");
  return `${s.tool}: ${m || "done"}`;
}
const uid = () => (crypto.randomUUID ? crypto.randomUUID() : String(Date.now() + Math.random()));

let S = DEMO ? {
  tasks: [
    { id: "a", title: "Review open pull requests", day: "2026-12-21", done: true },
    { id: "d", title: "Reply to design feedback", day: "2026-12-20", done: false },
    { id: "b", title: "Learn AI agent patterns", day: "2026-12-23", done: false },
    { id: "c", title: "Write release notes", day: "2026-12-25", done: false },
  ],
  topics: [
    { id: "t1", topic: "Agentic AI", links: ["https://www.anthropic.com/engineering/building-effective-agents"], details: ["Learn AI agent orchestration", "Tool calling and planning loops"] },
    { id: "t2", topic: "JEPA Architecture", links: ["https://ai.meta.com/blog/yann-lecun-ai-model-i-jepa/", "https://arxiv.org/abs/2301.08243"], details: ["Joint-embedding predictive architecture", "Predicts in embedding space instead of pixels"] },
    { id: "t3", topic: "Rust Rig framework", links: ["https://docs.rs/rig-core"], details: ["Build agents and tools in Rust", "Native tool-call execution"] },
    { id: "t4", topic: "Rust async", links: ["https://tokio.rs/tokio/tutorial"], details: ["Tokio is the async runtime most Rust services use."] },
    { id: "t5", topic: "Prompt engineering", links: ["https://docs.claude.com/en/docs/build-with-claude/prompt-engineering/overview"], details: ["Clear instructions, examples and structure"] },
    { id: "t6", topic: "Chrome extensions (MV3)", links: ["https://developer.chrome.com/docs/extensions"], details: ["New tab override, storage, host permissions"] },
  ],
  notes: [
    { id: "n1", chat_id: "x", text: "- Planning the week around AI agent learning\n- Release notes due Friday", at: "2026-12-21 18:30" },
    { id: "n2", chat_id: "x", text: "Learn Rust tool calling", at: "2026-12-21 16:30" },
    { id: "n3", chat_id: "y", text: "- Rig agents call tools in a loop\n- Log every tool call for debugging", at: "2026-12-22 10:15" },
    { id: "n4", chat_id: "z", text: "- JEPA predicts in embedding space, not pixels\n- Compare with generative models", at: "2026-12-22 19:22" },
    { id: "n5", chat_id: "w", text: "- Save links as top stories, then ask the agent to explain them", at: "2026-12-23 09:05" },
    { id: "n6", chat_id: "v", text: "- Finish the EAG assignment before Friday\n- Demo the dashboard", at: "2026-12-23 11:40" },
  ],
  sources: ["techcrunch.com", "arstechnica.com"],
  stories: [
    { id: "s1", title: "Tiktokenizer", url: "https://tiktokenizer.vercel.app/" },
    { id: "s2", title: "Building effective agents", url: "https://www.anthropic.com/engineering/building-effective-agents" },
  ],
} : { tasks: [], topics: [], notes: [], sources: [], stories: [] };

let chatId = uid(), online = DEMO ? null : false, busy = false;

/* ---------- data ---------- */
let loaded = DEMO;
function skeleton(id) {
  $(id).replaceChildren(...["90%", "70%", "80%"].map((w) => { const s = h("div", { class: "skel" }); s.style.setProperty("width", w); return s; }));
}
async function loadState() {
  if (DEMO) return renderAll();
  try { S = await api.state(); online = true; } catch { online = false; }
  loaded = true;
  renderAll();
}

/* ---------- header ---------- */
let userName = CONFIG.NAME;
function tick() {
  const n = new Date(), hr = n.getHours();
  $("date").textContent = n.toLocaleDateString([], { weekday: "long", month: "long", day: "numeric", year: "numeric" }) + " · " + n.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  $("greeting").textContent = `Good ${hr < 12 ? "morning" : hr < 18 ? "afternoon" : "evening"}${userName ? ", " + userName : ""}`;
}
tick(); setInterval(tick, 15000);

function setStatus() {
  const el = $("status");
  el.className = "pill " + (online ? "ok" : online === false ? "bad" : "");
  el.textContent = DEMO ? "Demo mode, sample data" : online ? "Agent connected" : "Agent offline, start the Rust agent";
}

/* ---------- widgets ---------- */
const todayKey = () => new Date().toLocaleDateString("en-CA");
const fmtDay = (d) => {
  const f = /^\d{4}-\d{2}-\d{2}$/.test(d || "")
    ? new Date(d + "T00:00:00").toLocaleDateString([], { weekday: "short", day: "numeric", month: "short" }) : (d || "Anytime this week");
  return d === todayKey() ? `Today · ${f}` : f;
};
function dayHead(k, list) {
  const late = k && k < todayKey() && list.some((t) => !t.done);
  return h("div", { class: "day" + (k === todayKey() ? " today" : "") + (late ? " overdue" : "") }, fmtDay(k) + (late ? " · Overdue" : ""));
}
function ago(v) {
  const t = Date.parse(v || "");
  if (Number.isNaN(t)) return (v || "").slice(0, 16);
  const m = Math.max(0, Math.round((Date.now() - t) / 60000));
  return m < 60 ? `${m}m ago` : m < 1440 ? `${Math.round(m / 60)}h ago` : `${Math.round(m / 1440)}d ago`;
}
const empty = (t) => h("p", { class: "empty" }, t);
const del = (kind, id) => h("button", { class: "x", type: "button", "aria-label": "Delete", onclick: () => widget(kind, id, "delete") }, "×");

async function widget(kind, id, action) {
  if (DEMO) {
    const key = { task: "tasks", note: "notes", learning: "topics", [CONFIG.STORY_KIND]: "stories" }[kind];
    if (action === "delete") S[key] = S[key].filter((x) => x.id !== id);
    else { const t = S.tasks.find((x) => x.id === id); if (t) t.done = !t.done; }
    return renderAll();
  }
  try { S = await api.widget(kind, id, action); renderAll(); } catch (e) { addMsg("error", e.message); }
}

const storyList = () => S.stories ?? S.news?.items ?? [];
const hostOf = (u) => { try { return new URL(u).hostname.replace(/^www\./, ""); } catch { return ""; } };
function renderNews() {
  const errors = S.news?.errors || [];
  const out = storyList().map((n) => {
    const src = n.source || hostOf(n.url);
    return h("div", { class: "item news" }, h("span", { class: "avatar", "aria-hidden": "true" }, (src || n.title || "?")[0].toUpperCase()),
      h("div", {}, h("a", { href: n.url || "#" }, n.title || n.url),
        h("span", { class: "meta" }, [src, ago(n.published)].filter(Boolean).join(" · ")),
        explainBtn(storyPrompt(n))),
      n.id ? del(CONFIG.STORY_KIND, n.id) : null);
  });
  if (errors.length) out.push(h("p", { class: "err" }, errors[0]));
  $("news").replaceChildren(...(out.length ? out : [empty("No top stories yet. Ask the agent to add a link.")]));
}

function renderTasks() {
  const groups = new Map();
  for (const t of S.tasks) { const k = t.day || ""; groups.set(k, [...(groups.get(k) || []), t]); }
  const keys = [...groups.keys()].sort((a, b) => (a === "") - (b === "") || a.localeCompare(b));
  $("tasks").replaceChildren(...(keys.length ? keys.map((k) => h("div", {}, dayHead(k, groups.get(k)),
    groups.get(k).map((t) => h("div", { class: "row" + (t.done ? " done" : "") },
      h("input", { type: "checkbox", checked: t.done, "aria-label": t.title, onchange: () => widget("task", t.id, "toggle") }),
      h("span", {}, t.title), del("task", t.id))))) : [empty("No tasks yet. Ask the agent to plan your week.")]));
  if (S.tasks.length) {
    const done = S.tasks.filter((t) => t.done).length;
    const bar = h("div", { class: "progress", title: `${done} of ${S.tasks.length} done` }, h("span"));
    bar.style.setProperty("--p", Math.round((done / S.tasks.length) * 100) + "%");
    $("tasks").prepend(bar);
  }
}

function renderLearning() {
  $("learning").replaceChildren(...(S.topics.length ? S.topics.map((t) => h("div", { class: "item" },
    h("div", { class: "topic-head" }, h("span", {}, t.topic), del("learning", t.id)),
    t.links.length ? h("ul", { class: "links" }, t.links.map((u) => h("li", {}, h("a", { href: u }, u.replace(/^https?:\/\/(www\.)?/, ""))))) : null,
    t.details.length ? h("ul", { class: "details" }, t.details.map((d) => h("li", {}, d))) : null,
    explainBtn(topicPrompt(t))))
    : [empty("Tell the agent a topic or paste a link to learn from.")]));
}

function renderNotes() {
  $("notes").replaceChildren(...(S.notes.length ? S.notes.map((n) => h("div", { class: "item" },
    h("div", { class: "topic-head" }, h("span", { class: "meta" }, n.at || "Note"), del("note", n.id)),
    h("div", { class: "note" }, n.text),
    explainBtn(notePrompt(n)))) : [empty("Short notes from your chats appear here.")]));
}

function renderSend() { $("send").disabled = busy; }

function renderCounts() {
  const n = (id, v, one, many) => { $(id).textContent = `${v} ${v === 1 ? one : many}`; };
  n("c-news", storyList().length, "story", "stories");
  n("c-tasks", S.tasks.filter((t) => !t.done).length, "open task", "open tasks");
  n("c-learning", S.topics.length, "topic", "topics");
  n("c-notes", S.notes.length, "note", "notes");
}
function renderAll() {
  if (!loaded) { setStatus(); ["news", "tasks", "learning", "notes"].forEach(skeleton); return; }
  setStatus(); renderCounts(); renderNews(); renderTasks(); renderLearning(); renderNotes(); renderSend(); }

/* ---------- chat ---------- */
function addMsg(role, text, steps = [], iterations = 0) {
  showTranscript(true);
  $("transcript").append(h("div", { class: "msg " + role }, text,
    steps.length ? h("ul", { class: "steps" }, [...steps.map((s) => h("li", { class: s.kind === "tool" ? (s.ok ? "ok" : "fail") : "info" }, stepText(s))),
      iterations ? h("li", { class: "info" }, `${iterations} iterations`) : null]) : null));
  $("transcript").scrollTop = $("transcript").scrollHeight;
}
let typingEl = null;
function setBusy(b) {
  busy = b; $("send").textContent = b ? "Working…" : "Send"; renderSend();
  if (b) { showTranscript(true); typingEl = h("div", { class: "msg assistant typing", "aria-label": "Agent is working" }, h("i"), h("i"), h("i")); $("transcript").append(typingEl); $("transcript").scrollTop = $("transcript").scrollHeight; }
  else if (typingEl) { typingEl.remove(); typingEl = null; }
}

$("composer").addEventListener("submit", async (e) => {
  e.preventDefault();
  const text = $("msg").value.trim();
  if (!text || busy) return;
  $("msg").value = ""; autosize();
  addMsg("user", text);
  setBusy(true);
  try {
    if (DEMO) { addMsg("assistant", "Demo mode: start the Rust agent and set API_BASE in newtab.js, then I can update your widgets."); }
    else {
      const r = await api.chat(chatId, text);
      addMsg("assistant", r.reply, r.steps, r.iterations);
      const logs = r.agent_logs ?? r.conversation_history;
      if (Array.isArray(logs)) {
        devLogs = [...devLogs, { request: text }, ...logs];
        devMeta = { iterations: r.iterations, completed: r.completed, total_duration_ms: r.total_duration_ms, termination_reason: r.termination_reason };
        renderDev(); $("dev").scrollTop = $("dev").scrollHeight;
      }
      S = r.state; online = true; renderAll();
    }
  } catch (err) { addMsg("error", err.message); }
  setBusy(false);
  $("msg").focus();
});
$("new-chat").addEventListener("click", () => { chatId = uid(); $("transcript").replaceChildren(); showTranscript(false); if (!DEMO) { devLogs = []; devMeta = null; renderDev(); } $("msg").focus(); });

/* ---------- Chrome storage helper (falls back to localStorage) ---------- */
const kv = {
  async get(k, d) { try { if (globalThis.chrome?.storage?.local) { const o = await chrome.storage.local.get(k); return o[k] ?? d; } } catch {} return store.get(k, d); },
  async set(k, v) { try { if (globalThis.chrome?.storage?.local) return await chrome.storage.local.set({ [k]: v }); } catch {} store.set(k, v); },
};

/* ---------- Explain = load a ready-made request into the chat box ---------- */
function autosize() { const m = $("msg"); m.style.height = "auto"; m.style.height = Math.min(m.scrollHeight, 120) + "px"; }
function setMsg(text) { const m = $("msg"); m.value = text; autosize(); m.focus(); m.setSelectionRange(text.length, text.length); }
const explainBtn = (text) => h("div", { class: "news-actions" },
  h("button", { class: "explain-btn", type: "button", title: "Load an explain request into the chat box", onclick: () => setMsg(text) }, "Explain"));
const storyPrompt = (n) => `Explain this top story clearly. Title: "${n.title}". Link: ${n.url}. Open the link, read the content and explain it in simple terms.`;
const topicPrompt = (t) => `Explain this learning topic clearly: "${t.topic}".` + (t.details.length ? ` Details: ${t.details.join("; ")}.` : "") + (t.links.length ? ` Links: ${t.links.join(", ")}. Use the links to read the content.` : "");
const notePrompt = (n) => `Explain this note clearly: "${n.text.replace(/\s+/g, " ").trim()}"`;
$("msg").addEventListener("input", autosize);
$("msg").addEventListener("keydown", (e) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); $("composer").requestSubmit(); } });

/* ---------- Developer mode: backend logs ---------- */
const J = (o) => JSON.stringify(o);
const SAMPLE_LOGS = [
  { request: "Add a learning topic JEPA Architecture and research it" },
  {
    iteration: 1, phase: "model_execution", status: "success", summary: "Learning topic created successfully", duration_ms: 3468, completed: false,
    tool_calls_logs: [{ tool: "learning", action: "add", ok: true, result: { data: { topic: "JEPA Architecture", links: [] }, message: "Learning topic created successfully", success: true } }],
    tool_calls_steps: [
      { kind: "plan", tool: "learning", ok: true, result: J({ action: "add", arguments: { topic: "JEPA Architecture" }, event: "tool_prediction", status: "predicted", tool: "learning" }) },
      { kind: "tool", tool: "learning", ok: true, result: J({ action: "add", arguments: { topic: "JEPA Architecture" }, event: "tool_execution", output: { message: "Learning topic created successfully", success: true } }) },
    ],
  },
  { iteration: 2, phase: "verification", status: "success", summary: "Additional verification required", duration_ms: 6117, completed: false, tool_calls_logs: [],
    tool_calls_steps: [{ kind: "verify", ok: true, result: J({ event: "verification_requested", message: "Minimum iterations not reached" }) }] },
  {
    iteration: 3, phase: "model_execution", status: "success", summary: "Learning topics retrieved", duration_ms: 2150, completed: false,
    tool_calls_logs: [{ tool: "learning", action: "list", ok: true, result: { data: [{ topic: "JEPA Architecture" }], message: "Learning topics retrieved", success: true } }],
    tool_calls_steps: [
      { kind: "plan", tool: "learning", ok: true, result: J({ action: "list", arguments: { action: "list" }, event: "tool_prediction", status: "predicted", tool: "learning" }) },
      { kind: "tool", tool: "learning", ok: true, result: J({ action: "list", event: "tool_execution", output: { message: "Learning topics retrieved", success: true } }) },
    ],
  },
  { iteration: 4, phase: "final_response", status: "success", summary: "Generated final response", duration_ms: 3992, completed: true, tool_calls_logs: [], tool_calls_steps: [] },
];
let devLogs = DEMO ? SAMPLE_LOGS : [], devMode = false;
let devMeta = DEMO ? { iterations: 4, completed: true, total_duration_ms: 17236, termination_reason: "completed" } : null;

let devFilter = "all";
function logInfo(e) {
  const obj = e !== null && typeof e === "object";
  const kind = String(obj ? (e.type || e.kind || e.role || e.event || (e.tool ? "tool" : e.model ? "model" : "log")) : "log").toLowerCase();
  const name = obj ? (e.tool || e.name || e.function || "") : "";
  const body = obj ? (e.message ?? e.content ?? e.text ?? e.result ?? e.output ?? "") : e;
  const text = typeof body === "string" ? body : JSON.stringify(body);
  const summary = [name, text].filter(Boolean).join(" · ") || JSON.stringify(e);
  const bad = /error|fail/.test(kind) || (obj && (e.error || e.ok === false));
  const cls = bad ? "error" : /tool|function/.test(kind) ? "tool" : /model|llm|assistant/.test(kind) ? "model" : "";
  return { obj, kind, summary, cls };
}
// One row per request, per agent phase, and per plan / tool / verify step, so the filters make sense.
function stepRow(t) {
  const r = tryJson(t.result), o = r && typeof r === "object" ? r : null;
  const out = o?.output ?? o;
  const msg = out && typeof out === "object" ? (out.message || "") : "";
  const bad = t.ok === false || out?.success === false;
  const detail = JSON.stringify({ ...t, result: r }, null, 2);
  if (t.kind === "plan") return { cls: bad ? "error" : "model", kind: "plan", summary: `${t.tool || "tool"} · ${o?.action || "?"} (planned)`, detail };
  if (t.kind === "verify") return { cls: bad ? "error" : "model", kind: "verify", summary: o?.message || "verification", detail };
  return { cls: bad ? "error" : "tool", kind: "tool", summary: [t.tool, o?.action, msg].filter(Boolean).join(" · "), detail };
}
function callRow(t) {   // tool_calls_logs entry (or the older tool_calls entry)
  const res = tryJson(t.result);
  const msg = res && typeof res === "object" ? (res.message || "") : String(res ?? "");
  const bad = t.ok === false || res?.success === false;
  return { cls: bad ? "error" : "tool", kind: "tool", summary: [t.tool, t.action, msg].filter(Boolean).join(" · "), detail: JSON.stringify({ ...t, result: res }, null, 2) };
}
function flattenLogs(list) {
  const out = [];
  for (const e of list) {
    if (e && typeof e === "object" && e.request !== undefined) {
      out.push({ cls: "", kind: "request", summary: String(e.request), detail: String(e.request) });
    } else if (e && typeof e === "object" && (e.phase || e.tool_calls || e.tool_calls_logs || e.tool_calls_steps)) {
      const failed = e.status && e.status !== "success";
      const { tool_calls, tool_calls_logs, tool_calls_steps, ...rest } = e;
      out.push({
        cls: failed ? "error" : "model", kind: e.phase || "phase",
        summary: [`iteration ${e.iteration ?? "?"}`, e.status, e.summary, e.duration_ms != null ? fmtMs(e.duration_ms) : ""].filter(Boolean).join(" · "),
        detail: JSON.stringify(rest, null, 2),
      });
      const steps = tool_calls_steps || [];
      out.push(...(steps.length ? steps.map(stepRow) : (tool_calls_logs || tool_calls || []).map(callRow)));
    } else {
      const i = logInfo(e);
      out.push({ cls: i.cls, kind: i.kind, summary: i.summary, detail: i.obj ? JSON.stringify(e, null, 2) : String(e) });
    }
  }
  return out;
}
function logEntry(r) {
  return h("details", { class: "log" },
    h("summary", {}, h("span", { class: "lk " + r.cls }, r.kind), h("span", { class: "ls" }, r.summary.slice(0, 140))),
    h("pre", {}, r.detail));
}
function renderDev() {
  const all = flattenLogs(devLogs);
  const rows = all.filter((r) => devFilter === "all" || r.cls === devFilter);
  $("c-dev").textContent = devFilter === "all" ? `${all.length} ${all.length === 1 ? "entry" : "entries"}` : `${rows.length} of ${all.length}`;
  const m = devMeta;
  $("dev-meta").textContent = m ? [m.iterations != null ? `${m.iterations} iterations` : "", m.total_duration_ms != null ? fmtMs(m.total_duration_ms) : "",
    m.termination_reason || (m.completed ? "completed" : "not completed")].filter(Boolean).join(" · ") : "";
  $("dev").replaceChildren(...(rows.length ? rows.map(logEntry)
    : [empty(all.length ? "No entries match this filter." : "Send a chat message to see backend logs, tool calls and model calls here.")]));
}
$("dev-filter").addEventListener("click", (e) => {
  const b = e.target.closest("button[data-f]");
  if (!b) return;
  devFilter = b.dataset.f;
  for (const x of $("dev-filter").children) x.classList.toggle("on", x === b);
  renderDev();
});
function applyDev() {
  $("dev-widget").hidden = !devMode;
  $("grid").classList.toggle("dev-on", devMode);
  $("dev-toggle").setAttribute("aria-checked", String(devMode));
}
$("dev-toggle").addEventListener("click", async () => { devMode = !devMode; applyDev(); await kv.set("devMode", devMode); });
$("dev-clear").addEventListener("click", () => { devLogs = []; devMeta = null; renderDev(); });
$("dev-copy").addEventListener("click", async () => {
  const b = $("dev-copy");
  try { await navigator.clipboard.writeText(JSON.stringify(devLogs, null, 2)); b.textContent = "Copied"; } catch { b.textContent = "Copy failed"; }
  setTimeout(() => { b.textContent = "Copy JSON"; }, 1500);
});
kv.get("devMode", false).then((v) => { devMode = !!v; applyDev(); });
renderDev();

$("news-refresh").addEventListener("click", async () => {
  const b = $("news-refresh");
  if (DEMO) return toast("Demo mode: sample data only");
  b.disabled = true; b.textContent = "Refreshing…";
  await loadState();
  b.disabled = false; b.textContent = "Refresh";
  toast(online ? "Top stories refreshed" : "Could not reach the backend", online ? "ok" : "err");
});

/* A name saved earlier in Chrome storage is still used; otherwise CONFIG.NAME in api.js. */
kv.get("profile", null).then((p) => { if (p && typeof p.name === "string") { userName = p.name; tick(); } });

/* ---------- quick actions + shortcuts ---------- */
const CHIPS = [
  ["Plan my week", "Plan my week with these tasks: "],
  ["Add top story", "Add this link to top stories: "],
  ["Research a topic", "Add a learning topic and research it: "],
  ["Save a note", "Add a note: "],
];
function showTranscript(on) {
  $("transcript").hidden = !on; $("hide-chat").hidden = !on; $("chips").hidden = on;
  const chips = CHIPS.map(([label, text]) => h("button", { class: "chip", type: "button", onclick: () => setMsg(text) }, label));
  if (!on && $("transcript").children.length) chips.unshift(h("button", { class: "chip", type: "button", onclick: () => showTranscript(true) }, "Show conversation"));
  $("chips").replaceChildren(...chips);
}
$("hide-chat").addEventListener("click", () => showTranscript(false));
document.addEventListener("keydown", (e) => {
  const tag = (e.target.tagName || "").toLowerCase();
  if (e.key === "/" && !["input", "textarea", "select"].includes(tag)) { e.preventDefault(); $("msg").focus(); }
  if (e.key === "Escape" && !$("transcript").hidden) showTranscript(false);
});
showTranscript(false);

// Keep the widgets clear of the pinned chat bar (and of the open reply panel).
const dockEl = document.querySelector(".dock");
const syncDock = () => document.documentElement.style.setProperty("--dock-h", dockEl.offsetHeight + "px");
new ResizeObserver(syncDock).observe(dockEl);
syncDock();

loadState();
if (!DEMO) setInterval(loadState, 5 * 60 * 1000);
