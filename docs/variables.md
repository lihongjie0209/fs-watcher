# 变量替换参考

所有处理器（Command、HTTP、Script）都支持相同的变量替换功能。您可以在配置中使用以下变量：

## 文件路径相关变量

| 变量 | 说明 | 示例 |
|------|------|------|
| `{file_path}` | 文件完整路径 | `/home/user/project/src/main.rs` |
| `{file_name}` | 文件名（含扩展名） | `main.rs` |
| `{file_stem}` | 文件名（不含扩展名） | `main` |
| `{file_ext}` | 文件扩展名（不含点） | `rs` |
| `{file_dir}` | 文件所在目录路径 | `/home/user/project/src` |
| `{file_dir_name}` | 文件所在目录名称 | `src` |
| `{file_dir_name_1}` | 父目录名称（第1级） | `src` |
| `{file_dir_name_2}` | 父目录名称（第2级） | `project` |
| `{file_dir_name_3}` | 父目录名称（第3级） | `user` |
| `{file_root}` | 根目录/驱动器名称 | `/` 或 `C:` |

## 文件内容与属性（懒加载）⚠️

这些变量只在被使用时才会加载，以避免性能问题。

| 变量 | 说明 | 示例 | 性能影响 |
|------|------|------|----------|
| `{file_content}` | 文件内容（UTF-8字符串，默认编码） | `fn main() { ... }` | 🟡 中等（需读取文件） |
| `{file_content_utf8}` | 文件内容（明确指定UTF-8编码） | `fn main() { ... }` | 🟡 中等（需读取文件） |
| `{file_content_gbk}` | 文件内容（GBK编码，适用于简体中文Windows） | `你好世界` | 🟡 中等（需读取+转码） |
| `{file_content_gb2312}` | 文件内容（GB2312/GB18030编码） | `你好世界` | 🟡 中等（需读取+转码） |
| `{file_content_base64}` | 文件内容（Base64编码） | `Zm4gbWFpbigpIHsgLi4uIH0=` | 🟡 中等（需读取文件） |
| `{file_size}` | 文件大小（字节） | `1024` | 🟢 低 |
| `{file_hash_md5}` | MD5 哈希值 | `5d41402abc4b2a76b9719d911017c592` | 🔴 高（需读取+计算） |
| `{file_hash_sha1}` | SHA1 哈希值 | `aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d` | 🔴 高（需读取+计算） |
| `{file_hash_sha256}` | SHA256 哈希值 | `2c26b46b68ffc68ff99b453c1d30413413422d706...` | 🔴 高（需读取+计算） |

## 事件与上下文变量

| 变量 | 说明 | 示例 |
|------|------|------|
| `{event_type}` | 事件类型（小写） | `create`, `modify`, `delete`, `rename` |
| `{event_time}` | 事件发生时间（ISO 8601） | `2024-11-06T10:30:45+08:00` |
| `{handler_name}` | 当前处理器名称 | `backup-handler` |
| `{retry_attempt}` | 重试次数（从0开始） | `0`, `1`, `2` |

## 时间戳变量

| 变量 | 说明 | 示例 |
|------|------|------|
| `{timestamp}` | Unix 时间戳（秒） | `1730889045` |
| `{timestamp_ms}` | Unix 时间戳（毫秒） | `1730889045000` |
| `{timestamp_iso}` | ISO 8601 格式 | `2024-11-06T10:30:45+08:00` |

## 日期时间变量

| 变量 | 说明 | 示例 |
|------|------|------|
| `{date}` | 日期（YYYY-MM-DD） | `2024-11-06` |
| `{time}` | 时间（HH:MM:SS） | `10:30:45` |
| `{datetime}` | 日期时间（YYYY-MM-DD HH:MM:SS） | `2024-11-06 10:30:45` |
| `{year}` | 年份（四位数） | `2024` |
| `{month}` | 月份（两位数） | `11` |
| `{day}` | 日（两位数） | `06` |
| `{hour}` | 小时（两位数，24小时制） | `10` |
| `{minute}` | 分钟（两位数） | `30` |
| `{second}` | 秒（两位数） | `45` |

