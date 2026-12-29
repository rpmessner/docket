use super::{
    Pull, Receipt, Shell,
    decision::{self, Event, State},
    forge,
};
use crate::theme::Icon;
use crate::theme::Theme;
use crate::{kit, model::Checkout};
use std::collections::BTreeMap;
mod actions;
mod header;
mod ledger;
mod project_type;
use gpui::{Div, div, prelude::*, rgb};

const HEADER_HELP: &str = "Approve records your assent in docket; Send back asks the coordinator for a fix. Neither merges or changes the pull request.";

type QueueRow<'a> = (&'a Checkout, &'a Pull, &'a super::Cache);

fn pull_color(t: Theme, state: State) -> u32 {
    match state {
        State::Approved => t.closed,
        State::Mergeable => t.colors[1],
        State::Pending => t.colors[0],
        State::Draft
        | State::Checking
        | State::MissingEvidence
        | State::OtherTarget
        | State::Release
        | State::Unrecorded
        | State::Stacked => t.muted,
        State::Failing | State::Conflicts | State::SentBack => t.colors[2],
    }
}

fn pull_block(
    t: Theme,
    color: u32,
    source: String,
    action: Option<header::Action>,
    kind: Option<&'static str>,
    ticket: Option<&str>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .rounded(gpui::px(11.))
        .bg(rgb(t.surface))
        .border_l(gpui::px(3.))
        .border_color(rgb(color))
        .p_3()
        .child(header::render(t, source, kind, ticket, action))
}
fn pull_title_line(t: Theme, expanded: bool, title: impl IntoElement) -> Div {
    div()
        .text_color(rgb(t.foreground))
        .text_size(gpui::px(13.))
        .items_start()
        .font_weight(gpui::FontWeight::MEDIUM)
        .flex()
        .gap_1()
        .child(Icon::Github.draw(14., t.muted).mt(gpui::px(3.)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .map(crate::hit!("pull title slot"))
                .child(
                    div()
                        .whitespace_normal()
                        // GPUI estimates the clamp in one font before shaping the mono
                        // number and UI title. Reserve an em per line for the difference.
                        .when(!expanded, |mut d| {
                            // Let the shaped ellipsis use the reserve, not a clipped glyph.
                            d.text_style().line_clamp = Some(2);
                            d.mr(gpui::px(26.)).text_ellipsis()
                        })
                        .child(title),
                ),
        )
}
fn pull_metadata(t: Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .text_size(gpui::px(11.5))
        .text_color(rgb(t.muted))
}
fn compact_requirements(t: Theme, p: &Pull) -> Option<Div> {
    let mut chips = project_type::chips(t, p).peekable();
    chips.peek()?;
    Some(
        pull_metadata(t)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .min_w_0()
                    .child(Icon::Branch.draw(13., t.muted))
                    .child(div().min_w_0().truncate().child(p.head_ref_name.clone())),
            )
            .children(chips),
    )
}

fn pull_summary(title: Div, meta: Div) -> Div {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_1()
        .child(title)
        .child(meta.map(crate::hit!("pull metadata")))
}
fn identifier_note(
    text: String,
    prefix_len: usize,
    color: u32,
    cx: &gpui::App,
) -> gpui::StyledText {
    let style = gpui::TextStyle {
        color: rgb(color).into(),
        font_family: crate::theme::ui_font(cx).into(),
        ..Default::default()
    };
    let mut identifier = style.to_run(text.len().saturating_sub(prefix_len));
    identifier.font.family = crate::theme::mono(cx).into();
    gpui::StyledText::new(text).with_runs(vec![style.to_run(prefix_len), identifier])
}

fn merge_blocker_line(p: &Pull, t: Theme, cx: &gpui::App) -> Option<Div> {
    if p.explanation.release_target {
        return None;
    }
    let (prefix, ids) = match p.open_blockers() {
        [] => return None,
        [id] => ("Merge blocked by ticket ", id.clone()),
        ids => ("Merge blocked by tickets ", ids.join(", ")),
    };
    let text = format!("{prefix}{ids}");
    Some(
        div()
            .text_size(gpui::px(12.))
            .line_height(gpui::px(18.))
            .map(crate::hit!(text.clone()))
            .child(identifier_note(text, prefix.len(), t.colors[2], cx)),
    )
}

fn earlier_receipt(t: Theme, label: String) -> Div {
    div()
        .text_sm()
        .text_color(rgb(t.needs_you))
        .map(crate::hit!(label.clone()))
        .child(label)
}

fn pull_section(t: Theme, heading: String, compact: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .when(compact, Styled::gap_2)
        .when(!compact, Styled::gap_3)
        .mt_1()
        .pt_3()
        .border_t_1()
        .border_color(rgb(t.border))
        .child(
            div()
                .text_xs()
                .text_color(rgb(t.muted))
                .map(crate::hit!(heading.clone()))
                .child(heading),
        )
}

fn combined_pull_header(
    t: Theme,
    name: &str,
    p: &Pull,
    target: &str,
    state: State,
    status: &str,
    ticket: Option<&str>,
) -> Div {
    let number = p.number;
    let kind = project_type::name(p);
    let color = pull_color(t, state);
    let icon = match state {
        State::Approved => Some(Icon::Approved),
        State::Conflicts => Some(Icon::Conflict),
        State::Failing => Some(Icon::Error),
        State::Mergeable
        | State::Pending
        | State::Draft
        | State::MissingEvidence
        | State::Checking
        | State::SentBack
        | State::OtherTarget
        | State::Release
        | State::Unrecorded
        | State::Stacked => None,
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .pb_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .min_w_0()
                .text_size(gpui::px(11.5))
                .text_color(rgb(t.muted))
                .when(ticket.is_some(), Styled::flex_1)
                .map(crate::hit!(format!("pull source #{number}")))
                .child(t.mark(name))
                .child(div().min_w_0().truncate().child(kind.map_or_else(
                    || format!("Local · {name} · GitHub · #{number}{target}"),
                    |kind| format!("Local · {name} · {kind} · GitHub · #{number}{target}"),
                ))),
        )
        .children(ticket.map(|id| crate::number::pull_header_copy(id, t)))
        .child(
            kit::status_receipt(status.into(), color, icon)
                .map(crate::hit!(format!("Pull {name} #{number} {status}")))
                .h(gpui::px(22.))
                .px(gpui::px(8.))
                .text_size(gpui::px(11.)),
        )
}

