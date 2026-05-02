use reqwest::Client;
use std::env;

use super::types::CommandSuggestion;

/// Query the Groq LLM for a command suggestion based on natural language input.
///
/// The system prompt instructs the model to return a JSON object with
/// `command`, `explanation`, and `risk_level` fields, tailored to the
/// detected operating system.
pub async fn query_ai(prompt: &str) -> Result<CommandSuggestion, Box<dyn std::error::Error + Send + Sync>> {
    let client = Client::new();
    let api_key = env::var("AI_API_KEY")
        .map_err(|_| "AI_API_KEY not found in .env file")?;

    let os_hint = if cfg!(target_os = "windows") {
        "You are a Windows CMD/PowerShell expert."
    } else if cfg!(target_os = "macos") {
        "You are a macOS terminal (zsh/bash) expert."
    } else {
        "You are a Linux terminal (bash/sh) expert."
    };

    let system_prompt = format!(
        "{os_hint} \
         CRITICAL: Always prepend the interpreter for scripts. \
         - If it is a Python file, use 'python filename.py'. \
         - If it is a Javascript file, use 'node filename.js'. \
         - Never suggest just the filename alone. \
         - Do not wrap commands in backticks or quotes; return raw command strings. \
         Return ONLY a JSON object with keys 'command', 'explanation', and 'risk_level' \
         (risk_level must be one of: low, medium, high)."
    );

    let response = client
        .post("https://api.groq.com/openai/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&serde_json::json!({
            "model": "llama-3.1-8b-instant",
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": prompt}
            ],
            "temperature": 0.2,
            "response_format": { "type": "json_object" }
        }))
        .send()
        .await?;

    let status = response.status();
    if !status.is_success() {
        let err_text = response.text().await?;
        return Err(format!("API Error ({}): {}", status, err_text).into());
    }

    let body: serde_json::Value = response.json().await?;

    let content = body["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| format!("Unexpected JSON structure: {}", body))?;

    let suggestion: CommandSuggestion = serde_json::from_str(content)
        .map_err(|e| format!("Failed to parse AI JSON: {}. Raw content: {}", e, content))?;

    Ok(suggestion)
}
