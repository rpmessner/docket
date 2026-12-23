---
id: docket-xg4.31
title: "Pull request cards end with an empty band below the actions"
type: bug
status: closed
priority: 3
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-19
close_reason: "Duplicate of docket-xg4.35, whose design question (docket-q-681db17f21d1a7b4) pictures the same fix."
---

## For you
Every pull request card ends with about 30px of empty space below the action row and its helper line, so the bottom padding is about twice the top. Seen in docket-xg4.14's captures (builds/docket-xg4.14/evidence/1198-dark-after.png, both cards) and already in the xg4.23 'before' pictures, so it predates both builds.

## Why now
Found while reviewing docket-xg4.14; pixel polish.

## Touches
Pull request card padding in the Pull requests list.

## Leaves alone
Card content, actions and order.

## How to check
A window test: a card's bottom padding equals its top padding at 658 and 1198; before and after captures.

## Risk or cost
Small; one card style.

## Visual change
Yes
