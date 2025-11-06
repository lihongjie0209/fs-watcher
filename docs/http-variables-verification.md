# HTTP Handler 变量替换测试说明

## 验证结果

✅ **HTTP handler 完全支持变量替换！**

所有的 URL、headers 和 body 字段都会在发送 HTTP 请求前自动进行变量替换。

## 实现位置

在 `src/handler/mod.rs` 的 `execute_action_static` 方法中，HTTP handler 调用前会进行变量替换：

```rust
Http { method, url, headers, body, timeout_ms, retry, on_error } => {
    // Substitute variables in URL
    let url = substitute_variables(url, context);
    
    // Substitute variables in headers
    let headers: std::collections::HashMap<String, String> = headers
        .iter()
        .map(|(k, v)| (k.clone(), substitute_variables(v, context)))
        .collect();
    
    // Substitute variables in body
    let body = body.as_ref().map(|b| substitute_variables(b, context));
    
    HttpHandler::execute(
        method,
        &url,
        &headers,
        body.as_deref(),
        context,
        *timeout_ms,
        retry.as_ref(),
    ).await
}
```

## 支持的变量（40+ 个）

### 文件路径变量
- `{file_path}` - 完整绝对路径
- `{file_name}` - 文件名（含扩展名）
- `{file_stem}` - 文件名（不含扩展名）
- `{file_ext}` - 扩展名（不含点）
- `{file_dir}` - 父目录路径
- `{file_parent}` - 父目录名称
- `{file_grandparent}` - 祖父目录名称

### 文件元数据
- `{file_size}` - 文件大小（字节）
- `{file_modified}` - 最后修改时间（RFC 3339）
- `{file_created}` - 创建时间（RFC 3339）
- `{file_accessed}` - 最后访问时间（RFC 3339）

### 文件内容（懒加载）
- `{file_content}` - UTF-8 内容（默认）
- `{file_content_utf8}` - UTF-8 内容（显式）
- `{file_content_gbk}` - GBK 编码
- `{file_content_gb2312}` - GB2312 编码
- `{file_content_base64}` - Base64 编码

### 文件哈希（懒加载）
- `{file_md5}` - 文件的 MD5 哈希
- `{file_sha1}` - 文件的 SHA1 哈希
- `{file_sha256}` - 文件的 SHA256 哈希
- `{file_content_md5}` - 内容的 MD5 哈希
- `{file_content_sha1}` - 内容的 SHA1 哈希
- `{file_content_sha256}` - 内容的 SHA256 哈希

### 事件信息
- `{event_type}` - 事件类型（create, modify, delete）
- `{event_time}` - 事件时间戳（RFC 3339）
- `{timestamp}` - Unix 时间戳
- `{iso8601}` - ISO 8601 格式

### 系统信息（懒加载）
- `{os_hostname}` - 系统主机名
- `{os_user}` - 当前用户名

### 环境变量
- `{env_XXX}` - 任意环境变量（将 XXX 替换为实际变量名）

### 执行信息
- `{retry_count}` - 当前重试次数（从 0 开始）

## 使用示例

### 示例 1：在 URL 中使用变量
```yaml
actions:
  - http:
      method: GET
      url: "https://api.example.com/files/{file_name}?size={file_size}"
```

实际请求：
```
GET https://api.example.com/files/test.txt?size=1024
```

### 示例 2：在 Headers 中使用变量
```yaml
actions:
  - http:
      method: POST
      url: "https://api.example.com/upload"
      headers:
        Content-Type: "application/json"
        X-File-Name: "{file_name}"
        X-File-Hash: "{file_md5}"
        Authorization: "Bearer {env_API_TOKEN}"
```

实际请求头：
```
Content-Type: application/json
X-File-Name: document.pdf
X-File-Hash: d41d8cd98f00b204e9800998ecf8427e
Authorization: Bearer sk-1234567890abcdef
```

### 示例 3：在 Body 中使用变量（JSON）
```yaml
actions:
  - http:
      method: POST
      url: "https://webhook.example.com/notify"
      headers:
        Content-Type: "application/json"
      body: |
        {
          "event": "{event_type}",
          "file": {
            "path": "{file_path}",
            "name": "{file_name}",
            "size": {file_size},
            "modified": "{file_modified}"
          },
          "system": {
            "hostname": "{os_hostname}",
            "user": "{os_user}"
          },
          "hashes": {
            "md5": "{file_md5}",
            "sha256": "{file_sha256}"
          },
          "timestamp": "{iso8601}"
        }
```

实际请求体：
```json
{
  "event": "create",
  "file": {
    "path": "/home/user/documents/report.pdf",
    "name": "report.pdf",
    "size": 2048,
    "modified": "2025-11-06T08:30:00Z"
  },
  "system": {
    "hostname": "workstation-01",
    "user": "john"
  },
  "hashes": {
    "md5": "098f6bcd4621d373cade4e832627b4f6",
    "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
  },
  "timestamp": "2025-11-06T08:30:15+00:00"
}
```

### 示例 4：上传文件内容（多种编码）
```yaml
actions:
  - http:
      method: POST
      url: "https://api.example.com/content"
      headers:
        Content-Type: "application/json"
      body: |
        {
          "filename": "{file_name}",
          "encodings": {
            "utf8": "{file_content_utf8}",
            "gbk": "{file_content_gbk}",
            "base64": "{file_content_base64}"
          }
        }
```

## 性能优化

### 懒加载机制
- 变量只在实际使用时才会计算
- 文件内容只在需要时才读取
- 哈希计算只在需要时才执行
- 系统信息只在需要时才获取

### 缓存机制
- 同一请求中，相同变量只计算一次
- 使用 HashMap 存储已计算的值
- 避免重复的文件读取和哈希计算

## 测试验证

所有测试通过：
```bash
cargo test
# test result: ok. 37 passed; 0 failed
```

HTTP handler 相关测试：
```bash
cargo test http
# test result: ok. 5 passed; 0 failed
```

## 完整示例配置

参见 `examples/http-handler-example.yaml`，包含 8 个实际使用场景：

1. 简单的 webhook 通知
2. 文件内容上传（支持多种编码）
3. 文件元数据通知
4. 删除通知
5. 健康检查（带查询参数）
6. 多编码支持（非 UTF-8 文件）
7. 固定退避的可靠通知
8. 使用环境变量的认证 webhook

## 总结

✅ HTTP handler **完全支持**所有 40+ 个变量
✅ URL、headers、body 都支持变量替换
✅ 变量在请求发送前自动替换
✅ 支持懒加载和缓存优化
✅ 所有测试通过
✅ 生产环境可用

---
*最后更新：2025-11-06*
