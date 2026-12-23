use docket_core::{
    Repository, coordinator, forge,
    remote::{self, ImageDetail, ImageReply, ImageRequest, Kind},
    ticket_pictures::{self, Attachment},
};
use docket_platform::{checkout, expand_home};
use std::{
    io::{self, Read as _},
    path::Path,
    time::Duration,
};

// Leave room for both the detail and Herdr base64 envelopes.
const MAX_BYTES: u64 = 4_000_000;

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
    if kind == Kind::Repos
        && docket_core::valid_id(&req.target)
        && let Ok(repo) = Repository::load(&root)
        && let Some(ticket) = repo.get(&req.target)
    {
        if remote::work_image_version(ticket).as_deref() != Some(&req.version)
            || !ticket_pictures::references(ticket).contains(&req.image.as_str())
        {
            return Err("Image unavailable");
        }
        return ticket_picture(&root, &req.image);
    }
    let cmd = if req.target.starts_with("https://") {
        let rows = super::pulls(&root, kind)?;
        let pull = rows
            .iter()
            .find(|p| p.url == req.target && p.details.image_version.as_ref() == Some(&req.version))
            .ok_or("Pull changed")?;
        forge::pull_image(&pull.url, &pull.body, &req.image)
    } else if kind == Kind::Repos && attached(&root, req) {
        forge::approval_image(&root, &req.image)
    } else {
        None
    }
    .ok_or("Image unavailable")?;
    fetch(&root, cmd)
}

fn ticket_picture(root: &Path, url: &str) -> Result<String, &'static str> {
    match ticket_pictures::attachment(root, url).map_err(|_invalid| "Image unavailable")? {
        Attachment::PrAssets => fetch(
            root,
            forge::approval_image(root, url).ok_or("Image unavailable")?,
        ),
        Attachment::Local(file) => {
            let mut bytes = Vec::new();
            file.take(MAX_BYTES.saturating_add(1))
                .read_to_end(&mut bytes)
                .map_err(|_unreadable| "Image unavailable")?;
            if u64::try_from(bytes.len()).is_ok_and(|len| len <= MAX_BYTES) {
                Ok(encode(&bytes))
            } else {
                Err("Image too large")
            }
        }
    }
}

fn fetch(root: &Path, cmd: std::process::Command) -> Result<String, &'static str> {
    let data = forge::response(checkout::run(
        root,
        None,
        Duration::from_secs(5),
        MAX_BYTES,
        cmd,
    ))?;
    (!data.is_empty())
        .then(|| encode(&data))
        .ok_or("Empty image")
}

fn attached(root: &Path, req: &ImageRequest) -> bool {
    if let Ok(rows) = super::Questions::open(root).and_then(|store| store.list())
        && let Some(q) = rows.into_iter().find(|q| q.header.id == req.target)
    {
        return q.evidence.contains(&req.image)
            && remote::Card::new(q).is_ok_and(|card| card.version == req.version);
    }
    super::Steps::open(root)
        .and_then(|store| store.list())
        .is_ok_and(|rows| {
            rows.iter().any(|step| {
                step.id == req.target
                    && remote::step_version(step).is_ok_and(|version| version == req.version)
                    && (step.evidence.contains(&req.image)
                        || step
                            .details
                            .as_ref()
                            .is_some_and(|d| d.images().any(|url| url == &req.image)))
            })
        })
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
    use super::{encode, forge::image_endpoint as endpoint};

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
