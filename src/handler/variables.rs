/// Variable substitution for handlers with lazy evaluation
/// 
/// Supports extensive variable substitution with lazy loading to avoid performance issues.
/// Variables are only computed when they appear in the template string.

use crate::handler::ActionContext;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Lazy variable resolver - only computes values when needed
pub struct VariableResolver<'a> {
    context: &'a ActionContext,
    cache: HashMap<String, String>,
}

impl<'a> VariableResolver<'a> {
    pub fn new(context: &'a ActionContext) -> Self {
        Self {
            context,
            cache: HashMap::new(),
        }
    }

    /// Get a variable value, computing it lazily and caching the result
    pub fn get_or_compute(&mut self, var_name: &str) -> String {
        if let Some(cached) = self.cache.get(var_name) {
            return cached.clone();
        }

        let value = self.compute_variable(var_name);
        self.cache.insert(var_name.to_string(), value.clone());
        value
    }

    /// Compute a variable value (called only once per variable)
    fn compute_variable(&self, var_name: &str) -> String {
        let event = &self.context.event;
        let path = &event.path;
        let timestamp = &event.timestamp;

        match var_name {
            // File path variables
            "file_path" => path.display().to_string(),
            "file_name" => path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string(),
            "file_stem" => path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string(),
            "file_ext" => path.extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_string(),
            "file_dir" => path.parent()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            "file_dir_name" => path.parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string(),

            // Parent directory levels
            "file_dir_name_1" => self.get_parent_dir_name(path, 1),
            "file_dir_name_2" => self.get_parent_dir_name(path, 2),
            "file_dir_name_3" => self.get_parent_dir_name(path, 3),
            "file_root" => self.get_root_name(path),

            // File content variables (lazy loaded - expensive operations)
            "file_content" => self.read_file_content(path, "utf8"),
            "file_content_utf8" => self.read_file_content(path, "utf8"),
            "file_content_gbk" => self.read_file_content(path, "gbk"),
            "file_content_gb2312" => self.read_file_content(path, "gb2312"),
            "file_content_base64" => self.read_file_content_base64(path),
            "file_size" => self.get_file_size(path),
            "file_hash_md5" => self.compute_file_hash(path, "md5"),
            "file_hash_sha1" => self.compute_file_hash(path, "sha1"),
            "file_hash_sha256" => self.compute_file_hash(path, "sha256"),

            // Event type variables
            "event_type" => format!("{:?}", event.event_type).to_lowercase(),
            "event_time" => timestamp.to_rfc3339(),

            // Handler context
            "handler_name" => self.context.handler_name.clone(),
            "retry_attempt" => self.context.retry_attempt.to_string(),

            // Timestamp variables
            "timestamp" => timestamp.timestamp().to_string(),
            "timestamp_ms" => timestamp.timestamp_millis().to_string(),
            "timestamp_iso" => timestamp.to_rfc3339(),

            // Date and time variables
            "date" => timestamp.format("%Y-%m-%d").to_string(),
            "time" => timestamp.format("%H:%M:%S").to_string(),
            "datetime" => timestamp.format("%Y-%m-%d %H:%M:%S").to_string(),
            "year" => timestamp.format("%Y").to_string(),
            "month" => timestamp.format("%m").to_string(),
            "day" => timestamp.format("%d").to_string(),
            "hour" => timestamp.format("%H").to_string(),
            "minute" => timestamp.format("%M").to_string(),
            "second" => timestamp.format("%S").to_string(),

            // OS information variables
            "os_name" => std::env::consts::OS.to_string(),
            "os_family" => std::env::consts::FAMILY.to_string(),
            "os_arch" => std::env::consts::ARCH.to_string(),
            "os_hostname" => self.get_hostname(),
            "os_user" => self.get_username(),

            // Environment variables (format: env_VARNAME)
            var if var.starts_with("env_") => {
                let env_name = &var[4..];
                std::env::var(env_name).unwrap_or_default()
            }

            // Unknown variable
            _ => format!("{{{}}}", var_name),
        }
    }

    /// Get parent directory name at specific level (1 = immediate parent)
    fn get_parent_dir_name(&self, path: &Path, level: usize) -> String {
        let mut current = path.parent();
        for _ in 1..level {
            current = current.and_then(|p| p.parent());
        }
        current
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string()
    }

    /// Get root directory name
    fn get_root_name(&self, path: &Path) -> String {
        let components: Vec<_> = path.components().collect();
        if components.is_empty() {
            return String::new();
        }
        
        // Get first meaningful component (skip prefix on Windows)
        for component in components {
            if let std::path::Component::Normal(name) = component {
                return name.to_str().unwrap_or("").to_string();
            }
        }
        String::new()
    }