fn push_stack<'a>(
    mut list: Div,
    parent: &'a Pull,
    stacked: &[&'a Pull],
    cache: &super::Cache,
    compact: bool,
    t: Theme,
    render: &impl Fn(&'a Pull) -> gpui::Stateful<Div>,
) -> Div {
    let gap = if compact { -8. } else { -12. };
    for &child in stacked {
        if cache.stacked_parent(child).map(|q| q.number) == Some(parent.number) {
            let has_grandchildren = stacked
                .iter()
                .any(|g| cache.stacked_parent(g).map(|q| q.number) == Some(child.number));
            let content = if has_grandchildren {
                div().flex_1().min_w_0().child(push_stack(
                    div()
                        .flex()
                        .flex_col()
                        .when(compact, Styled::gap_2)
                        .when(!compact, Styled::gap_3),
                    child,
                    stacked,
                    cache,
                    compact,
                    t,
                    render,
                ))
            } else {
                div().flex_1().min_w_0().child(render(child))
            };
            list = list.child(
                div()
                    .flex()
                    .child(
                        div()
                            .flex_none()
                            .w(gpui::px(14.))
                            .ml(gpui::px(10.))
                            .mb(gpui::px(gap))
                            .border_l_2()
                            .border_t_2()
                            .rounded_tl(gpui::px(8.))
                            .mt(gpui::px(22.))
                            .border_color(rgb(t.border)),
                    )
                    .child(content),
            );
        }
    }
    list.child(render(parent))
}
fn waiting_header(t: Theme, count: usize, detail: Option<String>, compact: bool) -> Div {
    let status = if count > 0 {
        #[cfg(test)]
        let label = format!("{count} waiting");
        t.waiting_count(count, "waiting").map(crate::hit!(label))
    } else {
        t.waiting_count_zero("Nothing waiting")
            .flex_none()
            .map(crate::hit!("Nothing waiting"))
    };
    let mut row = div()
        .flex()
        .items_center()
        .min_w_0()
        .gap_1()
        .text_sm()
        .when(compact, Styled::text_xs)
        .map(crate::hit!("pulls waiting header"))
        .child(status);
    if let Some(detail) = detail {
        row = row
            .child(
                div()
                    .flex_none()
                    .text_color(rgb(t.muted))
                    .map(crate::hit!("pulls waiting separator"))
                    .child("·"),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(t.muted))
                    .map(crate::hit!(detail.clone()))
                    .child(detail),
            );
    }
    row
}
impl Shell {
    fn pull_click(&mut self, hit: &str) {
        self.flush_wheel();
        self.handled_release = true;
        self.source = "click";
        self.click(Some(hit));
        self.source = "window";
    }
    pub(crate) fn outage_heading(&self, t: Theme, cx: &Context<Self>) -> Option<Div> {
        if !self.desk.decision.pulls() {
            return None;
        }
        let model = self.model.as_ref()?;
        let remote = model.remotes.get(&model.repos.get(self.repo)?.root)?;
        remote.repo()?;
        Some(Self::pull_heading(Some(forge::heading(remote)), t, cx))
    }

