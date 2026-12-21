//! Model call shapes against fixtures (no network). Expected values follow src/litebot/bot.py.
use litebot_rs::model::*;
use serde_json::json;

#[test]
fn clean_text_strips_think_and_rejects_empty() {
    assert_eq!(
        clean_text("<think>hmm</think>  Answer.  ").unwrap(),
        "Answer."
    );
    assert_eq!(clean_text("a<think>unclosed").unwrap(), "a");
    assert!(clean_text("   ").is_err());
    assert!(clean_text("<think>only</think>").is_err());
}

#[test]
fn groq_body_has_tools_only_when_given() {
    let msgs = vec![json!({"role": "user", "content": "hi"})];
    let plain = groq_body("m", 2000, &msgs, &[]);
    assert!(plain.get("tools").is_none());
    let tools =
        vec![json!({"name": "github_repo", "description": "d", "parameters": {"type": "object"}})];
    let with = groq_body("m", 2000, &msgs, &tools);
    assert_eq!(with["tools"][0]["type"], "function");
    assert_eq!(with["tools"][0]["function"]["name"], "github_repo");
    assert_eq!(with["max_tokens"], 2000);
}

#[test]
fn parse_groq_text_and_tool_calls() {
    let text = json!({"choices": [{"message": {"content": "<think>x</think>Hello"}}]});
    assert_eq!(parse_groq(&text).unwrap(), Turn::Text("Hello".into()));
    let calls = json!({"choices": [{"message": {"content": "", "tool_calls": [
        {"id": "c1", "type": "function", "function": {"name": "github_search", "arguments": "{\"repo\":\"A/b\"}"}}
    ]}}]});
    match parse_groq(&calls).unwrap() {
        Turn::Calls(c) => {
            assert_eq!(c[0].id, "c1");
            assert_eq!(c[0].name, "github_search");
            assert_eq!(c[0].arguments["repo"], "A/b");
        }
        other => panic!("expected calls, got {other:?}"),
    }
    let bad_args = json!({"choices": [{"message": {"tool_calls": [
        {"id": "c2", "function": {"name": "x", "arguments": "{oops"}}]}}]});
    match parse_groq(&bad_args).unwrap() {
        Turn::Calls(c) => assert_eq!(c[0].arguments["_bad_json"], "{oops"),
        other => panic!("{other:?}"),
    }
    assert!(parse_groq(&json!({"nope": 1})).is_err());
}

#[test]
fn gemini_body_and_parse() {
    let contents = vec![json!({"role": "user", "parts": [{"text": "hi"}]})];
    let body = gemini_body("sys", &contents, &[], 2000);
    assert!(body.get("tools").is_none());
    assert_eq!(body["systemInstruction"]["parts"][0]["text"], "sys");
    assert_eq!(body["generationConfig"]["maxOutputTokens"], 2000);
    let with = gemini_body("sys", &contents, &[json!({"name": "f"})], 2000);
    assert_eq!(with["tools"][0]["functionDeclarations"][0]["name"], "f");

    let text = json!({"candidates": [{"content": {"parts": [{"text": "42"}]}}]});
    assert_eq!(parse_gemini(&text).unwrap(), Turn::Text("42".into()));
    let call = json!({"candidates": [{"content": {"parts": [
        {"functionCall": {"name": "github_search", "args": {"repo": "A/b"}}}]}}]});
    match parse_gemini(&call).unwrap() {
        Turn::Calls(c) => assert_eq!(
            (c[0].name.as_str(), c[0].arguments["repo"].as_str()),
            ("github_search", Some("A/b"))
        ),
        other => panic!("{other:?}"),
    }
    assert!(parse_gemini(&json!({"candidates": []})).is_err());
}

#[test]
fn tool_result_messages() {
    assert_eq!(groq_tool_message("c1", "{}")["role"], "tool");
    assert_eq!(
        gemini_tool_part("f", &json!({"ok": true}))["functionResponse"]["name"],
        "f"
    );
}
