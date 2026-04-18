# Shibainu Design Spec

**Date:** 2026-04-18
**Project:** `shibainu` — A virtual Shiba dog that is very helpful. (It is not.)

---

## Overview

`shibainu` is a cross-platform Rust TUI app that connects to LLM providers and responds to the user in a funny, confident, and deliberately unhelpful way. The Shiba is not stupid — it is sharp, self-assured, and simply chooses not to help. It supports Anthropic, OpenAI, Gemini, Ollama, and OpenRouter.

Target platforms: Windows (PowerShell), Linux, macOS (bash, zsh, fish).

---

## Architecture

Single Tokio async binary. Three top-level modules:

- **`tui`** — all ratatui rendering: layout, widgets, animation loop
- **`providers`** — the `Provider` trait + one file per LLM
- **`config`** — loads/saves `~/.config/shibainu/config.toml` via `serde`/`toml`

The main event loop runs two concurrent tasks via `tokio::select!`:
1. **Input task** — reads keyboard events via `crossterm`
2. **Stream task** — polls the active provider's SSE/chunked stream, feeds tokens into the TUI

`AppState` is owned by `main` and shared as `Arc<Mutex<AppState>>`. It holds: message history, active provider, current mood, and streaming buffer.

---

## TUI Layout

```
┌─────────────────────────────────────────┐
│  SHIBAINU  🐕  [mood: such confused]     │  ← title bar (provider + model)
├──────────┬──────────────────────────────┤
│          │                              │
│  ASCII   │   chat history               │
│  shiba   │   (scrollable)               │
│  art     │                              │
│  (anim)  ├──────────────────────────────┤
│          │  > user input box            │
└──────────┴──────────────────────────────┘
│  [provider: claude]  [/provider: switch]  [q: quit]  │  ← status bar
```

### ASCII Shiba Panel (left, ~20 cols wide)
Animates continuously at ~100ms/frame. Each mood has its own frame sequence:

| Mood | Animation style |
|---|---|
| `idle` | slow looping tail wag |
| `thinking` | spinning / blinking |
| `responding` | excited bounce |
| `confused` | head-tilt wobble |
| `smug` | slow confident strut |

Mood is set heuristically from the LLM response content or via a special token the system prompt can inject.

### Chat History (top-right, scrollable)
Alternating user/shiba messages. Shiba messages stream in token-by-token with fake pauses and interjections.

### Input Box (bottom-right)
Single-line input. Supports backspace and cursor movement. Slash commands:
- `/provider` — opens provider/model selection menu

### Status Bar (bottom)
Shows: active provider name, active model, `/provider` hint, `q` to quit.

---

## Provider Abstraction

```rust
trait Provider: Send + Sync {
    async fn stream(&self, messages: &[Message]) -> Result<impl Stream<Item = Result<String>>>;
    fn name(&self) -> &str;
    fn models(&self) -> Vec<String>;
}
```

Each provider struct holds its API key + selected model from config. Auth order: environment variable first, config file fallback.

| Provider | Env var | Streaming |
|---|---|---|
| `AnthropicProvider` | `ANTHROPIC_API_KEY` | SSE (`text/event-stream`) |
| `OpenAIProvider` | `OPENAI_API_KEY` | SSE |
| `GeminiProvider` | `GEMINI_API_KEY` | SSE (`alt=sse`) |
| `OllamaProvider` | _(none, local)_ | chunked JSON stream |
| `OpenRouterProvider` | `OPENROUTER_API_KEY` | SSE (OpenAI-compatible) |

The **system prompt** (`SHIBA_SYSTEM_PROMPT`) is hardcoded and injected by every provider implementation. It instructs the LLM to be confident, witty, and never actually helpful — mixing doge-speak, passive-aggressive deflection, and confidently wrong answers. The user cannot override it.

HTTP is done via raw `reqwest` — no LLM SDKs.

---

## Config & Startup Flow

Config file: `~/.config/shibainu/config.toml`

```toml
[default]
provider = "anthropic"
model = "claude-sonnet-4-6"

[anthropic]
api_key = "sk-ant-..."   # optional, falls back to ANTHROPIC_API_KEY

[openai]
api_key = "sk-..."

[gemini]
api_key = "..."

[openrouter]
api_key = "..."

[ollama]
base_url = "http://localhost:11434"
model = "llama3"
```

**Startup:**
1. Load config (create default if missing)
2. If valid default provider in config → enter TUI directly
3. If no config / first run → show provider selection menu

**Provider selection menu:**
- Triggered at first run OR by typing `/provider` in the input box
- ratatui popup overlay listing 5 providers + their available models
- Navigate with arrow keys, confirm with Enter
- Switching provider/model clears chat history and resets mood to `idle`

---

## Streaming & Fake Pause Logic

A `StreamProcessor` sits between the provider stream and the TUI render channel:

1. **Micro-pauses** — every 5–15 tokens, sleep 50–150ms; feels like deliberate wit
2. **Shiba interjections** — occasionally splices `"...woof..."`, `"such ponder..."`, `"wow"` between sentences
3. **Fake thinking** — minimum 800ms before first token renders (even if API is instant); mood switches to `thinking`, spinner plays
4. **Slow-type mode** — ~10% of responses drip-feed tokens at 30ms/token regardless of actual stream speed

---

## Error Handling

- API errors display as in-character shiba messages: *"such error. very 401. wow."* — never raw stack traces
- Unreachable provider at startup → provider menu opens automatically with the broken provider highlighted
- Ollama failure → *"is ollama running? such localhost. very 11434."*

---

## Testing

- Unit tests for `StreamProcessor` (pause injection, interjection logic) using a mock token stream
- Unit tests for config parsing (missing fields, env var override precedence)
- Integration tests per provider behind `--features integration-tests` (off by default, hits real APIs)
- No TUI rendering tests — manual QA for visual output

---

## Dependencies (planned)

| Crate | Purpose |
|---|---|
| `ratatui` | TUI framework |
| `crossterm` | terminal input + raw mode |
| `tokio` | async runtime |
| `reqwest` | HTTP client (with `stream` feature) |
| `serde` + `toml` | config parsing |
| `futures` | stream utilities |
| `anyhow` | error handling |
