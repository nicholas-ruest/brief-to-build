//! Triage a messy brief into a draft plan.
//!
//! This is a transparent rule classifier, not a language model. It only moves
//! the owner's own sentences into buckets; it never invents goals, criteria or
//! dependencies. Anything it cannot place is kept as a note.

use btb_model::{Decision, Deliverable, Item, Plan, Priority, MAX_BRIEF, MAX_ITEMS};

/// Where a brief line was placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bucket {
    /// An outcome.
    Goal,
    /// Something to build.
    Work,
    /// An exclusion.
    Out,
    /// An open decision.
    Question,
    /// Context, or unsure.
    Note,
}

/// Headings recognised even without `#` or a trailing colon (exact match only).
const BARE_HEADINGS: [&str; 34] = [
    "goals",
    "goal",
    "objectives",
    "outcomes",
    "scope",
    "in scope",
    "requirements",
    "features",
    "deliverables",
    "to do",
    "todo",
    "must have",
    "should have",
    "could have",
    "nice to have",
    "out of scope",
    "not in scope",
    "non-goals",
    "non goals",
    "exclusions",
    "excluded",
    "not now",
    "later",
    "not doing",
    "not needed",
    "not required",
    "don't build",
    "do not build",
    "must not have",
    "should not have",
    "won't have",
    "questions",
    "open questions",
    "decisions",
];

/// Negated wording that unambiguously means "leave this out".
fn is_clear_exclusion(lower: &str) -> bool {
    const NEGATIONS: [&str; 11] = [
        "don't",
        "do not",
        "dont",
        "should not",
        "shouldn't",
        "must not",
        "mustn't",
        "will not",
        "won't",
        "not going to",
        "never",
    ];
    const VERBS: [&str; 14] = [
        "build",
        "add",
        "include",
        "implement",
        "create",
        "develop",
        "ship",
        "support",
        "offer",
        "provide",
        "integrate",
        "be built",
        "be added",
        "be included",
    ];
    has_word(
        lower,
        &[
            "out of scope",
            "not in scope",
            "won't",
            "will not",
            "don't need",
            "do not need",
            "not doing",
            "no need",
            "not needed",
            "not required",
            "exclude",
            "excluding",
            "not now",
            "not yet",
            "phase 2",
            "phase two",
            "v2",
            "not building",
        ],
    ) || NEGATIONS.iter().any(|n| {
        VERBS
            .iter()
            .any(|v| has_word(lower, &[&format!("{n} {v}")]))
    })
}

/// Any negation at all. Hyphenated words such as `no-shows` do not count.
fn is_negated(lower: &str) -> bool {
    lower
        .split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-'))
        .any(|w| matches!(w, "no" | "not" | "never" | "cannot" | "dont") || w.ends_with("n't"))
}

fn lower(text: &str) -> String {
    text.to_lowercase().replace('\u{2019}', "'")
}

/// Recognise a heading line, returning the bucket it introduces.
fn heading(line: &str) -> Option<Bucket> {
    let text = line.trim_start_matches('#').trim();
    let marked = line.starts_with('#') || text.ends_with(':');
    let key = lower(text.trim_end_matches(':').trim());
    let negated = is_negated(&key);
    let known = BARE_HEADINGS.contains(&key.as_str());
    // A negated lead-in may run long ("Things we should not build here:").
    let limit = if negated { 12 } else { 5 };
    if !(known || marked && key.split_whitespace().count() <= limit) {
        return None;
    }
    let has = |words: &[&str]| words.iter().any(|w| key.contains(w));
    Some(
        if has(&["not sure", "undecided", "not decided", "to be decided"]) {
            Bucket::Question
        } else if has(&[
            "out of scope",
            "non-goal",
            "non goal",
            "exclu",
            "later",
            "not have",
        ]) || is_clear_exclusion(&key)
        {
            Bucket::Out
        } else if negated {
            // Unclear negation: each entry below becomes a blocking decision.
            Bucket::Question
        } else if has(&["question", "open", "decide", "decision", "unknown", "tbd"]) {
            Bucket::Question
        } else if has(&["goal", "objective", "outcome", "why", "success"]) {
            Bucket::Goal
        } else if has(&[
            "scope",
            "deliverable",
            "feature",
            "requirement",
            "need",
            "must",
            "have",
            "build",
            "todo",
            "to do",
        ]) {
            Bucket::Work
        } else {
            Bucket::Note
        },
    )
}

