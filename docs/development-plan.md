# 文件系统监听器开发计划

## 项目概述
开发一个基于 Rust 的文件系统监听器，支持多路径监听、多事件处理和灵活的配置选项。

---

## 开发阶段

### 阶段 1: 项目初始化与基础架构 (1-2天)

#### 1.1 项目搭建
- [ ] 创建 Cargo 项目结构
- [ ] 配置依赖项
  - `notify` - 文件系统监听
  - `tokio` - 异步运行时
  - `clap` - 命令行解析
  - `serde` + `serde_yaml` - YAML 配置解析
  - `log` + `env_logger` / `tracing` - 日志框架
  - `anyhow` / `thiserror` - 错误处理

#### 1.2 项目目录结构设计
```
fs-watcher/
├── src/
│   ├── main.rs              # 入口文件
│   ├── cli.rs               # 命令行参数定义
│   ├── config/
│   │   ├── mod.rs           # 配置模块
│   │   └── schema.rs        # 配置结构定义
│   ├── watcher/
│   │   ├── mod.rs           # 监听器模块
│   │   ├── debounce.rs      # 防抖动逻辑
│   │   └── filter.rs        # 路径和事件过滤
│   ├── handler/
│   │   ├── mod.rs           # 处理器模块
│   │   ├── command.rs       # 命令行执行
│   │   ├── http.rs          # HTTP 调用
│   │   ├── script.rs        # JS 脚本执行
│   │   └── retry.rs         # 重试机制
│   └── error.rs             # 错误类型定义
├── docs/
│   ├── requirement.md
│   └── development-plan.md
├── examples/
│   └── config.yaml          # 示例配置文件
└── tests/
    └── integration_tests.rs
```

#### 1.3 基础错误处理和日志系统
- [ ] 定义统一的错误类型
- [ ] 配置日志框架（推荐 `tracing`）
- [ ] 实现日志级别配置

---

### 阶段 2: 配置系统实现 (2-3天)

#### 2.1 YAML 配置结构设计

**设计方案**: 支持两种配置模式
1. **全局配置模式**: 所有路径共享相同的处理逻辑
2. **独立配置模式**: 每个路径有独立的处理逻辑（推荐用于复杂场景）

##### 方案一: 独立路径配置（推荐）
每个监听路径独立配置，支持不同的事件处理逻辑：

```yaml
# 全局配置
log_level: info
global_debounce_ms: 500  # 全局默认防抖时间

# 监听任务列表
watchers:
  # 任务1: 监听源代码目录
  - name: "source-code-watcher"
    path: "/path/to/src"
    recursive: true
    ignore_initial: true
    debounce_ms: 300  # 可覆盖全局配置
    
    # 路径级别的排除规则
    exclude_paths:
      - "*.tmp"
      - "**/target/**"
      - "**/.git/**"
    
    # 监听的事件类型
    events:
      - create
      - modify
      - delete
    
    # 排除的事件类型
    exclude_events: []
    
    # 该路径的处理器
    handlers:
      - name: "code-backup"
        on_events: [create, modify]
        actions:
          - type: command
            command: "cp {file_path} /backup/src/"
            retry:
              max_attempts: 3
              delay_ms: 1000
      
      - name: "trigger-build"
        on_events: [modify]
        actions:
          - type: command
            command: "cargo build"
            timeout_ms: 30000
          
          - type: http
            method: POST
            url: "http://localhost:8080/build/notify"
            headers:
              Content-Type: "application/json"
            body: |
              {
                "event": "{event_type}",
                "file": "{file_path}",
                "timestamp": "{timestamp}"
              }

  # 任务2: 监听配置文件目录
  - name: "config-watcher"
    path: "/path/to/config"
    recursive: false
    ignore_initial: false
    
    events:
      - modify
    
    handlers:
      - name: "config-reload"
        on_events: [modify]
        actions:
          - type: http
            method: POST
            url: "http://localhost:8080/reload"
            
          - type: script
            engine: quickjs
            script: |
              console.log("Config file changed:", event.path);
              // 执行配置验证逻辑
              if (event.path.endsWith('.yaml')) {
                console.log("YAML config updated");
              }
  
  # 任务3: 监听文档目录
  - name: "docs-watcher"
    path: "/path/to/docs"
    recursive: true
    
    exclude_paths:
      - "**/.obsidian/**"
      - "**/node_modules/**"
    
    events:
      - create
      - modify
    
    handlers:
      - name: "docs-sync"
        on_events: [create, modify]
        actions:
          - type: command
            command: "rsync -av {file_path} remote:/docs/"
          
          - type: http
            method: POST
            url: "http://docs-server/webhook"
            body: '{"file": "{file_path}", "action": "sync"}'
```

