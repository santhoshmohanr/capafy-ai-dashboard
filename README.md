# Capafy – AI-Powered Personalized Dashboard

An AI-powered Chrome dashboard that helps users manage daily tasks, learning topics, research notes, and useful websites through natural language conversations.

## Features

- **Tasks:** Create, complete, and delete daily tasks.
- **Learning:** Manage learning topics and research resources.
- **Notes:** Save and append research content.
- **Top Stories:** Manage websites, articles, and bookmarks.
- **Context Memory:** Supports conversational follow-up requests.
- **Agent Orchestration:** Multi-intent classification, tool selection, execution, and verification.
- **Developer Mode:** View model iterations, predicted tools, arguments, execution results, and latency.
- **Persistence:** Local JSON-based storage.

## Technology Stack

- Frontend: Chrome Extension, JavaScript, HTML, CSS
- Backend: Rust, Axum, Tokio
- AI Framework: Rig
- LLM Provider: OpenAI
- Storage: JSON

## Folder Structure

```text
capafy/
├── chrome-extension/              # Chrome extension
├── rust-ai-agents/               # Rust AI backend
│   ├── src/
│   │   ├── api/           # REST API handlers
│   │   ├── models/        # Request and response models
│   │   ├── orchestrator/  # AI agent, prompts and tracking
│   │   ├── tools/         # Tasks, Learning, Notes, Stories
│   │   ├── memory/        # JSON persistence
│   │   ├── app_state.rs   # Application and widget state
│   │   ├── config.rs      # Environment configuration
│   │   └── main.rs        # Application entry point
│   ├── data/              # Persistent JSON storage
│   ├── Cargo.toml
│   └── .env               # Local configuration (do not commit)
└── README.md
```

## Getting Started

Configure the backend `.env` file:

```dotenv
OPENAI_API_KEY=your-api-key
OPENAI_MODEL=gpt-5-mini
AGENT_MIN_ITERATIONS=3
AGENT_MAX_ITERATIONS=8
```

Start the Rust backend:

```bash
cd backend
cargo run
```

Open `chrome://extensions`, enable Developer Mode, and load the frontend folder using **Load unpacked**.

## Sample Prompts

```text

- Task Planner --> Plan my week with these tasks: The School of AI EAG V4 Session 3 Assignment

- Learning --> Add a learning topic and research it: Recursive Self-Improvement in an Edge AI system deployed inside a vehicle

- Add a note --> Add a note: Key Distinctions: LLMs vs RAG vs AI Agents. Think of a spectrum. At one end is a plain LLM: text in, text out. In the middle is RAG: the same model, grounded in your documents. At the other end is an agent: a model that can act. Pick a request below and see what each one can do with it.

- Add Top Stories / Sites / Blogs --> Add this link to top stories: Blender MCP https://www.youtube.com/watch?v=oN1LoMz-6VM

MultiTask Utterance : 
- Add Task, Notes, Learning Plan together : Research about Recursive Self-Improvement in an Edge AI system deployed inside a vehicle, and add detials into notes and ass task for this week.

```
The demo covers multi-intent classification, AI tool execution, conversational memory, note updates, JSON persistence, and Developer Mode iteration logs.

[Watch the demo video](YOUR_VIDEO_URL)

## Project Status

Proof of concept developed as part of the EAG V4 assignment.
