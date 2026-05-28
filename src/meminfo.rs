use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemInfo {
    fields: HashMap<String, u64>,
}

impl MemInfo {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut fields = HashMap::new();
        for (index, raw_line) in text.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() {
                continue;
            }
            let (key, rest) = line
                .split_once(':')
                .ok_or_else(|| format!("line {}: missing ':'", index + 1))?;
            let key = key.trim();
            if key.is_empty() {
                return Err(format!("line {}: empty key", index + 1));
            }
            let token = rest
                .split_whitespace()
                .next()
                .ok_or_else(|| format!("line {}: missing value", index + 1))?;
            let value: u64 = token
                .parse()
                .map_err(|_| format!("line {}: invalid number '{}'", index + 1, token))?;
            fields.insert(key.to_string(), value);
        }
        if !fields.contains_key("MemTotal") {
            return Err("MemTotal is missing".to_string());
        }
        if !fields.contains_key("MemAvailable") && !fields.contains_key("MemFree") {
            return Err("MemAvailable and MemFree are missing".to_string());
        }
        Ok(Self { fields })
    }

    pub fn from_path(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {}", path.display(), error))?;
        Self::parse(&text)
    }

    pub fn field(&self, key: &str) -> Option<u64> {
        self.fields.get(key).copied()
    }

    pub fn total_kb(&self) -> u64 {
        self.field("MemTotal").unwrap_or(0)
    }

    pub fn available_kb(&self) -> u64 {
        self.field("MemAvailable")
            .or_else(|| self.field("MemFree"))
            .unwrap_or(0)
    }

    pub fn used_kb(&self) -> u64 {
        self.total_kb().saturating_sub(self.available_kb())
    }

    pub fn used_percent(&self) -> f64 {
        let total = self.total_kb();
        if total == 0 {
            return 0.0;
        }
        (self.used_kb() as f64 / total as f64) * 100.0
    }
}
