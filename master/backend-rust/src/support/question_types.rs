pub const ALL: &[&str] = &[
    "single_choice",
    "multiple_select",
    "true_false",
    "fill_blank",
    "short_answer",
    "essay",
    "matching",
    "ordering",
    "image",
    "mathematical",
];

pub const OBJECTIVE_WITH_OPTIONS: &[&str] = &[
    "single_choice",
    "multiple_select",
    "true_false",
    "image",
    "mathematical",
];

pub const USES_ANSWER_PAYLOAD: &[&str] =
    &["fill_blank", "short_answer", "essay", "matching", "ordering"];

pub fn is_valid(t: &str) -> bool {
    ALL.contains(&t)
}

pub fn uses_options(t: &str) -> bool {
    OBJECTIVE_WITH_OPTIONS.contains(&t)
}

pub fn uses_answer_payload(t: &str) -> bool {
    USES_ANSWER_PAYLOAD.contains(&t)
}
