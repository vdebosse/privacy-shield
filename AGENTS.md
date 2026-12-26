# Privacy Shield project instructions

For every task in this repository, read and follow the detailed [agent guide](agent.md).
Before changing code, read [instructions.md](instructions.md), especially its
decision log and progress, inspect `git status` and the last 20 commits, and use
the code-graph workflow described in the guide.

- Preserve unrelated work and never commit secrets.
- Run the code-graph Python/PowerShell helpers and `git status` without a separate
  owner confirmation, subject to runtime permission requirements.
- Implement small, focused changes; test new behavior and report actual results.
- Keep the relevant changelog and `instructions.md` decisions and progress current.
- For UI tests, save synthetic screenshots as described in the agent guide.
- After generating an Android APK, follow the versioned Google Drive copy
  convention in `instructions.md`.
- Explicitly ask the owner to test and validate each feature change, with
  review steps and artifacts; do not merely say validation is pending. Wait
  for approval before committing, and do not commit or push without authorization.
- Follow the full definition of done and handoff rules in `agent.md`.
