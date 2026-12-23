---
id: E17-02
title: "Check the second hermeneutic under explicit selection"
type: issue
epic: E17
priority: 2
requirements: [R1, R4, R5, R6, R7]
depends_on: [E17-01]
---

# E17-02 · Check the second hermeneutic under explicit selection

## Goal

Let a writer explicitly choose the second system and inspect a checked application of its rules.

## Tasks

- [ ] Implement the smallest fragment specified in E17-01, with independently checkable evidence for its own judgement. State exactly what Lean checks and what remains trusted.
- [ ] Require explicit selection. Enforce sense restrictions, enabled rules, declared grounds and cycle checks. Keep rule and evidence identities separate across systems.
- [ ] Show the selected system, cited words, actual grounds, rule applications and limits in saved reports and the reader. Test the worked case, near miss, disabled rule and forbidden cross-system use.

## Acceptance criteria

- The worked evidence checks offline. The near miss identifies the missing condition. A failed application alone cannot certify a gap.
- No import silently enables a rule or switches systems. Classical reports retain their original meaning and all seven E14 results replay unchanged.

## Notes

A successful check licenses only what the declared judgement promises. Keep any claim of classical truth preservation specific to the calculus that proves it.
