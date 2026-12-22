use super::*;
use std::{
    ops::Deref,
    sync::atomic::{AtomicBool, Ordering},
    task::{Poll, Waker},
};

pub(crate) type Visibility = Arc<AtomicBool>;

const PARALLEL: usize = 6;
struct Waiting {
    visible: Visibility,
    clicked: bool,
    wake: Waker,
}
pub(super) struct Queue {
    active: usize,
    waiting: VecDeque<Waiting>,
}
impl Queue {
    pub(super) const fn new() -> Mutex<Self> {
        Mutex::new(Self {
            active: 0,
            waiting: VecDeque::new(),
        })
    }
}
fn picture_pool() -> &'static Mutex<Queue> {
    static QUEUE: Mutex<Queue> = Queue::new();
    &QUEUE
}

fn queue(pool: &Mutex<Queue>) -> std::sync::MutexGuard<'_, Queue> {
    pool.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

// A sleeping waiter owns no executor thread. Removing it grants its slot;
// cancellation returns the slot even if the woken future has not run yet.
pub(super) struct Turn<P: Deref<Target = Mutex<Queue>>>(Visibility, P);
impl<P: Deref<Target = Mutex<Queue>>> Drop for Turn<P> {
    fn drop(&mut self) {
        let mut q = queue(&self.1);
        if let Some(i) = q
            .waiting
            .iter()
            .position(|w| Arc::ptr_eq(&w.visible, &self.0))
        {
            q.waiting.remove(i);
            return;
        }
        let next = q
            .waiting
            .iter()
            .position(|w| w.clicked)
            .or_else(|| {
                q.waiting
                    .iter()
                    .position(|w| w.visible.load(Ordering::Relaxed))
            })
            .unwrap_or(0);
        if let Some(w) = q.waiting.remove(next) {
            drop(q);
            w.wake.wake();
        } else {
            q.active = q.active.saturating_sub(1);
        }
    }
}

pub(super) async fn turn<P: Deref<Target = Mutex<Queue>>>(
    pool: P,
    visible: Visibility,
    clicked: bool,
) -> Turn<P> {
    let ticket = Turn(visible, pool);
    let mut queued = false;
    std::future::poll_fn(|cx| {
        let mut q = queue(&ticket.1);
        if queued {
            let Some(w) = q
                .waiting
                .iter_mut()
                .find(|w| Arc::ptr_eq(&w.visible, &ticket.0))
            else {
                return Poll::Ready(());
            };
            w.wake.clone_from(cx.waker());
        } else if q.active < PARALLEL {
            q.active = q.active.saturating_add(1);
            return Poll::Ready(());
        } else {
            queued = true;
            q.waiting.push_back(Waiting {
                visible: Arc::clone(&ticket.0),
                clicked,
                wake: cx.waker().clone(),
            });
        }
        Poll::Pending
    })
    .await;
    ticket
}

