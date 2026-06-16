# `mb` CLI — Tech Stack, Algorithms & Build Structure

> Mục tiêu: xây một CLI nhỏ, sạch, cross-platform, giúp AI agent đọc repo đúng chỗ, grep nhanh, parse compiler log gọn, và gom context kỹ thuật cho project bot/game/contest.

---

## 1. Ý tưởng chính

`mb` không nên chỉ là một clone của `ripgrep`. Nó nên là **AI repo assistant CLI**:

```bash
mb head main3.cpp -n 260
mb slice src/search.rs --from 80 --to 160
mb around src/search.rs --line 137 --context 40
mb count src/search.rs
mb grep "Protocol::run" main3.cpp
mb files --json
mb check --fast
mb diagnose
mb ai
```

Triết lý thiết kế:

```text
1. Output ngắn, ổn định, dễ parse.
2. Có JSON cho AI agent.
3. Không dump file quá dài.
4. Luôn gợi ý command đọc tiếp đúng chỗ.
5. Không over-engineering index sớm.
6. Grep phải fresh 100%, không phụ thuộc cache.
7. Index/search nâng cao để Phase sau.
```

---

## 2. Scope

### MVP bắt buộc

```text
- mb head
- mb slice
- mb around
- mb count
- mb grep
- mb files
- mb ai / mb context
- mb check --fast
- mb diagnose
```

### Phase sau

```text
- mb symbols
- mb logs
- mb pack
- mb locate
- mb impact
- mb rules
- mb index
- mb search
- mb replay summary
- mb stats
- mb notes / findings
```

---

## 3. Tech Stack

### Core CLI

```toml
[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

Dùng để:

```text
clap        -> parse CLI commands/flags
anyhow      -> error handling nhanh, sạch
serde       -> serialize output structs
serde_json  -> --json output
```

---

### File walking / glob / regex

```toml
[dependencies]
ignore = "0.4"
globset = "0.4"
regex = "1"
```

Dùng để:

```text
ignore   -> recursive walk, tôn trọng .gitignore, skip hidden tùy chọn
globset  -> filter --glob "**/*.rs", "**/*.cpp"
regex    -> grep cơ bản, symbols regex, compiler log fallback
```

---

### Compiler diagnostics

```toml
[dependencies]
cargo_metadata = "0.19"
```

Dùng để parse output từ:

```bash
cargo check --message-format=json
cargo clippy --message-format=json
cargo test --message-format=json
```

Nếu không muốn phụ thuộc `cargo_metadata` ngay, vẫn có thể parse JSON line bằng `serde_json::Value`.

---

### Optional: config file

```toml
[dependencies]
toml = "0.8"
```

Dùng để đọc:

```text
mb.toml
```

---

### Optional: logging nội bộ

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = "0.3"
```

Chỉ cần khi CLI bắt đầu phức tạp.

---

### Optional Phase 3: SQLite index

```toml
[dependencies]
rusqlite = { version = "0.32", features = ["bundled"] }
```

Dùng cho:

```text
.mb/index.sqlite
- files metadata
- symbols
- notes
- findings
- replay summaries
- stats
- full-text search FTS5
```

---

### Optional Phase 4: grep engine nhanh hơn

```toml
[dependencies]
grep = "0.3"
grep-searcher = "0.1"
grep-regex = "0.1"
```

Chỉ thêm khi `regex + ignore` không đủ nhanh.

---

## 4. Cargo.toml đề xuất cho MVP

```toml
[package]
name = "mb"
version = "0.1.0"
edition = "2021"

[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
ignore = "0.4"
globset = "0.4"
regex = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"
cargo_metadata = "0.19"

[dev-dependencies]
assert_cmd = "2"
predicates = "3"
tempfile = "3"
insta = { version = "1", features = ["json"] }
```

---

## 5. Cấu trúc thư mục project

