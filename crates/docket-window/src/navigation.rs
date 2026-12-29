docket_fsm::machine! {
    states { Dashboard, Reading, Document, Graph, GraphReading, GraphDocument, Questions, Steps, Evidence, Timeline, TimelineReading, TimelineDocument, Pulls, PullReading, Go, GoReading, List, ListReading, ListDocument, Backlog, BacklogReading, BacklogDocument, Triage, TriageReading, TriageDocument }
    events { Home, Pick, Close, OpenDocument, Back, ShowGraph, ShowQuestions, ShowSteps, ShowTimeline, ShowTriage, ShowBacklog, ShowPulls, ShowGo, ShowList, Switch, Next, Previous, ZoomIn, ZoomOut, Reset, Toggle, Inspect, Accept, Choose, Write, AskEvidence, Defer, Reopen, Resend, Mark, Go, Ungo }
    effects { Clear, Select, ReadDocument, Return, Respond, Preview, WriteGo }
    refusals { NoTicket, NoDocument, NotOnGraph, NotOnQuestions }
    transitions {
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Steps | Evidence | Timeline | TimelineReading | TimelineDocument | Pulls | PullReading | Go | GoReading | List | ListReading | ListDocument | Backlog | BacklogReading | BacklogDocument | Triage | TriageReading | TriageDocument + ShowTriage => Triage / [Clear];
        Triage | TriageReading | TriageDocument + Home => Dashboard / [Clear];
        Triage | TriageReading | TriageDocument + ShowGraph => Graph / [Clear];
        Triage | TriageReading | TriageDocument + ShowList => List / [Clear];
        Triage | TriageReading | TriageDocument + ShowTimeline => Timeline / [Clear];
        Triage | TriageReading | TriageDocument + ShowBacklog => Backlog / [Clear];
        Triage | TriageReading | TriageDocument + ShowQuestions => Questions / [Clear];
        Triage | TriageReading | TriageDocument + ShowSteps => Steps / [Clear];
        Triage | TriageReading | TriageDocument + ShowPulls => Pulls / [Clear];
        Triage | TriageReading | TriageDocument + ShowGo => Go / [Clear];
        Triage | TriageReading | TriageDocument + Switch => Triage / [Clear];
        Triage | TriageReading | TriageDocument + Pick => TriageReading / [Select];
        TriageReading + Close => Triage / [Clear];
        TriageReading + OpenDocument => TriageDocument / [ReadDocument];
        TriageReading + Go => TriageReading / [WriteGo];
        TriageReading + Ungo => TriageReading / [WriteGo];
        TriageDocument + Close => TriageReading / [Return];
        TriageDocument + Back => TriageReading / [Return];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Steps | Evidence | Timeline | TimelineReading | TimelineDocument | Pulls | PullReading | List | ListReading | ListDocument | Go | GoReading | Backlog | BacklogReading | BacklogDocument + ShowSteps => Steps / [Clear];
        Steps + Switch => Steps / [Clear];
        Steps + Home => Dashboard / [Clear];
        Steps + ShowGraph => Graph / [Clear];
        Steps + ShowQuestions => Questions / [Clear];
        Steps + ShowTimeline => Timeline / [Clear];
        Steps + ShowBacklog => Backlog / [Clear];
        Steps + ShowPulls => Pulls / [Clear];
        Steps + ShowGo => Go / [Clear];
        Steps + ShowList => List / [Clear];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Evidence | Timeline | TimelineReading | TimelineDocument | Pulls | PullReading | List | ListReading | ListDocument | Go | GoReading | Backlog | BacklogReading | BacklogDocument + ShowBacklog => Backlog / [Clear];
        Backlog | BacklogReading | BacklogDocument + Home => Dashboard / [Clear];
        Backlog | BacklogReading | BacklogDocument + ShowGraph => Graph / [Clear];
        Backlog | BacklogReading | BacklogDocument + ShowList => List / [Clear];
        Backlog | BacklogReading | BacklogDocument + ShowTimeline => Timeline / [Clear];
        Backlog | BacklogReading | BacklogDocument + ShowQuestions => Questions / [Clear];
        Backlog | BacklogReading | BacklogDocument + ShowPulls => Pulls / [Clear];
        Backlog | BacklogReading | BacklogDocument + ShowGo => Go / [Clear];
        Backlog | BacklogReading | BacklogDocument + Switch => Backlog / [Clear];
        Backlog | BacklogReading | BacklogDocument + Pick => BacklogReading / [Select];
        BacklogReading + Close => Backlog / [Clear];
        BacklogDocument + Close => BacklogReading / [Return];
        BacklogReading + OpenDocument => BacklogDocument / [ReadDocument];
        BacklogDocument + Back => BacklogReading / [Return];
        BacklogReading + Go => BacklogReading / [WriteGo];
        BacklogReading + Ungo => BacklogReading / [WriteGo];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Evidence | Timeline | TimelineReading | TimelineDocument | Pulls | PullReading | List | ListReading | ListDocument | Go | GoReading + ShowGo => Go / [Clear];
        Go | GoReading + ShowList => List / [Clear];
        Go | GoReading + Home => Dashboard / [Clear];
        Go | GoReading + ShowGraph => Graph / [Clear];
        Go | GoReading + ShowQuestions => Questions / [Clear];
        Go | GoReading + ShowTimeline => Timeline / [Clear];
        Go | GoReading + ShowPulls => Pulls / [Clear];
        Go | GoReading + Switch => Go / [Clear];
        Go | GoReading + Pick => GoReading / [Select];
        GoReading + Close => Go / [Clear];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Evidence | Timeline | TimelineReading | TimelineDocument | Pulls | PullReading | List | ListReading | ListDocument + ShowList => List / [Clear];
        List | ListReading | ListDocument + Home => Dashboard / [Clear];
        List | ListReading | ListDocument + ShowGraph => Graph / [Clear];
        List | ListReading | ListDocument + ShowTimeline => Timeline / [Clear];
        List | ListReading | ListDocument + ShowQuestions => Questions / [Clear];
        List | ListReading | ListDocument + ShowPulls => Pulls / [Clear];
        List | ListReading | ListDocument + Switch => List / [Clear];
        List | ListReading | ListDocument + Pick => ListReading / [Select];
        ListReading + Close => List / [Clear];
        ListDocument + Close => ListReading / [Return];
        ListReading + OpenDocument => ListDocument / [ReadDocument];
        ListDocument + Back => ListReading / [Return];
        ListReading + Go => ListReading / [WriteGo];
        ListReading + Ungo => ListReading / [WriteGo];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Evidence | Timeline | TimelineReading | TimelineDocument | Pulls | PullReading + ShowPulls => Pulls / [Clear];
        Pulls | PullReading + Home => Dashboard / [Clear];
        Pulls | PullReading + ShowGraph => Graph / [Clear];
        Pulls | PullReading + ShowQuestions => Questions / [Clear];
        Pulls | PullReading + ShowTimeline => Timeline / [Clear];
        Pulls | PullReading + Switch => Pulls / [Clear];
        Pulls | PullReading + Pick => PullReading / [Select];
        PullReading + Close => Pulls / [Clear];
        Reading + Go => Reading / [WriteGo];
        Reading + Ungo => Reading / [WriteGo];
        GraphReading + Go => GraphReading / [WriteGo];
        GraphReading + Ungo => GraphReading / [WriteGo];
        TimelineReading + Go => TimelineReading / [WriteGo];
        TimelineReading + Ungo => TimelineReading / [WriteGo];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Evidence + Home => Dashboard / [Clear];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Evidence + ShowGraph => Graph / [Clear];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Evidence + ShowQuestions => Questions / [Clear];
        Timeline | TimelineReading | TimelineDocument + Home => Dashboard / [Clear];
        Timeline | TimelineReading | TimelineDocument + ShowGraph => Graph / [Clear];
        Timeline | TimelineReading | TimelineDocument + ShowQuestions => Questions / [Clear];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions | Evidence | Timeline | TimelineReading | TimelineDocument + ShowTimeline => Timeline / [Clear];
        Timeline | TimelineReading | TimelineDocument + Switch => Timeline / [Clear];
        Timeline | TimelineReading | TimelineDocument + Pick => TimelineReading / [Select];
        TimelineReading + Close => Timeline / [Clear];
        TimelineDocument + Close => TimelineReading / [Return];
        TimelineReading + OpenDocument => TimelineDocument / [ReadDocument];
        TimelineDocument + Back => TimelineReading / [Return];
        Dashboard | Reading | Document + Switch => Dashboard / [Clear];
        Graph | GraphReading | GraphDocument + Switch => Graph / [Clear];
        Questions | Evidence + Switch => Questions / [Clear];
        Questions | Evidence + Inspect => Evidence / [Preview];
        Evidence + Back => Questions / [Return];
        Evidence + Close => Questions / [Return];
        Questions + Accept => Questions / [Respond];
        Questions + Choose => Questions / [Respond];
        Questions + Write => Questions / [Respond];
        Questions + AskEvidence => Questions / [Respond];
        Questions + Defer => Questions / [Respond];
        Questions + Reopen => Questions / [Respond];
        Questions + Resend => Questions / [Respond];
        Questions + Mark => Questions / [Respond];
        Evidence + Accept => Evidence / [Respond];
        Evidence + Choose => Evidence / [Respond];
        Evidence + Write => Evidence / [Respond];
        Evidence + AskEvidence => Evidence / [Respond];
        Evidence + Defer => Evidence / [Respond];
        Evidence + Reopen => Evidence / [Respond];
        Evidence + Resend => Evidence / [Respond];
        Evidence + Mark => Evidence / [Respond];

        Dashboard | Reading | Document + Pick => Reading / [Select];
        GraphReading + Pick => GraphReading / [Select];
        Graph | GraphReading | GraphDocument + Toggle => GraphReading / [Select];
        Reading + Close => Dashboard / [Clear];
        Document + Close => Reading / [Return];
        GraphReading + Close => Graph / [Clear];
        GraphDocument + Close => GraphReading / [Return];
        Reading + OpenDocument => Document / [ReadDocument];
        GraphReading + OpenDocument => GraphDocument / [ReadDocument];
        Document + Back => Reading / [Return];
        GraphDocument + Back => GraphReading / [Return];

        Graph | GraphReading | GraphDocument + Next => Graph / [Clear];
        Graph | GraphReading | GraphDocument + Previous => Graph / [Clear];
        Graph | GraphReading | GraphDocument + Reset => Graph / [Clear];
        Graph + ZoomIn => Graph;
        Graph + ZoomOut => Graph;
        GraphReading + ZoomIn => GraphReading;
        GraphReading + ZoomOut => GraphReading;
        GraphDocument + ZoomIn => GraphDocument;
        GraphDocument + ZoomOut => GraphDocument;
    }
    refuse {
        Triage + Close => NoTicket;
        Triage | TriageDocument + OpenDocument => NoTicket;
        Triage | TriageDocument + Go => NoTicket;
        Triage | TriageDocument + Ungo => NoTicket;
        Triage | TriageReading + Back => NoDocument;
        Triage | TriageReading | TriageDocument + Next => NotOnGraph;
        Triage | TriageReading | TriageDocument + Previous => NotOnGraph;
        Triage | TriageReading | TriageDocument + Reset => NotOnGraph;
        Triage | TriageReading | TriageDocument + ZoomIn => NotOnGraph;
        Triage | TriageReading | TriageDocument + ZoomOut => NotOnGraph;
        Triage | TriageReading | TriageDocument + Toggle => NotOnGraph;
        Triage | TriageReading | TriageDocument + Inspect => NotOnQuestions;
        Triage | TriageReading | TriageDocument + Accept => NotOnQuestions;
        Triage | TriageReading | TriageDocument + Choose => NotOnQuestions;
        Triage | TriageReading | TriageDocument + Write => NotOnQuestions;
        Triage | TriageReading | TriageDocument + AskEvidence => NotOnQuestions;
        Triage | TriageReading | TriageDocument + Defer => NotOnQuestions;
        Triage | TriageReading | TriageDocument + Reopen => NotOnQuestions;
        Triage | TriageReading | TriageDocument + Resend => NotOnQuestions;
        Triage | TriageReading | TriageDocument + Mark => NotOnQuestions;
        Steps + Pick => NoTicket;
        Steps + Close => NoTicket;
        Steps + OpenDocument => NoTicket;
        Steps + Back => NoDocument;
        Steps + Next => NotOnGraph;
        Steps + Previous => NotOnGraph;
        Steps + ZoomIn => NotOnGraph;
        Steps + ZoomOut => NotOnGraph;
        Steps + Reset => NotOnGraph;
        Steps + Toggle => NotOnGraph;
        Steps + Inspect => NotOnQuestions;
        Steps + Accept => NotOnQuestions;
        Steps + Choose => NotOnQuestions;
        Steps + Write => NotOnQuestions;
        Steps + AskEvidence => NotOnQuestions;
        Steps + Defer => NotOnQuestions;
        Steps + Reopen => NotOnQuestions;
        Steps + Resend => NotOnQuestions;
        Steps + Mark => NotOnQuestions;
        Steps + Go => NoTicket;
        Steps + Ungo => NoTicket;
        Backlog + Close => NoTicket;
        Backlog | BacklogDocument + OpenDocument => NoTicket;
        Backlog | BacklogDocument + Go => NoTicket;
        Backlog | BacklogDocument + Ungo => NoTicket;
        Backlog | BacklogReading + Back => NoDocument;
        Backlog | BacklogReading | BacklogDocument + Inspect => NotOnQuestions;
        Backlog | BacklogReading | BacklogDocument + Accept => NotOnQuestions;
        Backlog | BacklogReading | BacklogDocument + Choose => NotOnQuestions;
        Backlog | BacklogReading | BacklogDocument + Write => NotOnQuestions;
        Backlog | BacklogReading | BacklogDocument + AskEvidence => NotOnQuestions;
        Backlog | BacklogReading | BacklogDocument + Defer => NotOnQuestions;
        Backlog | BacklogReading | BacklogDocument + Reopen => NotOnQuestions;
        Backlog | BacklogReading | BacklogDocument + Resend => NotOnQuestions;
        Backlog | BacklogReading | BacklogDocument + Mark => NotOnQuestions;
        Backlog | BacklogReading | BacklogDocument + Next => NotOnGraph;
        Backlog | BacklogReading | BacklogDocument + Previous => NotOnGraph;
        Backlog | BacklogReading | BacklogDocument + ZoomIn => NotOnGraph;
        Backlog | BacklogReading | BacklogDocument + ZoomOut => NotOnGraph;
        Backlog | BacklogReading | BacklogDocument + Reset => NotOnGraph;
        Backlog | BacklogReading | BacklogDocument + Toggle => NotOnGraph;
        List | ListDocument + Go => NoTicket;
        List | ListDocument + Ungo => NoTicket;
        List + Close => NoTicket;
        List | ListDocument + OpenDocument => NoTicket;
        List | ListReading + Back => NoDocument;
        List | ListReading | ListDocument + Inspect => NotOnQuestions;
        List | ListReading | ListDocument + Accept => NotOnQuestions;
        List | ListReading | ListDocument + Choose => NotOnQuestions;
        List | ListReading | ListDocument + Write => NotOnQuestions;
        List | ListReading | ListDocument + AskEvidence => NotOnQuestions;
        List | ListReading | ListDocument + Defer => NotOnQuestions;
        List | ListReading | ListDocument + Reopen => NotOnQuestions;
        List | ListReading | ListDocument + Resend => NotOnQuestions;
        List | ListReading | ListDocument + Mark => NotOnQuestions;
        List | ListReading | ListDocument + Next => NotOnGraph;
        List | ListReading | ListDocument + Previous => NotOnGraph;
        List | ListReading | ListDocument + ZoomIn => NotOnGraph;
        List | ListReading | ListDocument + ZoomOut => NotOnGraph;
        List | ListReading | ListDocument + Reset => NotOnGraph;
        List | ListReading | ListDocument + Toggle => NotOnGraph;
        Go | Pulls + Close => NoTicket;
        Go | GoReading + Go => NoTicket;
        Go | GoReading + Ungo => NoTicket;
        Go | GoReading + OpenDocument => NoTicket;
        Go | GoReading + Back => NoDocument;
        Go | GoReading + Inspect => NotOnQuestions;
        Go | GoReading + Accept => NotOnQuestions;
        Go | GoReading + Choose => NotOnQuestions;
        Go | GoReading + Write => NotOnQuestions;
        Go | GoReading + AskEvidence => NotOnQuestions;
        Go | GoReading + Defer => NotOnQuestions;
        Go | GoReading + Reopen => NotOnQuestions;
        Go | GoReading + Resend => NotOnQuestions;
        Go | GoReading + Mark => NotOnQuestions;
        Go | GoReading + Next => NotOnGraph;
        Go | GoReading + Previous => NotOnGraph;
        Go | GoReading + ZoomIn => NotOnGraph;
        Go | GoReading + ZoomOut => NotOnGraph;
        Go | GoReading + Reset => NotOnGraph;
        Go | GoReading + Toggle => NotOnGraph;
        Pulls | PullReading + OpenDocument => NoTicket;
        Pulls | PullReading + Back => NoDocument;
        Pulls | PullReading + Inspect => NotOnQuestions;
        Pulls | PullReading + Accept => NotOnQuestions;
        Pulls | PullReading + Choose => NotOnQuestions;
        Pulls | PullReading + Write => NotOnQuestions;
        Pulls | PullReading + AskEvidence => NotOnQuestions;
        Pulls | PullReading + Defer => NotOnQuestions;
        Pulls | PullReading + Reopen => NotOnQuestions;
        Pulls | PullReading + Resend => NotOnQuestions;
        Pulls | PullReading + Mark => NotOnQuestions;
        Pulls | PullReading + Next => NotOnGraph;
        Pulls | PullReading + Previous => NotOnGraph;
        Pulls | PullReading + ZoomIn => NotOnGraph;
        Pulls | PullReading + ZoomOut => NotOnGraph;
        Pulls | PullReading + Reset => NotOnGraph;
        Pulls | PullReading + Toggle => NotOnGraph;
        Dashboard | Document | Graph | GraphDocument | Questions | Evidence | Timeline | TimelineDocument | Pulls | PullReading + Go => NoTicket;
        Dashboard | Document | Graph | GraphDocument | Questions | Evidence | Timeline | TimelineDocument | Pulls | PullReading + Ungo => NoTicket;
        Timeline + Close => NoTicket;
        Timeline | TimelineDocument + OpenDocument => NoTicket;
        Timeline | TimelineReading + Back => NoDocument;
        Timeline | TimelineReading | TimelineDocument + Inspect => NotOnQuestions;
        Timeline | TimelineReading | TimelineDocument + Accept => NotOnQuestions;
        Timeline | TimelineReading | TimelineDocument + Choose => NotOnQuestions;
        Timeline | TimelineReading | TimelineDocument + Write => NotOnQuestions;
        Timeline | TimelineReading | TimelineDocument + AskEvidence => NotOnQuestions;
        Timeline | TimelineReading | TimelineDocument + Defer => NotOnQuestions;
        Timeline | TimelineReading | TimelineDocument + Reopen => NotOnQuestions;
        Timeline | TimelineReading | TimelineDocument + Resend => NotOnQuestions;
        Timeline | TimelineReading | TimelineDocument + Mark => NotOnQuestions;
        Timeline | TimelineReading | TimelineDocument + Next => NotOnGraph;
        Timeline | TimelineReading | TimelineDocument + Previous => NotOnGraph;
        Timeline | TimelineReading | TimelineDocument + ZoomIn => NotOnGraph;
        Timeline | TimelineReading | TimelineDocument + ZoomOut => NotOnGraph;
        Timeline | TimelineReading | TimelineDocument + Reset => NotOnGraph;
        Timeline | TimelineReading | TimelineDocument + Toggle => NotOnGraph;
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument + Inspect => NotOnQuestions;
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument + Accept => NotOnQuestions;
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument + Choose => NotOnQuestions;
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument + Write => NotOnQuestions;
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument + AskEvidence => NotOnQuestions;
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument + Defer => NotOnQuestions;
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument + Reopen => NotOnQuestions;
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument + Resend => NotOnQuestions;
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument + Mark => NotOnQuestions;
        Graph | GraphDocument | Questions | Evidence + Pick => NoTicket;
        Dashboard | Graph | Questions + Close => NoTicket;
        Dashboard | Graph | Questions | Evidence | Document | GraphDocument + OpenDocument => NoTicket;
        Dashboard | Graph | Questions | Reading | GraphReading + Back => NoDocument;
        Dashboard | Reading | Document | Questions | Evidence + Next => NotOnGraph;
        Dashboard | Reading | Document | Questions | Evidence + Previous => NotOnGraph;
        Dashboard | Reading | Document | Questions | Evidence + ZoomIn => NotOnGraph;
        Dashboard | Reading | Document | Questions | Evidence + ZoomOut => NotOnGraph;
        Dashboard | Reading | Document | Questions | Evidence + Reset => NotOnGraph;
        Dashboard | Reading | Document | Questions | Evidence + Toggle => NotOnGraph;
    }
}
impl State {
    pub(super) fn graph(self) -> bool {
        matches!(self, Self::Graph | Self::GraphReading | Self::GraphDocument)
    }
    pub(super) fn list(self) -> bool {
        matches!(self, Self::List | Self::ListReading | Self::ListDocument)
    }
    pub(super) fn backlog(self) -> bool {
        matches!(
            self,
            Self::Backlog | Self::BacklogReading | Self::BacklogDocument
        )
    }
    pub(super) fn timeline(self) -> bool {
        matches!(
            self,
            Self::Timeline | Self::TimelineReading | Self::TimelineDocument
        )
    }
    pub(super) fn triage(self) -> bool {
        matches!(
            self,
            Self::Triage | Self::TriageReading | Self::TriageDocument
        )
    }
    pub(super) fn pulls(self) -> bool {
        matches!(self, Self::Pulls | Self::PullReading)
    }
    pub(super) fn drawer(self) -> bool {
        matches!(
            self,
            Self::Reading
                | Self::Document
                | Self::GraphReading
                | Self::GraphDocument
                | Self::ListReading
                | Self::ListDocument
                | Self::BacklogReading
                | Self::BacklogDocument
                | Self::TimelineReading
                | Self::TimelineDocument
                | Self::TriageReading
                | Self::TriageDocument
                | Self::GoReading
                | Self::PullReading
                | Self::Evidence
        )
    }
    pub(super) fn document(self) -> bool {
        matches!(
            self,
            Self::Document
                | Self::GraphDocument
                | Self::TimelineDocument
                | Self::BacklogDocument
                | Self::ListDocument
                | Self::TriageDocument
                | Self::Evidence
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn document_back_preserves_origin() {
        for (from, reading, doc) in [
            (State::Dashboard, State::Reading, State::Document),
            (State::Graph, State::GraphReading, State::GraphDocument),
            (
                State::Timeline,
                State::TimelineReading,
                State::TimelineDocument,
            ),
        ] {
            assert_eq!(step(reading, Event::OpenDocument).expect("open").to, doc);
            assert_eq!(step(doc, Event::Back).expect("back").to, reading);
            assert_eq!(step(doc, Event::Close).expect("close").to, reading);
            assert_eq!(step(reading, Event::Close).expect("close").to, from);
        }
    }
    #[test]
    fn drawer_guards_and_effects() {
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                match row.event {
                    Event::Go | Event::Ungo | Event::OpenDocument => {
                        assert_eq!(
                            result.is_ok(),
                            from.drawer()
                                && !from.document()
                                && !from.pulls()
                                && from != State::GoReading
                        );
                    }
                    Event::Inspect => assert_eq!(
                        result.is_ok(),
                        matches!(from, State::Questions | State::Evidence)
                    ),
                    Event::Accept
                    | Event::Choose
                    | Event::Write
                    | Event::AskEvidence
                    | Event::Defer
                    | Event::Reopen
                    | Event::Resend
                    | Event::Mark => assert_eq!(
                        result.is_ok(),
                        matches!(from, State::Questions | State::Evidence)
                    ),
                    Event::Back => assert_eq!(result.is_ok(), from.document()),
                    Event::Close => assert_eq!(result.is_ok(), from.drawer()),
                    Event::Toggle
                    | Event::Next
                    | Event::Previous
                    | Event::Reset
                    | Event::ZoomIn
                    | Event::ZoomOut => assert_eq!(result.is_ok(), from.graph()),
                    Event::Pick => assert_eq!(
                        result.is_ok(),
                        matches!(
                            from,
                            State::Dashboard
                                | State::Reading
                                | State::Document
                                | State::GraphReading
                                | State::List
                                | State::ListReading
                                | State::ListDocument
                                | State::Backlog
                                | State::BacklogReading
                                | State::BacklogDocument
                                | State::Timeline
                                | State::TimelineReading
                                | State::TimelineDocument
                                | State::Triage
                                | State::TriageReading
                                | State::TriageDocument
                                | State::Pulls
                                | State::PullReading
                                | State::Go
                                | State::GoReading
                        )
                    ),
                    Event::Home
                    | Event::ShowQuestions
                    | Event::ShowSteps
                    | Event::ShowList
                    | Event::ShowBacklog
                    | Event::ShowTimeline
                    | Event::ShowTriage
                    | Event::ShowPulls
                    | Event::ShowGo
                    | Event::ShowGraph
                    | Event::Switch => {
                        assert_eq!(result.expect("transition").effects, &[Effect::Clear]);
                    }
                }
            }
        }
    }
}
