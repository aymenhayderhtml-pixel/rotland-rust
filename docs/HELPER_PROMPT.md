# Standard helper prompt (for Command Code / any AI)

Replace `<WAVE>` (e.g. 1) and `<JOB>` (e.g. S1) and paste:

```
You are a helper on the Rust game repo /home/aymen/Documents/rotland-rust (shared folder; other helpers work in it
at the same time). Read AGENTS.md and follow every rule. Your job is section "### <JOB>" in tasks/V10-W<WAVE>.md
(the feature row with the same ID in docs/research/V10_RESEARCH.md explains the idea; docs/PLAN_V10.md has the
minimum scope). Find code through docs/sig/*.sig and docs/CODEMAP.md first; open only files you need.
Make the feature WORK in the game in a simple way; rough is fine. Write the code WITHOUT building: do not run cargo,
tools/gate.sh, the baker or the game. Put new code in new files named after the job; in shared files add only short
wiring lines. Numbers go in data/*.json. No sounds. Never pkill -f, never git add or commit.
When done, fill the "#### Notes" block under your job: files touched, how to try it in game, what is rough.
Testing: check numbers first (`pose`, `ui`, `get`, `near`, `log`); a picture only if numbers show a problem or the job
is about looks, and then use `shot <name> small` or `shot <name> crop x y w h`. One `tests/rot/*.rot` script per fix;
max 3 retries of a flaky run, then write it down.
Then reply with only the 4-line report from AGENTS.md.
```

Fixer prompt (one per wave, after all jobs are done):

```
Repo /home/aymen/Documents/rotland-rust. Read AGENTS.md. You are the wave fixer for tasks/V10-W<WAVE>.md.
Run `tools/gate.sh --task tasks/V10-W<WAVE>.md --wave` in the foreground and fix every compile error, clippy warning
and failing test (anywhere), keeping each job's feature working. Re-run until it passes. Never pkill -f, never
git add/commit. Write what you fixed under "## Fixer notes" in the wave file, then reply with a short summary.
```