```text
mb/
├── Cargo.toml
├── README.md
├── mb.toml.example
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── app.rs
│   ├── config.rs
│   ├── output.rs
│   ├── error.rs
│   │
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── head.rs
│   │   ├── slice.rs
│   │   ├── around.rs
│   │   ├── count.rs
│   │   ├── grep.rs
│   │   ├── files.rs
│   │   ├── context.rs
│   │   ├── check.rs
│   │   ├── diagnose.rs
│   │   ├── symbols.rs
│   │   ├── logs.rs
│   │   ├── pack.rs
│   │   └── index.rs
│   │
│   ├── fs/
│   │   ├── mod.rs
│   │   ├── read.rs
│   │   ├── walk.rs
│   │   ├── glob.rs
│   │   └── classify.rs
│   │
│   ├── grep/
│   │   ├── mod.rs
│   │   ├── engine.rs
│   │   ├── match_record.rs
│   │   └── context.rs
│   │
│   ├── diagnostics/
│   │   ├── mod.rs
│   │   ├── cargo_json.rs
│   │   ├── rustc.rs
│   │   ├── gcc.rs
│   │   ├── clang.rs
│   │   ├── msvc.rs
│   │   └── summary.rs
│   │
│   ├── project/
│   │   ├── mod.rs
│   │   ├── detect.rs
│   │   ├── rules.rs
│   │   └── important_files.rs
│   │
│   └── index/
│       ├── mod.rs
│       ├── sqlite.rs
│       ├── schema.rs
│       └── search.rs
│
├── tests/
│   ├── head_test.rs
│   ├── slice_test.rs
│   ├── around_test.rs
│   ├── grep_test.rs
│   ├── diagnose_test.rs
│   └── snapshots/
│
└── .mb/
    ├── logs/
    │   ├── latest-check.jsonl
    │   ├── latest-check.txt
    │   └── latest-check.summary.json
    └── index.sqlite
```

### Giải thích module

```text
cli.rs          -> định nghĩa Clap structs/enums
app.rs          -> dispatch command
config.rs       -> đọc mb.toml
output.rs       -> JSON/text envelope
fs/read.rs      -> read line range/head/slice
fs/walk.rs      -> ignore walker
fs/classify.rs  -> phân loại rust/cpp/build/log/docs/config
grep/engine.rs  -> scan file bằng regex
diagnostics/*   -> parse compiler logs
project/*       -> detect context project
index/*         -> SQLite index Phase sau
```

---

## 6. `mb.toml` đề xuất

```toml
project_type = "mushroom bot contest"
main_language = "Rust"

important_files = [
  "submission.rs",
  "main3.cpp",
  "src/search.rs",
  "src/board.rs",
  "src/eval.rs",
  "src/timeman.rs",
  "src/movegen.rs"
]

ignore = [
  ".git",
  "target",
  "build",
  "cmake-build-*",
  "node_modules",
  "dist",
  "out",
  ".mb"
]

[rules]
items = [
  "Do not allocate inside search hot path.",
  "Do not print debug logs in final submission.",
  "Prefer fixed arrays / SmallVec / ArrayVec in move loops.",
  "Always respect strict time limit.",
  "Keep JSON output stable for AI agent."
]

[commands]
check_fast = "cargo check --message-format=json"
check_full = "cargo fmt --check && cargo clippy --message-format=json && cargo test --message-format=json && cargo build --release --message-format=json"
build = "cargo build --release"
test = "cargo test"
run = "cargo run --release"
```

---

## 7. Output Contract

Mọi command có `--json` nên trả cùng một envelope:

```json
{
  "ok": true,
  "command": "slice",
  "data": {},
  "warnings": [],
  "truncated": false
}
```

Nếu lỗi:

```json
{
  "ok": false,
  "command": "slice",
  "error": {
    "kind": "invalid_argument",
    "message": "--from must be <= --to"
  },
  "warnings": [],
  "truncated": false
}
```

### Nguyên tắc

```text
- Không đổi tên field bừa.
- path luôn dùng slash `/`, kể cả Windows.
- line number bắt đầu từ 1.
- range inclusive: from/to đều tính.
- Có truncated nếu output bị cắt.
- Không trả stacktrace trong JSON mặc định.
```

---

## 8. Command Design

---

# 8.1. `mb head`

### Usage

```bash
mb head main3.cpp -n 260
mb head src/search.rs --lines 120 --json
```