    fn pull_heading(
        heading: Option<(String, Option<String>)>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let mut header = div().flex().items_center().gap_2().flex_wrap().child(
            div()
                .font_weight(gpui::FontWeight::MEDIUM)
                .child("Pull requests"),
        );
        if let Some((label, url)) = heading {
            let link = div().text_sm().min_w_0().truncate().child(label);
            if let Some(url) = url {
                header = header.child(
                    link.id("host-pulls")
                        .map(crate::hit!("host pulls"))
                        .text_color(rgb(t.accent))
                        .cursor_pointer()
                        .hover(Styled::underline)
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            shell.pull_click("Open pull requests");
                            shell.evidence.external(url.clone().into());
                            shell.evidence.launch(cx);
                        })),
                );
            } else {
                header = header.child(link.text_color(rgb(t.muted)));
            }
        }
        header
    }

    fn combined_pull_card(
        &self,
        repo: &Checkout,
        p: &Pull,
        cache: &super::Cache,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let root = repo.root.clone();
        let name = crate::model::name(&root);
        let url = p.url.clone();
        let questions = self.checkout_questions(&root);
        let state = cache.decision(p);
        let status = match state {
            State::Approved => "Approved",
            State::Mergeable => "Mergeable",
            State::MissingEvidence => "Not ready: design evidence",
            State::Checking if !p.evidence.pictures().is_empty() => "Cannot check design",
            State::Checking => "Checking design evidence",
            State::Draft => "Draft",
            State::Failing => "Checks failed",
            State::Conflicts => "Conflicts",
            State::Pending => "Pending",
            State::SentBack => "Sent back",
            State::OtherTarget => "Other target branch",
            State::Release | State::Unrecorded => "Managed on GitHub",
            State::Stacked => "Waiting on parent",
        };
        let target = if cache.restricted() || state == State::Release {
            format!(" · → {}", p.base_ref_name)
        } else {
            String::new()
        };
        let color = pull_color(t, state);
        div()
            .id(gpui::SharedString::from(format!(
                "combined-pull-{}-{}",
                root.display(),
                p.number
            )))
            .group("ticket-number")
            .border_l(gpui::px(3.))
            .border_color(rgb(color))
            .p_3()
            .rounded_md()
            .bg(rgb(t.surface))
            .cursor_pointer()
            .hover(|d| d.bg(rgb(t.border)))
            .map(crate::hit!(format!("Pull {name} #{}", p.number)))
            .child(combined_pull_header(
                t,
                &name,
                p,
                &target,
                state,
                status,
                repo.readable().and_then(|r| p.ticket_hint(r)),
            ))
            .children(merge_blocker_line(p, t, cx))
            .when(state != State::Release, |row| {
                row.children(self.check_lines(p, t, false, cx))
            })
            .child(
                div()
                    .line_clamp(2)
                    .text_ellipsis()
                    .map(crate::hit!(format!("pull title #{}", p.number)))
                    .child(p.title.clone()),
            )
            .children(compact_requirements(t, p))
            .children(actions::send_back_receipt(p, state, t))
            .children(self.evidence_panel(p, t, cx))
            .when_some(
                match state {
                    State::OtherTarget => Some("You merge and deploy this one yourself."),
                    State::Release => Some("Release branch"),
                    State::Unrecorded => Some("Not from Docket. Managed on GitHub."),
                    State::Stacked => Some("Waiting for the one below it."),
                    State::Mergeable
                    | State::Pending
                    | State::Draft
                    | State::Failing
                    | State::Conflicts
                    | State::MissingEvidence
                    | State::Checking
                    | State::SentBack
                    | State::Approved => None,
                },
                |row, text| {
                    row.child(
                        div()
                            .text_sm()
                            .text_color(rgb(t.muted))
                            .map(crate::hit!(text))
                            .child(text),
                    )
                },
            )
            .when_some(cache.stale(p, questions), |row, earlier| {
                row.child(self.pulls.earlier_label(&earlier))
            })
            .on_click(cx.listener(move |s, _, _, cx| {
                s.open_listed_pull(&root, url.clone(), cx);
            }))
    }

    pub(crate) fn desk_pull_refresh(&self, t: Theme, cx: &Context<Self>) -> gpui::Stateful<Div> {
        let busy = self.pulls.listings.iter().any(|(root, cache)| {
            cache.busy()
                && if self.all_projects() {
                    !self.parked(root)
                } else {
                    self.decision_root() == Some(root.as_path())
                }
        });
        let state = if busy {
            kit::State::Busy("Refreshing…")
        } else {
            kit::State::Rest
        };
        kit::secondary(t, "desk-refresh", "Refresh".into(), state).on_click(cx.listener(
            |s, _, _, cx| {
                if s.desk_open_pulls() {
                    s.pull_click("Refresh");
                    s.fetch_pulls(super::Trigger::Manual, cx);
                }
            },
        ))
    }

    fn queue_header(&self, t: Theme, cx: &Context<Self>) -> Div {
        let caches = || {
            self.model
                .iter()
                .flat_map(|model| &model.repos)
                .filter(|repo| repo.lists_pulls())
                .filter_map(|repo| self.pulls.listings.get(&repo.root))
        };
        let oldest = caches()
            .filter_map(|cache| Some((cache.last_read()?, cache)))
            .min_by_key(|(read, _)| *read)
            .and_then(|(_, cache)| cache.age(cx.background_executor().now()));
        let busy = caches().any(super::Cache::busy);
        let face = if busy {
            kit::State::Busy("Refreshing…")
        } else {
            kit::State::Rest
        };
        let refresh = kit::secondary(t, "refresh-all-pulls", "Refresh".into(), face)
            .flex_row_reverse()
            .child(Icon::Refresh.draw(15., if busy { t.colors[0] } else { t.muted }))
            .on_click(cx.listener(|shell, _, _, cx| {
                if shell.combined_pull_queue() {
                    shell.pull_click("Refresh");
                    shell.fetch_pulls(super::Trigger::Manual, cx);
                }
            }));
        let controls = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_none()
            .ml_auto()
            .when_some(oldest, |row, age| {
                row.child(
                    div()
                        .text_xs()
                        .text_color(rgb(t.muted))
                        .map(crate::hit!(age.clone()))
                        .child(age),
                )
            })
            .child(refresh);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_2()
            .child(waiting_header(
                t,
                self.queue_count(true),
                Some("Oldest first".into()),
                self.decision_width() < 400,
            ))
            .child(controls)
    }

    pub(crate) fn combined_pulls(&self, t: Theme, cx: &Context<Self>) -> Div {
        let mut list = div().flex().flex_col().gap_2().p_3().when_some(
            self.pulls.order.focus.as_ref(),
            InteractiveElement::track_focus,
        );
        for repo in self
            .model
            .iter()
            .flat_map(|m| &m.repos)
            .filter(|r| r.lists_pulls())
        {
            let Some(cache) = self.pulls.listings.get(&repo.root) else {
                continue;
            };
            if let Some(reason) = &cache.error {
                list = list.child(div().text_color(rgb(t.needs_you)).child(format!(
                    "{} · Stale · {reason}",
                    crate::model::name(&repo.root)
                )));
            }
        }
        list = list.child(self.queue_header(t, cx));
        let mut recorded = Vec::new();
        let mut stacked = Vec::new();
        let mut orphan_stacked = Vec::new();
        let mut other_target = Vec::new();
        let mut unrecorded = Vec::new();
        for item @ (_, p, cache) in self.ordered_pulls() {
            match cache.scope(p) {
                decision::Scope::Allowed => recorded.push(item),
                decision::Scope::Stacked if cache.stacked_parent(p).is_some() => {
                    stacked.push(item);
                }
                decision::Scope::Stacked => orphan_stacked.push(item),
                decision::Scope::OtherTarget | decision::Scope::Release => other_target.push(item),
                decision::Scope::Unrecorded => unrecorded.push(item),
            }
        }
        let repo_stacked = |root: &std::path::Path| -> Vec<&Pull> {
            stacked
                .iter()
                .filter(|(r, _, _)| r.root == root)
                .map(|(_, p, _)| *p)
                .collect()
        };
        list = self.combined_recorded_cards(list, recorded, &repo_stacked, t, cx);
        for (repo, p, cache) in orphan_stacked {
            let children = repo_stacked(&repo.root);
            list = push_stack(list, p, &children, cache, true, t, &|pull| {
                self.combined_pull_card(repo, pull, cache, t, cx)
            });
        }
        if !other_target.is_empty() {
            let mut section = pull_section(
                t,
                format!(
                    "Other target branches {}",
                    Theme::count_bracket(other_target.len())
                ),
                true,
            );
            for (repo, p, cache) in other_target {
                let children = repo_stacked(&repo.root);
                section = push_stack(section, p, &children, cache, true, t, &|pull| {
                    self.combined_pull_card(repo, pull, cache, t, cx)
                });
            }
            list = list.child(section);
        }
        if !unrecorded.is_empty() {
            let mut section = pull_section(
                t,
                format!(
                    "Managed on GitHub {}",
                    Theme::count_bracket(unrecorded.len())
                ),
                true,
            );
            for (repo, p, cache) in unrecorded {
                section = section.child(self.combined_pull_card(repo, p, cache, t, cx));
            }
            list = list.child(section);
        }
        list
    }
    fn combined_recorded_cards<'a>(
        &self,
        mut list: Div,
        recorded: Vec<QueueRow<'a>>,
        repo_stacked: &impl Fn(&std::path::Path) -> Vec<&'a Pull>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let mut sent = BTreeMap::<_, Vec<_>>::new();
        let mut rest = Vec::new();
        let render = |repo: &Checkout, pull: &Pull, cache: &super::Cache| {
            if cache.scope(pull) == decision::Scope::Allowed {
                self.listed_pull(repo, pull, t, cx)
            } else {
                self.combined_pull_card(repo, pull, cache, t, cx)
            }
        };
        for (repo, p, cache) in recorded {
            if cache.waiting(p) {
                list = push_stack(
                    list,
                    p,
                    &repo_stacked(&repo.root),
                    cache,
                    true,
                    t,
                    &|pull| render(repo, pull, cache),
                );
            } else if cache.decision(p) == State::SentBack {
                sent.entry(&repo.root).or_default().push((repo, p, cache));
            } else {
                rest.push((repo, p, cache));
            }
        }
        for (root, rows) in sent {
            let name = crate::model::name(root);
            let heading = div()
                .flex()
                .items_center()
                .gap_2()
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(t.muted))
                .map(crate::hit!(format!("Sent back in {name}")))
                .child(t.mark(&name))
                .child(name)
                .child(div().flex_1().h(gpui::px(1.)).bg(rgb(t.border)));
            let mut group = div().flex().flex_col().gap_2().mt_2().child(heading);
            let children = repo_stacked(root);
            for (repo, p, cache) in rows {
                group = push_stack(group, p, &children, cache, true, t, &|pull| {
                    render(repo, pull, cache)
                });
            }
            list = list.child(group);
        }
        for (repo, p, cache) in rest {
            list = push_stack(
                list,
                p,
                &repo_stacked(&repo.root),
                cache,
                true,
                t,
                &|pull| {
                    if pull.carried_from.is_some() && cache.scope(pull) == decision::Scope::Allowed
                    {
                        self.listed_pull(repo, pull, t, cx)
                    } else {
                        self.combined_pull_card(repo, pull, cache, t, cx)
                    }
                },
            );
        }
        list
    }

    fn unavailable_pulls(&self, repo: &Checkout, t: Theme) -> Option<Div> {
        self.model
            .as_ref()?
            .links
            .get(&repo.root)?
            .checkout
            .as_ref()
            .err()?;
        let message = "Pull requests are unavailable. You can still read tickets.";
        Some(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child("Pull requests")
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(t.muted))
                        .map(crate::hit!(message))
                        .child(message),
                ),
        )
    }
    pub(crate) fn pull_cards(&self, repo: &Checkout, t: Theme, cx: &Context<Self>) -> Div {
        let cache = self.pulls.listings.get(&repo.root);
        let busy = cache.is_some_and(super::Cache::busy);
        // Keep the first row under the pointer when a refresh fails or recovers.
        let compact = self.decision_width() < 400;
        let mut header = div()
            .flex()
            .items_center()
            .min_h(gpui::px(30.))
            .gap_2()
            .when(compact, Styled::gap_1);
        if let Some(reason) = cache.and_then(|c| c.error.as_ref()) {
            header = header.child(
                div()
                    .text_sm()
                    .min_w_0()
                    .text_color(rgb(t.needs_you))
                    .child(format!("Stale · {reason}")),
            );
        } else if let Some(count) = self.pull_count(self.repo) {
            let age = cache.and_then(|c| c.age(cx.background_executor().now()));
            header = header.child(waiting_header(t, count, age, compact));
        }
        header = header.child(div().flex_1());
        header = if cache.is_some_and(|c| c.remote.repo().is_none()) {
            header
        } else {
            let face = if busy {
                kit::State::Busy("Refreshing…")
            } else {
                kit::State::Rest
            };
            header.child(
                kit::secondary(t, "refresh-pulls", "Refresh".into(), face)
                    .w(gpui::px(126.))
                    .flex_row_reverse()
                    .child(Icon::Refresh.draw(15., if busy { t.colors[0] } else { t.muted }))
                    .on_click(cx.listener(|shell, _, _, cx| {
                        shell.pull_click("Refresh");
                        shell.fetch_pulls(super::Trigger::Manual, cx);
                    })),
            )
        };
        let mut list = div()
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .when(repo.watched(), |list| {
                list.child(div().text_color(rgb(t.muted)).child(
                    crate::selection::Pane::Pulls.plain(cx, "Watched for pull requests only."),
                ))
            });
        if let Some(unavailable) = self.unavailable_pulls(repo, t) {
            return list.child(unavailable);
        }
        list = list
            .child(Self::pull_heading(cache.map(super::Cache::heading), t, cx))
            .child(header);
        match cache.and_then(|c| c.rows.as_ref()) {
            None => list,
            Some(rows) if rows.is_empty() => list.child("No open pull requests."),
            Some(rows) => {
                if rows.len() == forge::MAX_ROWS {
                    list = list.child("Showing the newest 1,000 pull requests only. Counts exclude older requests.");
                }
                list = list.when_some(
                    self.pulls.order.focus.as_ref(),
                    InteractiveElement::track_focus,
                );
                self.grouped_pull_cards(repo, list, t, cx)
            }
        }
    }
    fn grouped_pull_cards(
        &self,
        repo: &Checkout,
        mut list: Div,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        let Some(cache) = self.pulls.listings.get(&repo.root) else {
            return list;
        };
        let mut recorded = Vec::new();
        let mut stacked = Vec::new();
        let mut orphan_stacked = Vec::new();
        let mut other_target = Vec::new();
        let mut unrecorded = Vec::new();
        for (_, p, c) in self.ordered_pulls() {
            match c.scope(p) {
                decision::Scope::Allowed => recorded.push(p),
                decision::Scope::Stacked if c.stacked_parent(p).is_some() => stacked.push(p),
                decision::Scope::Stacked => orphan_stacked.push(p),
                decision::Scope::OtherTarget | decision::Scope::Release => other_target.push(p),
                decision::Scope::Unrecorded => unrecorded.push(p),
            }
        }
        if !recorded.is_empty() {
            list = list.child(
                div()
                    .text_size(gpui::px(12.))
                    .text_color(rgb(t.muted))
                    .map(crate::hit!(HEADER_HELP))
                    .child(HEADER_HELP),
            );
        }
        let render = |pull: &Pull| self.listed_pull(repo, pull, t, cx);
        for &p in recorded.iter().chain(&orphan_stacked) {
            list = push_stack(list, p, &stacked, cache, false, t, &render);
        }
        if !other_target.is_empty() {
            let mut section = pull_section(
                t,
                format!(
                    "Other target branches {}",
                    Theme::count_bracket(other_target.len())
                ),
                false,
            );
            for p in other_target {
                section = push_stack(section, p, &stacked, cache, false, t, &render);
            }
            list = list.child(section);
        }
        if !unrecorded.is_empty() {
            let mut section = pull_section(
                t,
                format!(
                    "Managed on GitHub {}",
                    Theme::count_bracket(unrecorded.len())
                ),
                false,
            );
            for p in unrecorded {
                section = section.child(render(p));
            }
            list = list.child(section);
        }
        list
    }
    fn listed_pull(
        &self,
        repo: &Checkout,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
    ) -> gpui::Stateful<Div> {
        let url = p.url.clone();
        let subject =
            crate::menu::Subject::Pull(repo.root.clone(), url.clone(), p.head_ref_oid.clone());
        let combined = self.all_projects();
        let id = if combined {
            gpui::ElementId::from((
                gpui::ElementId::Path(repo.root.as_path().into()),
                format!("queue-{}", p.number),
            ))
        } else {
            gpui::ElementId::from(("pull", p.number))
        };
        self.pull_row(repo, p, t, cx, false)
            .id(id)
            .group("ticket-number")
            .map(crate::hit!("pull row"))
            .map(crate::hit!(format!(
                "Pull {} #{}",
                crate::model::name(&repo.root),
                p.number
            )))
            .when(!combined, |row| row.child(crate::menu::mark(cx, subject)))
            .cursor_pointer()
            .hover(|d| d.border_color(rgb(t.accent)))
            .on_click(cx.listener({
                let root = repo.root.clone();
                move |s, _, _, cx| s.open_listed_pull(&root, url.clone(), cx)
            }))
    }

    pub(crate) fn open_listed_pull(
        &mut self,
        root: &std::path::Path,
        url: String,
        cx: &mut Context<Self>,
    ) {
        if !self.all_projects() {
            self.open_pull_card(url, cx);
            return;
        }
        if self.desk.decision == crate::State::Pulls {
            self.set_row(crate::scope::Row::Pull(root.to_owned(), url.clone()));
            if !self.selectable_pull(&url)
                || self
                    .decision_transition(crate::Event::Pick, Some(url))
                    .is_err()
            {
                self.set_row(crate::scope::Row::List);
            }
            cx.notify();
        }
    }

    fn open_pull_card(&mut self, url: String, cx: &mut Context<Self>) {
        self.pull_click(&url);
        if self
            .decision_transition(crate::Event::Pick, Some(url))
            .is_ok()
        {
            cx.notify();
        }
    }
    pub(crate) fn pull_menu_target(
        &self,
        root: &std::path::Path,
        url: &str,
        head: &str,
    ) -> Option<(crate::menu::Target, Option<String>)> {
        if !self.pull_target(root, url)
            || self.desk.decision != crate::State::Pulls
            || !self.decisions_visible()
            || self.all_projects()
        {
            return None;
        }
        let pull = self.pull(url).filter(|p| p.head_ref_oid == head)?;
        let cache = self.pulls.listings.get(root)?;
        let state = cache.decision(pull);
        let fix = if self.pulls.sending.contains_key(&pull.key()) {
            None
        } else {
            match decision::action(state, pull.sent_back.as_ref()) {
                Some(Event::SendBack) => Some(crate::menu::Fix::Request),
                Some(Event::Retry) => Some(crate::menu::Fix::Retry),
                Some(Event::Approve) | None => None,
            }
        };
        let (label, failed, loading) = self.pulls.description.card_label(root, pull);
        let screenshots = pull.screenshots > 0 && !loading;
        let retry = (screenshots && failed == pull.screenshots).then_some(label);
        Some((crate::menu::Target::Pull { screenshots, fix }, retry))
    }
    pub(crate) fn run_pull_menu(
        &mut self,
        root: &std::path::Path,
        url: String,
        action: crate::menu::Action,
        w: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        use crate::menu::Action;
        match action {
            Action::OpenPull => self.open_pull_card(url, cx),
            Action::OpenGithub => self.launch_pull(url, cx),
            Action::ViewScreenshots => self.card_screenshots(root, &url, w, cx),
            Action::SendBack | Action::SendAgain => {
                if let Some(pull) = self.pull(&url).cloned() {
                    let event = if action == Action::SendAgain {
                        Event::Retry
                    } else {
                        Event::SendBack
                    };
                    self.send_back(root, &pull, event, "", cx);
                }
            }
            Action::OpenTicket
            | Action::OpenQuestion
            | Action::Inspect(_)
            | Action::CopyCommand
            | Action::PreviewTicket
            | Action::SelectTab
            | Action::SelectProject
            | Action::Pin
            | Action::Unpin
            | Action::CopySelection
            | Action::Cut
            | Action::Copy
            | Action::Paste
            | Action::SelectAll => {}
        }
    }
    fn launch_pull(&mut self, url: String, cx: &mut Context<Self>) {
        self.pull_click("Open pull request");
        self.evidence.external(url.into());
        self.evidence.launch(cx);
    }
    pub(crate) fn pull_link(&self, t: Theme, cx: &Context<Self>) -> Div {
        let Some(url) = self.desk.pull.clone() else {
            return div();
        };
        Self::github_link(t, "host-pull", url, cx)
    }
    /// The "Open on GitHub ↗" link shared by local pull readers and far pull cards.
    pub(crate) fn github_link(
        t: Theme,
        id: impl Into<gpui::ElementId>,
        url: String,
        cx: &Context<Self>,
    ) -> Div {
        div().child(
            kit::navigation_link(
                t,
                id,
                format!("Open on {}", forge::HOST),
                kit::LinkArrow::External,
                kit::State::Rest,
            )
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.launch_pull(url.clone(), cx);
            })),
        )
    }
    pub(crate) fn pull_description(
        &self,
        repo: &Checkout,
        rail: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Div, Option<Div>) {
        let Some(p) = self.desk.pull.as_deref().and_then(|url| self.pull(url)) else {
            return (
                div().child("This pull request is no longer in the open list."),
                None,
            );
        };
        let (summary, actions) = self.pull_row_parts(repo, p, true, rail, t, cx);
        let card = div()
            .flex()
            .flex_col()
            .gap_2()
            .when(rail, |d| {
                d.child(div().text_xs().text_color(rgb(t.muted)).child(format!(
                    "Pull request #{} · Head {}",
                    p.number,
                    p.head_ref_oid.chars().take(12).collect::<String>()
                )))
            })
            .when(self.all_projects(), |d| {
                d.child(
                    div()
                        .text_color(rgb(t.accent))
                        .child(crate::model::name(&repo.root)),
                )
            })
            .child(summary.flex_none());
        let blocks = &self.pulls.description.blocks;
        if blocks.is_empty() {
            return (
                card.child(
                    div()
                        .p_3()
                        .text_color(rgb(t.muted))
                        .child("No description provided."),
                ),
                actions,
            );
        }
        let prose = crate::prose::Prose::new(t, self, cx).pull();
        (
            card.children(blocks.iter().enumerate().map(|(i, b)| prose.block(i, b))),
            actions,
        )
    }
    pub(crate) fn read_only_pull(
        t: Theme,
        source: &str,
        name: &str,
        p: &docket_core::remote::Pull,
        cx: &Context<Self>,
    ) -> Div {
        use crate::selection::Pane::Pulls;
        let (status, color) = match p.approval() {
            Some(true) => ("Approved", t.closed),
            Some(false) => ("Not approved", t.needs_you),
            None => ("Approval unknown", t.needs_you),
        };
        let title = format!("#{}   {}", p.number, p.title);
        let title = pull_title_line(
            t,
            true,
            div()
                .map(crate::hit!(title.clone()))
                .child(Pulls.plain(cx, title)),
        );
        let meta = pull_metadata(t)
            .child(
                div()
                    .text_color(rgb(color))
                    .child(Pulls.plain(cx, format!("{status} on {name}"))),
            )
            .child(Pulls.plain(cx, if p.draft { "Draft" } else { "Open" }))
            .child(Pulls.plain(cx, format!("{} → {}", p.head, p.base)));
        let link = Self::github_link(t, format!("far-host-pull-{}", p.url), p.url.clone(), cx);
        pull_block(
            t,
            color,
            source.to_owned(),
            Some(header::Action::Link(link)),
            None,
            None,
        )
        .flex_none()
        .child(pull_summary(title, meta))
        .child(Pulls.plain(cx, p.url.clone()))
    }
    fn pull_content(
        cx: &Context<Self>,
        pane: crate::selection::Pane,
        p: &Pull,
        cache: Option<&super::Cache>,
        t: Theme,
        expanded: bool,
        repo_chip: Option<Div>,
    ) -> Div {
        let muted = cache.is_some_and(|c| c.scope(p) != decision::Scope::Allowed);
        let carried = p.carried_from.is_some() && !muted;
        let (status, reason) = if p.explanation.release_target {
            (State::Release, None)
        } else if carried {
            (State::Approved, None)
        } else {
            p.status()
        };
        let status_label = if status == State::Release {
            "Managed on GitHub".to_owned()
        } else {
            format!("{status:?}")
        };
        let show_target =
            status == State::Release || carried || cache.is_some_and(super::Cache::restricted);
        let color = if muted {
            t.muted
        } else {
            pull_color(t, status)
        };
        // Keep number and title in a single selectable block.
        let prefix = format!("#{}   ", p.number);
        let mut number = gpui::TextStyle::default().to_run(prefix.len());
        number.font.family = crate::theme::mono(cx).into();
        number.color = rgb(t.muted).into();
        let mut subject = gpui::TextStyle::default().to_run(p.title.len());
        if let Some(family) = docket_platform::bundled_ui_font() {
            subject.font.family = family.into();
        }
        subject.font.weight = gpui::FontWeight::MEDIUM;
        subject.color = rgb(t.foreground).into();
        let title = pull_title_line(
            t,
            expanded,
            pane.styled(
                cx,
                format!("{prefix}{}", p.title).into(),
                Some(vec![number, subject]),
                std::convert::identity,
            ),
        );
        let meta = pull_metadata(t)
            .child(
                t.pill(color)
                    .gap_1()
                    .when(matches!(status, State::Failing | State::Conflicts), |d| {
                        d.child(
                            (if status == State::Conflicts {
                                Icon::Conflict
                            } else {
                                Icon::Error
                            })
                            .draw(13., color),
                        )
                    })
                    .when(!matches!(status, State::Failing | State::Conflicts), |d| {
                        d.child(Theme::spot(color))
                    })
                    .map(crate::hit!(status_label.clone()))
                    .child(pane.plain(cx, status_label)),
            )
            .when_some(reason, |meta, text| {
                meta.child(div().child(pane.plain(cx, text)))
            })
            .when(status != State::Draft, |meta| {
                meta.child(pane.plain(cx, if p.is_draft { "Draft" } else { "Open" }))
            })
            .child(
                div()
                    .flex_none()
                    .child(pane.plain(cx, format!("{}d", p.age().unwrap_or_default()))),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .items_center()
                    .min_w_0()
                    .map(crate::hit!(format!("{} branch", p.url)))
                    .child(Icon::Branch.draw(13., t.muted))
                    .child(
                        div()
                            .min_w_0()
                            .when(!expanded, Styled::truncate)
                            .child(pane.plain(cx, p.head_ref_name.clone())),
                    )
                    .when(show_target, |d| {
                        d.child(
                            div()
                                .flex_none()
                                .child(pane.plain(cx, format!("→ {}", p.base_ref_name))),
                        )
                    }),
            );
        pull_summary(
            title,
            meta.children(project_type::chips(t, p)).children(repo_chip),
        )
        .children(merge_blocker_line(p, t, cx))
    }
    fn review_question(
        &mut self,
        root: &std::path::Path,
        url: &str,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        if self.pull_action_checkout(root, url).is_none() {
            return;
        }
        if self.all_projects() {
            self.navigate(crate::Event::ShowQuestions, cx);
            self.set_row(crate::scope::Row::Question(root.to_owned(), id.to_owned()));
        } else {
            self.activate(crate::Event::ShowQuestions, Some(id.to_owned()), cx);
        }
    }
    fn screenshot_button(
        &self,
        repo: &Checkout,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
    ) -> header::Action {
        let (label, failed, loading) = super::images::browser::label(p).map_or_else(
            || self.pulls.description.card_label(&repo.root, p),
            |label| (label, 0, false),
        );
        let root = repo.root.clone();
        let url = p.url.clone();
        let state = if loading {
            kit::State::Disabled
        } else {
            kit::State::Rest
        };
        let button = |id| {
            kit::secondary(t, (id, p.number), label.clone(), state)
                .h(gpui::px(28.))
                .px(gpui::px(10.))
                .text_size(gpui::px(12.))
                .flex_row_reverse()
                .child(Icon::Layers.draw(14., t.foreground))
        };
        let surround = |button| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .min_w_0()
                .max_w(gpui::relative(0.78))
                .mr_1()
                // Borrow space from the card padding and gap without moving the title.
                .my(gpui::px(-4.))
                .child(button)
                .when(failed > 0, |d| {
                    d.child(
                        div()
                            .text_xs()
                            .text_color(rgb(t.needs_you))
                            .truncate()
                            .child(format!("{failed} unavailable")),
                    )
                })
        };
        let control = button("screenshots")
            .when(loading, |d| d.map(crate::hit!(label.clone())))
            .on_click(cx.listener(move |shell, _, w, cx| {
                cx.stop_propagation();
                shell.card_screenshots(&root, &url, w, cx);
            }));
        header::Action::Pictures {
            control: surround(control),
            probe: div().flex().child(surround(button("pictures-probe"))),
        }
    }

    fn check_info(&self, t: Theme, name: &str, text: &'static str, color: u32) -> Div {
        let compact = self.decision_width() < 500;
        div()
            .flex()
            .when(self.decision_width() >= 370, Styled::flex_1)
            .min_w_0()
            .max_w_full()
            .items_center()
            .gap_2()
            .when(compact, |d| d.flex_col().items_start().gap_0())
            .child(
                div()
                    .min_w_0()
                    .max_w_full()
                    .truncate()
                    .when(!compact, Styled::flex_1)
                    .text_color(rgb(t.foreground))
                    .map(crate::hit!(format!("{name} name")))
                    .child(name.to_owned()),
            )
            .child(
                div()
                    .text_color(rgb(color))
                    .map(crate::hit!(format!("{name} outcome")))
                    .child(text),
            )
    }
    fn check_lines(&self, p: &Pull, t: Theme, expanded: bool, cx: &Context<Self>) -> Vec<Div> {
        let mut lines = Vec::new();
        for advisory in [false, true] {
            for (index, check) in p
                .issues()
                .enumerate()
                .filter(|(_, check)| check.advisory == advisory)
            {
                let name = check.label();
                let (color, text) = match (advisory, check.failure()) {
                    (false, None) => continue,
                    (false, Some(_)) => (t.colors[2], "Failed · Blocks approval"),
                    (true, None) => (t.colors[0], "Running · Does not block approval"),
                    (true, Some(_)) => (t.needs_you, "Failed · Does not block approval"),
                };
                let icon = if check.failure().is_some() {
                    Icon::Error
                } else {
                    Icon::Working
                };
                let info = self.check_info(t, name, text, color);
                let mut line = div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .min_h(gpui::px(32.))
                    .rounded_md()
                    .bg(rgb(t.inset_fill()))
                    .text_size(gpui::px(12.5))
                    .when(self.decision_width() < 370, |d| {
                        d.flex_col().items_start().gap_1().py_1()
                    })
                    .child(icon.draw(16., color))
                    .child(info);
                if let Some(link) = check.link().filter(|link| {
                    link.starts_with("https://")
                        && !link.contains(char::is_whitespace)
                        && !link.contains(char::is_control)
                }) {
                    let url = link.to_owned();
                    line = line.child(
                        kit::control(
                            t,
                            gpui::SharedString::from(format!("check-{}-{index}", p.url)),
                            "View run".into(),
                            kit::Kind::Link,
                            t.accent,
                            kit::State::Rest,
                        )
                        .bg(gpui::transparent_black())
                        .border_color(gpui::transparent_black())
                        .aria_label(format!("View run: {name}"))
                        .map(crate::hit!(format!("{name} run")))
                        .px_2()
                        .child(Icon::ExternalLink.draw(14., t.accent))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            cx.stop_propagation();
                            shell.launch_pull(url.clone(), cx);
                        })),
                    );
                }
                lines.push(line);
                if expanded
                    && advisory
                    && check.failure().is_some()
                    && self.pulls.advisory.get(&(
                        p.url.clone(),
                        p.head_ref_oid.clone(),
                        name.to_owned(),
                    )) == Some(&true)
                {
                    lines.push(
                        div()
                            .map(crate::hit!("advisory notified"))
                            .text_sm()
                            .text_color(rgb(t.muted))
                            .child("Coordinator notified to file a ticket."),
                    );
                }
            }
        }
        lines
    }

    fn pull_row(
        &self,
        repo: &Checkout,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
        expanded: bool,
    ) -> Div {
        self.pull_row_parts(repo, p, expanded, false, t, cx).0
    }
    fn pull_row_parts(
        &self,
        repo: &Checkout,
        p: &Pull,
        expanded: bool,
        rail: bool,
        t: Theme,
        cx: &Context<Self>,
    ) -> (Div, Option<Div>) {
        let pane = if expanded {
            crate::selection::Pane::PullCard
        } else {
            crate::selection::Pane::Pulls
        };
        let questions = self.checkout_questions(&repo.root);
        let cache = self.pulls.listings.get(&repo.root);
        let state = cache.map_or_else(
            || p.decision(false, decision::Scope::Allowed),
            |c| c.decision(p),
        );
        let stripe = pull_color(t, state);
        let desk_decision = expanded
            && matches!(
                state,
                State::Mergeable | State::Failing | State::Conflicts | State::MissingEvidence
            );
        let ticket = repo.readable().and_then(|r| p.ticket_hint(r));
        let mut block = pull_block(
            t,
            stripe,
            format!("Local · {}", crate::model::name(&repo.root)),
            (!expanded && p.screenshots > 0).then(|| self.screenshot_button(repo, p, t, cx)),
            project_type::name(p),
            ticket.filter(|_| !expanded || desk_decision),
        )
        .map(crate::hit!("measured pull"))
        .child(Self::pull_content(
            cx,
            pane,
            p,
            cache,
            t,
            expanded,
            (self.all_projects() && !expanded).then(|| {
                let name = crate::model::name(&repo.root);
                t.pill(t.muted)
                    .flex_none()
                    .text_size(gpui::px(11.5))
                    .whitespace_nowrap()
                    .map(crate::hit!(format!("Repo chip {name}")))
                    .child(name)
            }),
        ))
        .children(self.approval_notice_line(repo, p, state, t, cx))
        .when(state != State::Release, |row| {
            row.children(self.check_lines(p, t, expanded, cx))
        });
        if let Some(earlier) = cache.and_then(|c| c.stale(p, questions)) {
            block = block.child(earlier_receipt(t, self.pulls.earlier_label(&earlier)));
        }
        block = block.children(actions::send_back_receipt(p, state, t));
        if let Some(panel) = self.aligned_evidence_panel(p, t, cx) {
            block = block.child(panel);
        }
        if !p.review.gaps.is_empty()
            && !matches!(
                state,
                State::SentBack
                    | State::Approved
                    | State::OtherTarget
                    | State::Release
                    | State::Unrecorded
                    | State::Stacked
            )
        {
            block = block.child(
                div()
                    .text_sm()
                    .child("Send back asks the coordinator for the missing evidence."),
            );
        }
        let actions = if state == State::Unrecorded && expanded {
            self.record_actions(repo, p, t, cx)
        } else if desk_decision {
            self.desk_pull_actions(repo, p, state, t, cx)
        } else {
            let row = self.pull_list_action_row(repo, p, pane, ticket, t, cx);
            self.pull_actions(repo, p, state, row, t, cx)
        };
        if rail {
            (block, Some(actions))
        } else {
            (block.child(actions), None)
        }
    }

    fn pull_list_action_row(
        &self,
        repo: &Checkout,
        p: &Pull,
        pane: crate::selection::Pane,
        ticket: Option<&str>,
        t: Theme,
        cx: &Context<Self>,
    ) -> Div {
        div()
            .flex()
            .items_center()
            .justify_end()
            .flex_wrap()
            .gap_2()
            .when_some(ticket, |row, id| {
                row.child(
                    t.ticket_id_style(div().flex().items_center().gap_1(), false, cx)
                        .map(crate::hit!("pull ticket"))
                        .child(pane.plain(cx, format!("→ {id}"))),
                )
                .child(div().flex_1())
            })
            .children(self.pull_row_chat(repo, p, t, cx))
    }

    fn pull_row_chat(
        &self,
        repo: &Checkout,
        p: &Pull,
        t: Theme,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let repo = repo.readable()?;
        let id = p.ticket_hint(repo)?;
        let button = if self.combined_pull_queue() {
            self.pull_chat(repo, id, t, cx)
        } else {
            self.local_chat(id, t, cx)
        }?;
        Some(
            button
                .relative()
                .right_1()
                .tab_index(1)
                .tab_stop(false)
                .tab_group(),
        )
    }
}
