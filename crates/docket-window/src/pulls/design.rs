pub(super) mod picture;
use super::{Pull, Shell, images};
#[cfg(test)]
use super::{decision, forge};
use docket_core::{
    design_review::{Designs, Review},
    evidence::Source,
    forge::Repo,
    owner_ops::pull::{self, Approval, DesignEvidence, DisplayedEvidence, Pictures},
};
use gpui::{AppContext, Context};
use picture::{Picture, State};
#[cfg(test)]
use std::io;
use std::{ffi::OsStr, path::Path, sync::Arc};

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
        self.metadata.same_review_refs(&other.metadata)
            && self.body == other.body
            && self.review == other.review
    }

    fn review_design(&mut self, designs: &Designs, repo: &Repo) {
        let (review, evidence) =
            match pull::design_evidence(&self.metadata, &self.body, designs, repo) {
                DesignEvidence::Unmarked => return,
                DesignEvidence::Unreadable(review) => {
                    self.evidence = Evidence::Failed(format!(
                        "{}: cannot read design answers",
                        review.tickets.join(", ")
                    ));
                    return;
                }
                DesignEvidence::WrongOrigin(review) => (
                    review,
                    Evidence::Failed("pull does not match origin".into()),
                ),
                DesignEvidence::NeedsPictures(review) => (review, Evidence::Checking),
                DesignEvidence::Checked(review) => (review, Evidence::Checked),
            };
        self.review = Arc::new(review);
        self.evidence = evidence;
    }

    pub(super) fn approval(&self, state: pull::State) -> Option<Approval<'_>> {
        let evidence = match self.evidence {
            Evidence::Unmarked => DisplayedEvidence::Unmarked,
            Evidence::Checked => DisplayedEvidence::Checked,
            Evidence::Checking | Evidence::Failed(_) | Evidence::Pictures(_) => return None,
        };
        Approval::reviewed(&self.metadata, &self.body, &self.review, evidence, state)
    }
}

pub(super) struct ApprovalPictures<'a> {
    pub(super) dir: Option<&'a Path>,
    pub(super) path: Option<&'a OsStr>,
}

impl Pictures for ApprovalPictures<'_> {
    fn visible(&self, body: &str, source: Source) -> Vec<String> {
        images::screenshot_urls_for(&crate::markdown::parse(body), source)
    }

    fn readable(&self, root: &Path, url: &str, source: Source) -> bool {
        load(url, source, Some(root), self.dir, self.path).is_ok()
    }
}

pub(super) fn attach(mut rows: Vec<Pull>, root: &Path, repo: &Repo, watched: bool) -> Vec<Pull> {
    if !watched && !rows.is_empty() {
        let source = Source::for_repo(root);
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
    source: Source,
    root: Option<&Path>,
    dir: Option<&Path>,
    path: Option<&OsStr>,
) -> Result<(), images::Failure> {
    match source {
        Source::Local => {
            let root = root.ok_or(images::Failure::Setup("No project folder"))?;
            images::read_local_picture(root, url).map(drop)
        }
        Source::PrAssets => {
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
        let path = self.pulls.path.as_deref();
        pull.approval(pull.readiness().decision())
            .ok_or_else(|| io::Error::other("Pull or design changed. Review it again."))?
            .recheck(root, path, &ApprovalPictures { dir: None, path })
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
