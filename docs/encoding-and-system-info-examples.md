# 中文编码和系统信息示例配置

本示例展示如何使用新增的编码支持和系统信息变量。

## 场景 1：处理 GBK 编码的中文文件

适用于处理 Windows 中文环境下的文本文件。

```yaml
watchers:
  - name: chinese-text-processor
    paths:
      - "./chinese-files"
    events: [create, modify]
    handlers:
      - name: gbk-file-handler
        pattern: "**/*.txt"
        actions:
          # 读取 GBK 编码文件并发送到 API
          - type: http
            method: POST
            url: "https://api.example.com/process-text"
            headers:
              Content-Type: "application/json"
              X-Source-Host: "{os_hostname}"
              X-Source-User: "{os_user}"
            body: |
              {
                "file": "{file_name}",
                "path": "{file_path}",
                "content_utf8": "{file_content_utf8}",
                "content_gbk": "{file_content_gbk}",
                "size": {file_size},
                "timestamp": "{timestamp_iso}",
                "source": {
                  "hostname": "{os_hostname}",
                  "user": "{os_user}",
                  "os": "{os_name}",
                  "arch": "{os_arch}"
                }
              }
```

## 场景 2：多编码日志收集

收集不同编码的日志文件到中央服务器。

```yaml
watchers:
  - name: multi-encoding-log-collector
    paths:
      - "./logs"
    events: [create, modify]
    handlers:
      - name: utf8-logs
        pattern: "**/*-utf8.log"
        actions:
          - type: http
            method: POST
            url: "https://logs.example.com/api/ingest"
            body: |
              {
                "source": "{os_hostname}",
                "user": "{os_user}",
                "file": "{file_name}",
                "encoding": "utf-8",
                "content": "{file_content_utf8}",
                "timestamp": "{timestamp_iso}"
              }
      
      - name: gbk-logs
        pattern: "**/*-gbk.log"
        actions:
          - type: http
            method: POST
            url: "https://logs.example.com/api/ingest"
            body: |
              {
                "source": "{os_hostname}",
                "user": "{os_user}",
                "file": "{file_name}",
                "encoding": "gbk",
                "content": "{file_content_gbk}",
                "timestamp": "{timestamp_iso}"
              }
```

## 场景 3：按用户和主机分类的文件组织

根据系统信息自动组织文件。

```yaml
watchers:
  - name: user-host-organizer
    paths:
      - "./shared-files"
    events: [create]
    handlers:
      - name: organize-by-source
        actions:
          # 创建按主机名和用户名组织的目录
          - type: command
            command: "mkdir -p organized/{os_hostname}/{os_user}/{file_dir_name_1}"
          
          # 移动文件到对应目录
          - type: command
            command: "mv {file_path} organized/{os_hostname}/{os_user}/{file_dir_name_1}/{file_name}"
          
          # 记录操作日志
          - type: command
            command: "echo '[{datetime}] Organized file from {os_user}@{os_hostname}: {file_name}' >> organize.log"
```

**目录结构示例**：
```
organized/
  ├── desktop-pc/
  │   ├── john/
  │   │   └── documents/
  │   │       └── report.txt
  │   └── alice/
  │       └── photos/
  │           └── image.jpg
  └── server-01/
      └── admin/
          └── configs/
              └── app.conf
```

## 场景 4：中文文件内容搜索和索引

建立中文文件的全文搜索索引。

```yaml
watchers:
  - name: chinese-text-indexer
    paths:
      - "./documents"
    events: [create, modify]
    handlers:
      - name: index-chinese-files
        pattern: "**/*.{txt,md,doc}"
        actions:
          - type: http
            method: PUT
            url: "https://search.example.com/api/index"
            headers:
              Content-Type: "application/json"
              X-Index-Source: "{os_hostname}"
            body: |
              {
                "id": "{file_hash_sha256}",
                "document": {
                  "filename": "{file_name}",
                  "path": "{file_path}",
                  "size": {file_size},
                  "content": {
                    "utf8": "{file_content_utf8}",
                    "gbk": "{file_content_gbk}",
                    "gb2312": "{file_content_gb2312}"
                  },
                  "metadata": {
                    "indexed_at": "{timestamp_iso}",
                    "source_host": "{os_hostname}",
                    "source_user": "{os_user}",
                    "os": "{os_name}"
                  }
                }
              }
```

## 场景 5：多用户环境的审计日志

记录详细的文件操作审计日志，包含用户和主机信息。

```yaml
watchers:
  - name: multi-user-audit
    paths:
      - "./sensitive-data"
      - "./shared-projects"
    events: [create, modify, delete]
    handlers:
      - name: detailed-audit-logger
        actions:
          # 本地审计日志
          - type: command
            command: |
              echo "{timestamp_iso}|{os_hostname}|{os_user}|{event_type}|{file_path}|{file_size}|{file_hash_sha256}" >> audit-{date}.log
          
          # 发送到 SIEM 系统
          - type: http
            method: POST
            url: "https://siem.example.com/api/events"
            headers:
              Content-Type: "application/json"
              X-API-Key: "{env_SIEM_API_KEY}"
            body: |
              {
                "event_type": "file_system_audit",
                "severity": "info",
                "timestamp": "{timestamp_iso}",
                "source": {
                  "hostname": "{os_hostname}",
                  "user": "{os_user}",
                  "os_name": "{os_name}",
                  "os_family": "{os_family}",
                  "os_arch": "{os_arch}"
                },
                "file": {
                  "action": "{event_type}",
                  "path": "{file_path}",
                  "name": "{file_name}",
                  "size": {file_size},
                  "hash_sha256": "{file_hash_sha256}"
                },
                "handler": {
                  "name": "{handler_name}",
                  "retry_attempt": {retry_attempt}
                }
              }
```