## 系统信息变量

| 变量 | 说明 | 示例 |
|------|------|------|
| `{os_name}` | 操作系统名称 | `windows`, `linux`, `macos` |
| `{os_family}` | 操作系统家族 | `unix`, `windows` |
| `{os_arch}` | 系统架构 | `x86_64`, `aarch64` |
| `{os_hostname}` | 主机名 | `my-computer`, `server-01` |
| `{os_user}` | 当前用户名 | `john`, `administrator` |

## 环境变量

使用 `{env_变量名}` 格式访问环境变量：

| 变量 | 说明 | 示例 |
|------|------|------|
| `{env_PATH}` | PATH 环境变量 | `/usr/bin:/usr/local/bin:...` |
| `{env_HOME}` | HOME 环境变量 | `/home/user` |
| `{env_USER}` | USER 环境变量 | `user` |
| `{env_任意变量}` | 任意环境变量 | 根据系统而定 |

## 使用示例

### 1. 命令处理器

```yaml
handlers:
  - name: backup-handler
    actions:
      - type: command
        command: "cp {file_path} backup/{file_stem}_{date}_{time}.{file_ext}"
```

当文件 `/project/src/main.rs` 在 `2024-11-06 10:30:45` 被修改时，执行：
```bash
cp /project/src/main.rs backup/main_2024-11-06_10:30:45.rs
```

### 2. HTTP 处理器

```yaml
handlers:
  - name: webhook-handler
    actions:
      - type: http
        method: POST
        url: "https://api.example.com/webhook"
        body: |
          {
            "file": "{file_name}",
            "path": "{file_path}",
            "event": "{event_type}",
            "timestamp": "{timestamp_iso}",
            "date": "{date}",
            "time": "{time}"
          }
```

发送的 JSON 数据：
```json
{
  "file": "main.rs",
  "path": "/project/src/main.rs",
  "event": "modify",
  "timestamp": "2024-11-06T10:30:45+08:00",
  "date": "2024-11-06",
  "time": "10:30:45"
}
```

### 3. 日志记录

```yaml
handlers:
  - name: log-handler
    actions:
      - type: command
        command: "echo '[{datetime}] {event_type}: {file_path}' >> /var/log/fs-watcher.log"
```

生成日志：
```
[2024-11-06 10:30:45] modify: /project/src/main.rs
```

### 4. 文件备份（按日期组织）

```yaml
handlers:
  - name: organized-backup
    actions:
      - type: command
        command: "mkdir -p backup/{year}/{month}/{day} && cp {file_path} backup/{year}/{month}/{day}/{file_stem}_{hour}{minute}{second}.{file_ext}"
```

创建目录结构：
```
backup/2024/11/06/main_103045.rs
```

### 5. 条件处理（基于扩展名）

```yaml
watchers:
  - name: code-watcher
    paths:
      - "./src"
    events: [create, modify]
    handlers:
      - name: rust-handler
        pattern: "**/*.rs"
        actions:
          - type: command
            command: "rustfmt {file_path}"
      
      - name: python-handler
        pattern: "**/*.py"
        actions:
          - type: command
            command: "black {file_path}"
```

### 6. 通知系统

```yaml
handlers:
  - name: notification
    actions:
      - type: http
        method: POST
        url: "https://notification.example.com/send"
        body: |
          {
            "title": "File {event_type}",
            "message": "File '{file_name}' was {event_type}d in {file_dir_name} at {time}",
            "timestamp": {timestamp_ms}
          }
```

### 7. Git 自动提交