fn has_word(text: &str, words: &[&str]) -> bool {
    let padded = format!(
        " {} ",
        text.split(|c: char| !(c.is_alphanumeric() || c == '\''))
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    );
    words.iter().any(|w| padded.contains(&format!(" {w} ")))
}

/// Classify one sentence, given the heading it sits under.
#[must_use]
pub fn classify(sentence: &str, section: Option<Bucket>) -> Bucket {
    let s = lower(sentence);
    if s.ends_with('?')
        || has_word(
            &s,
            &[
                "tbd",
                "not sure",
                "unsure",
                "need to decide",
                "to be decided",
                "undecided",
                "open question",
                "figure out whether",
            ],
        )
    {
        return Bucket::Question;
    }
    if is_clear_exclusion(&s) || (s.starts_with("no ") && !s.starts_with("no one")) {
        return Bucket::Out;
    }
    let found = section.unwrap_or_else(|| by_wording(&s));
    // Never turn a negated sentence into work by guessing: ask.
    if found == Bucket::Work && is_negated(&s) {
        return Bucket::Question;
    }
    found
}

fn by_wording(s: &str) -> Bucket {
    if has_word(
        s,
        &[
            "goal",
            "objective",
            "we want to reduce",
            "we want to increase",
            "so that",
            "in order to",
            "reduce",
            "increase",
            "improve",
            "cut down",
            "success means",
            "success is",
        ],
    ) {
        return Bucket::Goal;
    }
    if has_word(
        s,
        &[
            "build",
            "add",
            "create",
            "need",
            "needs",
            "must",
            "should",
            "allow",
            "let",
            "lets",
            "support",
            "send",
            "show",
            "export",
            "import",
            "integrate",
            "implement",
            "be able to",
            "can",
            "could",
            "would be nice",
            "nice to have",
            "provide",
            "track",
        ],
    ) {
        return Bucket::Work;
    }
    Bucket::Note
}

/// Priority suggested by the wording; the owner can always change it.
#[must_use]
pub fn priority(sentence: &str) -> Priority {
    let s = sentence.to_lowercase();
    if has_word(
        &s,
        &[
            "nice to have",
            "would be nice",
            "could",
            "maybe",
            "optional",
            "if time",
        ],
    ) {
        Priority::Could
    } else if has_word(
        &s,
        &[
            "must",
            "critical",
            "required",
            "essential",
            "has to",
            "have to",
        ],
    ) {
        Priority::Must
    } else {
        Priority::Should
    }
}

