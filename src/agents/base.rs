use anyhow::Result;
use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

#[derive(Debug, Clone)]
pub struct ToolResult {
    pub tool: String,
    pub args: Value,
    pub result: String,
}

#[derive(Debug)]
pub struct AgentResult {
    pub response: String,
    pub tool_results: Vec<ToolResult>,
}

pub struct AnthropicClient {
    client: Client,
    api_key: String,
    base_url: String,
    model: String,
}

impl AnthropicClient {
    pub fn new(api_key: String, base_url: String, model: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url,
            model,
        }
    }

    /// Run a ReAct-style agent loop: call LLM → execute tools → feed back → repeat.
    pub async fn invoke_agent<F>(
        &self,
        system_prompt: &str,
        task_description: &str,
        tools: &[ToolDefinition],
        execute_tool: F,
        max_iterations: usize,
    ) -> Result<AgentResult>
    where
        F: Fn(&str, &Value) -> String,
    {
        let mut messages: Vec<Value> = vec![json!({
            "role": "user",
            "content": task_description,
        })];

        let tool_defs: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "input_schema": t.input_schema,
                })
            })
            .collect();

        let mut all_tool_results = Vec::new();

        for _ in 0..max_iterations {
            let body = json!({
                "model": self.model,
                "max_tokens": 4096,
                "system": system_prompt,
                "messages": messages,
                "tools": tool_defs,
            });

            let resp = self
                .client
                .post(format!("{}/v1/messages", self.base_url))
                .header("x-api-key", &self.api_key)
                .header("anthropic-version", "2023-06-01")
                .header("content-type", "application/json")
                .json(&body)
                .send()
                .await?;

            let resp_json: Value = resp.json().await?;

            // Extract content blocks
            let content = resp_json
                .get("content")
                .and_then(|c| c.as_array())
                .cloned()
                .unwrap_or_default();

            let stop_reason = resp_json
                .get("stop_reason")
                .and_then(|s| s.as_str())
                .unwrap_or("");

            // Add assistant message to history
            messages.push(json!({
                "role": "assistant",
                "content": content,
            }));

            // Check for tool use
            let tool_uses: Vec<&Value> = content
                .iter()
                .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("tool_use"))
                .collect();

            if tool_uses.is_empty() || stop_reason == "end_turn" {
                // Extract final text
                let text = content
                    .iter()
                    .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
                    .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
                    .collect::<Vec<_>>()
                    .join("\n");

                return Ok(AgentResult {
                    response: text,
                    tool_results: all_tool_results,
                });
            }

            // Execute tools and build tool_result messages
            let mut tool_result_blocks = Vec::new();
            for tu in &tool_uses {
                let tool_name = tu.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let tool_id = tu.get("id").and_then(|i| i.as_str()).unwrap_or("");
                let tool_input = tu.get("input").cloned().unwrap_or(json!({}));

                let result_str = execute_tool(tool_name, &tool_input);

                all_tool_results.push(ToolResult {
                    tool: tool_name.to_string(),
                    args: tool_input.clone(),
                    result: result_str.clone(),
                });

                tool_result_blocks.push(json!({
                    "type": "tool_result",
                    "tool_use_id": tool_id,
                    "content": result_str,
                }));
            }

            messages.push(json!({
                "role": "user",
                "content": tool_result_blocks,
            }));
        }

        // Max iterations reached
        let last_text = messages
            .iter()
            .rev()
            .filter(|m| m.get("role").and_then(|r| r.as_str()) == Some("assistant"))
            .find_map(|m| {
                m.get("content")
                    .and_then(|c| c.as_array())
                    .and_then(|blocks| {
                        blocks
                            .iter()
                            .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
                            .find_map(|b| b.get("text").and_then(|t| t.as_str()).map(String::from))
                    })
            })
            .unwrap_or_else(|| "Agent reached maximum iterations.".to_string());

        Ok(AgentResult {
            response: last_text,
            tool_results: all_tool_results,
        })
    }
}
