//! Owner commands in a DM: delete one of the bot's own messages by link, or all of them in that DM
//! after a CONFIRM. Pure parsing here; the Discord calls are in bot.rs. Only the bot's own messages
//! are ever deleted.

#[derive(Debug, PartialEq, Eq)]
pub enum Cmd {
    /// "Delete <message link>": channel id and message id from a discord.com/channels/... link.
    One {
        channel: u64,
        message: u64,
    },
    /// "Delete all my messages": asks for CONFIRM first.
    All,
    /// "CONFIRM": carries out a pending "all".
    Confirm,
    /// "Delete last" (or "delete last message"): the bot's most recent message in this DM.
    Last,
    /// "tasks": list the scheduled tasks.
    Tasks,
    /// "pause <id>" or "resume <id>".
    Pause(String),
    Resume(String),
    /// Not an owner command.
    Other,
}

pub fn parse(text: &str) -> Cmd {
    let t = text.trim();
    let lower = t.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if words == ["confirm"] || words == ["yes", "confirm"] {
        return Cmd::Confirm;
    }
    // A link to a message wins: "delete this <link>", "remove https://discord.com/channels/...".
    if let Some(pos) = t.find("/channels/") {
        let parts: Vec<&str> = t[pos + "/channels/".len()..].split('/').collect();
        if parts.len() >= 3 {
            let digits = |s: &str| -> Option<u64> {
                let d: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
                d.parse().ok()
            };
            if let (Some(channel), Some(message)) = (digits(parts[1]), digits(parts[2])) {
                return Cmd::One { channel, message };
            }
        }
    }
    if words
        .iter()
        .any(|w| matches!(*w, "tasks" | "task" | "schedule" | "scheduled"))
        && !words
            .iter()
            .any(|w| matches!(*w, "delete" | "remove" | "erase"))
    {
        return Cmd::Tasks;
    }
    let mut tokens = lower.split_whitespace();
    if let (Some(verb @ ("pause" | "resume")), Some(id)) = (tokens.next(), tokens.next()) {
        let id = id
            .trim_matches(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
            .to_string();
        return if verb == "pause" {
            Cmd::Pause(id)
        } else {
            Cmd::Resume(id)
        };
    }
    let removal = words.iter().any(|w| {
        matches!(
            *w,
            "delete" | "remove" | "erase" | "clear" | "clean" | "cleanup"
        )
    });
    if !removal {
        return Cmd::Other;
    }
    let everything = words
        .iter()
        .any(|w| matches!(*w, "all" | "everything" | "every"));
    if everything {
        return Cmd::All;
    }
    let recent = words
        .iter()
        .any(|w| matches!(*w, "last" | "latest" | "recent" | "previous"));
    let mentions_message = words.iter().any(|w| {
        matches!(
            *w,
            "message" | "messages" | "one" | "msg" | "that" | "it" | "this"
        )
    });
    if recent || mentions_message {
        return Cmd::Last;
    }
    Cmd::Other
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_commands() {
        assert_eq!(parse("Delete all"), Cmd::All);
        assert_eq!(parse("delete ALL my messages"), Cmd::All);
        assert_eq!(parse("CONFIRM"), Cmd::Confirm);
        assert_eq!(parse("delete last message"), Cmd::Last);
        assert_eq!(
            parse("Delete https://discord.com/channels/1/22/333"),
            Cmd::One {
                channel: 22,
                message: 333
            }
        );
        assert_eq!(
            parse("Delete <https://discord.com/channels/1/22/333>"),
            Cmd::One {
                channel: 22,
                message: 333
            }
        );
        assert_eq!(parse("delete the bug please"), Cmd::Other);
        assert_eq!(parse("show my scheduled tasks"), Cmd::Tasks);
        assert_eq!(parse("pause ci-watch"), Cmd::Pause("ci-watch".into()));
        assert_eq!(parse("resume ci-watch"), Cmd::Resume("ci-watch".into()));
        assert_eq!(parse("remove my last one"), Cmd::Last);
        assert_eq!(parse("erase the latest message, please"), Cmd::Last);
        assert_eq!(parse("clean up everything you sent"), Cmd::All);
        assert_eq!(parse("yes, confirm"), Cmd::Confirm);
        assert_eq!(parse("what is the latest release?"), Cmd::Other);
        assert_eq!(parse("what is the latest release?"), Cmd::Other);
    }
}
