/* ==================================================================
   Backend contract. This is the ONLY file that talks to your backend.
   Change CONFIG and the paths below to match your Rust API.
   Leave API_BASE empty to run in demo mode with sample data.

   State (returned by every call that says "-> State"):
   {
     tasks:   [{ id, title, day: "YYYY-MM-DD" | null, done }],
     topics:  [{ id, topic, links: [url], details: [text] }],
     notes:   [{ id, chat_id, text, at }],
     sources: ["techcrunch.com"],
     stories: [{ id, title, url }]   // top stories; optional extra fields: source, published (older shape still read: news: { items, errors })
   }
   ================================================================== */
const CONFIG = { API_BASE: "http://127.0.0.1:7878", NAME: "", STORY_KIND: "stories" };   // STORY_KIND: the `kind` your /api/widget expects when deleting a top story
const DEMO = !CONFIG.API_BASE;

async function call(path, opts = {}) {
  const r = await fetch(CONFIG.API_BASE + path, { headers: { "Content-Type": "application/json" }, ...opts });
  const j = await r.json().catch(() => ({}));
  if (!r.ok) throw new Error(j.error || `Request failed (${r.status})`);
  return j;
}
const post = (path, body) => call(path, { method: "POST", body: JSON.stringify(body) });

const api = {
  state: () => call("/api/state"),                                                        // -> State
  chat: (chat_id, message) => post("/api/chat", { chat_id, message }),
  // -> { reply, iterations, completed, total_duration_ms, termination_reason,
  //      agent_logs: [{ iteration, phase, status, summary, duration_ms, completed,
  //                     tool_calls_logs: [{ tool, action, ok, result: { data, message, success } }],
  //                     tool_calls_steps: [{ kind: "plan"|"tool"|"verify", tool?, ok, result: "<json string>" }] }],
  //      steps: [{ kind: "tool", tool, ok, result }],   // result is a JSON string: {"data":..., "message":..., "success":...}
  //      state: State }
  widget: (kind, id, action) => post("/api/widget", { kind, id, action }),                // kind: task|note|learning|stories (see CONFIG.STORY_KIND), action: toggle|delete -> State
};
