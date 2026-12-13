docket_fsm::machine! {
    states { Dashboard, Reading, Graph, Questions }
    events { Home, Pick, Close, ShowGraph, ShowQuestions, Switch }
    effects { Clear }
    refusals { NotOnDashboard }
    transitions {
        Dashboard | Reading | Graph | Questions + Home => Dashboard / [Clear];
        Dashboard | Reading + Pick => Reading;
        Dashboard | Reading + Close => Dashboard / [Clear];
        Dashboard | Reading | Graph | Questions + ShowGraph => Graph / [Clear];
        Dashboard | Reading | Graph | Questions + ShowQuestions => Questions / [Clear];
        Dashboard | Reading + Switch => Dashboard / [Clear];
        Graph + Switch => Graph / [Clear];
        Questions + Switch => Questions / [Clear];
    }
    refuse { Graph | Questions + Pick => NotOnDashboard; Graph | Questions + Close => NotOnDashboard; }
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