##### 方案二: 全局配置 + 路径模式匹配
适合处理逻辑相似但需要路径区分的场景：

```yaml
log_level: info

# 全局监听配置
watcher:
  debounce_ms: 500
  
  # 监听的所有路径
  paths:
    - path: "/path/to/src"
      recursive: true
      ignore_initial: true
    
    - path: "/path/to/config"
      recursive: false
      ignore_initial: false
    
    - path: "/path/to/docs"
      recursive: true
  
  # 全局排除规则
  exclude_paths:
    - "*.tmp"
    - "**/.git/**"
    - "**/node_modules/**"
  
  # 全局事件配置
  events:
    - create
    - modify
    - delete

# 处理器（带路径匹配）
handlers:
  # 处理器1: 只处理 src 目录
  - name: "source-code-handler"
    path_patterns:
      - "/path/to/src/**"
      - "*.rs"
      - "*.toml"
    on_events: [create, modify]
    actions:
      - type: command
        command: "cargo fmt {file_path}"
      
      - type: command
        command: "cargo clippy"
        on_error: continue  # 错误时继续

  # 处理器2: 只处理配置文件
  - name: "config-handler"
    path_patterns:
      - "/path/to/config/**/*.yaml"
      - "/path/to/config/**/*.json"
    on_events: [modify]
    actions:
      - type: http
        method: POST
        url: "http://localhost:8080/config/reload"
      
      - type: script
        engine: quickjs
        script: |
          // 验证配置文件
          console.log("Validating config:", event.path);

  # 处理器3: 处理文档
  - name: "docs-handler"
    path_patterns:
      - "/path/to/docs/**/*.md"
    on_events: [create, modify]
    actions:
      - type: command
        command: "markdown-lint {file_path}"
```

##### 方案三: 混合模式（最灵活）
结合方案一和方案二的优点：

```yaml
log_level: info

# 全局默认配置
defaults:
  debounce_ms: 500
  recursive: true
  ignore_initial: true

# 独立的监听任务
watchers:
  - name: "app-watcher"
    paths:  # 支持多个路径共享配置
      - "/path/to/src"
      - "/path/to/lib"
    
    recursive: true
    debounce_ms: 300
    
    exclude_paths:
      - "**/target/**"
    
    events: [create, modify]
    
    # 该任务组的处理器（支持路径模式细分）
    handlers:
      - name: "rust-files"
        path_patterns: ["**/*.rs"]  # 只处理 .rs 文件
        on_events: [modify]
        actions:
          - type: command
            command: "cargo fmt {file_path}"
      
      - name: "cargo-toml"
        path_patterns: ["**/Cargo.toml"]
        on_events: [modify]
        actions:
          - type: command
            command: "cargo check"

  - name: "config-watcher"
    paths: ["/path/to/config"]
    recursive: false
    events: [modify]
    
    handlers:
      - name: "reload"
        actions:
          - type: http
            method: POST
            url: "http://localhost:8080/reload"

# 全局处理器（应用于所有路径）
global_handlers:
  - name: "error-notification"
    on_events: [delete]
    actions:
      - type: http
        method: POST
        url: "http://localhost:8080/alert"
        body: '{"message": "File deleted: {file_path}"}'
```

##### 配置项详细说明

**路径配置项**:
- `path`: 监听路径（必需）
- `recursive`: 是否递归监听子目录（默认: true）
- `ignore_initial`: 是否忽略启动时的初始事件（默认: true）
- `debounce_ms`: 防抖时间毫秒数（默认: 500）
- `exclude_paths`: 排除路径模式列表（支持 glob）

**事件配置项**:
- `events`: 监听的事件类型（create, modify, delete, rename）
- `exclude_events`: 排除的事件类型

**处理器配置项**:
- `name`: 处理器名称（用于日志）
- `path_patterns`: 路径匹配模式（可选，用于细分）
- `on_events`: 触发的事件类型
- `actions`: 动作列表
- `parallel`: 是否并行执行（默认: false）

**动作配置项**:
- `type`: command | http | script
- `retry`: 重试配置
  - `max_attempts`: 最大重试次数
  - `delay_ms`: 重试延迟
  - `backoff`: 退避策略（fixed | exponential）
- `timeout_ms`: 超时时间
- `on_error`: 错误处理（fail | continue | retry）

