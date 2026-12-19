pub(super) mod picture;
use super::{Pull, Shell, decision, forge, images};
use docket_core::{
    design_review::{Designs, Review},
    forge::Repo,
};
use gpui::{AppContext, Context};
use picture::{Picture, State};
use std::{ffi::OsStr, io, path::Path, sync::Arc, time::Duration};

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) enum Evidence {
    #[default]
    Unmarked,
    Checking,
    Failed(String),
    Pictures(Vec<Picture>),
    Checked,
}
impl Evidence {
    #[cfg(test)]
    pub(super) fn download_fixture(
        capture: &docket_core::design_review::Capture,
        trying: bool,
    ) -> Self {
        let mut picture =
            Picture::check(capture, Err(images::Failure::Download("GitHub timed out")));
        if trying {
            assert!(picture.retry().is_some());
        }
        Self::Pictures(vec![picture])
    }
    #[cfg(test)]
    pub(super) fn outside_fixture(capture: &docket_core::design_review::Capture) -> Self {
        let reason = format!(
            "Outside the picture viewer. The coordinator must move it into the first {} pictures.",
            images::COUNT
        );
        Self::Pictures(vec![Picture::check(
            capture,
            Err(images::Failure::Replace("Outside viewer", reason)),
        )])
    }
    pub(super) fn pictures(&self) -> &[Picture] {
        match self {
            Self::Pictures(rows) => rows,
            Self::Unmarked | Self::Checked | Self::Checking | Self::Failed(_) => &[],
        }
    }

    pub(super) fn reasons(&self) -> impl Iterator<Item = String> {
        self.pictures().iter().map(|p| {
            format!(
                "{} {}: {}",
                p.capture.key,
                p.capture.side,
                p.reason.replace(',', "")
            )
        })
    }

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
            && self.base_ref_name == other.base_ref_name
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
        let rules = docket_core::pull::rules::Rules::resolve(root);
        if rules.error().is_some() {
            return Err(io::Error::other("Work branch unknown: run docket branch"));
        }
        let work_branch = rules.work_branch();
        let recorded = if work_branch.is_some() {
            Some(
                docket_core::pull::recorded::Recorded::load(root)
                    .map_err(|_error| io::Error::other("Cannot read recorded pull requests"))?,
            )
        } else {
            None
        };
        if work_branch.is_some_and(|branch| {
            branch != self.base_ref_name
                || recorded
                    .as_ref()
                    .is_some_and(|r| !r.recognizes_pull(&self.url, &self.head_ref_name))
        }) {
            return Err(changed());
        }
        // With no marked tickets there is no possible design association, even
        // after a body edit. Preserve the ordinary local click and follow-up read.
        if designs.is_empty() && self.evidence == Evidence::Unmarked {
            return Ok(());
        }
        let remote = docket_core::Repository::code_remote(root).unwrap_or_default();
        let repo = remote.repo().ok_or_else(changed)?;
        let mut live = forge::fetch(repo, root, path, Duration::from_secs(12))
            .map_err(io::Error::other)?
            .into_iter()
            .find(|row| row.url == self.url)
            .ok_or_else(changed)?;
        let scope = if let Some(branch) = work_branch {
            if recorded
                .as_ref()
                .is_some_and(|r| !r.recognizes_pull(&live.url, &live.head_ref_name))
            {
                decision::Scope::Unrecorded
            } else if branch != live.base_ref_name {
                decision::Scope::OtherTarget
            } else {
                decision::Scope::Allowed
            }
        } else {
            decision::Scope::Allowed
        };
        live.review_design(&designs, repo);
        if !self.same_inputs(&live) || !live.review.gaps.is_empty() || !self.evidence.available() {
            return Err(changed());
        }
        if live.evidence == Evidence::Checking {
            live.evidence = validate(&live.review, &live.body, root, dir, path);
        }
        if decision::step(live.decision(false, scope), decision::Event::Approve).is_err() {
            return Err(changed());
        }
        Ok(())
    }
}

pub(super) fn attach(mut rows: Vec<Pull>, root: &Path, repo: &Repo, watched: bool) -> Vec<Pull> {
    if !watched && !rows.is_empty() {
        let source = docket_core::evidence::Source::for_repo(root);
        let designs = Designs::load(root);
        for row in &mut rows {
            if source.is_local() {
                row.screenshots = images::screenshot_count_for(&row.body, source);
            }
            if let Ok(snapshot) = &designs {
                row.review_design(snapshot, repo);
            } else {
                row.evidence = Evidence::Failed("cannot read tickets or design answers".into());
            }
        }
    }
    rows
}

