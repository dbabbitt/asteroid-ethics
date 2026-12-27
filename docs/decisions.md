# Decisions to look at again

From 27 December 2026 Claude may adopt what it strongly recommends, so that more edge cases are found sooner (the author). Each such choice is listed here, is a commit of its own, and has a test that pins what it says.
None of them has been confirmed by the author yet. What the author decided is marked in the ledger instead (`grep "decision of the author" docs/premises.md`).

To reverse one: `git log --grep "(#346)"` finds its commits. Change the rule and see which tests fail; they show what was built on it. A decision that is reversed stays in this list, with what showed that it was wrong.

| Result | What was chosen | The rival | What would tell against it |
|---|---|---|---|
