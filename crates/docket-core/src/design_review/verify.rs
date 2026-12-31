use super::{Body, Designs, Review, forge};
use std::collections::BTreeSet;

impl Designs {
    /// Check the literal value after `Design: `, including spaces within the option.
    #[must_use]
    pub fn verify_design(&self, line: &str) -> Review {
        let mut result = Review::default();
        let Some((id, identity)) = line
            .split_once(' ')
            .filter(|_| !line.contains(['\n', '\r', '\u{2028}', '\u{2029}']))
        else {
            result.gap(
                "",
                "Design",
                "expected ticket, question, proposal and option in",
            );
            return result;
        };
        if !self.known.contains(id) {
            result.gap(id, "Tickets", "unknown ticket in");
            return result;
        }
        let Some(pick) = self.marked.get(id) else {
            result.gap(id, "design label", "missing");
            return result;
        };
        result.tickets.push(id.to_owned());
        if self.unreadable {
            result.unreadable = true;
            result.gap("", "Design", "cannot read");
        } else if let Some(pick) = pick {
            let mut actual = identity.splitn(3, ' ');
            for (item, expected) in ["question", "proposal", "option"]
                .into_iter()
                .zip(pick.identity.splitn(3, ' '))
            {
                if actual.next() != Some(expected) {
                    result.gap(id, item, "wrong Design");
                }
            }
        } else {
            result.gap(id, "Design", "missing current approval for");
        }
        result
    }

    /// Run the window checklist with an exact build manifest instead of branch hints.
    #[must_use]
    pub fn check_body(&self, source: &str, base: &str, head: &str, tickets: &[&str]) -> Review {
        let Ok(body) = Body::parse(source) else {
            return Review::oversized(self.source);
        };
        let expected: BTreeSet<_> = tickets.iter().map(|s| (*s).to_owned()).collect();
        // Chain validation binds all proposal pictures to the checkout's GitHub origin.
        // Never take the expected repository from a capture in the body under test.
        let slug = expected
            .iter()
            .filter_map(|id| self.marked.get(id)?.as_ref())
            .find_map(|pick| {
                forge::design_asset(pick.proposal_images.first()?).map(|(repo, _)| repo)
            })
            .or_else(|| self.origin.as_ref().map(forge::Repo::slug))
            .unwrap_or("");
        let mut result = self.review(&body, expected.clone(), slug, base, head);
        if result.unreadable {
            return result;
        }
        if !expected.iter().any(|id| self.requires_review(id)) {
            result.gap("", "design ticket", "missing");
        }
        if expected.len() != tickets.len() {
            result.gap("", "Tickets", "duplicate");
        }
        for id in expected.difference(&self.known) {
            if !result
                .gaps
                .iter()
                .any(|g| g.subject == *id && g.item == "Tickets")
            {
                result.gap(id, "Tickets", "unknown ticket in");
            }
        }
        for id in body
            .tickets
            .iter()
            .flatten()
            .filter(|id| !expected.contains(*id))
        {
            result.gap(id, "Tickets", "unexpected ticket in");
        }
        for id in body.designs.keys().filter(|id| !self.requires_review(id)) {
            result.gap(id, "Design", "unexpected");
        }
        result.check_rows(&body, self.picked(&result));
        if self.source.is_local()
            && let Some(root) = &self.root
        {
            let missing: Vec<_> = result
                .images
                .iter()
                .filter(|capture| crate::evidence::open_local(root, &capture.url).is_err())
                .map(|capture| (capture.key.clone(), capture.side))
                .collect();
            for (key, side) in missing {
                result.gap(&key, side, "missing on this machine");
            }
        }
        result
    }
}