fn load(
    url: &str,
    source: docket_core::evidence::Source,
    root: Option<&Path>,
    dir: Option<&Path>,
    path: Option<&OsStr>,
) -> Result<(), images::Failure> {
    match source {
        docket_core::evidence::Source::Local => {
            let root = root.ok_or(images::Failure::Setup("No project folder"))?;
            images::read_local_picture(root, url).map(drop)
        }
        docket_core::evidence::Source::PrAssets => {
            let dir = dir.ok_or(images::Failure::Setup("No picture cache"))?;
            images::read_picture(dir, url, path, &[]).map(drop)
        }
    }
}

fn validate(
    review: &Review,
    body: &str,
    root: &Path,
    dir: Option<&Path>,
    path: Option<&OsStr>,
) -> Evidence {
    let urls = images::screenshot_urls_for(&crate::markdown::parse(body), review.source);
    let mut failures = Vec::new();
    for capture in &review.images {
        let result = if urls.contains(&capture.url) {
            load(&capture.url, review.source, Some(root), dir, path)
        } else {
            Err(images::Failure::Replace(
                "Outside viewer",
                format!(
                    "Outside the picture viewer. The coordinator must move it into the first {} pictures.",
                    images::COUNT
                ),
            ))
        };
        let picture = Picture::check(capture, result);
        if picture.state != State::Passed {
            failures.push(picture);
        }
    }
    if failures.is_empty() {
        Evidence::Checked
    } else {
        Evidence::Pictures(failures)
    }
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
    #[cfg(test)]
    pub(crate) fn recheck_first_pull(&self, root: &Path) -> io::Result<()> {
        let pull = self
            .pulls
            .listings
            .get(root)
            .and_then(|c| c.rows.as_ref())
            .and_then(|rows| rows.first())
            .ok_or_else(|| io::Error::other("missing pull"))?;
        pull.recheck(root, self.pulls.path.as_deref(), None)
    }

    fn picture_rows(
        &mut self,
        review: &Arc<Review>,
    ) -> Option<(std::path::PathBuf, &mut Evidence)> {
        self.pulls.listings.iter_mut().find_map(|(root, cache)| {
            cache
                .rows
                .iter_mut()
                .flatten()
                .find(|p| Arc::ptr_eq(&p.review, review))
                .map(|p| (root.clone(), &mut p.evidence))
        })
    }

    pub(super) fn retry_picture(
        &mut self,
        review: Arc<Review>,
        url: String,
        cx: &mut Context<Self>,
    ) {
        let Some((root, Evidence::Pictures(rows))) = self.picture_rows(&review) else {
            return;
        };
        let Some(attempt) = rows
            .iter_mut()
            .find(|p| p.capture.url == url)
            .and_then(Picture::retry)
        else {
            return;
        };
        cx.notify();
        let source = review.source;
        let path = self.pulls.path.clone();
        let dir = self.journal.as_ref().map(|j| j.0.join("pull-images"));
        cx.spawn(async move |this, cx| {
            let (url, result) = cx
                .background_spawn(async move {
                    let result = load(&url, source, Some(&root), dir.as_deref(), path.as_deref());
                    (url, result)
                })
                .await;
            drop(this.update(cx, |shell, cx| {
                let Some((_, evidence)) = shell.picture_rows(&review) else {
                    return;
                };
                let Evidence::Pictures(rows) = evidence else {
                    return;
                };
                let Some(picture) = rows.iter_mut().find(|p| p.capture.url == url) else {
                    return;
                };
                if !picture.complete(&attempt, result) {
                    return;
                }
                rows.retain(|p| p.state != State::Passed);
                if rows.is_empty() {
                    *evidence = Evidence::Checked;
                }
                shell.check_alerts(cx);
                cx.notify();
            }));
        })
        .detach();
    }

    pub(super) fn check_captures(&self, root: &Path, cx: &Context<Self>) {
        let Some(rows) = self.pulls.listings.get(root).and_then(|c| c.rows.as_ref()) else {
            return;
        };
        let pending: Vec<_> = rows
            .iter()
            .filter(|row| row.evidence == Evidence::Checking)
            .map(|row| (Arc::clone(&row.review), Arc::clone(&row.body)))
            .collect();
        if pending.is_empty() {
            return;
        }
        let root = root.to_owned();
        let path = self.pulls.path.clone();
        let dir = self.journal.as_ref().map(|j| j.0.join("pull-images"));
        cx.spawn(async move |this, cx| {
            for (review, body) in pending {
                let check_root = root.clone();
                let dir = dir.clone();
                let path = path.clone();
                let (review, result) = cx
                    .background_spawn(async move {
                        let result =
                            validate(&review, &body, &check_root, dir.as_deref(), path.as_deref());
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
        assert!(
            decision::step(
                rows[0].decision(false, decision::Scope::Allowed),
                decision::Event::Approve
            )
            .is_err()
        );
    }
}
