use super::{Reply, Request};
use docket_platform::control::{self, Connection};
use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, BufReader, Read, Write};

#[cfg(test)]
mod tests;

const HEADER_LIMIT: u64 = 16384;
// Sent before dispatch; this is also the refusal unversioned windows send for v2 requests.
pub const INVALID_REQUEST: &str = "invalid window request";

#[derive(Clone, Copy, Debug)]
pub enum ReplyFormat {
    Inline,
    Framed,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum VersionedRequest<'a> {
    V2(&'a Request),
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum RequestHeader {
    Versioned { v2: Request },
    Inline(Request),
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum FramedReply {
    StateBody(u64),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ReplyHeader {
    Framed(FramedReply),
    Inline(Reply),
}

/// # Errors
/// Fails on timeout, invalid JSON, truncation or oversized headers.
pub fn read<T: serde::de::DeserializeOwned>(
    stream: &Connection,
) -> io::Result<(T, BufReader<&Connection>)> {
    let mut reader = control::reader(stream)?;
    let mut bytes = Vec::new();
    let count = reader
        .by_ref()
        .take(HEADER_LIMIT)
        .read_until(b'\n', &mut bytes)?;
    if bytes.last() != Some(&b'\n') {
        return Err(if u64::try_from(count) == Ok(HEADER_LIMIT) {
            io::Error::new(io::ErrorKind::InvalidData, "oversized window header")
        } else if bytes.is_empty() {
            io::Error::new(io::ErrorKind::UnexpectedEof, "missing window header")
        } else {
            io::Error::new(io::ErrorKind::UnexpectedEof, "unterminated window header")
        });
    }
    Ok((serde_json::from_slice(&bytes)?, reader))
}

/// # Errors
/// Fails on serialization, timeout or disconnect.
pub fn write(stream: &Connection, header: &impl Serialize, body: &[u8]) -> io::Result<()> {
    let mut writer = control::writer(stream)?;
    writer.write_all(&line(header)?)?;
    writer.write_all(body)
}

fn line(header: &impl Serialize) -> io::Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec(header)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Decode a request and learn which state format its caller can read.
/// # Errors
/// Fails on invalid or incomplete request headers and I/O failures.
pub fn read_request(stream: &Connection) -> io::Result<(Request, ReplyFormat)> {
    match read(stream)?.0 {
        RequestHeader::Versioned { v2 } => Ok((v2, ReplyFormat::Framed)),
        RequestHeader::Inline(request) => Ok((request, ReplyFormat::Inline)),
    }
}

/// Send one request and decode the reply, leaving any PNG/JSONL body unread.
/// # Errors
/// Fails on invalid or incomplete frames, version mismatch or I/O failures.
pub fn exchange<'a>(
    stream: &'a Connection,
    request: &Request,
) -> io::Result<(Reply, BufReader<&'a Connection>)> {
    let versioned = matches!(request, Request::State | Request::Send(_));
    if versioned {
        write(stream, &VersionedRequest::V2(request), &[])?;
    } else {
        write(stream, request, &[])?;
    }
    let (header, mut reader) = read::<ReplyHeader>(stream)?;
    let reply = match header {
        ReplyHeader::Inline(Reply::Error(error)) if versioned && error == INVALID_REQUEST => {
            return Err(io::Error::other(
                "window control protocol version mismatch: relaunch the docket window with the updated CLI",
            ));
        }
        ReplyHeader::Inline(reply) => reply,
        ReplyHeader::Framed(FramedReply::StateBody(len)) => {
            // Reuse the reader: it may already hold part of the body. The
            // length bounds reads, not allocation, even for a bogus length.
            let mut body = reader.by_ref().take(len);
            let state = serde_json::from_reader(&mut body)?;
            if body.limit() != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "incomplete window state body",
                ));
            }
            Reply::State(state)
        }
    };
    Ok((reply, reader))
}

/// Encode a reply using the requesting client's state format.
/// # Errors
/// Fails on serialization, timeout or disconnect.
pub fn write_reply(
    stream: &Connection,
    format: ReplyFormat,
    reply: &Reply,
    body: &[u8],
) -> io::Result<()> {
    if let Reply::State(state) = reply {
        if matches!(format, ReplyFormat::Framed) {
            let json = serde_json::to_vec(state)?;
            let len = u64::try_from(json.len()).map_err(io::Error::other)?;
            let mut writer = control::writer_with_body_limit(stream, json.len())?;
            writer.write_all(&line(&FramedReply::StateBody(len))?)?;
            return writer.write_all(&json);
        }
        let header = line(reply)?;
        if u64::try_from(header.len()).is_ok_and(|len| len <= HEADER_LIMIT) {
            return control::writer(stream)?.write_all(&header);
        }
        return write(
            stream,
            &Reply::Error("window control protocol version mismatch: update the docket CLI".into()),
            &[],
        );
    }
    write(stream, reply, body)
}
