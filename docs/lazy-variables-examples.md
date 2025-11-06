# 懒加载变量示例配置

本文件展示如何使用 fs-watcher 的懒加载变量系统。

## 示例 1：文件完整性监控

监控重要文件的哈希值，确保文件完整性。

```yaml
watchers:
  - name: integrity-monitor
    paths:
      - "./critical-files"
    events: [create, modify]
    handlers:
      - name: checksum-verification
        pattern: "**/*.{zip,tar,gz,exe,dll}"
        actions:
          - type: http
            method: POST
            url: "https://api.example.com/integrity/verify"
            headers:
              Content-Type: "application/json"
              Authorization: "Bearer {env_API_TOKEN}"
            body: |
              {
                "file_path": "{file_path}",
                "file_name": "{file_name}",
                "file_size": {file_size},
                "checksums": {
                  "md5": "{file_hash_md5}",
                  "sha1": "{file_hash_sha1}",
                  "sha256": "{file_hash_sha256}"
                },
                "timestamp": "{timestamp_iso}",
                "event": "{event_type}",
                "system": {
                  "os": "{os_name}",
                  "arch": "{os_arch}"
                }
              }
```

**性能说明**：
- 只对匹配 pattern 的文件触发
- 哈希计算只在文件匹配时执行
- 三种哈希一起计算（共享文件读取）

---

## 示例 2：日志文件收集

收集小型日志文件的内容并发送到中央服务器。

```yaml
watchers:
  - name: log-collector
    paths:
      - "./logs"
    events: [create, modify]
    handlers:
      - name: small-log-uploader
        pattern: "**/*.log"
        # 注意：实际使用中应添加文件大小过滤器
        actions:
          - type: http
            method: POST
            url: "https://logs.example.com/api/upload"
            headers:
              Content-Type: "application/json"
              X-Source-Host: "{env_HOSTNAME}"
            body: |
              {
                "log_file": "{file_name}",
                "log_path": "{file_path}",
                "project": "{file_dir_name_2}",
                "environment": "{file_dir_name_1}",
                "content": "{file_content}",
                "content_base64": "{file_content_base64}",
                "size_bytes": {file_size},
                "timestamp": "{timestamp_iso}",
                "date": "{date}",
                "time": "{time}"
              }
```

**性能说明**：
- `file_content` 适合小文件（< 1MB）
- `file_content_base64` 适合需要保持二进制内容的场景
- 大文件应使用文件上传而非内容嵌入

---

## 示例 3：智能文件组织

根据文件类型、日期和项目结构自动组织文件。

```yaml
watchers:
  - name: file-organizer
    paths:
      - "./downloads"
    events: [create]
    handlers:
      - name: organize-by-type-and-date
        actions:
          # 创建目标目录结构
          - type: command
            command: "mkdir -p organized/{file_ext}/{year}/{month}"
          
          # 移动文件并重命名（添加时间戳）
          - type: command
            command: "mv {file_path} organized/{file_ext}/{year}/{month}/{file_stem}_{year}{month}{day}_{hour}{minute}{second}.{file_ext}"
          
          # 记录操作日志
          - type: command
            command: "echo '[{datetime}] {handler_name}: Moved {file_name} to organized/{file_ext}/{year}/{month}/' >> organize.log"
```

**目录结构示例**：
```
organized/
  ├── pdf/
  │   └── 2024/
  │       └── 11/
  │           └── document_20241106_103045.pdf
  ├── jpg/
  │   └── 2024/
  │       └── 11/
  │           └── photo_20241106_143022.jpg
  └── zip/
      └── 2024/
          └── 11/
              └── archive_20241106_161530.zip
```

---

## 示例 4：项目文件备份（多层目录）

根据项目结构（多层父目录）组织备份。