pub(crate) fn prioritize(flag: Visibility) -> impl IntoElement {
    gpui::canvas(
        move |bounds, window, _| {
            let visible = window.content_mask().bounds.intersects(&bounds);
            flag.store(visible, Ordering::Relaxed);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_full()
}

// Only immutable successes cross card boundaries. Bound both pixels and keys.
struct Cached {
    dir: PathBuf,
    url: String,
    image: Arc<RenderImage>,
    bytes: usize,
}
fn recent() -> std::sync::MutexGuard<'static, VecDeque<Cached>> {
    static RECENT: Mutex<VecDeque<Cached>> = Mutex::new(VecDeque::new());
    RECENT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) struct Loader {
    dir: Option<PathBuf>,
    path: Option<std::ffi::OsString>,
    roots: Vec<(String, PathBuf)>,
    local_root: Option<PathBuf>,
}
impl Shell {
    pub(crate) fn evidence_source(&self, root: &Path) -> docket_core::evidence::Source {
        if self
            .model
            .as_ref()
            .is_some_and(|m| m.links.contains_key(root))
        {
            docket_core::evidence::Source::Local
        } else {
            docket_core::evidence::Source::PrAssets
        }
    }

    pub(crate) fn picture_loader_for(&self, local_root: Option<PathBuf>) -> Arc<Loader> {
        Arc::new(Loader {
            dir: self.journal.as_ref().map(|j| j.0.join("pull-images")),
            path: self.pulls.path.clone(),
            roots: self
                .model
                .iter()
                .flat_map(|m| &m.remotes)
                .filter_map(|(root, remote)| Some((remote.repo()?.slug().to_owned(), root.clone())))
                .collect(),
            local_root,
        })
    }
}
impl Loader {
    pub(crate) async fn ticket_picture(
        self: Arc<Self>,
        root: PathBuf,
        url: String,
        executor: gpui::BackgroundExecutor,
    ) -> Result<Arc<RenderImage>, &'static str> {
        use docket_core::ticket_pictures::{self, Attachment};
        #[cfg(test)]
        use tests::picture_pool;

        let permit = turn(picture_pool(), Visibility::default(), true).await;
        executor
            .spawn(async move {
                let _permit = permit;
                match ticket_pictures::attachment(&root, &url)
                    .map_err(|_invalid| "Image unavailable")?
                {
                    Attachment::Local(file) => decode_local_file(file, &url),
                    Attachment::PrAssets => read_picture(
                        self.dir.as_deref().ok_or("No state directory")?,
                        &url,
                        self.path.as_deref(),
                        &self.roots,
                    ),
                }
                .map_err(Failure::viewer_message)
            })
            .await
    }

    pub(crate) async fn picture(
        self: Arc<Self>,
        url: &str,
        visible: Visibility,
        clicked: bool,
        executor: gpui::BackgroundExecutor,
    ) -> Result<Arc<RenderImage>, &'static str> {
        self.picture_result(url, visible, clicked, executor)
            .await
            .map_err(Failure::viewer_message)
    }

    pub(super) async fn picture_result(
        self: Arc<Self>,
        url: &str,
        visible: Visibility,
        clicked: bool,
        executor: gpui::BackgroundExecutor,
    ) -> Result<Arc<RenderImage>, Failure> {
        #[cfg(test)]
        use tests::picture_pool;

        if let Some(root) = self.local_root.clone() {
            let permit = turn(picture_pool(), visible, clicked).await;
            let address = url.to_owned();
            return executor
                .spawn(async move {
                    let _permit = permit;
                    read_local_picture(&root, &address)
                })
                .await;
        }
        let dir = self
            .dir
            .as_ref()
            .ok_or(Failure::Setup("No state directory"))?;
        let cached = || {
            let mut entries = recent();
            let i = entries.iter().position(|e| e.dir == *dir && e.url == url)?;
            let hit = entries.remove(i)?;
            let image = Arc::clone(&hit.image);
            entries.push_back(hit);
            Some(image)
        };
        if let Some(image) = cached() {
            return Ok(image);
        }
        let permit = turn(picture_pool(), visible, clicked).await;
        if let Some(image) = cached() {
            return Ok(image);
        }
        let loader = Arc::clone(&self);
        let address = url.to_owned();
        let image = executor
            .spawn(async move {
                let _permit = permit;
                read_picture(
                    loader
                        .dir
                        .as_deref()
                        .ok_or(Failure::Setup("No state directory"))?,
                    &address,
                    loader.path.as_deref(),
                    &loader.roots,
                )
            })
            .await?;
        if immutable(url) {
            let mut entries = recent();
            entries.retain(|e| e.dir != *dir || e.url != url);
            entries.push_back(Cached {
                dir: dir.clone(),
                url: url.to_owned(),
                image: Arc::clone(&image),
                bytes: image.as_bytes(0).map_or(0, <[u8]>::len),
            });
            while entries.len() > 64
                || entries.iter().map(|e| e.bytes).sum::<usize>() > 128 * 1024 * 1024
            {
                entries.pop_front();
            }
        }
        Ok(image)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each headless test pumps only its own executor. A permit held by another
    // test can leave this one parked with unfinished pictures. Keep the pool
    // shared within the test, even when a permit moves to a background job.
    pub(super) fn picture_pool() -> Arc<Mutex<Queue>> {
        thread_local! { static POOL: Arc<Mutex<Queue>> = Arc::new(Queue::new()); }
        POOL.with(Arc::clone)
    }

    #[test]
    fn parked_test_executors_do_not_hold_each_others_picture_slots() {
        let mut cx = std::task::Context::from_waker(Waker::noop());
        let active: Vec<_> = (0..PARALLEL)
            .map(|_| gpui::block_on(turn(picture_pool(), Visibility::default(), false)))
            .collect();
        let mut next = Box::pin(turn(picture_pool(), Visibility::default(), false));
        assert!(next.as_mut().poll(&mut cx).is_pending());
        std::thread::spawn(|| {
            let mut cx = std::task::Context::from_waker(Waker::noop());
            let mut other = Box::pin(turn(picture_pool(), Visibility::default(), false));
            assert!(other.as_mut().poll(&mut cx).is_ready());
        })
        .join()
        .unwrap();
        drop(active);
        assert!(next.as_mut().poll(&mut cx).is_ready());
    }

    #[test]
    fn clicked_then_visible_then_fifo_and_cancelled_waiters_release_capacity() {
        let pool = super::picture_pool();
        let mut cx = std::task::Context::from_waker(Waker::noop());
        let mut active: Vec<_> = (0..6)
            .map(|_| gpui::block_on(turn(pool, Visibility::default(), false)))
            .collect();
        let flag = Visibility::default();
        let mut first = Box::pin(turn(pool, Visibility::default(), false));
        let mut visible = Box::pin(turn(pool, Arc::clone(&flag), false));
        let mut cancel = Box::pin(turn(pool, Visibility::default(), true));
        let mut clicked = Box::pin(turn(pool, Visibility::default(), true));
        for waiter in [&mut first, &mut visible, &mut cancel, &mut clicked] {
            assert!(waiter.as_mut().poll(&mut cx).is_pending());
        }
        drop(cancel);
        flag.store(true, Ordering::Relaxed);
        active.pop();
        assert!(first.as_mut().poll(&mut cx).is_pending());
        assert!(visible.as_mut().poll(&mut cx).is_pending());
        assert!(clicked.as_mut().poll(&mut cx).is_ready());
        assert!(first.as_mut().poll(&mut cx).is_pending());
        assert!(visible.as_mut().poll(&mut cx).is_ready());
        assert!(first.as_mut().poll(&mut cx).is_ready());
        drop(active);
        assert_eq!(queue(pool).active, 0);
    }
}
