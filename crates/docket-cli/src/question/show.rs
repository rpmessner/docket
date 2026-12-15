use super::{CliError, Questions, display, usage};
use std::io::Write as _;
pub(super) fn run(store: &Questions, args: &[String], json: bool) -> Result<(), CliError> {
    let [id] = args else {
        return Err(usage("expected question show <id>").into());
    };
    let (q, verdict) = store.show_with_design(id)?;
    if let Some(verdict) = verdict {
        if json {
            #[derive(serde::Serialize)]
            struct Design<'a> {
                #[serde(flatten)]
                question: super::JsonQuestion<'a>,
                #[serde(flatten)]
                verdict: docket_core::question::DesignVerdict,
            }
            return crate::output::json(&Design {
                question: super::json_question(&q),
                verdict,
            })
            .map_err(CliError::Stdout);
        }
        display(&q, false)?;
        writeln!(
            std::io::stdout().lock(),
            "Approved design: {}",
            verdict.approved_option.as_deref().unwrap_or("none")
        )?;
    } else {
        display(&q, json)?;
    }
    Ok(())
}
