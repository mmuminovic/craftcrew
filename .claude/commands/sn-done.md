---
description: Capture the current unit's diff and open it for human review
allowed-tools: Bash(stepnotch capture:*)
---

Make sure you have written this iteration's `report.md`. Then capture the diff and
hand the unit to the human reviewer:

!`stepnotch capture`

The unit is now `in_review`. Do exactly what the last line of that output says:

- "Stop here" — stop. The human decides, in the viewer or with `stepnotch review`.
- "the viewer starts the next unit" — stop. The app types the next prompt in itself.
- "continue with /sn-next now" — run `/sn-next` and keep going. AutoAccept approves
  the captured unit as part of that command; if its checks failed, `/sn-next` says so
  and stops, which means the decision came back to the human. Stop there too.
