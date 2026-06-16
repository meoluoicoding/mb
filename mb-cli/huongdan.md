# `mb` — CLI Hướng Dẫn Sử Dụng

AI-friendly repo assistant CLI. Đọc file, grep, parse compiler log, gom context kỹ thuật.

---

## Cài đặt

```bash
cd mb
cargo build --release
./target/release/mb --help
```

---

## 1. Đọc file

### `mb head` — Đọc N dòng đầu tiên

```bash
mb head main.cpp -n 50
mb head src/search.rs --lines 100
mb head src/lib.rs -n 20 --json
```
- `-n` / `--lines`: số dòng (mặc định 50)
- Nếu file có tổng số dòng nhiều hơn N, hiển thị `... (showing first N lines of total)`

### `mb slice` — Đọc khoảng dòng

```bash
mb slice src/search.rs --from 80 --to 160
mb slice main.cpp --from 10 --to 20 --json
mb slice data.bin --from 1 --to 5 --force         # bắt buộc đọc binary
mb slice old.txt --from 1 --to 10 --lossy         # lossy UTF-8
```
- `--from`, `--to`: inclusive
- `--force`: bỏ qua binary check
- `--lossy`: thay ký tự lỗi UTF-8 bằng placeholder

### `mb around` — Đọc quanh một dòng

```bash
mb around src/search.rs --line 137 --context 40
mb around src/eval.rs --line 200 --context 20 --json
```
- `--line`: dòng trung tâm
- `--context`: số dòng context mỗi bên (mặc định 40)
- Dòng target được highlight bằng `>` trong text output
- JSON: field `target: true`

### `mb count` — Đếm dòng/byte/char

```bash
mb count src/search.rs
mb count --glob "**/*.rs"
mb count src/main.rs --chars
mb count src/main.rs --chars --json
```

---

## 2. Tìm kiếm

### `mb grep` — Tìm pattern bằng regex

```bash
# Tìm trong toàn bộ project
mb grep "fn search"

# Tìm trong file cụ thể
mb grep "Protocol::run" main.cpp

# Filter bằng glob
mb grep "timeout" --glob "**/*.rs"

# Không phân biệt hoa/thường
mb grep "move_order" --ignore-case

# Hiển thị context xung quanh
mb grep "evaluate" --context 5

# Chỉ hiện tên file có match
mb grep "TODO" --files-with-matches

# Chỉ đếm số match
mb grep "unwrap" --count

# JSON output
mb grep "fn search" --glob "**/*.rs" --json

# Giới hạn số kết quả
mb grep "loop" --limit 50
```

Text output format: `path:line:column: text`

---

## 3. Project context

### `mb files` — Liệt kê file theo loại

```bash
mb files
mb files --kind rust
mb files --kind cpp
mb files --kind build
mb files --kind logs
mb files --json
```

Phân loại: `rust`, `cpp`, `build`, `logs`, `docs`, `config`, `other`

### `mb context` / `mb ai` — Hiển thị context project

```bash
mb context
mb ai          # alias
mb context --json
```

Output gồm:
- Project type, main language
- Important files (từ `mb.toml`)
- Rules (từ `mb.toml`)
- Các command gợi ý
- Thư mục ignore

---

## 4. Compiler / Diagnostics

### `mb check` — Chạy build check và lưu log

```bash
mb check --fast
mb check --full
mb check --fast --json
```

- `--fast`: `cargo check --message-format=json` (hoặc custom từ mb.toml)
- `--full`: cargo fmt + clippy + test + build (hoặc custom)
- Log lưu vào `.mb/logs/latest-check.jsonl` và `.mb/logs/latest-check.txt`
- Summary lưu vào `.mb/logs/latest-check.summary.json`
- Thoát với exit code 4 nếu có lỗi

### `mb diagnose` — Parse compiler diagnostic

```bash
mb diagnose
mb diagnose .mb/logs/latest-check.jsonl
mb diagnose build.log --kind gcc
mb diagnose build.log --kind msvc
mb diagnose --json
```

- Mặc định đọc `.mb/logs/latest-check.jsonl`
- Mỗi lỗi kèm `suggested_read` `mb around ...`
- Hỗ trợ: cargo JSON, GCC, MSVC
- Sắp xếp: errors trước, warnings sau, theo path/line
- Thoát với exit code 4 nếu có lỗi

---

## 5. Symbols

### `mb symbols` — Trích xuất symbol từ source

```bash
mb symbols
mb symbols --json
```

Hỗ trợ Rust (`fn`, `struct`, `enum`, `trait`, `impl`, `mod`, `type`, `const`, `static`, `macro`) và C++ (`class`, `struct`, `namespace`, `function`, `enum`, `typedef`).

---

## 6. Logs

### `mb logs` — Liệt kê file log gần đây

```bash
mb logs --latest 10
mb logs --latest 5 --json
mb logs --glob "**/*.replay.log"
```

Sắp xếp theo thời gian sửa đổi giảm dần.

---

## 7. Pack

### `mb pack` — Gom context cho AI debug

```bash
mb pack "fix timeout late game"
mb pack --changed
mb pack --symbol negamax
mb pack --json
```

Tự động thu thập:
- Project type, language
- Important files
- Diagnostics mới nhất
- File đã thay đổi (git diff)
- Suggested reads và checks

---

## 8. Cấu hình `mb.toml`

Đặt file `mb.toml` ở gốc project:

```toml
project_type = "mushroom bot contest"
main_language = "Rust"

important_files = [
  "src/search.rs",
  "src/eval.rs",
  "main.cpp"
]

ignore = [
  "target",
  "build",
  "node_modules",
  ".mb"
]

[rules]
items = [
  "Do not allocate inside search hot path.",
  "Always respect strict time limit."
]

[commands]
check_fast = "cargo check --message-format=json"
check_full = "cargo fmt --check && cargo clippy --message-format=json && cargo test"
build = "cargo build --release"
test = "cargo test"
run = "cargo run --release"
```

---

## 9. Global options

```
mb <command> --json      # JSON output
mb <command> --root <DIR> # Chạy từ thư mục khác
```

---

## 10. JSON Output Contract

### Thành công
```json
{
  "ok": true,
  "command": "grep",
  "data": { ... },
  "warnings": [],
  "truncated": false
}
```

### Lỗi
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

### Quy ước
- `path` luôn dùng `/` (kể cả Windows)
- Line number bắt đầu từ 1
- Range inclusive: `from` và `to` đều tính
- `truncated: true` nếu output bị cắt vượt limit

---

## 11. Exit Codes

| Code | Ý nghĩa |
|------|---------|
| 0 | Thành công |
| 1 | Lỗi chung |
| 2 | Argument không hợp lệ |
| 3 | Không tìm thấy match |
| 4 | Compiler thất bại / có lỗi |
| 5 | Parse error |

---

## 12. Ví dụ workflow AI Agent

```bash
# Bước 1: Hiểu project
mb context

# Bước 2: Đọc file quan trọng
mb head src/search.rs -n 100

# Bước 3: Đọc đoạn cụ thể
mb slice src/search.rs --from 250 --to 350

# Bước 4: Tìm pattern
mb grep "timeout" --glob "**/*.rs" --context 3

# Bước 5: Đọc quanh function
mb around src/search/negamax.rs --line 87 --context 40

# Bước 6: Kiểm tra build
mb check --fast

# Bước 7: Đọc lỗi
mb diagnose

# Bước 8: Gom context để debug
mb pack "negamax timeout late game"
```
