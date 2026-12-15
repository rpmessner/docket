use std::io;

pub(crate) fn approval_verb(text: &str) -> bool {
    const VERBS: [&str; 4] = ["merge", "approve", "land", "ship"];
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .any(|word| VERBS.iter().any(|verb| word.eq_ignore_ascii_case(verb)))
}

fn mentions_pull(text: &str) -> bool {
    if docket_core::forge::contains_pull_url(text) {
        return true;
    }
    let mut previous = "";
    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        if word.eq_ignore_ascii_case("pr")
            || (previous.eq_ignore_ascii_case("pull") && word.eq_ignore_ascii_case("request"))
        {
            return true;
        }
        previous = word;
    }
    false
}

pub(crate) fn check_instruction(instruction: &str, copy: Option<&str>) -> io::Result<()> {
    let fields = std::iter::once(instruction).chain(copy);
    if fields.clone().any(|text| {
        approval_verb(text)
            || text
                .split(|c: char| !c.is_alphanumeric())
                .any(|word| word.eq_ignore_ascii_case("approval"))
    }) && fields.into_iter().any(mentions_pull)
    {
        return Err(crate::usage(
            "The open pull request itself asks for approval. Use docket hold <id> --reason <text> --waits-on <pull-request-url>. For a real owner step, describe the machine action and expected result instead of asking for approval or merge.",
        ));
    }
    Ok(())
}
