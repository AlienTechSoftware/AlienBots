//! litebot-rs: the Rust lite bot runtime (stage 2 of docs/guides/bot-rust-plan.md).
//! This step: a binary that reports its version and checks its own pure logic, so a
//! deployed binary can prove it runs before anything else is switched over.

use litebot_rs::{issue_target, no_images, route_request, safety_reason};

fn self_check() -> Result<(), String> {
    let checks: [(&str, bool); 4] = [
        (
            "links",
            no_images("Go to https://x.io/a.") == "Go to <https://x.io/a>.",
        ),
        ("safety", safety_reason("hello there").is_none()),
        ("issue", issue_target("issue #1051").is_some()),
        (
            "route",
            route_request("status of #1051").0 == Some("single_issue"),
        ),
    ];
    let failed: Vec<&str> = checks
        .iter()
        .filter(|(_, ok)| !ok)
        .map(|(n, _)| *n)
        .collect();
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("failed: {}", failed.join(", ")))
    }
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    match arg.as_str() {
        "--version" => println!("litebot-rs {}", env!("CARGO_PKG_VERSION")),
        "--run" => {
            // Bot directory: BOT_DIR (default /opt/data). Runs until the Discord connection ends.
            let dir = std::env::var("BOT_DIR").unwrap_or_else(|_| "/opt/data".into());
            let cfg = match litebot_rs::config::load(std::path::Path::new(&dir)) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("litebot-rs config: {e}");
                    std::process::exit(3);
                }
            };
            let rt = tokio::runtime::Runtime::new().expect("runtime");
            if let Err(e) = rt.block_on(litebot_rs::bot::run(cfg)) {
                eprintln!("litebot-rs: {e}");
                std::process::exit(4);
            }
        }
        "--self-check" => match self_check() {
            Ok(()) => println!("litebot-rs self-check ok"),
            Err(e) => {
                eprintln!("litebot-rs self-check {e}");
                std::process::exit(1);
            }
        },
        _ => {
            eprintln!("usage: litebot-rs --version | --self-check | --run");
            std::process::exit(2);
        }
    }
}
