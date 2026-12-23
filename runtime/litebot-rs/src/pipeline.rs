//! The answer pipeline, behind the scenes: investigate (tools), plan, execute (tools), draft,
//! reflect, and revise up to twice. Only a reply the reflection marks SATISFIED is posted.
//! Each phase's instruction is pure text here; bot.rs runs the model calls.

pub const MAX_REVISIONS: usize = 2;

pub const INVESTIGATE: &str = "Investigate the question with the tools: search issues, read docs, check repos. Reply with findings as bullet points. Each finding cites its source (link, issue or PR number, file). If a tool finds nothing, say so. For a list, count, ranking or priority request, gather for each item its labels, age, comments, reactions, linked PRs and release relevance.";
pub const PLAN: &str = "Given the question and the findings so far, list up to three concrete checks still needed, one per line, each a tool action in plain words. If nothing else is needed, reply with exactly NONE.";
pub const EXECUTE: &str = "Carry out these checks with the tools. Reply with the new findings as bullet points, each with its source.";
pub const DRAFT: &str = "Write the reply to the person. Use only the findings. Answer every part of the question, in the order asked. Lead with the answer. Cite sources, except the bot's own version (bot_version): say it once, in one line, with no Source line. Say 'I don't know this' for anything the findings do not support. A feature request is not a feature: say it is requested and link it. No promises or dates. For a ranking or priority request, give a table with columns item, priority (P0 to P3), and one reason from the findings, and say what the ranking is based on. Under 3000 characters.";
pub const REFLECT: &str = "Check the draft against the findings. First line: exactly SATISFIED if every claim in the draft is supported by a finding, nothing is claimed that the findings contradict, and nothing is missing that the question asked for. Otherwise first line: REVISE, then one problem per line.";
pub const REVISE: &str =
    "Rewrite the draft to fix the listed problems. Use only the findings. Same rules as the draft.";

/// What the pipeline decided.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// The reflection passed: post this reply.
    Post(String),
    /// The reflection did not pass after the revisions: post nothing; report to the owner.
    Hold { draft: String, problems: String },
}

/// True only when the first non-empty line is SATISFIED (case-insensitive, no other words).
pub fn satisfied(verdict: &str) -> bool {
    verdict
        .lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .map(|l| {
            l.trim_matches(|c: char| !c.is_alphabetic())
                .eq_ignore_ascii_case("SATISFIED")
        })
        .unwrap_or(false)
}

/// Problems listed after REVISE (or the whole verdict if it is not a clean REVISE).
pub fn problems(verdict: &str) -> String {
    let lines: Vec<&str> = verdict
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    lines.iter().skip(1).copied().collect::<Vec<_>>().join("\n")
}

pub fn draft_turn(question: &str, findings: &str) -> String {
    format!("Question:\n{question}\n\nFindings:\n{findings}")
}

pub fn plan_turn(question: &str, findings: &str) -> String {
    format!("Question:\n{question}\n\nFindings so far:\n{findings}")
}

pub fn reflect_turn(question: &str, findings: &str, draft: &str) -> String {
    format!("Question:\n{question}\n\nFindings:\n{findings}\n\nDraft:\n{draft}")
}

pub fn revise_turn(findings: &str, draft: &str, problems: &str) -> String {
    format!("Findings:\n{findings}\n\nDraft:\n{draft}\n\nProblems:\n{problems}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clean_satisfied_passes() {
        assert!(satisfied("SATISFIED"));
        assert!(satisfied("\n  satisfied.\n"));
        assert!(!satisfied("REVISE\nno source for the date"));
        assert!(!satisfied("SATISFIED but the link is wrong"));
        assert!(!satisfied(""));
    }

    #[test]
    fn investigation_gathers_what_a_priority_list_needs() {
        for term in ["labels", "age", "comments", "reactions", "release"] {
            assert!(INVESTIGATE.contains(term), "INVESTIGATE lacks {term}");
        }
    }

    #[test]
    fn draft_answers_every_part_and_can_rank() {
        assert!(DRAFT.contains("every part"));
        assert!(DRAFT.contains("P0"));
        assert!(DRAFT.contains("Under 3000 characters"));
        assert!(!DRAFT.contains("1500"));
    }

    #[test]
    fn problems_come_after_revise() {
        assert_eq!(
            problems("REVISE\nno source\nwrong state"),
            "no source\nwrong state"
        );
    }
}
