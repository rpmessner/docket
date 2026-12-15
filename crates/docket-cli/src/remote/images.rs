use docket_core::{
    coordinator, forge,
    remote::{self, ImageDetail, ImageReply, ImageRequest, Kind},
};
use docket_platform::{checkout, expand_home};
use std::{io, time::Duration};

pub(super) fn reply(store: String, req: &ImageRequest) -> io::Result<Vec<u8>> {
    let result = if req.store == store {
        load(req)
    } else {
        Err("Installation changed")
    };
    let (bytes, error) = match result {
        Ok(data) => (Some(data), None),
        Err(reason) => (None, Some(reason.into())),
    };
    Ok(serde_json::to_vec(&ImageReply {
        v: 1,
        store,
        as_of: remote::now(),
        next: (),
        detail: ImageDetail {
            kind: "image".into(),
            text: (),
            bytes,
            error,
        },
    })?)
}

fn load(req: &ImageRequest) -> Result<String, &'static str> {
    let config = coordinator::Config::read().map_err(|_error| "Cannot read configuration")?;
    let repos = config
        .repos
        .iter()
        .cloned()
        .map(expand_home)
        .map(|p| (p, Kind::Repos));
    let watch = config.watched_roots().into_iter().map(|p| (p, Kind::Watch));
    let (root, kind) = repos
        .chain(watch)
        .find(|(p, _)| p.to_str() == Some(&req.project))
        .ok_or("Project unavailable")?;
    let rows = super::pulls(&root, kind)?;
    let pull = rows
        .iter()
        .find(|p| p.url == req.target && p.details.image_version.as_ref() == Some(&req.version))
        .ok_or("Pull changed")?;
    let endpoint = endpoint(&pull.url, &pull.body, &req.image).ok_or("Image unavailable")?;
    let cmd = forge::command(&[
        "api",
        "-H",
        "Accept: application/vnd.github.raw",
        &endpoint,
        "--hostname",
        "github.com",
    ]);
    // Leave room for both the detail and Herdr base64 envelopes.
    let data = forge::response(checkout::run(
        &root,
        None,
        Duration::from_secs(5),
        4_000_000,
        cmd,
    ))?;
    (!data.is_empty())
        .then(|| encode(&data))
        .ok_or("Empty image")
}

// Only GitHub attachments and contents of this very repository. Never use
// a path, host or API route supplied by the window as a command argument.
fn endpoint(pull: &str, body: &str, image: &str) -> Option<String> {
    if image.len() > 4096
        || !body.split("![").skip(1).any(|span| {
            span.split_once("](")
                .and_then(|(_, dest)| dest.split_once(')'))
                .is_some_and(|(url, _)| url == image)
        })
    {
        return None;
    }
    let safe = |s: &str| {
        !matches!(s, "" | "." | "..")
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    };
    if let Some(id) = image.strip_prefix("https://github.com/user-attachments/assets/") {
        return safe(id).then(|| format!("https://github.com/user-attachments/assets/{id}"));
    }
    let (slug, _) = forge::pull_identity(pull)?;
    let path = if let Some(raw) = image.strip_prefix("https://raw.githubusercontent.com/") {
        raw.strip_prefix(slug)?.strip_prefix('/')?
    } else {
        let rest = image
            .strip_prefix("https://github.com/")?
            .strip_prefix(slug)?;
        rest.strip_prefix("/blob/")
            .or_else(|| rest.strip_prefix("/raw/"))?
    };
    let (branch, file) = path
        .strip_suffix("?raw=true")
        .unwrap_or(path)
        .split_once('/')?;
    (safe(branch) && file.split('/').all(safe))
        .then(|| format!("repos/{slug}/contents/{file}?ref={branch}"))
}

fn encode(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut input = chunk.iter().copied();
        let a = input.next().unwrap_or_default();
        let b = input.next().unwrap_or_default();
        let c = input.next().unwrap_or_default();
        let digits = [
            a >> 2,
            (a & 3) << 4 | b >> 4,
            (b & 15) << 2 | c >> 6,
            c & 63,
        ];
        for (i, digit) in digits.into_iter().enumerate() {
            let c = TABLE.get(usize::from(digit)).copied().unwrap_or_default();
            out.push(if i > chunk.len() { '=' } else { char::from(c) });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{encode, endpoint};

    #[test]
    fn only_attached_images_or_same_repo_contents() {
        let resolve = |url: &str| {
            endpoint(
                "https://github.com/demo/alpha/pull/7",
                &format!("![Preview]({url})"),
                url,
            )
        };
        for url in [
            "https://raw.githubusercontent.com/demo/alpha/main/a.png",
            "https://github.com/demo/alpha/blob/main/a.png?raw=true",
        ] {
            assert_eq!(
                resolve(url).as_deref(),
                Some("repos/demo/alpha/contents/a.png?ref=main")
            );
        }
        for url in [
            "https://github.com/demo/other/blob/main/a.png",
            "https://github.com/demo/alpha/blob/main/../a.png",
            "https://github.com/user-attachments/assets/..",
            "file:///tmp/a.png",
        ] {
            assert!(resolve(url).is_none());
        }
        assert_eq!(encode(&[255, 255]), "//8=");
        assert_eq!(encode(b"abc"), "YWJj");
    }
}
