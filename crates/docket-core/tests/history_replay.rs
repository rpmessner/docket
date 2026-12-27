//! The replay read of the wait history (docket-nwi.57): the same lines in the
//! same order as the full read, cheaper, with a derived checkpoint.
#[cfg(test)]
mod tests {
    use docket_core::slots::{
        JobKind,
        collision::{CollisionObservation, CollisionVerdict, Footprint, Target},
        history::{Event, History, NoticeResult, WaitLine, summary},
    };
    use jiff::Timestamp;
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs,
        io::Write,
        sync::{Arc, Barrier},
        thread,
    };

    fn line(ticket: &str, event: Event) -> WaitLine {
        WaitLine::new(Timestamp::UNIX_EPOCH, event, "docket", ticket, JobKind::New)
    }

    /// A heavy observation, distinguished by `tag`.
    fn observed(ticket: &str, tag: &str, handed_off: Option<&str>) -> WaitLine {
        let mut line = line(ticket, Event::Collision);
        line.collision = Some(Box::new(CollisionObservation {
            target: Some(Target {
                repo: "o/r".to_owned(),
                branch: "main".to_owned(),
            }),
            tip: Some(format!("tip-{tag}")),
            roster_at: Some(Timestamp::UNIX_EPOCH),
            footprint: Footprint {
                paths: BTreeSet::from([format!("src/{tag}.rs")]),
                complete: false,
            },
            handed_off_head: handed_off.map(str::to_owned),
            confirmed_overlaps: BTreeMap::from([(
                tag.to_owned(),
                BTreeSet::from(["a".to_owned()]),
            )]),
            verdict: CollisionVerdict::UnavailableRoster {
                missing: BTreeSet::new(),
            },
        }));
        line
    }

    fn history_of(lines: &[WaitLine]) -> (tempfile::TempDir, History) {
        let dir = tempfile::tempdir().unwrap();
        let history = History::new(dir.path());
        history.append(lines).unwrap();
        (dir, history)
    }

    fn sample() -> Vec<WaitLine> {
        vec![
            observed("t-1", "a", None),
            observed("t-2", "x", None),
            observed("t-1", "b", Some("head-1")),
            line("t-1", Event::Startable),
            observed("t-1", "c", None),
            observed("t-1", "d", None),
            line("t-2", Event::Granted),
            observed("t-2", "y", None),
        ]
    }

    #[test]
    fn the_replay_read_keeps_every_line_and_what_a_replay_reads_of_it() {
        let lines = sample();
        let (_dir, history) = history_of(&lines);
        let replay = history.read_replay().unwrap();
        assert_eq!(replay.len(), lines.len(), "no line is removed");
        for (full, thin) in lines.iter().zip(&replay) {
            assert_eq!(
                (full.at, full.event, &full.ticket, full.job),
                (thin.at, thin.event, &thin.ticket, thin.job)
            );
            assert_eq!(
                full.collision
                    .as_ref()
                    .map(|c| (&c.target, &c.handed_off_head)),
                thin.collision
                    .as_ref()
                    .map(|c| (&c.target, &c.handed_off_head)),
                "target and handed-off head survive on every line"
            );
        }
        // Newest per ticket stay whole: t-1 "d", t-2 "y". Line 2 ("b") is the
        // newest t-1 observation as of the startable line, so it stays too.
        for kept in [2, 5, 7] {
            assert_eq!(replay[kept], lines[kept], "line {kept} is read by a replay");
        }
        for cut in [0, 1, 4] {
            let c = replay[cut].collision.as_ref().unwrap();
            assert_eq!(c.verdict, CollisionVerdict::Clear, "line {cut} is cut down");
            assert!(c.footprint.paths.is_empty() && c.confirmed_overlaps.is_empty());
        }
    }

    #[test]
    fn a_checkpoint_plus_the_tail_reads_the_same_as_reading_from_scratch() {
        let lines = sample();
        let (dir, history) = history_of(&lines[..5]);
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(history.path())
            .unwrap();
        file.write_all(&vec![
            b' ';
            usize::try_from(summary::REWRITE_AFTER).unwrap()
        ])
        .unwrap();
        file.write_all(b"\n").unwrap();
        drop(file);
        let cold = history.read_replay_passive().unwrap();
        assert!(
            !dir.path().join(summary::FILE).exists(),
            "read-only replay cannot create a checkpoint even above the rewrite threshold"
        );
        let saved = summary::read(dir.path(), &history.path(), 0).unwrap();
        assert_eq!(saved, cold);
        assert!(dir.path().join(summary::FILE).exists());
        history.append(&lines[5..]).unwrap();
        // A cut-short last line is read like the full read reads it: skipped.
        fs::OpenOptions::new()
            .append(true)
            .open(history.path())
            .unwrap()
            .write_all(br#"{"at":"1970-01-01T00:00:00Z","event":"wai"#)
            .unwrap();
        let warm = history.read_replay_passive().unwrap();
        let scratch = tempfile::tempdir().unwrap();
        fs::copy(history.path(), scratch.path().join("wait-history.jsonl")).unwrap();
        let fresh = History::new(scratch.path()).read_replay().unwrap();
        assert_eq!(warm, fresh);
        assert_eq!(warm.len(), lines.len());
    }

    #[test]
    fn a_checkpoint_of_a_replaced_history_is_not_used() {
        let (dir, history) = history_of(&sample());
        summary::read(dir.path(), &history.path(), 0).unwrap();
        let other = vec![
            line("n-1", Event::Granted),
            observed("n-1", "q", None),
            line("n-1", Event::Started),
        ];
        let staged = tempfile::tempdir().unwrap();
        let incoming = History::new(staged.path());
        incoming.append(&other).unwrap();
        fs::rename(incoming.path(), history.path()).unwrap();
        assert_eq!(history.read_replay().unwrap(), other);
    }

    #[test]
    fn an_old_checkpoint_cannot_hide_a_grant_notice() {
        let (dir, history) = history_of(&[line("t-1", Event::Granted)]);
        // Legacy grants resolve to their one-based journal position.
        let at = history
            .record_grant_notice(1, NoticeResult::Delivered, std::time::Duration::ZERO)
            .unwrap()
            .unwrap();
        summary::read(dir.path(), &history.path(), 0).unwrap();
        let path = dir.path().join(summary::FILE);
        let saved = fs::read_to_string(&path).unwrap();
        let header = saved
            .lines()
            .next()
            .unwrap()
            .replace(r#""version":2"#, r#""version":1"#);
        // A v1 reader retained the observation line but dropped its new field.
        let mut rows = history.read().unwrap();
        rows.last_mut().unwrap().grant_notice = None;
        let mut checkpoint = fs::File::create(path).unwrap();
        writeln!(checkpoint, "{header}").unwrap();
        for row in rows {
            writeln!(checkpoint, "{}", serde_json::to_string(&row).unwrap()).unwrap();
        }

        let replay = history.read_replay_passive().unwrap();
        assert_eq!(replay.len(), 2);
        assert_eq!(replay[1].at, at);
        assert_eq!(replay[1].grant_id, Some(1));
        assert_eq!(replay[1].grant_notice, Some(NoticeResult::Delivered));
    }

    #[test]
    fn two_writers_at_once_lose_no_lines() {
        let dir = tempfile::tempdir().unwrap();
        let barrier = Arc::new(Barrier::new(2));
        let writers: Vec<_> = ["w-1", "w-2"]
            .into_iter()
            .map(|ticket| {
                let history = History::new(dir.path());
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    for round in 0..200 {
                        history
                            .append(&[observed(ticket, &round.to_string(), None)])
                            .unwrap();
                    }
                })
            })
            .collect();
        for writer in writers {
            writer.join().unwrap();
        }
        let history = History::new(dir.path());
        let all = history.read().unwrap();
        assert_eq!(all.len(), 400);
        for ticket in ["w-1", "w-2"] {
            let mine: Vec<_> = all.iter().filter(|l| l.ticket == ticket).collect();
            assert_eq!(mine.len(), 200, "{ticket}");
            assert!(mine.iter().enumerate().all(|(i, l)| {
                l.collision
                    .as_ref()
                    .is_some_and(|c| c.tip == Some(format!("tip-{i}")))
            }));
        }
        assert_eq!(history.read_replay().unwrap().len(), 400);
    }
}
