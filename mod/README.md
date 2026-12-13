# Interim Herdr view

A Herdr app mod that shows tickets from `tickets/` folders: a dashboard, a layered dependency
graph, a questions screen whose cards send answers back to the asking session, and a drawer for
ticket text and documents.

Interim: `graph.py` stands in for `docket graph --json` and reads tickets with the `foreman`
CLI; `answer.py` records an answer in `questions.json` (untracked) and delivers it with `hc send`.

Install: link this folder into Herdr's mods folder as `docket-proto`, then open it with
`herdr-app do tab.new '{"mod":"docket-proto"}'`. Check after every change with `herdr-app check`.
