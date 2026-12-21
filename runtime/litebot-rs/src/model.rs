//! Model call shapes for the lite runtime: request bodies and reply parsing for Groq
//! (OpenAI-style chat completions) and Gemini (generateContent). Ported from the
//! request and reply handling in src/litebot/bot.py (ask_model). No network here: the
//! HTTP call is made by the caller, so these functions are tested with fixtures.

use serde_json::{json, Value};

/// What a model turn returned: final text, or tool calls to run and send back.
#[derive(Debug, PartialEq)]
pub enum Turn {
    Text(String),
    Calls(Vec<ToolCall>),
}

#[derive(Debug, PartialEq, Clone)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

/// Remove <think>...</think> blocks and trim; empty text is an error (as in bot.py).
pub fn clean_text(text: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("<think>") {
        out.push_str(&rest[..start]);
        match rest[start..].find("</think>") {
            Some(end) => rest = &rest[start + end + "</think>".len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    let t = out.trim().to_string();
    if t.is_empty() {
        Err("empty answer".into())
    } else {
        Ok(t)
    }
}

/// Groq / OpenAI-style request body. `tools` are the neutral specs {name, description, parameters}.
pub fn groq_body(model: &str, max_tokens: u32, messages: &[Value], tools: &[Value]) -> Value {
    let mut body = json!({"model": model, "max_tokens": max_tokens, "messages": messages});
    if !tools.is_empty() {
        let t: Vec<Value> = tools
            .iter()
            .map(|s| json!({"type": "function", "function": s}))
            .collect();
        body["tools"] = Value::Array(t);
    }
    body
}

/// Read a Groq chat completion: tool calls if present, else the message text.
pub fn parse_groq(reply: &Value) -> Result<Turn, String> {
    let msg = reply
        .pointer("/choices/0/message")
        .ok_or_else(|| "no choices[0].message in reply".to_string())?;
    if let Some(calls) = msg
        .get("tool_calls")
        .and_then(|c| c.as_array())
        .filter(|c| !c.is_empty())
    {
        let mut out = Vec::new();
        for c in calls {
            let name = c
                .pointer("/function/name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let raw = c
                .pointer("/function/arguments")
                .and_then(|v| v.as_str())
                .unwrap_or("{}");
            // Arguments arrive as a JSON string; a bad string becomes an error object the caller can return.
            let arguments = serde_json::from_str(raw).unwrap_or_else(|_| json!({"_bad_json": raw}));
            out.push(ToolCall {
                id: c["id"].as_str().unwrap_or("").to_string(),
                name,
                arguments,
            });
        }
        return Ok(Turn::Calls(out));
    }
    let text = msg.get("content").and_then(|v| v.as_str()).unwrap_or("");
    Ok(Turn::Text(clean_text(text)?))
}

/// Gemini request body: system instruction, the conversation so far, and optional function declarations.
pub fn gemini_body(system: &str, contents: &[Value], tools: &[Value], max_output: u32) -> Value {
    let mut body = json!({
        "systemInstruction": {"parts": [{"text": system}]},
        "contents": contents,
        "generationConfig": {"maxOutputTokens": max_output},
    });
    if !tools.is_empty() {
        body["tools"] = json!([{"functionDeclarations": tools}]);
    }
    body
}

/// Read a Gemini generateContent reply: function calls if present, else the text parts joined.
pub fn parse_gemini(reply: &Value) -> Result<Turn, String> {
    let parts = reply
        .pointer("/candidates/0/content/parts")
        .and_then(|p| p.as_array())
        .ok_or_else(|| "no candidates[0].content.parts in reply".to_string())?;
    let calls: Vec<ToolCall> = parts
        .iter()
        .filter_map(|p| p.get("functionCall"))
        .map(|f| ToolCall {
            id: String::new(),
            name: f["name"].as_str().unwrap_or("").to_string(),
            arguments: f.get("args").cloned().unwrap_or_else(|| json!({})),
        })
        .collect();
    if !calls.is_empty() {
        return Ok(Turn::Calls(calls));
    }
    let text: String = parts
        .iter()
        .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
        .collect();
    Ok(Turn::Text(clean_text(&text)?))
}

/// Tool results go back as Groq "tool" messages.
pub fn groq_tool_message(call_id: &str, result_json: &str) -> Value {
    json!({"role": "tool", "tool_call_id": call_id, "content": result_json})
}

/// Tool results go back to Gemini as a functionResponse part.
pub fn gemini_tool_part(name: &str, response: &Value) -> Value {
    json!({"functionResponse": {"name": name, "response": response}})
}
