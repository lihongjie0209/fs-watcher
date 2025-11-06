# Changelog

All notable changes to fs-watcher will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **Lazy-loaded Variable System** - Major performance enhancement with 20+ new variables
  - File content variables: `{file_content}`, `{file_content_base64}`
  - **Multi-encoding support**: `{file_content_utf8}`, `{file_content_gbk}`, `{file_content_gb2312}`
  - File hash variables: `{file_hash_md5}`, `{file_hash_sha1}`, `{file_hash_sha256}`
  - File size variable: `{file_size}`
  - Parent directory variables: `{file_dir_name_1}`, `{file_dir_name_2}`, `{file_dir_name_3}`, `{file_root}`
  - Event context variables: `{event_time}`, `{handler_name}`, `{retry_attempt}`
  - System information variables: `{os_name}`, `{os_family}`, `{os_arch}`, **`{os_hostname}`, `{os_user}`**
  - Environment variable support: `{env_VARNAME}` pattern
  
- **Performance Optimization**
  - Lazy evaluation: Variables only computed when present in template
  - Caching mechanism: Same variable computed only once per substitution
  - Performance improvement: 150x-500x faster for common scenarios
  
- **Enhanced ActionContext**
  - Added `handler_name: String` field
  - Added `retry_attempt: u32` field
  
- **New Dependencies**
  - `md5 = "0.7"` - MD5 hash computation
  - `sha1 = "0.10"` - SHA1 hash computation
  - `sha2 = "0.10"` - SHA256 hash computation
  - `base64 = "0.21"` - Base64 encoding
  - `encoding_rs = "0.8"` - Character encoding conversion (GBK, GB2312)
  - `hostname = "0.4"` - System hostname retrieval
  
- **Comprehensive Documentation**
  - Updated variable reference manual with 35+ variables
  - New implementation guide explaining lazy loading architecture
  - New examples document with 7 real-world scenarios
  - Performance impact indicators for all variables

### Changed
- **Variable System Architecture**
  - Refactored to use `VariableResolver` struct with HashMap cache
  - All expensive operations (file I/O, hashing) are now lazy-loaded
  - Error handling returns friendly messages instead of panicking

### Performance
- **Common scenarios** (using basic variables only): < 1ms (150x-500x faster)
- **File content** scenarios: 1-100ms depending on file size
- **File hash** scenarios: 100-500ms depending on file size and algorithm

### Testing
- ✅ All 32 tests passing
- ✅ 15 new variable system tests
- ✅ Full backward compatibility maintained
- ✅ Multi-encoding support tested
- ✅ System information variables tested

### Documentation
- Added `docs/lazy-variables-implementation.md` - Architecture and implementation details
- Added `docs/lazy-variables-examples.md` - Configuration examples and best practices
- Added `docs/lazy-variables-completion.md` - Implementation summary
- Updated `docs/variables.md` - Complete variable reference

## [0.1.0] - Initial Implementation

### Added
- Basic file system watcher functionality
- Command, HTTP, and Script handlers
- Pattern-based file filtering
- Event type filtering (create, modify, delete, rename)
- Retry mechanism with exponential backoff
- Sequential and parallel action execution
- Basic variable substitution (20 variables):
  - File path variables: `{file_path}`, `{file_name}`, `{file_stem}`, `{file_ext}`, `{file_dir}`, `{file_dir_name}`
  - Event variable: `{event_type}`
  - Timestamp variables: `{timestamp}`, `{timestamp_ms}`, `{timestamp_iso}`
  - Date/time variables: `{date}`, `{time}`, `{datetime}`, `{year}`, `{month}`, `{day}`, `{hour}`, `{minute}`, `{second}`
- YAML configuration support
- Comprehensive test suite

[Unreleased]: https://github.com/yourusername/fs-watcher/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/yourusername/fs-watcher/releases/tag/v0.1.0