### Text output

```text
==> main3.cpp:1-260
1 | #include "board.hpp"
2 | #include "search.hpp"
...
```

### JSON output

```json
{
  "ok": true,
  "command": "head",
  "data": {
    "path": "main3.cpp",
    "from": 1,
    "to": 260,
    "total_lines": 811,
    "lines": [
      { "line": 1, "text": "#include \"board.hpp\"" }
    ]
  },
  "warnings": [],
  "truncated": false
}
```

### Algorithm

```text
1. Normalize path.
2. Open file with BufReader.
3. Iterate lines with enumerate starting at 1.
4. Stop after n lines.
5. Count total lines only if requested or cheap enough.
6. Print with line numbers.
```

---

# 8.2. `mb slice`

### Usage

```bash
mb slice src/search.rs --from 80 --to 160
mb slice src/search.rs --from 80 --to 160 --json
```

### Algorithm

```text
Input:
- path
- from_line
- to_line

Steps:
1. Validate from_line >= 1.
2. Validate to_line >= from_line.
3. Open file with BufReader.
4. Skip lines before from_line.
5. Emit lines from from_line to to_line inclusive.
6. Stop immediately after to_line.
7. Mark truncated=false unless explicit output cap triggers.
```

### Edge cases

```text
- File shorter than --from: return empty lines with warning.
- File shorter than --to: return until EOF with warning.
- Binary file: reject unless --force.
- Invalid UTF-8: use lossy mode only with --lossy.
```

---

# 8.3. `mb around`

### Usage

```bash
mb around src/search.rs --line 137 --context 40
```

### Algorithm

```text
from = max(1, line - context)
to   = line + context
call slice(path, from, to)
highlight target line in text output
```

### Text output

```text
==> src/search.rs:97-177 target=137
  134 | let entry = tt.probe(key);
  135 | if let Some(e) = entry {
  136 |     ...
> 137 | ctx.stats.nodes += 1;
  138 | ...
```

### JSON output

```json
{
  "ok": true,
  "command": "around",
  "data": {
    "path": "src/search.rs",
    "target_line": 137,
    "from": 97,
    "to": 177,
    "lines": [
      {
        "line": 137,
        "text": "ctx.stats.nodes += 1;",
        "target": true
      }
    ]
  },
  "warnings": [],
  "truncated": false
}
```

---

# 8.4. `mb count`

### Usage

```bash
mb count src/search.rs
mb count src/search.rs --json
mb count --lines
mb count --chars
mb count --glob "**/*.rs"
```

### Output

```text
src/search.rs
lines: 421
bytes: 13820
chars: 13402
```

### Algorithm

```text
Single file:
1. Read bytes.
2. Count '\n' for lines.
3. bytes = metadata.len()
4. chars only if requested.

Recursive/glob:
1. Walk project using ignore walker.
2. Filter by glob.
3. Count per file.
4. Sum totals.
```

---

# 8.5. `mb grep`

### Usage

```bash
mb grep "evaluate"
mb grep "Protocol::run" main3.cpp
mb grep "fn search" --glob "**/*.rs"
mb grep "timeout" --ignore-case
mb grep "move_order" --context 3
mb grep "pattern" --json
mb grep "pattern" --files-with-matches
mb grep "pattern" --count
```

### Text output

```text
src/search.rs:137:13: ctx.stats.nodes += 1;
```

### JSON output

```json
{
  "ok": true,
  "command": "grep",
  "data": {
    "matches": [
      {
        "path": "src/search.rs",
        "line": 137,
        "column": 13,
        "text": "ctx.stats.nodes += 1;",
        "before": [],
        "after": []
      }
    ],
    "total_matches": 1,
    "files_scanned": 42
  },
  "warnings": [],
  "truncated": false
}
```

### Algorithm MVP

```text
1. Compile regex.
2. Build ignore walker from root.
3. Apply default ignore list:
   - .git/
   - target/
   - build/
   - cmake-build-*/
   - node_modules/
   - dist/
   - out/
   - .mb/
4. Apply --glob filters through globset.
5. For each text file:
   - read line by line
   - regex.find on each line
   - record path, line, column, text
6. For --context N:
   - keep ring buffer of previous N lines
   - after match, read next N lines
7. Stop if output cap reached, set truncated=true.
```