## 场景 6：跨平台文件同步通知

发送包含系统信息的文件同步通知。

```yaml
watchers:
  - name: cross-platform-sync
    paths:
      - "./sync-folder"
    events: [create, modify, delete]
    handlers:
      - name: sync-notification
        actions:
          - type: http
            method: POST
            url: "https://sync.example.com/api/notify"
            body: |
              {
                "action": "{event_type}",
                "file": {
                  "name": "{file_name}",
                  "path": "{file_path}",
                  "size": {file_size},
                  "hash": "{file_hash_sha256}"
                },
                "source": {
                  "hostname": "{os_hostname}",
                  "user": "{os_user}",
                  "platform": {
                    "name": "{os_name}",
                    "family": "{os_family}",
                    "arch": "{os_arch}"
                  }
                },
                "timestamp": "{timestamp_iso}"
              }
```

## 场景 7：编码转换和文件处理

自动检测和转换不同编码的文件。

```yaml
watchers:
  - name: encoding-converter
    paths:
      - "./mixed-encoding"
    events: [create]
    handlers:
      - name: detect-and-convert
        pattern: "**/*.txt"
        actions:
          # 尝试多种编码读取并保存结果
          - type: command
            command: |
              echo "File: {file_name}" >> encoding-report.txt
              echo "UTF-8 Content: {file_content_utf8}" >> encoding-report.txt
              echo "GBK Content: {file_content_gbk}" >> encoding-report.txt
              echo "GB2312 Content: {file_content_gb2312}" >> encoding-report.txt
              echo "---" >> encoding-report.txt
          
          # 发送到编码分析服务
          - type: http
            method: POST
            url: "https://encoding-analyzer.example.com/api/analyze"
            body: |
              {
                "file": "{file_name}",
                "size": {file_size},
                "encodings": {
                  "utf8": "{file_content_utf8}",
                  "gbk": "{file_content_gbk}",
                  "gb2312": "{file_content_gb2312}"
                },
                "source": {
                  "hostname": "{os_hostname}",
                  "user": "{os_user}"
                }
              }
```

## 使用说明

### 编码选择指南

1. **UTF-8** (`{file_content}` 或 `{file_content_utf8}`)
   - 现代文本文件的标准编码
   - 支持所有 Unicode 字符
   - 跨平台兼容性最好

2. **GBK** (`{file_content_gbk}`)
   - Windows 简体中文环境的默认编码
   - 包含所有 GB2312 字符加上扩展字符
   - 适用于处理旧版 Windows 中文文件

3. **GB2312** (`{file_content_gb2312}`)
   - 简体中文国家标准
   - 包含常用简体中文字符
   - 实际使用 GB18030 解码（完全兼容 GB2312）

### 性能考虑

- 编码转换会增加少量开销（通常 < 10ms）
- 只在需要时使用多编码变量
- 对于大文件，建议先检查文件大小
- 编码错误会返回 `[Error: XXX decoding failed]`

### 最佳实践

1. **只使用需要的编码**
   ```yaml
   # ✅ 好：只使用需要的编码
   body: '{"content": "{file_content_gbk}"}'
   
   # ❌ 不好：同时使用多种编码
   body: '{"utf8": "{file_content_utf8}", "gbk": "{file_content_gbk}", "gb2312": "{file_content_gb2312}"}'
   ```

2. **使用系统信息进行分类**
   ```yaml
   # ✅ 好：按主机和用户组织
   command: "mkdir -p backup/{os_hostname}/{os_user} && cp {file_path} backup/{os_hostname}/{os_user}/"
   ```

3. **在审计日志中包含完整上下文**
   ```yaml
   # ✅ 好：完整的审计信息
   command: "echo '{timestamp_iso}|{os_hostname}|{os_user}|{event_type}|{file_path}' >> audit.log"
   ```

## 环境变量

某些场景可能需要设置环境变量：

```bash
# SIEM API 密钥
export SIEM_API_KEY="your-siem-api-key"

# 自定义配置
export BACKUP_ROOT="/mnt/backups"
export SYNC_API_URL="https://sync.example.com"
```

## 故障排除

### 编码问题

如果文件内容显示乱码或出现解码错误：

1. 检查源文件的实际编码
2. 尝试不同的编码变量
3. 查看错误消息（会显示具体失败原因）

### 系统信息变量为空

如果 `{os_hostname}` 或 `{os_user}` 返回 `[Unknown]`：

1. **主机名问题**：
   - 检查系统是否正确配置了主机名
   - Windows: `hostname` 命令
   - Linux/Mac: `hostname` 或 `cat /etc/hostname`

2. **用户名问题**：
   - 检查 `USER` 或 `USERNAME` 环境变量
   - Windows: `echo %USERNAME%`
   - Linux/Mac: `echo $USER`

## 总结

新增的编码支持和系统信息变量使 fs-watcher 能够：

- ✅ 处理多种字符编码的文件（UTF-8, GBK, GB2312）
- ✅ 自动识别文件来源（主机名和用户名）
- ✅ 在多用户、多主机环境中更好地组织和审计文件
- ✅ 支持中文 Windows 环境的文本处理
- ✅ 提供更详细的审计和日志信息
