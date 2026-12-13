docket_fsm::machine! {
    states { Dashboard, Reading, Graph, Questions }
    events { Home, Pick, Close, ShowGraph, ShowQuestions, Switch, Next, Previous, ZoomIn, ZoomOut, Reset, Toggle }
    effects { Clear }
    refusals { NotOnDashboard, NotOnGraph }
    transitions {
        Dashboard | Reading | Graph | Questions + Home => Dashboard / [Clear];
        Dashboard | Reading + Pick => Reading;
        Dashboard | Reading + Close => Dashboard / [Clear];
        Dashboard | Reading | Graph | Questions + ShowGraph => Graph / [Clear];
        Dashboard | Reading | Graph | Questions + ShowQuestions => Questions / [Clear];
        Dashboard | Reading + Switch => Dashboard / [Clear];
        Graph + Switch => Graph / [Clear];
        Graph + Next => Graph;
        Graph + Previous => Graph;
        Graph + ZoomIn => Graph;
        Graph + ZoomOut => Graph;
        Graph + Reset => Graph;
        Graph + Toggle => Graph;
        Questions + Switch => Questions / [Clear];
    }
    refuse {
        Graph | Questions + Pick => NotOnDashboard;
        Graph | Questions + Close => NotOnDashboard;
        Dashboard | Reading | Questions + Next => NotOnGraph;
        Dashboard | Reading | Questions + Previous => NotOnGraph;
        Dashboard | Reading | Questions + ZoomIn => NotOnGraph;
        Dashboard | Reading | Questions + ZoomOut => NotOnGraph;
        Dashboard | Reading | Questions + Reset => NotOnGraph;
        Dashboard | Reading | Questions + Toggle => NotOnGraph;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drawer_opens_only_on_dashboard_and_clears_on_navigation() {
        for row in TABLE {
            for &from in row.from {
                let result = step(from, row.event);
                match row.event {
                    Event::Pick if matches!(from, State::Dashboard | State::Reading) => {
                        assert_eq!(result.map(|s| s.to), Ok(State::Reading));
                    }
                    Event::Pick => assert_eq!(result, Err(Refused::NotOnDashboard)),
                    Event::Next
                    | Event::Previous
                    | Event::ZoomIn
                    | Event::ZoomOut
                    | Event::Reset
                    | Event::Toggle => assert_eq!(result.is_ok(), from == State::Graph),
                    Event::Close
                    | Event::Home
                    | Event::ShowGraph
                    | Event::ShowQuestions
                    | Event::Switch => {
                        if let Ok(s) = result {
                            assert_ne!(s.to, State::Reading);
                            assert_eq!(s.effects, &[Effect::Clear]);
                        }
                    }
                }
            }
        }
    }
}
