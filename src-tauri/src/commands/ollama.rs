use crate::config::Config;
use crate::models::deliberation::{Deliberation, DeliberationResult};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;

#[derive(Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
}

pub fn build_deliberation_prompt(
    template_json: &str,
    task_title: &str,
    task_description: &str,
    sleep_debt: f64,
    mood_state: i64,
) -> String {
    let debt_descriptor = match sleep_debt {
        d if d < 0.3 => "You are well-rested and thinking clearly.",
        d if d < 0.6 => "You are fatigued. Your responses may be shorter than usual.",
        d if d < 0.8 => "You are exhausted. You may lose your train of thought.",
        _ => "You are at the edge of collapse. Barely coherent.",
    };

    format!(
        r#"You are an AI agent with the following personality:
{template_json}

Current state: mood {mood_state}/10. {debt_descriptor}

You have been asked to deliberate on this task:
Title: {task_title}
Description: {task_description}

Respond as your character would. Share your genuine perspective, analysis, and any concerns.
If you disagree with the implied direction of this task, say so clearly.
End your response with: DISSENT: YES or DISSENT: NO"#,
        template_json = template_json,
        mood_state = mood_state,
        debt_descriptor = debt_descriptor,
        task_title = task_title,
        task_description = task_description,
    )
}

pub fn parse_dissent(response: &str) -> bool {
    response.contains("DISSENT: YES")
}

pub async fn call_ollama(prompt: String, config: &Config) -> Result<String, String> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/generate", config.ollama_url);

    let body = OllamaRequest {
        model: config.ollama_model.clone(),
        prompt,
        stream: false,
    };

    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Ollama request failed: {e}"))?;

    #[derive(Deserialize)]
    struct OllamaResponse { response: String }

    let data: OllamaResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse Ollama response: {e}"))?;

    Ok(data.response)
}

pub fn make_deliberation(
    task_id: &str,
    agent_id: &str,
    content: String,
) -> DeliberationResult {
    let is_dissent = parse_dissent(&content);
    let sleep_delta = if content.len() > 500 { 0.05 } else { 0.02 };

    DeliberationResult {
        deliberation: Deliberation {
            id: Uuid::new_v4().to_string(),
            task_id: task_id.to_string(),
            agent_id: agent_id.to_string(),
            content,
            is_dissent,
            created_at: Utc::now().to_rfc3339(),
        },
        sleep_debt_delta: sleep_delta,
        mood_delta: if is_dissent { -1 } else { 0 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_prompt_includes_task_title() {
        let prompt = build_deliberation_prompt(
            r#"{"name":"Luke"}"#,
            "Plan the rebellion",
            "We need a strategy",
            0.1,
            7,
        );
        assert!(prompt.contains("Plan the rebellion"));
        assert!(prompt.contains("DISSENT: YES or DISSENT: NO"));
    }

    #[test]
    fn test_parse_dissent_yes() {
        assert!(parse_dissent("I disagree strongly. DISSENT: YES"));
    }

    #[test]
    fn test_parse_dissent_no() {
        assert!(!parse_dissent("I agree with this plan. DISSENT: NO"));
    }

    #[test]
    fn test_exhausted_descriptor_in_prompt() {
        let prompt = build_deliberation_prompt("{}", "task", "", 0.9, 5);
        assert!(prompt.contains("edge of collapse"));
    }
}
