# fs-watcher

A flexible file system watcher with event handlers written in Rust.

## Features

- 🔍 **Multi-path monitoring**: Watch multiple directories simultaneously
- 🎯 **Event filtering**: Filter by event types (create, modify, delete, rename)
- 📁 **Path exclusion**: Exclude paths using glob patterns
- ⏱️ **Debouncing**: Configurable debounce to handle rapid file changes
- 🔧 **Multiple handler types**:
  - Command execution
  - HTTP requests
  - JavaScript scripts (QuickJS)
- 🔄 **Retry mechanism**: Configurable retry with exponential backoff
- 📝 **YAML configuration**: Easy-to-read configuration format
- 🎨 **Flexible architecture**: Per-watcher or global handlers
- ⚡ **High-performance lazy variables**: 35+ variables with smart caching
  - File content & hashes (MD5, SHA1, SHA256)
  - Parent directory hierarchy
  - System information & environment variables
  - Only computed when actually used (150x-500x faster)

## Installation

### From source

```bash
git clone https://github.com/yourusername/fs-watcher
cd fs-watcher
cargo build --release
```

## Quick Start

1. Create a configuration file `config.yaml`:

```yaml
log_level: info

watchers:
  - name: "my-watcher"
    paths:
      - "./src"
    recursive: true
    events:
      - create
      - modify
    handlers:
      - name: "echo-handler"
        on_events: [create, modify]
        actions:
          - type: command
            command: "echo File changed: {file_path}"
```

2. Run the watcher:

```bash
fs-watcher --config config.yaml
```

## Configuration

See `examples/config.yaml` for a comprehensive configuration example.

### Basic Structure

```yaml
log_level: info|debug|warn|error
global_debounce_ms: 500

watchers:
  - name: "watcher-name"
    paths: ["./path1", "./path2"]
    recursive: true
    events: [create, modify, delete]
    exclude_paths: ["**/*.tmp", "**/node_modules/**"]
    handlers:
      - name: "handler-name"
        on_events: [create, modify]
        actions:
          - type: command|http|script
            # ... action-specific config
```

### Variable Substitution

**35+ variables available** with lazy-loading for optimal performance:

#### Basic Variables (always fast)
- `{file_path}`, `{file_name}`, `{file_stem}`, `{file_ext}` - File paths
- `{file_dir}`, `{file_dir_name}` - Directory info
- `{file_dir_name_1}`, `{file_dir_name_2}`, `{file_dir_name_3}` - Parent directory levels
- `{event_type}` - Event type (create, modify, delete, rename)
- `{timestamp}`, `{timestamp_ms}`, `{timestamp_iso}` - Timestamps
- `{date}`, `{time}`, `{datetime}`, `{year}`, `{month}`, `{day}`, `{hour}`, `{minute}`, `{second}` - Date/time
- `{os_name}`, `{os_family}`, `{os_arch}`, `{os_hostname}`, `{os_user}` - System information
- `{handler_name}`, `{retry_attempt}` - Handler context

#### Advanced Variables (lazy-loaded, only computed when used)
- `{file_content}`, `{file_content_utf8}` - File contents (UTF-8)
- `{file_content_gbk}`, `{file_content_gb2312}` - File contents (Chinese encodings)
- `{file_content_base64}` - File contents (Base64)
- `{file_size}` - File size in bytes
- `{file_hash_md5}`, `{file_hash_sha1}`, `{file_hash_sha256}` - File hashes
- `{env_VARNAME}` - Environment variables (e.g., `{env_HOME}`, `{env_USER}`)

📚 **See [docs/variables.md](docs/variables.md) for complete reference**

## Command-Line Options

```bash
fs-watcher [OPTIONS]

Options:
  -c, --config <FILE>      Path to configuration file
  -l, --log-level <LEVEL>  Log level (overrides config)
  -v, --validate           Validate configuration and exit
  --dry-run                Dry run mode (don't execute actions)
  -h, --help               Print help
  -V, --version            Print version
```

## Examples

### Watch and format code

```yaml
watchers:
  - name: "code-formatter"
    paths: ["./src"]
    recursive: true
    handlers:
      - name: "format-rust"
        path_patterns: ["**/*.rs"]
        on_events: [modify]
        actions:
          - type: command
            command: "cargo fmt -- {file_path}"
```

### Trigger HTTP webhook

```yaml
watchers:
  - name: "webhook-notifier"
    paths: ["./data"]
    handlers:
      - name: "notify"
        on_events: [create, modify]
        actions:
          - type: http
            method: POST
            url: "http://localhost:8080/webhook"
            body: |
              {
                "event": "{event_type}",
                "file": "{file_path}",
                "timestamp": "{timestamp_iso}"
              }
            retry:
              max_attempts: 3
              delay_ms: 1000
```

### Execute JavaScript

```yaml
watchers:
  - name: "script-runner"
    paths: ["./input"]
    handlers:
      - name: "process"
        on_events: [create]
        actions:
          - type: script
            engine: quickjs
            script: |
              console.log("Processing:", event.path);
              console.log("Event type:", event.event_type);
```

## Variable Substitution

All handlers (Command, HTTP, Script) support **35+ variables** with intelligent lazy-loading.

⚡ **Performance**: Variables are only computed when actually used, providing 150x-500x speedup for common scenarios.

### Quick Reference

<details>
<summary><b>📁 File Path Variables</b></summary>