```yaml
watchers:
  - name: project-backup
    paths:
      - "./projects"
    events: [modify, create]
    handlers:
      - name: hierarchical-backup
        pattern: "**/*.{rs,py,js,go,java}"
        actions:
          # 创建层次化备份目录
          - type: command
            command: "mkdir -p backup/{file_dir_name_3}/{file_dir_name_2}/{file_dir_name_1}"
          
          # 备份文件（保留目录结构）
          - type: command
            command: "cp {file_path} backup/{file_dir_name_3}/{file_dir_name_2}/{file_dir_name_1}/{file_stem}_{timestamp}.{file_ext}"
          
          # 记录到项目特定的日志
          - type: command
            command: "echo '[{datetime}] Backup: {file_dir_name_2}/{file_dir_name_1}/{file_name} (hash: {file_hash_sha256})' >> backup/{file_dir_name_3}/backup.log"
```

**路径映射示例**：
```
原始: /home/user/projects/myapp/src/main.rs
      └─────┬─────┘ └──┬──┘ └┬┘ └──┬──┘
       file_root    dir_3  dir_2  dir_1

备份: backup/myapp/src/main_1730889045.rs
```

---

## 示例 5：跨平台构建触发器

根据操作系统触发不同的构建命令。

```yaml
watchers:
  - name: build-trigger
    paths:
      - "./src"
    events: [modify]
    handlers:
      - name: auto-build
        pattern: "**/*.{rs,toml}"
        retry:
          max_attempts: 3
          initial_delay_ms: 1000
        actions:
          # 记录构建尝试
          - type: command
            command: "echo '[{datetime}] {handler_name} attempt {retry_attempt}: Building on {os_name}/{os_arch}' >> build.log"
          
          # 执行构建（使用脚本根据 OS 选择命令）
          - type: script
            engine: bash
            script: |
              echo "Building {file_name} on {os_family}..."
              
              if [ "{os_family}" = "unix" ]; then
                  cargo build --release
              else
                  cargo.exe build --release
              fi
              
              echo "Build completed at {datetime}"
              echo "Changed file: {file_path}"
              echo "File hash: {file_hash_sha256}"
```

---

## 示例 6：开发环境同步

使用环境变量同步文件到不同的开发环境。

```yaml
watchers:
  - name: dev-sync
    paths:
      - "./src"
    events: [create, modify]
    handlers:
      - name: sync-to-dev-server
        pattern: "**/*.{rs,js,py,go}"
        actions:
          # 同步到远程开发服务器
          - type: command
            command: "scp {file_path} {env_DEV_USER}@{env_DEV_HOST}:{env_DEV_PATH}/{file_dir_name_1}/{file_name}"
          
          # 发送通知
          - type: http
            method: POST
            url: "{env_SLACK_WEBHOOK_URL}"
            body: |
              {
                "text": "🔄 File synced to dev server",
                "attachments": [{
                  "color": "good",
                  "fields": [
                    {"title": "File", "value": "{file_name}", "short": true},
                    {"title": "Path", "value": "{file_dir_name_1}", "short": true},
                    {"title": "Size", "value": "{file_size} bytes", "short": true},
                    {"title": "Time", "value": "{time}", "short": true},
                    {"title": "User", "value": "{env_USER}", "short": true},
                    {"title": "Host", "value": "{env_HOSTNAME}", "short": true}
                  ]
                }]
              }
```

**所需环境变量**：
```bash
export DEV_USER="developer"
export DEV_HOST="dev.example.com"
export DEV_PATH="/home/developer/projects"
export SLACK_WEBHOOK_URL="https://hooks.slack.com/services/XXX/YYY/ZZZ"
```

---

## 示例 7：安全审计日志

创建详细的安全审计日志，包含文件哈希和系统信息。

