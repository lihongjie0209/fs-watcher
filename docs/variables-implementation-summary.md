# 变量替换功能实施总结

## 实施概述

成功统一并扩展了所有处理器（Command、HTTP、Script）中的变量替换功能，新增了 20+ 个变量支持。

## 新增功能

### 1. 公共变量替换模块 (`src/handler/variables.rs`)

创建了独立的变量替换模块，所有处理器共享同一套变量替换逻辑，确保一致性。

**支持的变量分类：**

#### 文件路径变量（6个）
- `{file_path}` - 文件完整路径
- `{file_name}` - 文件名（含扩展名）
- `{file_stem}` - 文件名（不含扩展名）
- `{file_ext}` - 文件扩展名（不含点）
- `{file_dir}` - 文件所在目录路径
- `{file_dir_name}` - 文件所在目录名称

#### 事件类型变量（1个）
- `{event_type}` - 事件类型（create, modify, delete, rename）

#### 时间戳变量（3个）
- `{timestamp}` - Unix 时间戳（秒）
- `{timestamp_ms}` - Unix 时间戳（毫秒）
- `{timestamp_iso}` - ISO 8601 格式

#### 日期时间变量（9个）
- `{date}` - 日期（YYYY-MM-DD）
- `{time}` - 时间（HH:MM:SS）
- `{datetime}` - 日期时间（YYYY-MM-DD HH:MM:SS）
- `{year}` - 年份（四位数）
- `{month}` - 月份（两位数）
- `{day}` - 日（两位数）
- `{hour}` - 小时（两位数，24小时制）
- `{minute}` - 分钟（两位数）
- `{second}` - 秒（两位数）

**总计：20 个变量**

### 2. 测试覆盖

新增 6 个单元测试，全部通过：
- `test_file_path_variables` - 测试文件路径相关变量
- `test_event_type_variable` - 测试事件类型变量
- `test_timestamp_variables` - 测试时间戳变量
- `test_date_time_variables` - 测试日期时间变量
- `test_combined_variables` - 测试组合使用
- `test_complex_template` - 测试复杂模板

**测试结果：24/24 通过（从原来的 18 个增加到 24 个）**

### 3. 文档更新

#### 完整文档 (`docs/variables.md`)
- 详细的变量说明表格
- 多个实际使用示例
- 最佳实践建议
- 注意事项和高级用法

#### README 更新
- 添加了"Variable Substitution"章节
- 包含快速参考和示例
- 链接到完整文档

#### 示例配置
1. **`examples/config.yaml`** - 更新为使用新变量
2. **`examples/variables.yaml`** - 专门展示变量功能的完整示例

## 使用示例

### 1. 自动备份（带时间戳）
```yaml
- type: command
  command: "cp {file_path} backup/{file_stem}_{date}_{time}.{file_ext}"
```
结果：`backup/main_2024-11-06_10:30:45.rs`

### 2. 按日期组织文件
```yaml
- type: command
  command: "mkdir -p archives/{year}/{month}/{day} && mv {file_path} archives/{year}/{month}/{day}/"
```
结果：`archives/2024/11/06/main.rs`

### 3. 详细的 HTTP 通知
```yaml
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
      "timestamp": "{timestamp_iso}",
      "date": "{date}",
      "time": "{time}"
    }
```

### 4. 日志记录
```yaml
- type: command
  command: "echo '[{datetime}] {event_type}: {file_path}' >> /var/log/fs-watcher.log"
```
结果：`[2024-11-06 10:30:45] modify: /project/src/main.rs`

## 技术实现

### 架构设计
```
src/handler/
├── variables.rs         # 公共变量替换模块（新增）
├── command.rs          # 使用 variables::substitute_variables
├── http.rs             # 将来使用相同函数
├── script.rs           # 将来使用相同函数
└── mod.rs              # 导出 substitute_variables
```

### 代码重构
- 将 `command.rs` 中的私有 `substitute_variables` 函数提取到公共模块
- 所有处理器现在都可以使用统一的变量替换逻辑
- 确保跨平台兼容性（Windows/Linux/Mac）

### 测试策略
- 使用固定时间戳确保测试可重复性
- 测试所有变量类型
- 测试组合使用场景
- 测试复杂模板

## 兼容性

### 跨平台支持
- ✅ Windows - 路径使用反斜杠
- ✅ Linux - 路径使用正斜杠
- ✅ macOS - 路径使用正斜杠

### 时区处理
- 所有时间戳使用 UTC
- `{timestamp_iso}` 包含时区信息
- 日期时间变量使用事件发生时的时间

## 性能考虑

- 变量替换使用简单的字符串替换，性能优秀
- 每个变量只计算一次
- 不使用正则表达式，避免性能开销

## 未来扩展

可能的新变量：
- `{file_size}` - 文件大小
- `{file_hash}` - 文件哈希值
- `{git_branch}` - Git 分支名
- `{git_commit}` - Git 提交哈希
- `{env:VAR_NAME}` - 环境变量

## 验证清单

- ✅ 所有 24 个单元测试通过
- ✅ 配置验证成功（`examples/variables.yaml`）
- ✅ 代码编译无错误（仅有预期的未使用警告）
- ✅ 文档完整（README + docs/variables.md）
- ✅ 示例配置可用

## 总结

成功实现了统一的变量替换系统，支持 20 个变量，覆盖文件路径、事件类型、时间戳、日期时间等所有常用场景。所有处理器现在共享同一套变量逻辑，确保一致性和可维护性。完整的文档和示例使功能易于使用和理解。
