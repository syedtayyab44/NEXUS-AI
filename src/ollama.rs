use serde::Deserialize;

const OLLAMA_TAGS_URL: &str = "http://127.0.0.1:11434/api/tags";

#[derive(Debug, Deserialize)]
struct TagsResponse { models: Vec<ModelInfo> }
#[derive(Debug, Deserialize)]
struct ModelInfo { name: String }

pub async fn check_connection() -> Result<Vec<String>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(4))
        .build().map_err(|e| e.to_string())?;
    let response = client.get(OLLAMA_TAGS_URL).send().await
        .map_err(|e| format!("Cannot reach Ollama at 127.0.0.1:11434: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("Ollama returned HTTP {}", response.status()));
    }
    let payload: TagsResponse = response.json().await
        .map_err(|e| format!("Invalid Ollama response: {e}"))?;
    Ok(payload.models.into_iter().map(|m| m.name).collect())
}