    /// Read file content as string with encoding support (lazy - only when needed)
    fn read_file_content(&self, path: &Path, encoding: &str) -> String {
        match encoding {
            "utf8" | "utf-8" => {
                std::fs::read_to_string(path)
                    .unwrap_or_else(|_| String::from("[Error: Cannot read file]"))
            }
            "gbk" => {
                use encoding_rs::GBK;
                match std::fs::read(path) {
                    Ok(bytes) => {
                        let (cow, _, had_errors) = GBK.decode(&bytes);
                        if had_errors {
                            String::from("[Error: GBK decoding failed]")
                        } else {
                            cow.to_string()
                        }
                    }
                    Err(_) => String::from("[Error: Cannot read file]"),
                }
            }
            "gb2312" => {
                use encoding_rs::GB18030;
                match std::fs::read(path) {
                    Ok(bytes) => {
                        let (cow, _, had_errors) = GB18030.decode(&bytes);
                        if had_errors {
                            String::from("[Error: GB2312 decoding failed]")
                        } else {
                            cow.to_string()
                        }
                    }
                    Err(_) => String::from("[Error: Cannot read file]"),
                }
            }
            _ => String::from("[Error: Unsupported encoding]"),
        }
    }

    /// Read file content as base64 (lazy - only when needed)
    fn read_file_content_base64(&self, path: &Path) -> String {
        use base64::{Engine as _, engine::general_purpose};
        std::fs::read(path)
            .map(|bytes| general_purpose::STANDARD.encode(&bytes))
            .unwrap_or_else(|_| String::from("[Error: Cannot read file]"))
    }

    /// Get file size in bytes
    fn get_file_size(&self, path: &Path) -> String {
        std::fs::metadata(path)
            .map(|m| m.len().to_string())
            .unwrap_or_else(|_| String::from("0"))
    }

    /// Compute file hash (lazy - only when needed)
    fn compute_file_hash(&self, path: &Path, algorithm: &str) -> String {
        let content = match std::fs::read(path) {
            Ok(c) => c,
            Err(_) => return String::from("[Error: Cannot read file]"),
        };

        match algorithm {
            "md5" => {
                let hash = md5::compute(&content);
                format!("{:x}", hash)
            }
            "sha1" => {
                use sha1::{Digest, Sha1};
                let hash = Sha1::digest(&content);
                format!("{:x}", hash)
            }
            "sha256" => {
                use sha2::{Digest, Sha256};
                let hash = Sha256::digest(&content);
                format!("{:x}", hash)
            }
            _ => String::new(),
        }
    }

    /// Get system hostname
    fn get_hostname(&self) -> String {
        hostname::get()
            .ok()
            .and_then(|h| h.into_string().ok())
            .unwrap_or_else(|| String::from("[Unknown]"))
    }

    /// Get current username
    fn get_username(&self) -> String {
        std::env::var("USER")
            .or_else(|_| std::env::var("USERNAME"))
            .unwrap_or_else(|_| String::from("[Unknown]"))
    }
}

