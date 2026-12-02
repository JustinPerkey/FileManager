# Plans

Plans come in two categories, kept in separate directories:

```
docs/plans/
  project/<slug>.md          project plan: backend and architecture   (planner)
  project/<slug>-ui.md       project plan: design                     (ui-designer)
  tasks/<slug>/M<n>-<name>.md   one task plan per backend milestone   (planner)
  tasks/<slug>/U<n>-<name>.md   one task plan per UI task             (ui-designer)
  archive/project/…, archive/tasks/<slug>/…   landed plans, same relative paths (history only)
```

A change with no visual surface has no `-ui.md` project plan and no `U` tasks.
A purely visual change has only the UI plans.

## Project plans

A project plan is the whole-change picture, and it is where decisions are made:

- the request;
- the architecture and the reasons for it;
- the cross-cutting rules;
- the design brief and tokens;
- the ordered index of task plans;
- the open questions for the human.

It is read by the planner, the ui-designer, the reviewer, the orchestrator, and
the human. **It is never read by an implementer.**

## Task plans

A task plan is the complete brief for exactly one `implementer` or
`ui-implementer` run. It is **self-contained**: everything the implementer needs
that is not already in the code or in `CLAUDE.md` is written into the task plan
itself. That includes:

- the excerpt of a spec it implements;
- the rules that bind it;
- the files it owns;
- how it is proved done.

A task plan never says "see the project plan". It may point at code, at
`CLAUDE.md`, or at a reference doc that an earlier task created outside
`docs/plans/` (for example `docs/tarpack-manifest.md`).

Implementers are handed the path of one task plan and read no other file under
`docs/plans/`. For the Claude runtime, a `PreToolUse` hook, the Rust binary in `devtools/task-plan-guard/`, keeps the implementer subagents out of every plan except task plans. Codex has no hooks, so there the agent
instructions carry the rule on their own.

When a project plan changes, its author updates every task plan the change
reaches, in the same commit. The reviewer checks that the task plans still agree
with the project plan.

### Backend task plan

```markdown
# M<n> — <goal>

Status: awaiting approval | approved | in progress | done
Project: <slug>   Depends on: M<k> (landed), or "none"

## Goal
One sentence.

## Context
Everything needed from the project plan, restated: the spec excerpt, the rules
that bind this task, and the code from earlier tasks it builds on (by path).

## Files
What to create or edit. The boundary this task must not cross.

## Acceptance criteria
Checkable statements, not intentions.

## Tests proving completion
Named tests, and the command that runs them.

## Out of scope
What this task must not do, including what later tasks will do.

## Risks
Compatibility and regression concerns.
```

### UI task plan

```markdown
# U<n> — <goal>

Status: ...
Project: <slug>   Depends on: U<k>, M<k>

## Goal
## Context
The brief excerpt, the tokens it uses (by name; values live in
apps/filemanager/src/theme/tokens.rs once the theme task lands; tokens.css
for the legacy Tauri UI), the inventory entries for its widgets, and the
model API it calls (apps/filemanager/src/tools/<tool>/model.rs; lib/ for the
legacy Tauri UI).
## Files
## Skill
The impeccable sub-command to apply: shape or critique (of screenshots).
## Acceptance criteria
Including keyboard reachability and labels.
## Tests proving completion
## States covered
Loading / empty / error / success.
## Out of scope
```

## Committing in a shared checkout

Several agents may work in the same checkout at once. Every agent,
**including the planner**, commits only its own paths:

- `git commit -- <path> [<path>…]` (or `git commit --only <path>…`)
  commits exactly those paths, even if another agent has staged something
  else;
- never `git commit -a`, `git add -A`, `git add .`, or a bare `git commit`
  over a shared index;
- before committing, check with `git status --short` that only your paths
  are listed.

(Rule added 2026-11-28, after a plans commit picked up another agent's
staged deletion.)

## Archive

Keep both kinds of plan after the work merges. They are the record of why the
architecture and the interface look the way they do. Once a plan has landed,
it moves to `docs/plans/archive/`, keeping its relative path:
`tasks/<slug>/M<n>-<name>.md` becomes `archive/tasks/<slug>/M<n>-<name>.md`,
and the project plan of a finished project, `project/<slug>.md`, becomes
`archive/project/<slug>.md`.

- **What goes there:** a task plan whose work has merged to main, with no work
  left in it (review follow-ups included); a superseded or dropped task plan
  whose replacement has landed; the project plans of a finished project, or of
  a one-off evaluation. A plan with work still to do stays where it is, even
  if part of it has landed.
- **How:** `git mv`, so history follows the file. Its Status line becomes
  `Status: done (archived).`, followed by the previous status.
- **The live project plan** keeps the archived task in its index, marked done,
  with its link pointing into `archive/`. Its decisions and open questions
  stay where they are while they are in force.
- **History only.** Nothing is planned from the archive, and it is never
  updated to follow later changes, so its text can be stale.
- **Implementers never read it.** A live task plan never points into
  `archive/`: it stays self-contained, pointing at code, at `CLAUDE.md`, or at
  a reference doc outside `docs/plans/`. The task-plan guard treats
  `archive/` like `project/`: it is outside `docs/plans/tasks/`, so the
  guard blocks Read, Edit and Write there, Grep over it, and any Glob, Grep
  or Bash call that names `plans/archive`.
