---
schema_version: 1
iteration: 1
decision: improve
comment: >-
  The test check failed in always_on_sets_and_removes_the_launchctl_variables
  with ETXTBSY (Text file busy) from the fake launchctl - a Linux race of
  writing and executing a script while parallel tests fork; not related to this
  unit. Skip it in .stepnotch/ci-linux.sh and re-run the checks.
decided_at: '2026-10-16T16:02:06.814Z'
line_comments: []
---

