# `mb` — AI-friendly repo assistant CLI

A small, cross-platform CLI that helps AI agents read code, grep fast, parse compiler logs, and gather technical context.

## Quick Start

```bash
# Read first 50 lines
mb head main3.cpp -n 50

# Read a specific range
mb slice src/search.rs --from 80 --to 160

# Read around a specific line
mb around src/search.rs --line 137 --context 40

# Count lines in a file
mb count src/search.rs

# Grep with context
mb grep "Protocol::run" main3.cpp
mb grep "fn search" --glob "**/*.rs" --json

# List project files
mb files --json

# Show project context
mb context
mb ai

# Run compiler check
mb check --fast

# Diagnose compiler errors
mb diagnose
mb diagnose .mb/logs/latest-check.jsonl --json
```

## Commands

| Command | Description |
|---------|-------------|
| `head` | Read first N lines of a file |
| `slice` | Read a range of lines from a file |
| `around` | Read context around a specific line |
| `count` | Count lines, bytes, chars |
| `grep` | Search files with regex |
| `files` | List project files by kind |
| `context` / `ai` | Show project context summary |
| `check` | Run compiler check and save logs |
| `diagnose` | Parse and display compiler diagnostics |
| `symbols` | Extract symbols from source files |
| `logs` | List recent log files |
| `pack` | Gather context for AI debugging |

## JSON Output

All commands support `--json` with a stable envelope:

```json
{
  "ok": true,
  "command": "slice",
  "data": {},
  "warnings": [],
  "truncated": false
}
```

## Configuration

Copy `mb.toml.example` to `mb.toml` in your project root.