### Không dùng index cho grep

```text
mb grep = always direct scan
```

Lý do:

```text
- luôn fresh
- match regex chính xác
- line number đúng
- không cần build cache
```

---

# 8.6. `mb files`

### Usage

```bash
mb files
mb files --kind rust
mb files --kind cpp
mb files --kind build
mb files --kind logs
mb files --json
```

### Classification

```text
rust:
- *.rs

cpp:
- *.cpp
- *.cc
- *.cxx
- *.hpp
- *.hh
- *.h

build:
- Cargo.toml
- Cargo.lock
- CMakeLists.txt
- Makefile
- package.json

logs:
- *.log
- *.replay.log
- *.jsonl

docs:
- *.md
- *.txt

config:
- *.toml
- *.json
- *.yaml
- *.yml
```

### JSON output

```json
{
  "ok": true,
  "command": "files",
  "data": {
    "rust": ["src/main.rs", "src/search.rs"],
    "cpp": ["main3.cpp"],
    "build": ["Cargo.toml", "CMakeLists.txt"],
    "logs": ["runs/game_001.replay.log"]
  },
  "warnings": [],
  "truncated": false
}
```

---

# 8.7. `mb ai` / `mb context`

### Usage

```bash
mb ai
mb context
mb context --json
```

### Output

```text
Project type: mushroom bot contest
Main language: Rust

Important files:
- submission.rs
- src/search.rs
- src/board.rs
- src/eval.rs
- src/timeman.rs
- main3.cpp

Useful commands:
- mb grep "pattern" --glob "**/*.rs"
- mb around src/search.rs --line 120 --context 40
- mb check --fast
- mb diagnose

Ignore folders:
- .git/
- target/
- build/
- cmake-build-*/
```

### Algorithm

```text
1. Read mb.toml if exists.
2. Detect fallback:
   - Cargo.toml -> Rust project
   - CMakeLists.txt -> C++ project
   - package.json -> Node project
3. Merge important_files from config + detected hot files.
4. Print concise context.
```

---

# 8.8. `mb check`

### Usage

```bash
mb check --fast
mb check --full
mb check --json
```

### Fast command

```bash
cargo check --message-format=json
```

### Full command

```bash
cargo fmt --check
cargo clippy --message-format=json
cargo test --message-format=json
cargo build --release --message-format=json
```

### Behavior

```text
1. Detect project type.
2. Pick command from mb.toml if available.
3. Run command.
4. Store raw output:
   .mb/logs/latest-check.jsonl
   .mb/logs/latest-check.txt
5. Parse diagnostics.
6. Print short summary.
```

### Text output

```text
cargo check: failed

Errors: 2
Warnings: 4

1) src/search/negamax.rs:87:13
   E0502: cannot borrow `ctx` as mutable because it is also borrowed as immutable

   Suggested read:
   mb around src/search/negamax.rs --line 87 --context 40
```

---

# 8.9. `mb diagnose`

### Usage

```bash
mb diagnose
mb diagnose .mb/logs/latest-check.jsonl
mb diagnose build.log
mb diagnose --kind gcc build.log
mb diagnose --kind clang build.log
mb diagnose --kind msvc build.log
mb diagnose --json
```

### Rust JSON algorithm

```text
Input:
- cargo --message-format=json output as JSON Lines

Steps:
1. For each line:
   - parse JSON
   - check reason == "compiler-message"
2. Extract:
   - message.level
   - message.message
   - message.code.code
   - message.spans
3. Choose primary span:
   - span.is_primary == true
   - file_name not empty
   - line_start > 0
4. Extract:
   - path
   - line_start
   - column_start
   - line_end
   - column_end
   - snippet if available
5. Extract related spans:
   - non-primary spans with labels
6. Build suggested reads:
   - mb around path --line line_start --context 40
7. Sort:
   - errors first
   - warnings after
   - by file/path/line
8. Deduplicate repeated diagnostics.
```

