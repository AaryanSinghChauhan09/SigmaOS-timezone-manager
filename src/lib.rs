//! SigmaOS timezone manager.

#![forbid(unsafe_code)]

pub mod zoneinfo;

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum TimezoneError {
    InvalidTimezone(String),
}
impl fmt::Display for TimezoneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTimezone(e) => write!(f, "invalid timezone: {e}"),
        }
    }
}
impl std::error::Error for TimezoneError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Timezone {
    pub id: String,
    pub name: String,
    pub region: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TimezoneConfig {
    pub current: String,
    pub timezones: BTreeMap<String, Timezone>,
}

impl Default for TimezoneConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl TimezoneConfig {
    pub fn new() -> Self {
        Self {
            current: "UTC".to_string(),
            timezones: BTreeMap::new(),
        }
    }
    pub fn add_timezone(&mut self, tz: Timezone) -> Result<(), TimezoneError> {
        if tz.name.is_empty() || tz.region.is_empty() {
            return Err(TimezoneError::InvalidTimezone(
                "name or region empty".into(),
            ));
        }
        self.timezones.insert(tz.id.clone(), tz);
        Ok(())
    }
    pub fn list_timezones(&self) -> Vec<&Timezone> {
        self.timezones.values().collect()
    }
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_timezone() {
        let mut cfg = TimezoneConfig::new();
        cfg.add_timezone(Timezone {
            id: "1".to_string(),
            name: "UTC".to_string(),
            region: "Etc/UTC".to_string(),
        })
        .unwrap();
        assert_eq!(cfg.list_timezones().len(), 1);
    }
}