/// Split a line into sentences without breaking decimals such as `2.5`.
fn sentences(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        current.push(c);
        let boundary = matches!(c, '.' | '!' | '?' | ';')
            && chars.peek().is_none_or(|n| n.is_whitespace())
            && !["e.g.", "i.e.", "etc.", "vs."]
                .iter()
                .any(|a| current.to_lowercase().ends_with(a));
        if boundary {
            out.push(std::mem::take(&mut current));
        }
    }
    out.push(current);
    out.into_iter()
        .map(|s| s.trim().trim_end_matches(['.', ';']).trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn strip_marker(line: &str) -> &str {
    let t = line.trim();
    let t = t.strip_prefix(['-', '*', '•']).unwrap_or(t).trim_start();
    let t = t.strip_prefix("[ ]").unwrap_or(t).trim_start();
    let digits = t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits > 0 && digits < 3 {
        if let Some(rest) = t[digits..].strip_prefix(['.', ')']) {
            if rest.starts_with(' ') {
                return rest.trim_start();
            }
        }
    }
    t
}

fn title_of(sentence: &str) -> String {
    let lower = sentence.to_lowercase();
    let lead = [
        "we need to ",
        "we need ",
        "we should ",
        "we must ",
        "please ",
        "also ",
        "and ",
    ]
    .iter()
    .find(|p| lower.starts_with(**p))
    .map_or(0, |p| p.len());
    let rest = sentence.get(lead..).unwrap_or(sentence);
    let mut chars = rest.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// Turn a brief into a draft plan. Input past the size limits is not silently
/// dropped: an error is returned and the caller keeps its previous state.
///
/// # Errors
/// Returns a reason when the brief is empty or too large.
pub fn triage(title: &str, brief: &str) -> Result<Plan, String> {
    if brief.trim().is_empty() {
        return Err("Paste or type a brief first.".into());
    }
    if brief.chars().count() > MAX_BRIEF {
        return Err(format!(
            "The brief is longer than {MAX_BRIEF} characters. Trim it and try again."
        ));
    }
    let mut plan = Plan {
        title: btb_model::clean(title.trim()),
        brief: brief.replace("\r\n", "\n"),
        ..Plan::default()
    };
    let mut section = None;
    let mut seen = std::collections::HashSet::new();
    for line in brief.lines() {
        let line = line.trim();
        if let Some(found) = heading(line) {
            section = Some(found);
            continue;
        }
        if line.is_empty() {
            continue;
        }
        let mut body = strip_marker(line);
        let mut forced = section;
        // Inline label, e.g. "Goal: fewer no-shows".
        if let Some((label, rest)) = body.split_once(':') {
            if !rest.trim().is_empty() && label.split_whitespace().count() <= 3 {
                if let Some(found) = heading(&format!("{label}:")).filter(|b| *b != Bucket::Note) {
                    forced = Some(found);
                    body = rest.trim();
                }
            }
        }
        for raw in sentences(body) {
            let text = btb_model::clean(&raw);
            let bucket = classify(&text, forced);
            // Per bucket, so an entry listed both in and out reaches the review.
            if seen.insert((bucket, text.to_lowercase())) {
                place(&mut plan, &text, bucket);
            }
        }
    }
    let full = [
        plan.goals.len(),
        plan.scope_in.len(),
        plan.scope_out.len(),
        plan.notes.len(),
        plan.decisions.len(),
    ]
    .iter()
    .any(|n| *n > MAX_ITEMS);
    if full {
        return Err(format!("The brief yields more than {MAX_ITEMS} entries in one list. Split it into smaller projects."));
    }
    if plan.title.is_empty() {
        plan.title = "Untitled project".into();
    }
    Ok(plan)
}

fn place(plan: &mut Plan, text: &str, bucket: Bucket) {
    let item = |plan: &mut Plan, p| Item {
        id: plan.mint(p),
        text: text.to_string(),
    };
    match bucket {
        Bucket::Goal => {
            let v = item(plan, 'G');
            plan.goals.push(v);
        }
        Bucket::Out => {
            let v = item(plan, 'X');
            plan.scope_out.push(v);
        }
        Bucket::Note => {
            let v = item(plan, 'N');
            plan.notes.push(v);
        }
        Bucket::Question => {
            let id = plan.mint('Q');
            plan.decisions.push(Decision {
                id,
                question: text.to_string(),
                blocking: true,
                answer: String::new(),
            });
        }
        Bucket::Work => {
            let v = item(plan, 'S');
            let covers = vec![v.id.clone()];
            plan.scope_in.push(v);
            let id = plan.mint('D');
            plan.deliverables.push(Deliverable {
                id,
                title: title_of(text),
                priority: priority(text),
                covers,
                ..Deliverable::default()
            });
        }
    }
}

#[cfg(test)]
mod tests;