### GCC/Clang fallback regex

```text
pattern:
path:line:column: error: message
path:line:column: warning: message
```

### MSVC fallback regex

```text
pattern:
path(line,column): error Cxxxx: message
path(line): warning Cxxxx: message
```

### JSON output

```json
{
  "ok": false,
  "command": "diagnose",
  "data": {
    "summary": {
      "errors": 2,
      "warnings": 4
    },
    "diagnostics": [
      {
        "level": "error",
        "code": "E0502",
        "message": "cannot borrow `ctx` as mutable because it is also borrowed as immutable",
        "path": "src/search/negamax.rs",
        "line": 87,
        "column": 13,
        "line_end": 87,
        "column_end": 16,
        "related": [
          {
            "path": "src/search/negamax.rs",
            "line": 74,
            "label": "immutable borrow occurs here"
          }
        ],
        "suggested_read": "mb around src/search/negamax.rs --line 87 --context 40"
      }
    ],
    "suggested_reads": [
      "mb around src/search/negamax.rs --line 87 --context 40"
    ]
  },
  "warnings": [],
  "truncated": false
}
```

---

## 9. Custom AI Commands Phase Sau

---

# 9.1. `mb symbols`

### Usage

```bash
mb symbols
mb symbols --file src/search.rs
mb symbols --kind function
mb symbols --json
```

### MVP regex patterns

Rust:

```text
fn name(
pub fn name(
struct Name
enum Name
trait Name
impl Name
```

C++:

```text
class Name
struct Name
namespace Name
int main(
Type name(
```

### Output

```json
{
  "ok": true,
  "command": "symbols",
  "data": {
    "symbols": [
      {
        "kind": "function",
        "name": "negamax",
        "path": "src/search/negamax.rs",
        "line": 42
      }
    ]
  },
  "warnings": [],
  "truncated": false
}
```

---

# 9.2. `mb locate`

### Usage

```bash
mb locate negamax
mb locate Board
mb locate generate_moves --json
```

### Output

```text
Definition:
- src/search/negamax.rs:42 fn negamax(...)

Usages:
- src/search/root.rs:88
- src/search/mod.rs:12
```

### Algorithm

```text
1. Find definitions from symbols.
2. Grep exact word boundary for usages.
3. Exclude definition line from usages.
4. Return top N with path/line/snippet.
```

---

# 9.3. `mb pack`

### Usage

```bash
mb pack "fix timeout late game"
mb pack "analyze negamax bug" --json
mb pack --changed
mb pack --symbol negamax
```

### Output includes

```text
- project context
- relevant files
- grep hits
- symbols
- latest diagnostics
- latest logs
- changed files
- suggested reads
- suggested checks
```

### Algorithm

```text
1. Parse query.
2. Search direct grep for query tokens.
3. Include important files from mb.toml.
4. Include changed files from git diff.
5. Include latest diagnostics if present.
6. Include latest loss/log summary if present.
7. Deduplicate snippets.
8. Respect token/output budget.
```

---

# 9.4. `mb hot`

### Usage

```bash
mb hot
mb hot --changed
mb hot --json
```

### Scoring idea

```text
score =
  important_file_bonus
+ changed_file_bonus
+ symbol_count_weight
+ recent_error_bonus
+ recent_log_match_bonus
+ config_rule_match_bonus
```

---

# 9.5. `mb impact`

### Usage

```bash
mb impact src/eval.rs
mb impact negamax
```

### MVP algorithm

```text
1. If input is file:
   - list symbols defined in file
   - grep usages of those symbols
2. If input is symbol:
   - locate definition
   - grep usages
3. Suggest tests based on file names:
   - eval -> cargo test eval
   - search -> cargo test search
   - board -> cargo test board
```

---

# 9.6. `mb rules`

### Usage

```bash
mb rules
mb rules --json
```

### Source

```text
- mb.toml [rules]
- RULES.md
- NOTES.md marked section
```

---

# 9.7. `mb logs`

### Usage

```bash
mb logs --latest 10
mb logs --latest 10 --json
mb logs --glob "**/*.replay.log"
```

### Algorithm

