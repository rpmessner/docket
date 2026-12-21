use crate::Shell;
use docket_platform::control::Endpoint;
use docket_wire::{Reply, ReplyFormat, Request};
use gpui::{AppContext, Context, Window};
use std::io;

pub(super) fn listen(window: &Window, cx: &Context<Shell>) -> io::Result<()> {
    let endpoint = std::sync::Arc::new(Endpoint::bind()?);
    endpoint.unlink_on_quit(cx);
    cx.spawn_in(window, async move |this, cx| {
        while let Ok(stream) = endpoint.accept().await {
            let (stream, request) = cx
                .background_spawn(async move { stream.receive(docket_wire::read_request) })
                .await;
            let format = request
                .as_ref()
                .map_or(ReplyFormat::Inline, |(_, format)| *format);
            let (header, bytes) = if let Ok((request, _)) = request {
                let Ok(Ok(result)) = cx.update(|window, app| {
                    let send = matches!(request, Request::Send(_));
                    let result = this.update(app, |shell, cx| {
                        if matches!(request, Request::Shot) {
                            shell.graph.capture_motion = Some(cx.reduce_motion());
                            let reply = shell.request(request);
                            shell.graph.capture_motion = None;
                            return reply;
                        }
                        let finished = matches!(request, Request::PullFinished(_));
                        let reply = shell.request(request);
                        if finished {
                            cx.notify();
                        }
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
                (
                    Reply::Error(docket_wire::INVALID_REQUEST.into()),
                    Vec::new(),
                )
            };
            cx.background_spawn(async move {
                drop(docket_wire::write_reply(&stream, format, &header, &bytes));
            })
            .await;
        }
    })
    .detach();
    Ok(())
}
