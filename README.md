<div align="center">

# ✦ Lumina CLI

**An AI-powered dual-pane terminal — a real shell + an intelligent assistant, side by side.**

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)
![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-brightgreen?style=for-the-badge)

</div>

---

## What is Lumina?

Lumina is a **concurrent dual-pane terminal** built in Rust:

- **Left pane** — A fully functional shell (CMD, PowerShell, Bash, Zsh, or Sh)
- **Right pane** — An AI assistant that translates natural language into shell commands

Type `list all .py files modified this week` in the AI pane and Lumina will suggest the exact command, explain it, show the risk level, and let you approve it — the command then runs in the real shell pane.

## Features

- 🖥️ **Dual-pane layout** — Real terminal + AI assistant side by side
- 🤖 **AI-powered** — Natural language → shell commands via Groq LLama 3.1
- 🔀 **Cross-platform** — Windows (CMD/PowerShell), macOS (Zsh), Linux (Bash/Sh)
- 📜 **Command history** — Up/Down arrow to recall previous commands
- 📊 **Scrollable output** — PgUp/PgDn with visible scrollbars on both panes
- 🛡️ **Safety validation** — Blocks dangerous commands before execution
- ⚡ **Concurrent** — Query AI while commands run in the shell
- 🎨 **Premium dark theme** — Custom color palette with risk-level coloring

## Installation

### Option 1: Download Binary (Recommended)

Go to the [**Releases**](../../releases/latest) page and download the binary for your OS:

| OS | File |
|----|------|
| Windows | `lumina-cli-windows-x86_64.exe` |
| macOS (Apple Silicon) | `lumina-cli-macos-aarch64` |
| macOS (Intel) | `lumina-cli-macos-x86_64` |
| Linux | `lumina-cli-linux-x86_64` |

Then:

**Windows:**
```powershell
# Move to a folder in your PATH, e.g.:
Move-Item lumina-cli-windows-x86_64.exe C:\Users\<YOU>\.cargo\bin\lumina-cli.exe
```

**macOS / Linux:**
```bash
chmod +x lumina-cli-*
sudo mv lumina-cli-* /usr/local/bin/lumina-cli
```

### Option 2: Build from Source

Requires [Rust](https://rustup.rs/) installed.

```bash
git clone https://github.com/<YOUR_USERNAME>/lumina-cli.git
cd lumina-cli
cargo install --path .
```

## Setup

1. Get a **free API key** from [Groq Console](https://console.groq.com/keys)
2. Create a `.env` file in the directory where you'll run Lumina (or set the env var globally):

```bash
# .env
AI_API_KEY=gsk_your_key_here
```

Or set it globally:

```bash
# Windows (PowerShell)
[System.Environment]::SetEnvironmentVariable("AI_API_KEY", "gsk_your_key_here", "User")

# macOS / Linux
echo 'export AI_API_KEY=gsk_your_key_here' >> ~/.bashrc
source ~/.bashrc
```

3. Run from any directory:

```bash
lumina-cli
```

## Keybindings

| Key | Action |
|-----|--------|
| `Tab` | Switch between Shell and AI pane |
| `Enter` | Run command / Send AI query / Approve suggestion |
| `↑` `↓` | Navigate command history (shell pane) |
| `PgUp` `PgDn` | Scroll output up/down |
| `Home` `End` | Jump to top/bottom of output |
| `Esc` | Cancel/reject AI suggestion |
| `Ctrl+S` | Toggle shell (CMD ↔ PowerShell / Bash ↔ Zsh ↔ Sh) |
| `Ctrl+C` | Quit Lumina |

## Architecture

```
src/
├── main.rs          # Entry point
├── app.rs           # Central state management
├── event.rs         # Async event handler (tokio::select!)
├── safety.rs        # Cross-platform command blocklist
├── ai/
│   ├── client.rs    # Groq API integration
│   └── types.rs     # CommandSuggestion, AiMode
├── shell/
│   ├── executor.rs  # Cross-platform command execution
│   └── history.rs   # Command history with recall
└── ui/
    ├── mod.rs       # Dual-pane layout
    ├── shell_pane.rs
    ├── ai_pane.rs
    └── theme.rs     # Dark color palette
```

## License

MIT — free to use, modify, and distribute.
