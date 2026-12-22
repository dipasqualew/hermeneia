# Agent notes

## Working with issues

The backlog is kept as markdown in `docs/issues/`. Read `docs/issues/README.md` for the conventions and the epic index.

- **Status is the folder.** Open work is in `docs/issues/pending/` and finished work is in `docs/issues/completed/`. Don't add a status field.
- **Pick work in order.** Take the lowest-priority-number epic whose `depends_on` are all completed. Within it, take the lowest-priority-number issue whose dependencies are done.
- **Work one issue at a time.** Use its acceptance criteria as the definition of done. Tick its task checkboxes as you go.
- **Record decisions.** Note decisions made during an issue in its **Notes** section. Add assumptions that hold beyond the issue to `docs/assumptions.md`.
- **Flag meaning changes.** If a decision would change the meaning of R1–R4 in `brief.md`, add it under **Flagged** in `docs/assumptions.md` and ask before acting on it.
- **Complete an issue.** In the same commit as the work, `git mv` the issue file to `completed/`. Move the epic too once all of its issues are completed, and update the index in `docs/issues/README.md`.
- **Add issues.** Name new issues `E<n>-<nn>-<slug>.md` and use the template in `docs/issues/README.md`. IDs never change.
- **Break down the next epic.** When starting an epic that has no issues yet, write its issues first and list them in the epic file.