```yaml
handlers:
  - name: auto-commit
    actions:
      - type: command
        command: |
          cd {file_dir} && 
          git add {file_name} && 
          git commit -m "[AUTO] {event_type} {file_name} at {datetime}"
```

## 最佳实践

1. **使用引号**：在 YAML 中使用变量时，建议用引号包裹字符串，特别是包含特殊字符时
   ```yaml
   command: "echo '{file_path}'"  # 推荐
   ```

2. **路径安全**：处理文件路径时，注意空格和特殊字符
   ```yaml
   command: "process \"{file_path}\""  # Windows
   command: 'process "{file_path}"'    # Linux/Mac
   ```

3. **日志时间戳**：使用 `{datetime}` 或 `{timestamp_iso}` 记录日志
   ```yaml
   command: "echo '[{datetime}] Processing {file_name}' >> app.log"
   ```

4. **文件组织**：使用日期变量创建有组织的目录结构
   ```yaml
   command: "mkdir -p archives/{year}/{month} && mv {file_path} archives/{year}/{month}/"
   ```

5. **API 调用**：使用 `{timestamp_iso}` 作为标准时间格式
   ```yaml
   body: '{"timestamp": "{timestamp_iso}", "file": "{file_name}"}'
   ```

## 注意事项

### 基本规则
- 所有变量名都是大小写敏感的，必须使用小写和下划线
- 如果文件没有扩展名，`{file_ext}` 将为空字符串
- 如果文件在根目录，`{file_dir_name}` 可能为空
- 时间戳变量使用事件发生时的时间，而非处理器执行时的时间
- 在 Windows 上使用路径变量时，路径分隔符会是反斜杠（`\`）

### 性能优化（懒加载）⚡

变量系统采用懒加载机制，**只有在模板中实际使用的变量才会被计算**：

- ✅ **轻量变量**（始终可用，性能影响极小）：
  - 文件路径相关：`file_path`, `file_name`, `file_stem`, `file_ext`, `file_dir`, `file_dir_name`
  - 父目录：`file_dir_name_1`, `file_dir_name_2`, `file_dir_name_3`, `file_root`
  - 事件信息：`event_type`, `event_time`
  - 时间戳：`timestamp`, `timestamp_ms`, `timestamp_iso`, `date`, `time`, `datetime`, `year`, `month`, `day`, `hour`, `minute`, `second`
  - 上下文：`handler_name`, `retry_attempt`
  - 系统信息：`os_name`, `os_family`, `os_arch`

- 🟡 **中等开销变量**（需要文件 I/O）：
  - `{file_content}` - 需要读取整个文件
  - `{file_content_base64}` - 需要读取文件并编码
  - `{file_size}` - 需要获取文件元数据

- 🔴 **高开销变量**（需要文件 I/O + CPU 密集型计算）：
  - `{file_hash_md5}` - 需要读取文件并计算 MD5
  - `{file_hash_sha1}` - 需要读取文件并计算 SHA1
  - `{file_hash_sha256}` - 需要读取文件并计算 SHA256

**性能最佳实践**：
1. 仅在需要时使用高开销变量
2. 避免在高频事件处理器中使用哈希变量
3. 对大文件避免使用 `file_content` 变量
4. 变量计算结果会被缓存，同一处理器中多次使用同一变量不会重复计算

**示例**：
```yaml
# ❌ 不好：即使不需要也计算哈希
- type: command
  command: "echo {file_name}"  # 只用了 file_name，但如果之前有其他 action 用了 hash...

# ✅ 好：只在真正需要时使用
- type: http
  method: POST
  url: "https://api.example.com/verify"
  body: '{"file": "{file_name}", "hash": "{file_hash_sha256}"}'  # 只有这个 action 会触发哈希计算
