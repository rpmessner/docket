use super::{Pull, Shell, decision, forge, images};
use docket_core::{
    design_review::{Designs, Review},
    forge::Repo,
};
use gpui::{AppContext, Context};
use std::{ffi::OsStr, io, path::Path, sync::Arc, time::Duration};

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) enum Evidence {
    #[default]
    Unmarked,
    Checking,
    Failed(String),
    Checked,
}
impl Evidence {
    pub(super) fn available(&self) -> bool {
        matches!(self, Self::Unmarked | Self::Checked)
    }
}

impl Pull {
    pub(super) fn same_inputs(&self, other: &Self) -> bool {
        self.url == other.url
            && self.head_ref_oid == other.head_ref_oid
            && self.base_ref_oid == other.base_ref_oid
            && self.head_ref_name == other.head_ref_name
            && self.body == other.body
            && self.review == other.review
    }

    fn review_design(&mut self, designs: &Designs, repo: &Repo) {
        let review = designs.check(
            &self.body,
            &self.head_ref_name,
            repo.slug(),
            &self.base_ref_oid,
            &self.head_ref_oid,
        );
        if review.tickets.is_empty() {
            return;
        }
        if review.unreadable {
            self.evidence = Evidence::Failed(format!(
                "{}: cannot read design answers",
                review.tickets.join(", ")
            ));
            return;
        }
        self.evidence = if !self.url.eq_ignore_ascii_case(&repo.pull(self.number)) {
            Evidence::Failed("pull does not match origin".into())
        } else if review.images.is_empty() || review.images.len() > images::COUNT {
            Evidence::Checked
        } else if !images::includes_captures(&self.body, &review) {
            Evidence::Failed("required pictures are outside the screenshot viewer".into())
        } else {
            Evidence::Checking
        };
        self.review = Arc::new(review);
    }

    // Called under both the checkout write lock and the per-pull publication lock.
    pub(super) fn recheck(
        &self,
        root: &Path,
        path: Option<&OsStr>,
        dir: Option<&Path>,
    ) -> io::Result<()> {
        let changed = || io::Error::other("Pull or design changed. Review it again.");
        let designs = Designs::load(root).map_err(io::Error::other)?;
        // With no marked tickets there is no possible design association, even
        // after a body edit. Preserve the ordinary local click and follow-up read.
        if designs.is_empty() && self.evidence == Evidence::Unmarked {
            return Ok(());
        }
        let remote = forge::checkout(root);
        let repo = remote.repo().ok_or_else(changed)?;
        let mut live = forge::fetch(repo, root, path, Duration::from_secs(12))
            .map_err(io::Error::other)?
            .into_iter()
            .find(|row| row.url == self.url)
            .ok_or_else(changed)?;
        live.review_design(&designs, repo);
        if !self.same_inputs(&live) || !live.review.gaps.is_empty() || !self.evidence.available() {
            return Err(changed());
        }
        if live.evidence == Evidence::Checking {
            live.evidence = validate(&live.review, dir, path);
        }
        if decision::step(live.decision(false), decision::Event::Approve).is_err() {
            return Err(changed());
        }
        Ok(())
    }
}

pub(super) fn attach(mut rows: Vec<Pull>, root: &Path, repo: &Repo, watched: bool) -> Vec<Pull> {
    if !watched && !rows.is_empty() {
        let designs = Designs::load(root);
        for row in &mut rows {
            if let Ok(snapshot) = &designs {
                row.review_design(snapshot, repo);
            } else {
                row.evidence = Evidence::Failed("cannot read tickets or design answers".into());
            }
        }
    }
    rows
}

fn validate(review: &Review, dir: Option<&Path>, path: Option<&OsStr>) -> Evidence {
    let Some(dir) = dir else {
        return Evidence::Failed("no screenshot cache".into());
    };
    for picture in &review.images {
        if images::load(dir, &picture.url, path).is_err() {
            let file = picture
                .url
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .trim_end_matches("?raw=true");
            return Evidence::Failed(format!(
                "{}: cannot load {} ({file})",
                picture.key, picture.side
            ));
        }
    }
    Evidence::Checked
}

// The Arc identifies one fetch, including body-only edits and retries on the same head.
fn complete(rows: &mut [Pull], review: &Arc<Review>, result: Evidence) -> bool {
    let Some(row) = rows
        .iter_mut()
        .find(|p| p.evidence == Evidence::Checking && Arc::ptr_eq(&p.review, review))
    else {
        return false;
    };
    row.evidence = result;
    true
}

impl Shell {
    pub(super) fn check_captures(&self, root: &Path, cx: &Context<Self>) {
        let Some(rows) = self.pulls.listings.get(root).and_then(|c| c.rows.as_ref()) else {
            return;
        };
        let pending: Vec<_> = rows
            .iter()
            .filter(|row| row.evidence == Evidence::Checking)
            .map(|row| Arc::clone(&row.review))
            .collect();
        if pending.is_empty() {
            return;
        }
        let root = root.to_owned();
        let path = self.pulls.path.clone();
        let dir = self.journal.as_ref().map(|j| j.0.join("pull-images"));
        cx.spawn(async move |this, cx| {
            for review in pending {
                let dir = dir.clone();
                let path = path.clone();
                let (review, result) = cx
                    .background_spawn(async move {
                        let result = validate(&review, dir.as_deref(), path.as_deref());
                        (review, result)
                    })
                    .await;
                if !this
                    .update(cx, |shell, cx| {
                        if !shell
                            .pulls
                            .listings
                            .get_mut(&root)
                            .and_then(|c| c.rows.as_mut())
                            .is_some_and(|rows| complete(rows, &review, result))
                        {
                            return false;
                        }
                        shell.check_alerts(cx);
                        cx.notify();
                        true
                    })
                    .unwrap_or(false)
                {
                    return;
                }
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_success_cannot_enable_a_new_listing_or_replace_a_failure() {
        let mut rows = forge::parse(crate::pulls::tests::SAMPLE.as_bytes()).unwrap();
        let p = rows.first_mut().unwrap();
        p.evidence = Evidence::Checking;
        let old = Arc::clone(&p.review);
        p.body = "edited".into();
        p.review = Arc::new(Review::default());
        let current = Arc::clone(&p.review);
        assert!(!complete(&mut rows, &old, Evidence::Checked));
        assert!(complete(
            &mut rows,
            &current,
            Evidence::Failed("missing image".into())
        ));
        assert!(!complete(&mut rows, &current, Evidence::Checked));
        assert!(decision::step(rows[0].decision(false), decision::Event::Approve).is_err());
    }
}
