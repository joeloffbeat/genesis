use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub ollama_url: String,
    pub ollama_model: String,
    pub max_agents: u8,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ollama_url: "http://localhost:11434".into(),
            ollama_model: "fredrezones55/Gemma-4-Uncensored-HauhauCS-Aggressive".into(),
            max_agents: 8,
        }
    }
}

pub fn load() -> Config {
    let path = std::env::current_dir()
        .unwrap_or_default()
        .join("genesis.config.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_has_expected_values() {
        let cfg = Config::default();
        assert_eq!(cfg.ollama_url, "http://localhost:11434");
        assert_eq!(cfg.max_agents, 8);
        assert!(!cfg.ollama_model.is_empty());
    }
}