```text
1. Walk project.
2. Filter *.log and *.replay.log.
3. Sort by modified time descending.
4. Return latest N.
5. Include path, modified time, size.
```

---

# 9.8. `mb replay summary`

### Usage

```bash
mb replay summary latest
mb replay summary runs/game_001.replay.log --json
```

### MVP output

```text
Replay: runs/game_001.replay.log
Result: loss
Turns: 83
Suspected reason: timeout
Last 10 moves:
...
```

### Algorithm

```text
1. Detect replay format.
2. Extract metadata:
   - winner
   - score
   - turns
   - timeout
   - illegal move
3. Print compact summary.
```

---

## 10. Index Design Phase 3

Index không thay thế grep. Index dùng cho `mb search`, `mb notes`, `mb findings`, `mb symbols`.

### Commands

```bash
mb index build
mb index update
mb index status
mb search "timeout late game"
mb search "move ordering bad eval" --json
```

### SQLite schema đề xuất

```sql
CREATE TABLE files (
  path TEXT PRIMARY KEY,
  mtime INTEGER NOT NULL,
  size INTEGER NOT NULL,
  hash TEXT,
  language TEXT
);

CREATE TABLE symbols (
  name TEXT NOT NULL,
  kind TEXT NOT NULL,
  path TEXT NOT NULL,
  line INTEGER NOT NULL
);

CREATE VIRTUAL TABLE chunks_fts USING fts5(
  path,
  line_start UNINDEXED,
  line_end UNINDEXED,
  content
);

CREATE VIRTUAL TABLE notes_fts USING fts5(
  category,
  content
);

CREATE TABLE findings (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  category TEXT NOT NULL,
  content TEXT NOT NULL,
  created_at TEXT NOT NULL
);
```

### Chunking algorithm

```text
1. For each text file:
   - split into chunks of 80-160 lines
   - prefer function boundaries if symbols available
2. Store:
   - path
   - line_start
   - line_end
   - content
3. On update:
   - compare mtime + size
   - if changed, recompute hash
   - delete old chunks
   - insert new chunks
```

### Search output

```json
{
  "ok": true,
  "command": "search",
  "data": {
    "results": [
      {
        "path": "src/timeman.rs",
        "line_start": 40,
        "line_end": 90,
        "score": 12.7,
        "snippet": "time budget depth timeout..."
      }
    ]
  },
  "warnings": [],
  "truncated": false
}
```

---

## 11. Error Handling

### Error kinds

```rust
enum MbErrorKind {
    InvalidArgument,
    Io,
    NotFound,
    BinaryFile,
    InvalidUtf8,
    Regex,
    CommandFailed,
    ParseError,
    ConfigError,
}
```

### Principles

```text
- Text mode: message dễ hiểu.
- JSON mode: structured error.
- Không panic trong command bình thường.
- Có exit code chuẩn.
```

### Exit codes

```text
0 = success
1 = generic error
2 = invalid usage
3 = no matches
4 = command failed / compiler failed
5 = parse error
```

---

## 12. Performance Rules

```text
1. Use BufReader for line-based reading.
2. Stop early in head/slice/around.
3. Do not read entire file unless count chars/hash required.
4. Skip binary files.
5. Respect default ignore.
6. Cap output by default.
7. For grep, stream line-by-line.
8. For JSON, avoid huge arrays unless --limit raised.
```

### Default limits

```text
max_matches: 1000
max_files_scanned: unlimited
max_line_length: 20_000 chars
max_output_bytes: 2 MB
context_default: 3
around_context_default: 40
```

If exceeded:

```json
{
  "truncated": true,
  "warnings": ["output limit reached; use --limit to raise cap"]
}
```

---

## 13. Binary File Detection

Simple MVP algorithm:

```text
1. Read first 8192 bytes.
2. If contains NUL byte -> binary.
3. If UTF-8 invalid and not --lossy -> skip/reject.
```

---

## 14. Path Normalization

```text
- Internal path uses `/`.
- Strip project root prefix in output.
- Accept Windows paths as input.
- Do not canonicalize if it makes output unreadable.
```

Example:

```text
C:\repo\mb\src\main.rs -> src/main.rs
```