**变量替换**:
- `{file_path}`: 文件完整路径
- `{file_name}`: 文件名
- `{file_dir}`: 文件所在目录
- `{event_type}`: 事件类型
- `{timestamp}`: 时间戳
- `{timestamp_iso}`: ISO 格式时间戳
```

#### 2.2 配置解析实现
- [ ] 定义配置结构体（使用 `serde`）
- [ ] 实现配置文件加载和验证
- [ ] 实现配置默认值
- [ ] 添加配置验证逻辑（路径存在性、参数合法性等）

---

### 阶段 3: 命令行接口实现 (1天)

#### 3.1 CLI 参数定义
- [ ] 使用 `clap` 定义命令行参数
  - `--config` / `-c`: 配置文件路径
  - `--log-level` / `-l`: 日志级别
  - `--dry-run`: 测试模式（不执行实际操作）
  - `--validate`: 仅验证配置文件

#### 3.2 示例命令
```bash
# 启动监听器
fs-watcher --config config.yaml

# 验证配置
fs-watcher --config config.yaml --validate

# 调试模式
fs-watcher --config config.yaml --log-level debug
```

---

### 阶段 4: 文件系统监听核心功能 (3-4天)

#### 4.1 基础监听器实现
- [ ] 使用 `notify` 创建文件监听器
- [ ] 实现多路径监听
- [ ] 实现递归监听控制
- [ ] 实现忽略初始事件功能

#### 4.2 事件过滤
- [ ] 实现事件类型过滤（监听指定事件）
- [ ] 实现路径排除功能（支持 glob 模式）
- [ ] 实现排除事件功能

#### 4.3 防抖动实现
- [ ] 实现事件防抖动逻辑
- [ ] 支持可配置的防抖时间
- [ ] 处理连续相同事件的合并

#### 4.4 异步事件处理
- [ ] 使用 `tokio` 实现异步事件处理
- [ ] 实现事件队列管理
- [ ] 确保事件处理不阻塞监听

---

### 阶段 5: 事件处理器实现 (4-5天)

#### 5.1 命令行执行处理器
- [ ] 实现命令执行功能
- [ ] 支持变量替换（`{file_path}`, `{event_type}`, `{timestamp}` 等）
- [ ] 捕获命令输出和错误
- [ ] 实现超时控制

#### 5.2 HTTP 调用处理器
- [ ] 使用 `reqwest` 实现 HTTP 客户端
- [ ] 支持 GET/POST/PUT/DELETE 等方法
- [ ] 支持请求头和请求体配置
- [ ] 支持变量替换
- [ ] 实现超时控制

#### 5.3 JS 脚本执行处理器
- [ ] 集成 QuickJS 引擎（使用 `rquickjs` 或 `quick-js`）
- [ ] 实现脚本上下文和 API
  - 提供事件信息对象
  - 提供 console.log 等调试功能
  - 提供文件操作 API（可选）
- [ ] 错误处理和脚本沙箱

#### 5.4 重试机制
- [ ] 实现通用重试逻辑
- [ ] 支持配置重试次数
- [ ] 支持配置重试延迟（固定延迟、指数退避）
- [ ] 记录重试日志

#### 5.5 多处理器支持
- [ ] 支持一个事件触发多个处理器
- [ ] 实现处理器的并行/串行执行（可配置）
- [ ] 处理器错误隔离（一个失败不影响其他）

---

### 阶段 6: 测试 (2-3天)

#### 6.1 单元测试
- [ ] 配置解析测试
- [ ] 事件过滤测试
- [ ] 防抖动逻辑测试
- [ ] 重试机制测试
- [ ] 各个处理器单元测试

#### 6.2 集成测试
- [ ] 创建测试文件系统
- [ ] 测试文件创建/修改/删除事件
- [ ] 测试多路径监听
- [ ] 测试排除路径和事件
- [ ] 测试完整的事件处理流程

#### 6.3 性能测试
- [ ] 大量文件变化场景测试
- [ ] 防抖动性能测试
- [ ] 内存使用测试

---

### 阶段 7: 文档和示例 (1-2天)

#### 7.1 用户文档
- [ ] README.md（项目介绍、快速开始）
- [ ] 配置文件完整说明
- [ ] CLI 参数说明
- [ ] 常见问题 FAQ

#### 7.2 示例配置
- [ ] 基础监听示例
- [ ] 命令执行示例
- [ ] HTTP 调用示例
- [ ] JS 脚本示例
- [ ] 复杂场景示例

#### 7.3 代码文档
- [ ] 添加模块和函数的文档注释
- [ ] 生成 API 文档（`cargo doc`）

---

### 阶段 8: 优化和发布准备 (1-2天)

#### 8.1 性能优化
- [ ] 优化事件处理性能
- [ ] 优化内存使用
- [ ] 减少不必要的文件系统操作

#### 8.2 错误处理完善
- [ ] 确保所有错误都有清晰的提示
- [ ] 添加错误恢复机制
- [ ] 优化日志输出

#### 8.3 发布准备
- [ ] 完善 Cargo.toml 元数据
- [ ] 添加 LICENSE
- [ ] 准备发布说明
- [ ] 跨平台测试（Windows/Linux/macOS）

---

## 技术难点与解决方案

### 1. 防抖动实现
**难点**: 短时间内大量文件变化事件
**方案**: 使用 `tokio::time::sleep` + HashMap 缓存最近事件，延迟处理

### 2. QuickJS 集成
**难点**: Rust 与 JS 引擎的互操作
**方案**: 使用 `rquickjs` crate，提供安全的绑定和上下文管理

### 3. 重试机制
**难点**: 处理器失败后的智能重试
**方案**: 实现指数退避算法，记录重试状态

### 4. 异步事件处理
**难点**: 保证事件处理不阻塞监听器
**方案**: 使用 `tokio::spawn` 异步处理事件，使用 channel 解耦

### 5. 路径排除模式匹配
**难点**: 支持 glob 模式的路径匹配
**方案**: 使用 `globset` crate 实现高效的 glob 匹配

---

## 依赖清单

### 核心依赖
```toml
[dependencies]
# 异步运行时
tokio = { version = "1.35", features = ["full"] }