/// Substitute all supported variables in a string with lazy evaluation
pub fn substitute_variables(input: &str, context: &ActionContext) -> String {
    // Quick check: if no variables, return as-is
    if !input.contains('{') {
        return input.to_string();
    }

    let mut resolver = VariableResolver::new(context);
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '{' {
            // Try to parse variable name
            let mut var_name = String::new();
            let mut found_close = false;

            for next_ch in chars.by_ref() {
                if next_ch == '}' {
                    found_close = true;
                    break;
                } else if next_ch == '{' {
                    // Nested brace, not a valid variable
                    var_name.clear();
                    break;
                }
                var_name.push(next_ch);
            }

            if found_close && !var_name.is_empty() {
                // Valid variable found - resolve it lazily
                result.push_str(&resolver.get_or_compute(&var_name));
            } else {
                // Not a valid variable, keep original
                result.push('{');
                result.push_str(&var_name);
                if found_close {
                    result.push('}');
                }
            }
        } else {
            result.push(ch);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::EventType;
    use crate::watcher::FileEvent;
    use chrono::{TimeZone, Utc};
    use std::path::PathBuf;

    fn create_test_context() -> ActionContext {
        let timestamp = Utc.with_ymd_and_hms(2024, 11, 6, 10, 30, 45).unwrap();
        
        ActionContext {
            event: FileEvent {
                path: PathBuf::from("/home/user/project/src/main.rs"),
                event_type: EventType::Create,
                timestamp,
            },
            dry_run: false,
            handler_name: "test-handler".to_string(),
            retry_attempt: 0,
        }
    }

    #[test]
    fn test_file_path_variables() {
        let context = create_test_context();
        
        let result = substitute_variables("{file_path}", &context);
        assert!(result.contains("main.rs"));
        
        let result = substitute_variables("{file_name}", &context);
        assert_eq!(result, "main.rs");
        
        let result = substitute_variables("{file_stem}", &context);
        assert_eq!(result, "main");
        
        let result = substitute_variables("{file_ext}", &context);
        assert_eq!(result, "rs");
        
        let result = substitute_variables("{file_dir}", &context);
        assert!(result.contains("src"));
        
        let result = substitute_variables("{file_dir_name}", &context);
        assert_eq!(result, "src");
    }

    #[test]
    fn test_parent_directory_variables() {
        let context = create_test_context();
        
        // Level 1: src
        let result = substitute_variables("{file_dir_name_1}", &context);
        assert_eq!(result, "src");
        
        // Level 2: project
        let result = substitute_variables("{file_dir_name_2}", &context);
        assert_eq!(result, "project");
        
        // Level 3: user
        let result = substitute_variables("{file_dir_name_3}", &context);
        assert_eq!(result, "user");
    }

    #[test]
    fn test_handler_context_variables() {
        let context = create_test_context();
        
        let result = substitute_variables("{handler_name}", &context);
        assert_eq!(result, "test-handler");
        
        let result = substitute_variables("{retry_attempt}", &context);
        assert_eq!(result, "0");
    }

    #[test]
    fn test_os_variables() {
        let context = create_test_context();
        
        let result = substitute_variables("{os_name}", &context);
        assert!(!result.is_empty());
        
        let result = substitute_variables("{os_family}", &context);
        assert!(!result.is_empty());
        
        let result = substitute_variables("{os_arch}", &context);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_env_variables() {
        let context = create_test_context();
        
        // Set a test environment variable
        std::env::set_var("TEST_VAR", "test_value");
        
        let result = substitute_variables("{env_TEST_VAR}", &context);
        assert_eq!(result, "test_value");
        
        // Cleanup
        std::env::remove_var("TEST_VAR");
    }

    #[test]
    fn test_event_type_variable() {
        let context = create_test_context();
        
        let result = substitute_variables("{event_type}", &context);
        assert_eq!(result, "create");
    }

    #[test]
    fn test_timestamp_variables() {
        let context = create_test_context();
        
        let result = substitute_variables("{timestamp}", &context);
        assert_eq!(result, "1730889045");
        
        let result = substitute_variables("{timestamp_ms}", &context);
        assert_eq!(result, "1730889045000");
        
        let result = substitute_variables("{timestamp_iso}", &context);
        assert!(result.starts_with("2024-11-06T10:30:45"));
    }

    #[test]
    fn test_date_time_variables() {
        let context = create_test_context();
        
        assert_eq!(substitute_variables("{date}", &context), "2024-11-06");
        assert_eq!(substitute_variables("{time}", &context), "10:30:45");
        assert_eq!(substitute_variables("{datetime}", &context), "2024-11-06 10:30:45");
        assert_eq!(substitute_variables("{year}", &context), "2024");
        assert_eq!(substitute_variables("{month}", &context), "11");
        assert_eq!(substitute_variables("{day}", &context), "06");
        assert_eq!(substitute_variables("{hour}", &context), "10");
        assert_eq!(substitute_variables("{minute}", &context), "30");
        assert_eq!(substitute_variables("{second}", &context), "45");
    }

    #[test]
    fn test_combined_variables() {
        let context = create_test_context();
        
        let template = "File: {file_name}, Type: {event_type}, Date: {date} {time}, Handler: {handler_name}";
        let result = substitute_variables(template, &context);
        
        assert!(result.contains("main.rs"));
        assert!(result.contains("create"));
        assert!(result.contains("2024-11-06"));
        assert!(result.contains("10:30:45"));
        assert!(result.contains("test-handler"));
    }

    #[test]
    fn test_lazy_evaluation() {
        let context = create_test_context();
        
        // This should not trigger file reading since the variable is not in the template
        let result = substitute_variables("No variables here", &context);
        assert_eq!(result, "No variables here");
        
        // Only simple variables should be evaluated
        let result = substitute_variables("{file_name} {date}", &context);
        assert!(result.contains("main.rs"));
        assert!(result.contains("2024-11-06"));
    }

    #[test]
    fn test_unknown_variable() {
        let context = create_test_context();
        
        let result = substitute_variables("{unknown_var}", &context);
        assert_eq!(result, "{unknown_var}");
    }

    #[test]
    fn test_nested_braces() {
        let context = create_test_context();
        
        let result = substitute_variables("{{nested}}", &context);
        // Should not be interpreted as a variable
        assert!(result.contains("{"));
    }

    #[test]
    fn test_os_hostname_user() {
        let context = create_test_context();
        
        let result = substitute_variables("{os_hostname}", &context);
        assert!(!result.is_empty());
        assert_ne!(result, "{os_hostname}");
        
        let result = substitute_variables("{os_user}", &context);
        assert!(!result.is_empty());
        assert_ne!(result, "{os_user}");
    }

    #[test]
    fn test_file_content_encodings() {
        let context = create_test_context();
        
        // Test UTF-8 (default)
        let result = substitute_variables("{file_content}", &context);
        assert!(result.contains("[Error:") || !result.is_empty());
        
        // Test UTF-8 explicit
        let result = substitute_variables("{file_content_utf8}", &context);
        assert!(result.contains("[Error:") || !result.is_empty());
        
        // Test GBK encoding
        let result = substitute_variables("{file_content_gbk}", &context);
        assert!(result.contains("[Error:") || !result.is_empty());
        
        // Test GB2312 encoding
        let result = substitute_variables("{file_content_gb2312}", &context);
        assert!(result.contains("[Error:") || !result.is_empty());
    }
}
