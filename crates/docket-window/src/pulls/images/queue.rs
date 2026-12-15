use super::*;
use std::{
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
static QUEUE: Mutex<Queue> = Queue::new();
fn queue(pool: &Mutex<Queue>) -> std::sync::MutexGuard<'_, Queue> {
    pool.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

// A sleeping waiter owns no executor thread. Removing it grants its slot;
// cancellation returns the slot even if the woken future has not run yet.
pub(super) struct Turn(Visibility, &'static Mutex<Queue>);
impl Drop for Turn {
    fn drop(&mut self) {
        let mut q = queue(self.1);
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

pub(super) async fn turn(pool: &'static Mutex<Queue>, visible: Visibility, clicked: bool) -> Turn {
    let ticket = Turn(visible, pool);
    let mut queued = false;
    std::future::poll_fn(|cx| {
        let mut q = queue(pool);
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
}
impl Shell {
    pub(crate) fn picture_loader(&self) -> Arc<Loader> {
        Arc::new(Loader {
            dir: self.journal.as_ref().map(|j| j.0.join("pull-images")),
            path: self.pulls.path.clone(),
            roots: self
                .model
                .iter()
                .flat_map(|m| &m.remotes)
                .filter_map(|(root, remote)| Some((remote.repo()?.slug().to_owned(), root.clone())))
                .collect(),
        })
    }
}
impl Loader {
    pub(crate) async fn picture(
        self: Arc<Self>,
        url: &str,
        visible: Visibility,
        clicked: bool,
        executor: gpui::BackgroundExecutor,
    ) -> Result<Arc<RenderImage>, &'static str> {
        let dir = self.dir.as_ref().ok_or("No state directory")?;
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
        let permit = turn(&QUEUE, visible, clicked).await;
        if let Some(image) = cached() {
            return Ok(image);
        }
        let loader = Arc::clone(&self);
        let address = url.to_owned();
        let image = executor
            .spawn(async move {
                let _permit = permit;
                read_image(
                    loader.dir.as_deref().ok_or("No state directory")?,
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
    #[test]
    fn clicked_then_visible_then_fifo_and_cancelled_waiters_release_capacity() {
        static POOL: Mutex<Queue> = Queue::new();
        let mut cx = std::task::Context::from_waker(Waker::noop());
        let mut active: Vec<_> = (0..6)
            .map(|_| gpui::block_on(turn(&POOL, Visibility::default(), false)))
            .collect();
        let flag = Visibility::default();
        let mut first = Box::pin(turn(&POOL, Visibility::default(), false));
        let mut visible = Box::pin(turn(&POOL, Arc::clone(&flag), false));
        let mut cancel = Box::pin(turn(&POOL, Visibility::default(), true));
        let mut clicked = Box::pin(turn(&POOL, Visibility::default(), true));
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
        assert_eq!(queue(&POOL).active, 0);
    }
}
