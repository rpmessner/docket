//! Declare each record name once, together with the roots where it can occur.
//! The same declaration supplies writer constants and the guard inventory.
pub const ROOT: &str = "docket";

macro_rules! stores {
    ($($scope:ident { $($key:ident = $name:literal),+ $(,)? })+) => {
        $(
            $(pub const $key: &str = $name;)+
            pub const $scope: &[&str] = &[$($key),+];
        )+
    };
}

stores! {
    GIT_ONLY {
        BUILD_LIMIT = "build-limit",
        GO = "go",
        HOLD = "hold",
        JEV = "jev",
        KEPT = "kept",
        MIGRATED = "migrated",
        PAUSE = "pause",
        REVIEW = "review",
        WORK_BRANCH = "work-branch",
    }
    GIT_AND_CHECKOUT {
        QUESTIONS = "questions",
        STEPS = "steps",
    }
    GIT_AND_DATA {
        APPROVALS = "approvals",
    }
    DATA_ONLY {
        FIRST = "first.json",
        PULLS = "pulls",
        REMOTE = "remote",
        REQUESTS = "requests.json",
        SENT_BACK = "sent-back",
        SIGNED_APPROVAL = "signed-approval",
    }
}
