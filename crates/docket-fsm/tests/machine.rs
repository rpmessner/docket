#[cfg(test)]
mod tests {
    docket_fsm::machine! {
        states { Empty, Full }
        events { Fill, Drain }
        effects { Record }
        refusals { AlreadyEmpty, AlreadyFull }
        transitions {
            Empty + Fill => Full / [Record];
            Full + Drain => Empty;
        }
        refuse {
            Empty + Drain => AlreadyEmpty;
            Full + Fill => AlreadyFull;
        }
    }

    #[test]
    fn table_and_execution_agree_including_refusals() {
        assert_eq!(TABLE.len(), 4);
        for row in TABLE {
            for &from in row.from {
                assert_eq!(step(from, row.event), row.result);
            }
        }
        assert_eq!(step(State::Full, Event::Fill), Err(Refused::AlreadyFull));
        assert_eq!(step(State::Empty, Event::Drain), Err(Refused::AlreadyEmpty));
        assert_eq!(
            mermaid(),
            "stateDiagram-v2\n    Empty --> Full: Fill / Record\n    Full --> Empty: Drain\n"
        );
    }
}
