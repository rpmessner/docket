use crate::Shell;
use async_io::Async;
use docket_wire::{Reply, Request};
use gpui::{AppContext, Context, Window};
use std::{
    fs, io,
    os::unix::{
        fs::{DirBuilderExt, FileTypeExt, PermissionsExt},
        net::UnixListener,
    },
    path::PathBuf,
};

struct Socket(PathBuf);
impl Drop for Socket {
    fn drop(&mut self) {
        drop(fs::remove_file(&self.0));
    }
}

pub(super) fn listen(window: &Window, cx: &Context<Shell>) -> io::Result<()> {
    let root = docket_wire::runtime()?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&root)?;
    let path = root.join(format!("{}.sock", std::process::id()));
    // One window per process. A previous owner of this PID cannot be alive.
    if path
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_socket())
    {
        fs::remove_file(&path)?;
    }
    let listener = Async::new(UnixListener::bind(&path)?)?;
    let socket = Socket(path);
    fs::set_permissions(&socket.0, fs::Permissions::from_mode(0o600))?;
    cx.spawn_in(window, async move |this, cx| {
        let _socket = socket;
        while let Ok((stream, _)) = listener.accept().await {
            let Ok(stream) = stream.into_inner() else {
                continue;
            };
            let (stream, request) = cx
                .background_spawn(async move {
                    let request = stream
                        .set_nonblocking(false)
                        .and_then(|()| docket_wire::read::<Request>(&stream).map(|(r, _)| r));
                    (stream, request)
                })
                .await;
            let (header, bytes) = if let Ok(request) = request {
                let Ok(Ok(result)) = cx.update(|window, app| {
                    let send = matches!(request, Request::Send(_));
                    let result = this.update(app, |shell, cx| {
                        let reply = shell.request(request);
                        if send {
                            shell.evidence.launch(cx);
                            shell.deliver(cx);
                            cx.notify();
                        }
                        reply
                    })?;
                    if send && matches!(result.0, Reply::State(_)) {
                        window.draw(app).clear(app);
                        window.refresh();
                        return this
                            .update(app, |s, _| (Reply::State(Box::new(s.state())), Vec::new()));
                    }
                    Ok(result)
                }) else {
                    break;
                };
                result
            } else {
                (Reply::Error("invalid window request".into()), Vec::new())
            };
            cx.background_spawn(async move {
                drop(docket_wire::write(&stream, &header, &bytes));
            })
            .await;
        }
    })
    .detach();
    Ok(())
}