```yaml
watchers:
  - name: security-audit
    paths:
      - "./sensitive-data"
      - "./configs"
    events: [create, modify, delete]
    handlers:
      - name: audit-logger
        actions:
          # 本地审计日志（详细）
          - type: command
            command: |
              echo "{timestamp_iso}|{event_type}|{file_path}|{file_size}|{file_hash_sha256}|{env_USER}|{env_HOSTNAME}|{os_name}" >> audit.log
          
          # 发送到 SIEM 系统
          - type: http
            method: POST
            url: "https://siem.example.com/api/events"
            headers:
              Content-Type: "application/json"
              X-API-Key: "{env_SIEM_API_KEY}"
            body: |
              {
                "event_type": "file_system_change",
                "severity": "info",
                "timestamp": "{timestamp_iso}",
                "details": {
                  "action": "{event_type}",
                  "file": {
                    "path": "{file_path}",
                    "name": "{file_name}",
                    "directory": "{file_dir}",
                    "size": {file_size},
                    "hash_sha256": "{file_hash_sha256}"
                  },
                  "system": {
                    "os": "{os_name}",
                    "os_family": "{os_family}",
                    "arch": "{os_arch}",
                    "user": "{env_USER}",
                    "hostname": "{env_HOSTNAME}"
                  },
                  "handler": {
                    "name": "{handler_name}",
                    "retry_attempt": {retry_attempt}
                  }
                }
              }
```

---

## 性能优化建议

### 1. 使用模式过滤器

```yaml
# ✅ 好：只处理特定文件
handlers:
  - name: checksum-important
    pattern: "**/*.{zip,tar,exe}"  # 限制文件类型
    actions:
      - type: command
        command: "verify {file_path} {file_hash_sha256}"

# ❌ 不好：处理所有文件
handlers:
  - name: checksum-all
    # 没有 pattern，所有文件都会触发
    actions:
      - type: command
        command: "verify {file_path} {file_hash_sha256}"
```

### 2. 避免在高频场景使用昂贵变量

```yaml
# ✅ 好：编译完成后才检查
handlers:
  - name: post-build-check
    pattern: "**/target/release/**"  # 只监控构建输出
    events: [create]
    actions:
      - type: command
        command: "check-binary {file_path} {file_hash_sha256}"

# ❌ 不好：每次源码修改都计算哈希
handlers:
  - name: source-hash
    pattern: "**/*.rs"
    events: [modify]  # 高频事件
    actions:
      - type: command
        command: "echo {file_hash_sha256}"  # 昂贵操作
```

### 3. 大文件使用引用而非内容

```yaml
# ✅ 好：传递文件路径
handlers:
  - name: large-file-handler
    actions:
      - type: http
        method: POST
        url: "https://api.example.com/process"
        body: '{"file_path": "{file_path}", "size": {file_size}}'

# ❌ 不好：嵌入文件内容
handlers:
  - name: large-file-handler
    actions:
      - type: http
        method: POST
        url: "https://api.example.com/process"
        body: '{"content": "{file_content}"}'  # 可能导致内存问题
```

### 4. 合理使用重试机制

```yaml
# ✅ 好：重试日志清晰
handlers:
  - name: reliable-upload
    retry:
      max_attempts: 3
      initial_delay_ms: 1000
    actions:
      - type: command
        command: "echo '[{handler_name}] Attempt {retry_attempt}: Uploading {file_name}' >> upload.log"
      
      - type: http
        method: POST
        url: "https://api.example.com/upload"
        body: '{"file": "{file_path}", "attempt": {retry_attempt}}'
```

---

## 环境变量配置示例

```bash
# 开发环境
export DEV_USER="developer"
export DEV_HOST="dev.example.com"
export DEV_PATH="/opt/projects"

# API 密钥
export API_TOKEN="your-api-token-here"
export SIEM_API_KEY="your-siem-key-here"
export SLACK_WEBHOOK_URL="https://hooks.slack.com/services/XXX/YYY/ZZZ"

# 系统信息（通常已存在）
export USER="$(whoami)"
export HOSTNAME="$(hostname)"

# 备份路径
export BACKUP_DIR="/mnt/backups"
```

---

## 总结

懒加载变量系统提供了：

- ✅ **35+ 变量类型**：覆盖文件、时间、系统、环境等
- ✅ **性能优化**：只计算实际使用的变量
- ✅ **灵活性**：支持复杂的文件组织和工作流
- ✅ **安全性**：支持哈希校验和审计日志
- ✅ **跨平台**：自动适配不同操作系统

记住：**只在需要时使用昂贵的变量（文件内容、哈希等），并使用模式过滤器减少触发频率**。
