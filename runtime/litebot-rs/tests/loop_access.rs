//! Tests for the tool loop and the access rules (pure, no Discord, no network).
use litebot_rs::access::{decide, Decision, Msg};
use litebot_rs::model::{ToolCall, Turn};
use litebot_rs::tool_loop::run;
use serde_json::json;

fn call(name: &str) -> ToolCall {
    ToolCall {
        id: "1".into(),
        name: name.into(),
        arguments: json!({}),
    }
}

#[test]
fn loop_answers_after_one_tool_round() {
    let mut step = 0;
    let out = run(
        |_, allow| {
            step += 1;
            if step == 1 {
                assert!(allow);
                Ok(Turn::Calls(vec![call("github_repo")]))
            } else {
                Ok(Turn::Text("done".into()))
            }
        },
        |c| json!({"ran": c.name}),
        4,
    );
    assert_eq!(out.unwrap(), "done");
}

#[test]
fn last_round_offers_no_tools_and_refuses_calls() {
    let out = run(
        |_, _allow| Ok(Turn::Calls(vec![call("x")])),
        |_| json!({}),
        2,
    );
    assert!(out.is_err());
}

#[test]
fn tool_results_reach_the_next_round() {
    let mut seen = 0;
    let out = run(
        |results, _| {
            seen = results.len();
            if results.is_empty() {
                Ok(Turn::Calls(vec![call("a"), call("b")]))
            } else {
                Ok(Turn::Text("ok".into()))
            }
        },
        |_| json!({"n": 1}),
        3,
    );
    assert_eq!(out.unwrap(), "ok");
    assert_eq!(seen, 2);
}

fn base() -> Msg {
    Msg {
        is_dm: false,
        addressed: false,
        is_owner_or_admin: false,
        has_role: false,
        live_channel: false,
        keyworded: false,
        allow_all: true,
        channel_ok: true,
        open_channel: false,
    }
}

#[test]
fn owners_always_answered() {
    assert_eq!(
        decide(&Msg {
            is_owner_or_admin: true,
            ..base()
        }),
        Decision::Answer
    );
}

#[test]
fn public_user_needs_mention_or_keyword() {
    assert_eq!(
        decide(&base()),
        Decision::Drop {
            reason: "not addressed",
            log: false
        }
    );
    assert_eq!(
        decide(&Msg {
            addressed: true,
            ..base()
        }),
        Decision::Answer
    );
    assert_eq!(
        decide(&Msg {
            keyworded: true,
            ..base()
        }),
        Decision::Answer
    );
}

#[test]
fn public_user_outside_allowed_channel_is_logged() {
    assert_eq!(
        decide(&Msg {
            addressed: true,
            channel_ok: false,
            ..base()
        }),
        Decision::Drop {
            reason: "channel not in DISCORD_ALLOWED_CHANNELS",
            log: true
        }
    );
}

#[test]
fn role_member_follows_up_in_live_channel_only_if_addressed_or_live() {
    let role = Msg {
        has_role: true,
        allow_all: false,
        ..base()
    };
    assert!(matches!(decide(&role), Decision::Drop { log: true, .. }));
    assert_eq!(
        decide(&Msg {
            live_channel: true,
            ..role
        }),
        Decision::Answer
    );
}

#[test]
fn closed_bot_drops_non_owners_without_log_unless_addressed() {
    let closed = Msg {
        allow_all: false,
        ..base()
    };
    assert_eq!(
        decide(&closed),
        Decision::Drop {
            reason: "sender not allowed",
            log: false
        }
    );
    assert!(matches!(
        decide(&Msg {
            addressed: true,
            ..closed
        }),
        Decision::Drop { log: true, .. }
    ));
}

#[test]
fn open_channel_answers_any_public_question() {
    // A question with no mention and no topic keyword, in an open channel, is answered.
    assert_eq!(
        decide(&Msg {
            open_channel: true,
            ..base()
        }),
        Decision::Answer
    );
}

#[test]
fn ordinary_channel_still_needs_mention_or_keyword() {
    assert!(matches!(decide(&base()), Decision::Drop { .. }));
}