```

## 高级用法

### 组合多个变量

```yaml
command: "backup_{file_stem}_{year}{month}{day}_{hour}{minute}{second}.{file_ext}"
# 结果: backup_main_20241106_103045.rs
```

### 在 URL 中使用变量

```yaml
url: "https://api.example.com/files/{file_stem}/events?type={event_type}&ts={timestamp}"
```

### 在 HTTP 头中使用变量

```yaml
headers:
  X-File-Name: "{file_name}"
  X-Event-Type: "{event_type}"
  X-Timestamp: "{timestamp_iso}"
```

### 使用文件哈希进行完整性检查

```yaml
handlers:
  - name: integrity-check
    actions:
      - type: http
        method: POST
        url: "https://api.example.com/file-integrity"
        body: |
          {
            "file": "{file_path}",
            "size": {file_size},
            "md5": "{file_hash_md5}",
            "sha256": "{file_hash_sha256}",
            "timestamp": "{timestamp_iso}"
          }
```

⚠️ **性能提示**：哈希计算是昂贵的操作，只在真正需要时使用。

### 使用文件内容发送通知

```yaml
handlers:
  - name: content-webhook
    pattern: "**/*.log"
    actions:
      - type: http
        method: POST
        url: "https://webhook.example.com/logs"
        body: |
          {
            "log_file": "{file_name}",
            "content": "{file_content}",
            "content_base64": "{file_content_base64}"
          }
```

⚠️ **注意**：`file_content` 适合小文件，大文件会导致性能问题。

### 根据父目录组织文件

```yaml
handlers:
  - name: organize-by-project
    actions:
      - type: command
        # 将文件移动到按项目名组织的目录
        command: "mkdir -p output/{file_dir_name_2} && cp {file_path} output/{file_dir_name_2}/{file_name}"
```

示例：`/home/user/project/src/main.rs` → `output/project/main.rs`

### 使用环境变量

```yaml
handlers:
  - name: user-specific-backup
    actions:
      - type: command
        command: "cp {file_path} {env_HOME}/backups/{file_dir_name_1}/{file_name}"
```

### 使用主机名和用户名

```yaml
handlers:
  - name: centralized-logging
    actions:
      - type: http
        method: POST
        url: "https://logs.example.com/api/events"
        body: |
          {
            "file": "{file_path}",
            "event": "{event_type}",
            "timestamp": "{timestamp_iso}",
            "source": {
              "hostname": "{os_hostname}",
              "user": "{os_user}",
              "os": "{os_name}"
            }
          }
```

### 读取不同编码的文件

```yaml
handlers:
  - name: chinese-file-processor
    pattern: "**/*.txt"
    actions:
      # 读取 GBK 编码的中文文件（常见于 Windows 中文环境）
      - type: http
        method: POST
        url: "https://api.example.com/process"
        body: |
          {
            "file": "{file_name}",
            "content_utf8": "{file_content}",
            "content_gbk": "{file_content_gbk}",
            "content_gb2312": "{file_content_gb2312}"
          }
```

**编码说明**：
- `{file_content}` 和 `{file_content_utf8}` - 默认 UTF-8 编码，适用于大多数现代文本文件
- `{file_content_gbk}` - GBK 编码，适用于 Windows 简体中文环境的文本文件
- `{file_content_gb2312}` - GB2312/GB18030 编码，兼容更多中文字符

### 条件处理（基于操作系统）

虽然变量本身不支持条件，但可以在脚本中使用：

```yaml
handlers:
  - name: os-specific
    actions:
      - type: script
        engine: bash
        script: |
          if [ "{os_family}" = "unix" ]; then
            chmod +x {file_path}
          fi
```

### 重试日志记录

```yaml
handlers:
  - name: retry-logger
    retry:
      max_attempts: 3
      initial_delay_ms: 1000
    actions:
      - type: command
        command: "echo '[{handler_name}] Attempt {retry_attempt}: {event_type} {file_path}' >> retry.log"
```

输出示例：
```
[retry-logger] Attempt 0: modify /path/to/file.txt
[retry-logger] Attempt 1: modify /path/to/file.txt
```
