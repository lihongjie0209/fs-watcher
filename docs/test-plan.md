# 文件系统监听器测试计划

## 测试策略

### 测试金字塔原则
本项目采用自底向上的测试策略，遵循测试金字塔原则：
- **单元测试 (70-80%)**: 覆盖基础模块和核心逻辑
- **集成测试 (15-20%)**: 测试模块间的交互
- **端到端测试 (5-10%)**: 测试完整的用户场景

### 覆盖率目标
| 模块类型 | 测试覆盖率目标 | 优先级 |
|---------|---------------|--------|
| 核心逻辑模块 (config, filter, debounce, retry) | 90%+ | 最高 |
| 处理器模块 (handler/*) | 85%+ | 高 |
| 监听器模块 (watcher) | 80%+ | 高 |
| 工具和辅助函数 | 80%+ | 中 |
| CLI 接口 | 40-50% | 低 |
| 主入口 (main.rs) | 30-40% | 最低 |

---

## 测试层级

### Level 1: 单元测试 (70-80% 测试量)

#### 1.1 配置模块 (config/) - 覆盖率目标: 95%

**测试文件**: `src/config/tests.rs`

##### 配置解析测试
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_config() {
        // 测试: 解析有效的完整配置
    }

    #[test]
    fn test_parse_minimal_config() {
        // 测试: 解析最小配置（只有必需字段）
    }

    #[test]
    fn test_parse_config_with_defaults() {
        // 测试: 缺失可选字段时使用默认值
    }

    #[test]
    fn test_parse_invalid_config_missing_required_fields() {
        // 测试: 缺失必需字段时返回错误
    }

    #[test]
    fn test_parse_invalid_config_wrong_types() {
        // 测试: 字段类型错误时返回错误
    }

    #[test]
    fn test_parse_invalid_yaml_syntax() {
        // 测试: YAML 语法错误时返回错误
    }
}
```

##### 配置验证测试
```rust
#[test]
fn test_validate_config_valid_paths() {
    // 测试: 验证路径存在性
}

#[test]
fn test_validate_config_invalid_paths() {
    // 测试: 不存在的路径返回错误
}

#[test]
fn test_validate_config_invalid_debounce_value() {
    // 测试: 防抖值超出范围
}

#[test]
fn test_validate_config_invalid_retry_attempts() {
    // 测试: 重试次数无效值
}

#[test]
fn test_validate_config_invalid_event_types() {
    // 测试: 无效的事件类型
}

#[test]
fn test_validate_config_conflicting_settings() {
    // 测试: 冲突的配置项（如同时包含和排除同一事件）
}
```

##### 配置默认值测试
```rust
#[test]
fn test_default_log_level() {
    // 测试: 默认日志级别
}

#[test]
fn test_default_debounce_value() {
    // 测试: 默认防抖时间
}

#[test]
fn test_default_recursive_value() {
    // 测试: 默认递归监听设置
}

#[test]
fn test_default_retry_settings() {
    // 测试: 默认重试配置
}
```

**测试用例数**: ~25-30 个
**预计覆盖率**: 95%+

---

#### 1.2 过滤模块 (watcher/filter.rs) - 覆盖率目标: 95%

**测试文件**: `src/watcher/filter.rs` (内联测试) 或 `tests/filter_tests.rs`

##### 路径过滤测试
```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_filter_exact_path_match() {
        // 测试: 精确路径匹配
    }

    #[test]
    fn test_filter_glob_pattern_wildcard() {
        // 测试: 通配符模式 (*.tmp, *.log)
    }

    #[test]
    fn test_filter_glob_pattern_directory() {
        // 测试: 目录模式 (node_modules/*, .git/*)
    }

    #[test]
    fn test_filter_glob_pattern_recursive() {
        // 测试: 递归模式 (**/target/*, **/build/**)
    }

    #[test]
    fn test_filter_multiple_patterns() {
        // 测试: 多个排除模式
    }

    #[test]
    fn test_filter_case_sensitivity() {
        // 测试: 大小写敏感性 (Windows vs Unix)
    }

    #[test]
    fn test_filter_symlink_paths() {
        // 测试: 符号链接路径处理
    }

    #[test]
    fn test_filter_relative_vs_absolute_paths() {
        // 测试: 相对路径和绝对路径
    }
}
```

##### 事件类型过滤测试
```rust
#[test]
fn test_filter_create_event() {
    // 测试: 过滤创建事件
}

#[test]
fn test_filter_modify_event() {
    // 测试: 过滤修改事件
}

#[test]
fn test_filter_delete_event() {
    // 测试: 过滤删除事件
}

#[test]
fn test_filter_rename_event() {
    // 测试: 过滤重命名事件
}

#[test]
fn test_filter_multiple_event_types() {
    // 测试: 同时过滤多个事件类型
}

#[test]
fn test_exclude_events_takes_precedence() {
    // 测试: 排除事件优先级高于包含事件
}
```

##### 边界情况测试
```rust
#[test]
fn test_filter_empty_exclude_list() {
    // 测试: 空排除列表
}

#[test]
fn test_filter_empty_include_list() {
    // 测试: 空包含列表
}

#[test]
fn test_filter_all_events_excluded() {
    // 测试: 所有事件被排除
}

#[test]
fn test_filter_invalid_glob_pattern() {
    // 测试: 无效的 glob 模式处理
}
```

**测试用例数**: ~20-25 个
**预计覆盖率**: 95%+

---

#### 1.3 防抖动模块 (watcher/debounce.rs) - 覆盖率目标: 90%

**测试文件**: `src/watcher/debounce.rs`

##### 基础防抖测试
```rust
#[tokio::test]
async fn test_debounce_single_event() {
    // 测试: 单个事件立即触发
}

#[tokio::test]
async fn test_debounce_multiple_events_same_path() {
    // 测试: 同一路径的多个事件合并
}

#[tokio::test]
async fn test_debounce_multiple_events_different_paths() {
    // 测试: 不同路径的事件独立处理
}

#[tokio::test]
async fn test_debounce_timing() {
    // 测试: 防抖时间精确性
}

#[tokio::test]
async fn test_debounce_zero_delay() {
    // 测试: 零延迟配置（禁用防抖）
}
```

##### 事件合并测试
```rust
#[tokio::test]
async fn test_debounce_merge_same_event_type() {
    // 测试: 相同事件类型合并
}

#[tokio::test]
async fn test_debounce_keep_different_event_types() {
    // 测试: 不同事件类型保留
}

#[tokio::test]
async fn test_debounce_latest_event_wins() {
    // 测试: 保留最新的事件信息
}
```

##### 并发和性能测试
```rust
#[tokio::test]
async fn test_debounce_concurrent_events() {
    // 测试: 并发事件处理
}

#[tokio::test]
async fn test_debounce_high_frequency_events() {
    // 测试: 高频事件处理（100+ 事件/秒）
}

#[tokio::test]
async fn test_debounce_memory_cleanup() {
    // 测试: 过期事件的内存清理
}
```

**测试用例数**: ~15-20 个
**预计覆盖率**: 90%+

---

#### 1.4 重试模块 (handler/retry.rs) - 覆盖率目标: 95%

**测试文件**: `src/handler/retry.rs`

##### 基础重试逻辑测试
```rust
#[tokio::test]
async fn test_retry_success_on_first_attempt() {
    // 测试: 第一次尝试成功
}

#[tokio::test]
async fn test_retry_success_on_second_attempt() {
    // 测试: 第二次尝试成功
}

#[tokio::test]
async fn test_retry_max_attempts_exceeded() {
    // 测试: 超过最大重试次数
}

#[tokio::test]
async fn test_retry_zero_max_attempts() {
    // 测试: 不重试配置
}
```

##### 重试延迟测试
```rust
#[tokio::test]
async fn test_retry_fixed_delay() {
    // 测试: 固定延迟重试
}

#[tokio::test]
async fn test_retry_exponential_backoff() {
    // 测试: 指数退避重试
}

#[tokio::test]
async fn test_retry_delay_timing_accuracy() {
    // 测试: 延迟时间精确性
}

#[tokio::test]
async fn test_retry_max_delay_cap() {
    // 测试: 最大延迟上限
}
```

##### 错误处理测试
```rust
#[tokio::test]
async fn test_retry_transient_error() {
    // 测试: 瞬态错误重试
}

#[tokio::test]
async fn test_retry_permanent_error() {
    // 测试: 永久性错误不重试
}

#[tokio::test]
async fn test_retry_error_logging() {
    // 测试: 错误日志记录
}
```

**测试用例数**: ~15-18 个
**预计覆盖率**: 95%+

---

#### 1.5 命令执行处理器 (handler/command.rs) - 覆盖率目标: 85%

**测试文件**: `src/handler/command.rs`

##### 命令执行测试
```rust
#[tokio::test]
async fn test_execute_simple_command() {
    // 测试: 执行简单命令 (echo "test")
}

#[tokio::test]
async fn test_execute_command_with_arguments() {
    // 测试: 带参数的命令
}

#[tokio::test]
async fn test_execute_command_with_pipes() {
    // 测试: 管道命令 (ls | grep test)
}

#[tokio::test]
async fn test_execute_nonexistent_command() {
    // 测试: 不存在的命令
}

#[tokio::test]
async fn test_execute_command_timeout() {
    // 测试: 命令超时
}
```

##### 变量替换测试
```rust
#[test]
fn test_variable_substitution_file_path() {
    // 测试: {file_path} 变量替换
}

#[test]
fn test_variable_substitution_event_type() {
    // 测试: {event_type} 变量替换
}

#[test]
fn test_variable_substitution_timestamp() {
    // 测试: {timestamp} 变量替换
}

#[test]
fn test_variable_substitution_multiple_variables() {
    // 测试: 多个变量同时替换
}

#[test]
fn test_variable_substitution_special_characters() {
    // 测试: 路径中的特殊字符转义
}

#[test]
fn test_variable_substitution_missing_variable() {
    // 测试: 未定义的变量处理
}
```

##### 输出处理测试
```rust
#[tokio::test]
async fn test_capture_stdout() {
    // 测试: 捕获标准输出
}

#[tokio::test]
async fn test_capture_stderr() {
    // 测试: 捕获标准错误
}

#[tokio::test]
async fn test_command_exit_code() {
    // 测试: 命令退出码处理
}
```

**测试用例数**: ~18-22 个
**预计覆盖率**: 85%+

---

#### 1.6 HTTP 处理器 (handler/http.rs) - 覆盖率目标: 85%

**测试文件**: `src/handler/http.rs`

##### HTTP 请求测试
```rust
#[tokio::test]
async fn test_http_get_request() {
    // 测试: GET 请求
    // 使用 mock server (wiremock)
}

#[tokio::test]
async fn test_http_post_request() {
    // 测试: POST 请求
}

#[tokio::test]
async fn test_http_put_request() {
    // 测试: PUT 请求
}

#[tokio::test]
async fn test_http_delete_request() {
    // 测试: DELETE 请求
}
```

##### 请求配置测试
```rust
#[tokio::test]
async fn test_http_custom_headers() {
    // 测试: 自定义请求头
}

#[tokio::test]
async fn test_http_json_body() {
    // 测试: JSON 请求体
}

#[tokio::test]
async fn test_http_form_body() {
    // 测试: Form 请求体
}

#[tokio::test]
async fn test_http_timeout() {
    // 测试: 请求超时
}
```

##### 响应处理测试
```rust
#[tokio::test]
async fn test_http_success_response() {
    // 测试: 成功响应 (2xx)
}

#[tokio::test]
async fn test_http_client_error_response() {
    // 测试: 客户端错误 (4xx)
}

#[tokio::test]
async fn test_http_server_error_response() {
    // 测试: 服务器错误 (5xx)
}

#[tokio::test]
async fn test_http_network_error() {
    // 测试: 网络错误
}
```

##### 变量替换测试
```rust
#[test]
fn test_http_url_variable_substitution() {
    // 测试: URL 中的变量替换
}

#[test]
fn test_http_body_variable_substitution() {
    // 测试: 请求体中的变量替换
}

#[test]
fn test_http_header_variable_substitution() {
    // 测试: 请求头中的变量替换
}
```

**测试用例数**: ~18-22 个
**预计覆盖率**: 85%+

---

#### 1.7 JS 脚本处理器 (handler/script.rs) - 覆盖率目标: 80%

**测试文件**: `src/handler/script.rs`

##### 脚本执行测试
```rust
#[test]
fn test_execute_simple_script() {
    // 测试: 执行简单脚本
}

#[test]
fn test_execute_script_with_return_value() {
    // 测试: 脚本返回值
}

#[test]
fn test_execute_script_syntax_error() {
    // 测试: 脚本语法错误
}

#[test]
fn test_execute_script_runtime_error() {
    // 测试: 脚本运行时错误
}

#[test]
fn test_execute_script_timeout() {
    // 测试: 脚本执行超时
}
```

##### 上下文和 API 测试
```rust
#[test]
fn test_script_access_event_object() {
    // 测试: 访问事件对象
}

#[test]
fn test_script_console_log() {
    // 测试: console.log 输出
}

#[test]
fn test_script_access_file_path() {
    // 测试: 访问文件路径信息
}

#[test]
fn test_script_access_event_type() {
    // 测试: 访问事件类型
}
```

##### 安全和隔离测试
```rust
#[test]
fn test_script_sandbox_file_access() {
    // 测试: 沙箱文件访问限制
}

#[test]
fn test_script_sandbox_network_access() {
    // 测试: 沙箱网络访问限制
}

#[test]
fn test_script_memory_limit() {
    // 测试: 内存限制
}
```

**测试用例数**: ~15-18 个
**预计覆盖率**: 80%+

---

### Level 2: 集成测试 (15-20% 测试量)

#### 2.1 监听器集成测试

**测试文件**: `tests/watcher_integration_tests.rs`

```rust
#[tokio::test]
async fn test_watcher_detect_file_creation() {
    // 创建临时目录
    // 启动监听器
    // 创建文件
    // 验证事件被触发
}

#[tokio::test]
async fn test_watcher_detect_file_modification() {
    // 测试文件修改检测
}

#[tokio::test]
async fn test_watcher_detect_file_deletion() {
    // 测试文件删除检测
}

#[tokio::test]
async fn test_watcher_recursive_monitoring() {
    // 测试递归监听
}

#[tokio::test]
async fn test_watcher_exclude_paths() {
    // 测试排除路径功能
}

#[tokio::test]
async fn test_watcher_multiple_paths() {
    // 测试多路径监听
}

#[tokio::test]
async fn test_watcher_with_debounce() {
    // 测试带防抖的监听
}

#[tokio::test]
async fn test_watcher_ignore_initial_events() {
    // 测试忽略初始事件
}
```

**测试用例数**: ~10-12 个

---

#### 2.2 端到端事件处理测试

**测试文件**: `tests/end_to_end_tests.rs`

```rust
#[tokio::test]
async fn test_e2e_file_change_triggers_command() {
    // 测试: 文件变化 -> 命令执行
    // 创建配置
    // 启动监听器
    // 触发文件变化
    // 验证命令被执行
}

#[tokio::test]
async fn test_e2e_file_change_triggers_http_call() {
    // 测试: 文件变化 -> HTTP 调用
    // 使用 mock HTTP server
}

#[tokio::test]
async fn test_e2e_file_change_triggers_script() {
    // 测试: 文件变化 -> JS 脚本执行
}

#[tokio::test]
async fn test_e2e_multiple_handlers() {
    // 测试: 一个事件触发多个处理器
}

#[tokio::test]
async fn test_e2e_handler_with_retry() {
    // 测试: 处理器失败后重试
}

#[tokio::test]
async fn test_e2e_complex_workflow() {
    // 测试: 复杂工作流
    // 多路径、多事件类型、多处理器
}
```

**测试用例数**: ~8-10 个

---

#### 2.3 配置加载集成测试

**测试文件**: `tests/config_integration_tests.rs`

```rust
#[test]
fn test_load_config_from_file() {
    // 测试从文件加载配置
}

#[test]
fn test_config_validation_errors() {
    // 测试配置验证错误
}

#[test]
fn test_config_with_env_variables() {
    // 测试环境变量替换（如果支持）
}
```

**测试用例数**: ~5-6 个

---

### Level 3: 端到端测试 (5-10% 测试量)

#### 3.1 CLI 端到端测试

**测试文件**: `tests/cli_e2e_tests.rs`

```rust
#[test]
fn test_cli_start_with_config() {
    // 测试: 使用配置文件启动
    // 使用 assert_cmd
}

#[test]
fn test_cli_validate_config() {
    // 测试: 验证配置命令
}

#[test]
fn test_cli_invalid_config_path() {
    // 测试: 无效的配置路径
}

#[test]
fn test_cli_help_command() {
    // 测试: 帮助命令输出
}

#[test]
fn test_cli_version_command() {
    // 测试: 版本命令输出
}
```

**测试用例数**: ~5-8 个

---

#### 3.2 实际场景测试

**测试文件**: `tests/real_world_scenarios.rs`

```rust
#[tokio::test]
#[ignore] // 长时间运行的测试
async fn test_scenario_code_backup() {
    // 场景: 代码文件变化自动备份
}

#[tokio::test]
#[ignore]
async fn test_scenario_build_trigger() {
    // 场景: 源码变化触发构建
}

#[tokio::test]
#[ignore]
async fn test_scenario_webhook_notification() {
    // 场景: 文件变化发送 webhook 通知
}
```

**测试用例数**: ~3-5 个

---

## 测试工具和依赖

### 测试依赖
```toml
[dev-dependencies]
# 测试框架
tokio-test = "0.4"

# 临时文件和目录
tempfile = "3.8"

# HTTP Mock
wiremock = "0.5"
mockito = "1.2"

# 断言增强
assert_matches = "1.5"
pretty_assertions = "1.4"

# CLI 测试
assert_cmd = "2.0"
predicates = "3.0"

# 异步测试工具
tokio = { version = "1.35", features = ["test-util", "time"] }
```

---

## 测试执行策略

### 本地开发
```bash
# 运行所有测试
cargo test

# 运行特定模块测试
cargo test config::tests

# 运行单个测试
cargo test test_parse_valid_config

# 显示输出
cargo test -- --nocapture

# 运行集成测试
cargo test --test watcher_integration_tests

# 跳过长时间测试
cargo test -- --skip ignored
```

### 持续集成
```bash
# 运行所有测试（包括忽略的测试）
cargo test -- --include-ignored

# 生成覆盖率报告
cargo tarpaulin --out Html --output-dir coverage
```

---

## 测试数据管理

### 测试文件组织
```
tests/
├── fixtures/               # 测试数据
│   ├── configs/           # 测试配置文件
│   │   ├── valid/
│   │   │   ├── minimal.yaml
│   │   │   ├── complete.yaml
│   │   │   └── with_all_handlers.yaml
│   │   └── invalid/
│   │       ├── missing_fields.yaml
│   │       ├── wrong_types.yaml
│   │       └── syntax_error.yaml
│   ├── scripts/           # 测试脚本
│   │   ├── simple.js
│   │   ├── with_error.js
│   │   └── timeout.js
│   └── test_files/        # 测试用的临时文件
├── helpers/               # 测试辅助函数
│   ├── mod.rs
│   ├── mock_server.rs
│   └── temp_env.rs
└── integration/           # 集成测试
    ├── watcher_integration_tests.rs
    ├── end_to_end_tests.rs
    └── cli_e2e_tests.rs
```

---

## 覆盖率监控

### 覆盖率工具
- **推荐**: `cargo-tarpaulin` 或 `cargo-llvm-cov`
- **CI 集成**: Codecov 或 Coveralls

### 覆盖率报告
```bash
# 生成 HTML 报告
cargo tarpaulin --out Html

# 生成多种格式
cargo tarpaulin --out Xml --out Html --out Json
```

### 覆盖率门槛
- **整体项目**: 75%+
- **核心模块**: 90%+
- **新增代码**: 80%+

---

## 性能测试

### 基准测试
**工具**: `criterion`

```toml
[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }

[[bench]]
name = "debounce_bench"
harness = false
```

### 基准测试用例
```rust
// benches/debounce_bench.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_debounce_high_frequency(c: &mut Criterion) {
    c.bench_function("debounce 1000 events", |b| {
        b.iter(|| {
            // 测试 1000 个事件的防抖处理
        });
    });
}

criterion_group!(benches, bench_debounce_high_frequency);
criterion_main!(benches);
```

---

## 测试最佳实践

### 1. 测试命名规范
- 使用描述性名称: `test_<功能>_<场景>_<预期结果>`
- 示例: `test_filter_glob_pattern_excludes_matched_files`

### 2. 测试组织
- 每个模块的测试放在同一文件的 `tests` 模块中
- 复杂的集成测试放在 `tests/` 目录

### 3. 测试隔离
- 使用临时目录和文件
- 清理测试产生的副作用
- 避免测试间的依赖

### 4. Mock 和 Stub
- 对外部依赖使用 mock
- HTTP 调用使用 mock server
- 文件系统操作使用临时环境

### 5. 异步测试
- 使用 `#[tokio::test]`
- 注意超时设置
- 测试并发场景

---

## 测试里程碑

### Sprint 1: 基础模块测试 (完成 70% 测试)
- ✅ 配置模块完整测试
- ✅ 过滤模块完整测试
- ✅ 防抖动模块完整测试
- ✅ 重试模块完整测试

### Sprint 2: 处理器测试 (完成 90% 测试)
- ✅ 命令处理器测试
- ✅ HTTP 处理器测试
- ✅ JS 脚本处理器测试

### Sprint 3: 集成测试 (完成 100% 测试)
- ✅ 监听器集成测试
- ✅ 端到端测试
- ✅ CLI 测试
- ✅ 性能测试

---

## 总结

### 测试统计预估
| 测试类型 | 测试用例数 | 比例 |
|---------|-----------|------|
| 单元测试 | 130-160 个 | 75% |
| 集成测试 | 25-30 个 | 18% |
| 端到端测试 | 10-15 个 | 7% |
| **总计** | **165-205 个** | **100%** |

### 时间分配
- **单元测试开发**: 与功能开发同步进行
- **集成测试**: 功能完成后 1-2 天
- **端到端测试**: 集成测试后 1 天
- **性能测试**: 功能稳定后 0.5-1 天

### 质量保证
通过这套测试计划，可以确保：
1. **高代码覆盖率**: 核心模块 90%+，整体 75%+
2. **早期发现问题**: 自底向上的测试策略
3. **快速反馈**: 单元测试快速执行
4. **持续保障**: CI/CD 自动化测试
5. **性能监控**: 基准测试追踪性能变化
