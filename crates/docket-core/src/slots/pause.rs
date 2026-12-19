//! One project's pause for grants (docs/specs/build-slots.md, decision 23 and
//! the lifecycle row "granted | 10 minutes pass unused"). A lapsed grant pauses
//! its project; the project gets no grant until its coordinator next reads its
//! grants, which logs seen once per pause. Only a coordinator's read lifts it:
//! a read that is not a coordinator's (the window) never fires `CoordinatorRead`.

docket_fsm::machine! {
    states { Open, Paused }
    events {
        // A grant of this project lapsed unused.
        GrantLapsed,
        // The project's coordinator read its grants: a capacity read from its checkout.
        CoordinatorRead,
    }
    effects { LogSeen }
    refusals { NotPaused }
    transitions {
        Open | Paused + GrantLapsed => Paused;
        Paused + CoordinatorRead => Open / [LogSeen];
    }
    refuse {
        Open + CoordinatorRead => NotPaused;
    }
}
