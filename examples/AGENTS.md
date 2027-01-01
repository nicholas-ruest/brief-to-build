## Development contract

Use the deliverable ID assigned by your runner wherever TASK appears below.

1. Run `btb start TASK`. Read the JSON task, scope, exclusions, decisions, boundaries and acceptance criteria. On a nonzero exit, return the blockers or error to the runner and stop.
2. Before writing, run `btb start TASK path/to/file ...` with the repository-relative paths you intend to change. Repeat when the file list changes. Follow the written action limits. If a stop condition applies, request a decision before continuing.
3. Implement the task and verify each criterion. Record the command or observation and its actual result. Report anything you could not verify.
4. Stage your intended changes. Run `btb check TASK` and inspect the complete staged path list. If another task's changes are staged, stop and report the conflict. Repeat the check whenever the index changes.
5. Submit the task ID, JSON report and criterion-level evidence to the runner. The runner owns the committed plan and predecessor acceptance record. Escalate changes to those files.