---

## 15. Test Plan

### Unit tests

```text
fs::read:
- head returns first N lines
- slice inclusive range
- around clamps at line 1
- count line endings

grep:
- basic regex
- ignore-case
- glob include
- context before/after
- files-with-matches
- count

diagnostics:
- parse cargo JSON error
- parse rust warning
- parse GCC log
- parse MSVC log

config:
- read mb.toml
- merge default ignore
```

### Integration tests

Dùng `assert_cmd`:

```rust
#[test]
fn head_prints_first_lines() {
    let mut cmd = assert_cmd::Command::cargo_bin("mb").unwrap();
    cmd.args(["head", "tests/fixtures/main.rs", "-n", "3"])
       .assert()
       .success();
}
```

### Snapshot tests

Dùng `insta` cho JSON output:

```rust
insta::assert_json_snapshot!(output);
```

### Fixtures

```text
tests/fixtures/
├── rust_project/
│   ├── Cargo.toml
│   └── src/main.rs
├── cpp_project/
│   ├── CMakeLists.txt
│   └── main3.cpp
├── logs/
│   ├── cargo_check.jsonl
│   ├── gcc.log
│   └── msvc.log
└── binary.bin
```

---

## 16. Build Phases

---

# Phase 1 — File Reader Core

### Goal

AI đọc file đúng đoạn, không dump lung tung.

### Commands

```bash
mb head FILE -n N
mb slice FILE --from A --to B
mb around FILE --line L --context N
mb count FILE
```

### Done khi

```text
- đọc line chính xác
- line number bắt đầu từ 1
- output text sạch
- --json hoạt động
- test Windows path cơ bản
```

---

# Phase 2 — Grep + Files + Context

### Goal

AI tìm pattern và file quan trọng.

### Commands

```bash
mb grep PATTERN
mb grep PATTERN FILE
mb grep PATTERN --glob "**/*.rs"
mb files --json
mb ai
mb context
```

### Done khi

```text
- recursive grep mặc định từ .
- ignore target/build/.git
- glob hoạt động
- JSON ổn định
- context đọc được từ mb.toml
```

---

# Phase 3 — Compiler Log Reader

### Goal

AI sửa lỗi build nhanh hơn.

### Commands

```bash
mb check --fast
mb diagnose
mb diagnose --json
```

### Done khi

```text
- chạy cargo check --message-format=json
- lưu latest log vào .mb/logs/
- parse errors/warnings
- lấy primary span
- trả suggested around command
```

---

# Phase 4 — Symbols + Locate

### Goal

AI tìm definition/usages nhanh.

### Commands

```bash
mb symbols
mb locate SYMBOL
```

### Done khi

```text
- parse Rust symbols bằng regex
- parse C++ symbols cơ bản
- locate definition + usages
- JSON output ổn định
```

---

# Phase 5 — AI Pack

### Goal

Một command gom context đủ để AI debug.

### Commands

```bash
mb pack "fix timeout"
mb pack --changed
mb pack --symbol negamax
```

### Done khi

```text
- include project context
- include relevant files/snippets
- include latest diagnostics
- include changed files
- include suggested reads/checks
```

---

# Phase 6 — Logs / Replay / Stats

### Goal

Phục vụ bot contest.

### Commands

```bash
mb logs --latest 10
mb replay summary latest
mb stats --last 100
```

### Done khi

```text
- list replay logs mới nhất
- parse summary đơn giản
- stats win/loss/draw nếu có data
```

---

# Phase 7 — SQLite Index

### Goal

Search nhanh, notes/findings/stats bền.

### Commands

```bash
mb index build
mb index update
mb search QUERY
mb notes
mb findings
```

### Done khi

```text
- index files/chunks
- FTS search hoạt động
- update incremental
- grep vẫn direct scan
```

---

## 17. Suggested CLI Definition

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "mb")]
#[command(about = "AI-friendly repo assistant CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    #[arg(long, global = true)]
    pub json: bool,

    #[arg(long, global = true)]
    pub root: Option<String>,
}

