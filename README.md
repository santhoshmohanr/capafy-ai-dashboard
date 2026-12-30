# Capafy – AI-Powered Personalized Dashboard

An AI-powered Chrome dashboard that helps users manage daily tasks, learning topics, research notes, and useful websites through natural language conversations. Every new Chrome tab provides a convenient view of your plans and learning goals.

## Features

- **Task Planner:** Create, complete, and delete daily tasks.
- **Learning Topics:** Manage learning topics and research resources.
- **Notes:** Save and append research content.
- **Top Stories:** Manage websites, articles, and bookmarks.
- **Context Memory:** Supports conversational follow-up requests.
- **Agent Orchestration:** Multi-intent classification, tool selection, execution, and verification.
- **Developer Mode:** Toggle model iteration logs, predicted tools, arguments, execution results, and latency.
- **Sample Prompts:** Quickly start conversations using category-specific prompts.
- **Persistence:** Local JSON-based storage.
- **Automatic Startup:** Run the Rust backend as a Linux systemd service.

## Technology Stack

- Frontend: Chrome Extension, JavaScript, HTML, CSS
- Backend: Rust, Axum, Tokio
- AI Framework: Rig
- LLM Provider: OpenAI
- Storage: JSON

## Folder Structure

```text
capafy-ai-dashboard/
├── chrome-extension/          # Chrome extension
├── rust-ai-agents/            # Rust AI backend
│   ├── src/
│   │   ├── api/               # REST API handlers
│   │   ├── models/            # Request and response models
│   │   ├── orchestrator/      # AI agent, prompts and tracking
│   │   ├── tools/             # Tasks, Learning, Notes, Stories
│   │   ├── memory/            # JSON persistence
│   │   ├── app_state.rs       # Application and widget state
│   │   ├── config.rs          # Environment configuration
│   │   └── main.rs            # Application entry point
│   ├── data/                  # Persistent JSON storage
│   ├── install-capafy.sh      # Build and automatic startup setup
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── .env                   # Local configuration (do not commit)
└── README.md
```

## Getting Started

### 1. Prerequisites

- Rust and Cargo
- Google Chrome
- OpenAI API key
- Linux with systemd and sudo access (for automatic startup only)

### 2. Configure Environment Variables

From the repository root:

```bash
cd rust-ai-agents
```

Create or update the `.env` file:

```dotenv
SERVER_HOST=127.0.0.1
SERVER_PORT=7878
OPENAI_API_KEY=<your-api-key>
OPENAI_MODEL=gpt-4o-mini
AGENT_MIN_ITERATIONS=4
AGENT_MAX_ITERATIONS=8
DATA_DIR=./data
RUST_LOG=info
```

Replace the API key placeholder with your own key. Do not commit `.env` to Git.

### 3. Start the Rust Backend

Choose one of the following options from the `rust-ai-agents/` directory.

#### Option A: Manual Execution (Development)

```bash
cargo check
cargo build
cargo run
```

Confirm the terminal logs for successful server startup and Keep the terminal running while using the dashboard.

#### Option B: Automatic Startup (Linux and macOS)

```bash
chmod +x install-capafy.sh
./install-capafy.sh
```

The same script works on Linux and macOS. It automatically detects the operating system, builds the Rust release executable, installs the backend, preserves existing installed `data/state.json`, and configures automatic startup and restart on failure. Run it as your normal user, not with `sudo`.

- **Linux:** Uses systemd, starts at system boot, and requests sudo when needed. Installs under `/opt/capafy/` with configuration at `/etc/capafy/capafy.env`.
- **macOS:** Uses a per-user launchd LaunchAgent, starts at graphical login, and does not require sudo. Installs under `~/Library/Application Support/Capafy/` and uses the installed `.env` file. The Rust backend must load `.env` from its working directory.

Stop any manually running backend before installing the service to avoid port conflicts. Back up important JSON data before installation.

Check the service status:

```bash
# Linux
sudo systemctl status capafy

# macOS
launchctl print "gui/$(id -u)/com.capafy.backend"
```

### 4. Verify the Backend

```bash
curl http://127.0.0.1:7878/health
```

### 5. Install the Chrome Extension

1. Open Google Chrome and navigate to `chrome://extensions`.
2. Enable **Developer Mode**.
3. Click **Load unpacked**.
4. Select the `chrome-extension/` directory from the repository.
5. Open a new Chrome tab to access the Capafy dashboard.

## Service Management (Linux)

| Operation | Command |
| --- | --- |
| Check status | `sudo systemctl status capafy` |
| Start server | `sudo systemctl start capafy` |
| Stop server | `sudo systemctl stop capafy` |
| Restart server | `sudo systemctl restart capafy` |
| Enable automatic startup | `sudo systemctl enable capafy` |
| Disable automatic startup | `sudo systemctl disable capafy` |
| View live logs | `sudo journalctl -u capafy -f` |

### Update Environment Variables

```bash
sudo nano /etc/capafy/capafy.env
sudo systemctl restart capafy
```

### Deploy Backend Changes

From the repository root:

```bash
cd rust-ai-agents
./install-capafy.sh
```

Reinstallation copies the project's `.env` again, so keep it in sync with your installed configuration. Existing installed dashboard data is intended to be preserved.

## Sample Prompts

### Task Planner

> Plan my week with these tasks: The School of AI EAG V4 Session 3 Assignment.

### Learning Topics

> Add a learning topic and research it: EAG Session 3 Retrieval Augmented Generation: Features and Limitations.

### Notes

> Add a note: Key Distinctions: LLMs vs RAG vs AI Agents. Think of a spectrum. At one end is a plain LLM: text in, text out. In the middle is RAG: the same model, grounded in your documents. At the other end is an agent: a model that can act. Pick a request below and see what each one can do with it.

### Top Stories / Sites / Blogs

> Add this link to top stories: Blender MCP https://www.youtube.com/watch?v=oN1LoMz-6VM

### Multi-Intent Request (Tasks, Notes and Learning)

> Research Recursive Self-Improvement in an Edge AI system deployed inside a vehicle, add the details to my notes, create a learning topic, and add a task for this week.

Research explanations are generated by the LLM; external web research and URL verification are not part of this proof of concept.

## Developer Mode

Use the Developer Mode toggle in the dashboard to view model execution iterations, model-predicted tools and arguments, actual tool-calling results, verification steps, and execution latency.

## Testing

For manual testing, try the sample prompts, verify widget updates, test conversational follow-ups, and inspect the Developer Mode logs. Restart the backend to check JSON persistence. For automatic startup, reboot the system and verify:

```bash
systemctl is-enabled capafy
systemctl status capafy
curl http://127.0.0.1:7878/health
```

## Demo Video

The demo covers multi-intent classification, AI tool execution, conversational memory, note updates, JSON persistence, and Developer Mode iteration logs.

[Watch the demo video](https://www.youtube.com/watch?v=wisJugBvdik)

## Project Status

Proof of concept developed as part of The School of AI EAG V4 Session 3 assignment.
