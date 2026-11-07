---
schema_version: 1
iteration: 2
intent: improve
summary: "clippy: a type alias for the expected steps in the delivery recipes test"
created_at: '2026-11-08T04:35:00.000Z'
criteria_met: [1, 2, 3]
follow_ups:
  - "The recipes were checked but not run with real agents and apps (as in iteration 1)."
---

`crates/recipes/tests/recipes.rs`: `type ExpectedStep = (&str, &str, &[&str])` instead of the nested tuple type that
`clippy::type_complexity` refused. Nothing else changed.