#[derive(Subcommand)]
pub enum Command {
    Head(HeadArgs),
    Slice(SliceArgs),
    Around(AroundArgs),
    Count(CountArgs),
    Grep(GrepArgs),
    Files(FilesArgs),
    Context(ContextArgs),
    Ai(ContextArgs),
    Check(CheckArgs),
    Diagnose(DiagnoseArgs),
    Symbols(SymbolsArgs),
    Logs(LogsArgs),
    Pack(PackArgs),
}
```

---

## 18. Suggested Output Types

```rust
use serde::Serialize;

#[derive(Serialize)]
pub struct Envelope<T> {
    pub ok: bool,
    pub command: &'static str,
    pub data: Option<T>,
    pub error: Option<MbError>,
    pub warnings: Vec<String>,
    pub truncated: bool,
}

#[derive(Serialize)]
pub struct MbError {
    pub kind: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct LineRecord {
    pub line: usize,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<bool>,
}

#[derive(Serialize)]
pub struct FileSlice {
    pub path: String,
    pub from: usize,
    pub to: usize,
    pub total_lines: Option<usize>,
    pub lines: Vec<LineRecord>,
}
```

---

## 19. Clean Code Rules

```text
1. Command module chỉ parse args + gọi service.
2. Logic đọc file nằm trong fs/read.rs.
3. Logic walk nằm trong fs/walk.rs.
4. Logic output nằm trong output.rs.
5. Không print trực tiếp trong logic core.
6. Core functions trả struct, command layer mới render.
7. JSON output không phụ thuộc vào format text.
8. Không unwrap trong production path.
9. Test core logic không cần spawn process.
10. Integration test chỉ test CLI behavior.
```

Ví dụ clean split:

```text
commands/head.rs
- pub fn run(args, ctx) -> Result<CommandResult>

fs/read.rs
- pub fn read_head(path, n) -> Result<FileSlice>
- pub fn read_slice(path, from, to) -> Result<FileSlice>
- pub fn read_around(path, line, context) -> Result<FileSlice>

output.rs
- pub fn print_text(result)
- pub fn print_json(result)
```

---

## 20. MVP Checklist

```text
[ ] clap command tree
[ ] JSON envelope
[ ] path normalization
[ ] default ignore list
[ ] mb head
[ ] mb slice
[ ] mb around
[ ] mb count
[ ] mb grep basic
[ ] mb grep --glob
[ ] mb grep --ignore-case
[ ] mb grep --context
[ ] mb grep --json
[ ] mb files
[ ] mb context / mb ai
[ ] mb check --fast
[ ] mb diagnose cargo JSON
[ ] tests fixtures
[ ] README examples
```

---

## 21. Final Recommended MVP

Nếu muốn làm bản đầu thật chắc, chỉ cần:

```bash
mb head main3.cpp -n 260
mb count src/search.rs
mb slice src/search.rs --from 80 --to 160
mb around src/search.rs --line 137 --context 40
mb grep "Protocol::run" main3.cpp
mb grep "fn search" --glob "**/*.rs" --json
mb files --json
mb ai
mb check --fast
mb diagnose
```

Đây là bộ đủ để AI agent:

```text
- đọc đúng file
- đọc đúng đoạn
- tìm pattern
- hiểu project
- đọc lỗi compiler
- biết command đọc tiếp
- không bị ngập log dài
```

---

## 22. Roadmap gọn

```text
v0.1
- head/slice/around/count
- grep basic
- json envelope

v0.2
- files/context/ai
- glob/ignore
- grep context/count/files-with-matches

v0.3
- check/diagnose Rust JSON
- suggested around commands

v0.4
- symbols/locate
- hot/impact

v0.5
- logs/replay summary
- bot contest helpers

v0.6
- SQLite index
- search/notes/findings/stats

v1.0
- stable JSON contract
- clean docs
- integration tests
- cross-platform polish
```

---

## 23. One-Line Design Summary

`mb` nên là một CLI nhỏ nhưng cực thực dụng: **đọc đúng đoạn, grep fresh, parse compiler log, xuất JSON ổn định, và gom context đủ sạch để AI agent sửa repo mà không phải mò shell command.**
