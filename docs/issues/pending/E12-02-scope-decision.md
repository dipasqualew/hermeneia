---
id: E12-02
title: "Rank scope changes against the observed failures"
type: issue
epic: E12
priority: 2
requirements: [R1, R2, R4, R7]
depends_on: [E12-01, E19-05]
---

# E12-02 · Rank scope changes against the observed failures

## Goal

Decide which problems call for better translation, an explicit reconstruction, richer narration or another hermeneutic.

## Tasks

- [ ] Review the rough translations and open moves in [Part I](../completed/E19-ethics-in-lean.md). Identify which recurring problems affected a reader’s understanding and which were isolated to a single example.
- [ ] Rank candidate changes by observed cases, interpretive value and risk to existing reports. Include retaining the present scope as an option.
- [ ] For any proposal changing R1–R4, record the precise difference under Flagged in `docs/assumptions.md` and ask before implementation. Test approved changes against the adjacent controls or document why no extension is needed.
- [ ] Identify a recurring question for E17 and the distinctions the report must preserve in E4.

## Acceptance criteria

- The written decision cites examples, including cases a proposed change would leave unresolved. Any approved extension has regression tests for the original scope.
- E17 has evidence for choosing a second hermeneutic and E4 has examples of distinct assessment limits. No undecided meaning change is implemented.

## Notes

A failed supplied proof alone cannot justify widening the logic.