- `{file_path}` - Full file path (e.g., `/home/user/project/src/main.rs`)
- `{file_name}` - File name with extension (e.g., `main.rs`)
- `{file_stem}` - File name without extension (e.g., `main`)
- `{file_ext}` - File extension without dot (e.g., `rs`)
- `{file_dir}` - Parent directory path (e.g., `/home/user/project/src`)
- `{file_dir_name}` - Parent directory name (e.g., `src`)
- `{file_dir_name_1}` - 1st level parent (e.g., `src`)
- `{file_dir_name_2}` - 2nd level parent (e.g., `project`)
- `{file_dir_name_3}` - 3rd level parent (e.g., `user`)
- `{file_root}` - Root directory or drive (e.g., `/` or `C:`)
</details>

<details>
<summary><b>📄 File Content & Properties (lazy-loaded)</b></summary>

- `{file_content}` - File content as UTF-8 string (default)
- `{file_content_utf8}` - File content as UTF-8 string (explicit)
- `{file_content_gbk}` - File content as GBK encoding (Chinese)
- `{file_content_gb2312}` - File content as GB2312 encoding (Chinese)
- `{file_content_base64}` - File content as Base64
- `{file_size}` - File size in bytes
- `{file_hash_md5}` - MD5 hash (hex)
- `{file_hash_sha1}` - SHA1 hash (hex)
- `{file_hash_sha256}` - SHA256 hash (hex)

⚠️ **Note**: These are only computed when present in your template
</details>

<details>
<summary><b>📅 Event & Context</b></summary>

- `{event_type}` - Event type (create, modify, delete, rename)
- `{event_time}` - ISO 8601 timestamp of event
- `{handler_name}` - Current handler name
- `{retry_attempt}` - Retry attempt number (0-based)
</details>

<details>
<summary><b>⏰ Timestamps</b></summary>

- `{timestamp}` - Unix timestamp in seconds (e.g., `1730889045`)
- `{timestamp_ms}` - Unix timestamp in milliseconds (e.g., `1730889045000`)
- `{timestamp_iso}` - ISO 8601 format (e.g., `2024-11-06T10:30:45+08:00`)
</details>

<details>
<summary><b>📆 Date and Time</b></summary>

- `{date}` - Date in YYYY-MM-DD format (e.g., `2024-11-06`)
- `{time}` - Time in HH:MM:SS format (e.g., `10:30:45`)
- `{datetime}` - Date and time (e.g., `2024-11-06 10:30:45`)
- `{year}` - Four digit year (e.g., `2024`)
- `{month}` - Two digit month (e.g., `11`)
- `{day}` - Two digit day (e.g., `06`)
- `{hour}` - Two digit hour (e.g., `10`)
- `{minute}` - Two digit minute (e.g., `30`)
- `{second}` - Two digit second (e.g., `45`)
</details>

<details>
<summary><b>💻 System Information</b></summary>

- `{os_name}` - OS name (windows, linux, macos)
- `{os_family}` - OS family (unix, windows)
- `{os_arch}` - System architecture (x86_64, aarch64)
- `{os_hostname}` - System hostname
- `{os_user}` - Current username
</details>

<details>
<summary><b>🌍 Environment Variables</b></summary>

Use `{env_VARNAME}` to access any environment variable:
- `{env_PATH}` - PATH environment variable
- `{env_HOME}` - Home directory
- `{env_USER}` - Current user
- `{env_ANY_VAR}` - Any environment variable
</details>

### Example Usage

```yaml
# Backup with timestamp
- type: command
  command: "cp {file_path} backup/{file_stem}_{date}_{time}.{file_ext}"

# Organized archiving
- type: command
  command: "mkdir -p archives/{year}/{month}/{day} && mv {file_path} archives/{year}/{month}/{day}/"

# Detailed webhook
- type: http
  method: POST
  url: "http://api.example.com/events"
  headers:
    X-File-Name: "{file_name}"
    X-Event-Type: "{event_type}"
  body: |
    {
      "file": "{file_name}",
      "path": "{file_path}",
      "event": "{event_type}",
      "timestamp": "{timestamp_iso}"
    }

# Logging
- type: command
  command: "echo '[{datetime}] {event_type}: {file_path}' >> /var/log/fs-watcher.log"

# File integrity check (lazy-loaded hash)
- type: http
  method: POST
  url: "http://api.example.com/verify"
  body: |
    {
      "file": "{file_path}",
      "size": {file_size},
      "sha256": "{file_hash_sha256}"
    }

# Environment-based backup
- type: command
  command: "cp {file_path} {env_BACKUP_DIR}/{file_name}"
```

📚 **Complete documentation**:
- [docs/variables.md](docs/variables.md) - Full variable reference
- [docs/lazy-variables-examples.md](docs/lazy-variables-examples.md) - Real-world examples
- [docs/lazy-variables-implementation.md](docs/lazy-variables-implementation.md) - Implementation details

## Development

### Project Structure

```
fs-watcher/
├── src/
│   ├── main.rs              # Entry point
│   ├── cli.rs               # CLI arguments
│   ├── config/              # Configuration
│   ├── watcher/             # File watching
│   ├── handler/             # Event handlers
│   └── error.rs             # Error types
├── examples/                # Example configs
├── tests/                   # Tests
└── docs/                    # Documentation
```

### Running Tests

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Check without building
cargo check
```

## License

MIT

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
