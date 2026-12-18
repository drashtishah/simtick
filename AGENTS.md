# Working on Simtick

Start with the [README](README.md) and the question under discussion. Follow the [Simtick skill](.agents/skills/simtick/SKILL.md) to run, explain, audit or change the engine. The owner has authorized incremental implementation and GitHub checkpoints. Make routine design decisions, explain them in plain language, and keep them reversible.

- Keep data generation, portfolio logic, analysis, storage and CLI concerns separate. Change only the files needed for the task.
- Give each assumption and business rule one home in the engine. Derive expected results independently so a faulty formula cannot confirm itself.
- Document each new piece with a tiny fictional example, expected result, units, limitations and how to reproduce it. Record proposals separately from accepted decisions.
- Test both success and failure. Have a fresh agent review each part, verify the findings, and fix consequential issues before publishing. Check the staged diff and keep each checkpoint focused.
- Keep private notes, credentials and local run output out of the public repository.
- Use the skill's [independent review](.agents/skills/simtick/SKILL.md#independent-code-review) and [Git record](.agents/skills/simtick/SKILL.md#leave-a-review-trail-in-git) for substantive changes. Resume with `git log --oneline -- docs/reviews`. Distinguish reviewed scope, open risks and verified fixes.

## Review every new or changed methodology

Use the [method review procedure](docs/research/method-review.md) for each economic or statistical change. Declare the claim and controls first. Compare the primary source with the implementation, check an independent answer and an adverse case, and have fresh readers challenge the arithmetic and the claim. Record the verdict and limitations in the method register and the dated review trail. Run `python3 verification/methods.py` and `python3 verification/test_methods.py -v`. Update a fingerprint only after reviewing the corresponding diff and rerunning its tests.
