//! The tool loop: ask the model, run the tool calls it asks for, send the results back, until it answers.
//! Ported from ask_model in src/litebot/bot.py. The last round offers no tools, so the model must answer.
//! The caller owns the conversation format (Groq messages or Gemini parts); this loop only drives it.
use crate::model::{ToolCall, Turn};
use serde_json::Value;

/// Runs the loop. `ask(results, allow_tools)` returns the model's turn given the results so far.
/// `run_tool(call)` runs one tool and returns its JSON result.
pub fn run<A, T>(mut ask: A, mut run_tool: T, max_rounds: usize) -> Result<String, String>
where
    A: FnMut(&[(ToolCall, Value)], bool) -> Result<Turn, String>,
    T: FnMut(&ToolCall) -> Value,
{
    let mut results: Vec<(ToolCall, Value)> = Vec::new();
    for round in 0..=max_rounds {
        let allow_tools = round < max_rounds;
        match ask(&results, allow_tools)? {
            Turn::Text(t) => return Ok(t),
            Turn::Calls(calls) => {
                if !allow_tools {
                    return Err("model asked for tools after the last round".into());
                }
                for c in calls {
                    let r = run_tool(&c);
                    results.push((c, r));
                }
            }
        }
    }
    Err("no answer within the tool rounds".into())
}
