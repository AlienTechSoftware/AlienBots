//! Who gets an answer, ported from refusal() in src/litebot/bot.py. Pure: the Discord layer fills in
//! the facts and acts on the decision.

#[derive(Debug, PartialEq)]
pub enum Decision {
    Answer,
    /// Not answered; `log` says whether the drop is worth a log line (as in bot.py).
    Drop {
        reason: &'static str,
        log: bool,
    },
}

/// Facts about one message, gathered by the Discord layer.
pub struct Msg {
    pub is_dm: bool,
    pub addressed: bool, // mentions the bot, or replies to one of its messages
    pub is_owner_or_admin: bool, // in DISCORD_OWNERS or DISCORD_ALLOWED_USERS
    pub has_role: bool,  // member of an allowed role, in a server
    pub live_channel: bool, // the bot answered someone here within FOLLOWUP seconds
    pub keyworded: bool, // a topic keyword matched (public users only)
    pub allow_all: bool, // DISCORD_ALLOW_ALL_USERS
    pub channel_ok: bool, // in DISCORD_ALLOWED_CHANNELS, or none set
    pub open_channel: bool, // in DISCORD_OPEN_CHANNELS: any public question is answered here
}

pub fn decide(m: &Msg) -> Decision {
    if m.is_owner_or_admin {
        return Decision::Answer; // owners and named admins: always answered
    }
    if m.has_role {
        if m.addressed || m.live_channel || (m.keyworded && m.channel_ok && !m.is_dm) {
            return Decision::Answer;
        }
        return Decision::Drop {
            reason: "role member, not addressed to the bot",
            log: true,
        };
    }
    if m.allow_all && !m.is_dm {
        if !m.addressed && !m.keyworded && !m.open_channel {
            return Decision::Drop {
                reason: "not addressed",
                log: false,
            };
        }
        if !m.channel_ok {
            return Decision::Drop {
                reason: "channel not in DISCORD_ALLOWED_CHANNELS",
                log: true,
            };
        }
        return Decision::Answer;
    }
    Decision::Drop {
        reason: if m.is_dm {
            "sender not allowed (DM)"
        } else {
            "sender not allowed"
        },
        log: m.is_dm || m.addressed,
    }
}
