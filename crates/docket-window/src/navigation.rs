docket_fsm::machine! {
    states { Dashboard, Reading, Document, Graph, GraphReading, GraphDocument, Questions }
    events { Home, Pick, Close, OpenDocument, Back, ShowGraph, ShowQuestions, Switch, Next, Previous, ZoomIn, ZoomOut, Reset, Toggle }
    effects { Clear, Select, ReadDocument, Return }
    refusals { NoTicket, NoDocument, NotOnGraph }
    transitions {
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions + Home => Dashboard / [Clear];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions + ShowGraph => Graph / [Clear];
        Dashboard | Reading | Document | Graph | GraphReading | GraphDocument | Questions + ShowQuestions => Questions / [Clear];
        Dashboard | Reading | Document + Switch => Dashboard / [Clear];
        Graph | GraphReading | GraphDocument + Switch => Graph / [Clear];
        Questions + Switch => Questions / [Clear];

        Dashboard | Reading | Document + Pick => Reading / [Select];
        GraphReading + Pick => GraphReading / [Select];
        Graph | GraphReading | GraphDocument + Toggle => GraphReading / [Select];
        Reading | Document + Close => Dashboard / [Clear];
        GraphReading | GraphDocument + Close => Graph / [Clear];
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
        Graph | GraphDocument | Questions + Pick => NoTicket;
        Dashboard | Graph | Questions + Close => NoTicket;
        Dashboard | Graph | Questions | Document | GraphDocument + OpenDocument => NoTicket;
        Dashboard | Graph | Questions | Reading | GraphReading + Back => NoDocument;
        Dashboard | Reading | Document | Questions + Next => NotOnGraph;
        Dashboard | Reading | Document | Questions + Previous => NotOnGraph;
        Dashboard | Reading | Document | Questions + ZoomIn => NotOnGraph;
        Dashboard | Reading | Document | Questions + ZoomOut => NotOnGraph;
        Dashboard | Reading | Document | Questions + Reset => NotOnGraph;
        Dashboard | Reading | Document | Questions + Toggle => NotOnGraph;
    }
}
impl State {
    pub(super) fn graph(self) -> bool {
        matches!(self, Self::Graph | Self::GraphReading | Self::GraphDocument)
    }
    pub(super) fn drawer(self) -> bool {
        matches!(
            self,
            Self::Reading | Self::Document | Self::GraphReading | Self::GraphDocument
        )
    }
    pub(super) fn document(self) -> bool {
        matches!(self, Self::Document | Self::GraphDocument)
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
        ] {
            assert_eq!(step(reading, Event::OpenDocument).expect("open").to, doc);
            assert_eq!(step(doc, Event::Back).expect("back").to, reading);
            assert_eq!(step(doc, Event::Close).expect("close").to, from);
        }
    }
    #[test]
    fn drawer_guards_and_effects() {
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                match row.event {
                    Event::OpenDocument => {
                        assert_eq!(result.is_ok(), from.drawer() && !from.document());
                    }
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
                        )
                    ),
                    Event::Home | Event::ShowQuestions | Event::ShowGraph | Event::Switch => {
                        assert_eq!(result.expect("transition").effects, &[Effect::Clear]);
                    }
                }
            }
        }
    }
}
