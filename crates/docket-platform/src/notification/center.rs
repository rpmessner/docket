use async_lock::OnceCell;
use std::io;

type Outcome = Result<(), io::ErrorKind>;
pub(super) type Completion = async_channel::Receiver<Outcome>;

pub(super) fn installed(id: Option<&str>) -> bool {
    id == Some("org.docketapp.Docket")
}

async fn completion(rx: Completion) -> Outcome {
    rx.recv().await.unwrap_or(Err(io::ErrorKind::BrokenPipe))
}

// A burst of notices can race the first prompt. Park the futures, not GPUI's
// worker threads, and remember the decision for the lifetime of this app.
pub(super) async fn deliver(
    permission: &OnceCell<Outcome>,
    authorize: impl FnOnce() -> Completion,
    post: impl FnOnce() -> Completion,
) -> io::Result<()> {
    let decision = permission.get_or_init(|| completion(authorize())).await;
    (*decision)?;
    completion(post()).await.map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unbundled_never_opens_the_center() {
        for id in [None, Some("org.example.Other")] {
            assert!(!installed(id));
        }
        assert!(installed(Some("org.docketapp.Docket")));
    }

    #[test]
    fn denial_is_shared_and_never_posts() {
        let permission = OnceCell::new();
        let (tx, rx) = async_channel::bounded(1);
        let mut first = std::pin::pin!(deliver(&permission, || rx, || completed(Ok(()))));
        let mut second = std::pin::pin!(deliver(
            &permission,
            || completed(Ok(())),
            || completed(Ok(()))
        ));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(first.as_mut().poll(&mut cx).is_pending());
        assert!(second.as_mut().poll(&mut cx).is_pending());
        tx.try_send(Err(io::ErrorKind::PermissionDenied)).unwrap();
        for result in [async_io::block_on(first), async_io::block_on(second)] {
            assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        }
    }

    fn completed(result: Result<(), io::ErrorKind>) -> Completion {
        let (tx, rx) = async_channel::bounded(1);
        tx.try_send(result).unwrap();
        rx
    }

    #[test]
    fn accepts_only_after_the_center_completes_and_propagates_failure() {
        let permission = OnceCell::new();
        let (tx, rx) = async_channel::bounded(1);
        let mut send = std::pin::pin!(deliver(&permission, || completed(Ok(())), || rx));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(send.as_mut().poll(&mut cx).is_pending());
        tx.try_send(Ok(())).unwrap();
        async_io::block_on(send).unwrap();
        let failure = async_io::block_on(deliver(
            &permission,
            || completed(Err(io::ErrorKind::PermissionDenied)),
            || completed(Err(io::ErrorKind::Other)),
        ));
        assert_eq!(failure.unwrap_err().kind(), io::ErrorKind::Other);
    }
}