# 文件系统监听
notify = { version = "6.1", features = ["macos_kqueue"] }

# 命令行解析
clap = { version = "4.4", features = ["derive"] }

# 配置解析
serde = { version = "1.0", features = ["derive"] }
serde_yaml = "0.9"

# 日志
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

# 错误处理
anyhow = "1.0"
thiserror = "1.0"

# HTTP 客户端
reqwest = { version = "0.11", features = ["json"] }

# JS 引擎
rquickjs = { version = "0.4", features = ["tokio"] }

# 路径匹配
globset = "0.4"

# 时间处理
chrono = "0.4"
```

---

## 时间估算

| 阶段 | 任务 | 预计时间 |
|------|------|---------|
| 1 | 项目初始化与基础架构 | 1-2 天 |
| 2 | 配置系统实现 | 2-3 天 |
| 3 | 命令行接口实现 | 1 天 |
| 4 | 文件系统监听核心功能 | 3-4 天 |
| 5 | 事件处理器实现 | 4-5 天 |
| 6 | 测试 | 2-3 天 |
| 7 | 文档和示例 | 1-2 天 |
| 8 | 优化和发布准备 | 1-2 天 |
| **总计** | | **15-22 天** |

---

## 里程碑

### Milestone 1: MVP (最小可行产品) - 8-10 天
- ✅ 基础监听功能
- ✅ YAML 配置
- ✅ 命令行执行处理器
- ✅ 基础日志

### Milestone 2: 完整功能 - 15-18 天
- ✅ 所有处理器（命令、HTTP、JS）
- ✅ 完整的过滤和防抖功能
- ✅ 重试机制
- ✅ 基础测试

### Milestone 3: 生产就绪 - 20-22 天
- ✅ 完整测试覆盖
- ✅ 完善文档
- ✅ 性能优化
- ✅ 跨平台支持

---

## 后续扩展计划

### 潜在功能
- [ ] Web UI 管理界面
- [ ] 分布式监听（多机协同）
- [ ] 支持更多脚本语言（Python、Lua）
- [ ] 支持数据库操作处理器
- [ ] 支持消息队列集成（Kafka、RabbitMQ）
- [ ] 支持规则热重载
- [ ] 性能监控和统计
- [ ] Docker 镜像发布

---

## 开发建议

1. **优先实现 MVP**: 先实现基础功能，确保核心流程可用
2. **增量开发**: 每个阶段完成后进行测试和验证
3. **代码质量**: 遵循 Rust 最佳实践，使用 `clippy` 和 `rustfmt`
4. **文档同步**: 开发过程中同步更新文档
5. **版本控制**: 使用 Git 进行版本管理，合理使用分支
6. **持续集成**: 配置 CI/CD 自动化测试和构建

---

## 风险和挑战

### 技术风险
- QuickJS Rust 绑定的稳定性和性能
- 跨平台文件系统事件差异
- 大量文件变化时的性能问题

### 缓解措施
- 充分测试 QuickJS 集成，准备备选方案
- 在多个操作系统上进行充分测试
- 实现性能监控和优化机制

---

## 总结

这个开发计划提供了一个清晰的路线图，从项目初始化到生产就绪。建议按照阶段顺序开发，优先实现 MVP，然后逐步添加高级功能。整个项目预计需要 3-4 周完成基础版本，后续可根据实际需求进行功能扩展。
