# Language

- Write documentation, code, comments and commit messages in concise, clear English.
- Design documents may be written in any language.

# Coding Rules

Write code that is **consistent, short and fast**, in that order:

- **Consistent:** each concept has one owning component, one representation, one canonical path and one name.
- **Short:** the least code that does the job coherently, counting deletions; no speculative mechanisms, wrappers without semantics, single-implementation interfaces or utility bags.
- **Fast:** shown by measurement.

To keep it that way:

- **Fix causes, not symptoms.** Each decision is made once, by its owning component; a consumer lacking a fact has the owning component publish it. Before fixing a defect, look for every path and form that shares the same decision, and fix them together in the component that owns it. A second fix for a related symptom means the cause was missed: analyze one level higher and replace both. A local patch is allowed only for wrong code that cannot wait, with its removal condition.
- **Signs of a symptom fix** (stop and analyze again): a special case for one form; a `bool`, mode or optional parameter that steers a function; a side table for one feature; suppressing duplicate reports afterwards; a second copy of a rule; a chain of fallbacks; a catch-all or silent default that hides a failure; a temporary structure without a removal condition.
- **Share by meaning.** Share code when the meaning and the contract are the same. Code that only looks similar stays separate. A new concept answers a recurring decision or an unowned responsibility, states what it removes and replaces every existing use in the same change.
- **Structure.** A responsibility's code lives in its owning component's files. Split a member by responsibility before it grows too large.
- **Separate commits.** When a change does not fit the current structure as one row or function, commit a restructuring that keeps behavior first, then the behavior change. Remove what a change makes redundant in the same unit of work.
- **Keep commented-out code** unless its removal is requested. It records designs in progress.
- **Follow the existing style.** Builds and lints should have no warnings. Rust follows `cargo fmt` and Clippy. C# follows `.editorconfig` and StyleCop: use `this.`, file-scoped namespaces, `#region FieldAndProperty`, and a short comment after an opening brace where it explains the branch (`{// Canceled`).

# Verification

- Run the related tests while working, and all tests before finishing. Documentation changes need no build.
- A defect fix adds a regression test that fails before the fix and passes after it. If a test is not possible, say so and describe how the fix was checked.
- Never weaken a test to make it pass.
- Report what was verified and what was not.
- **Before landing on `main`**, combine the finished units, commit them, and run `./scripts/test-landing.ps1` on that commit. Land only if its exit code is 0. Run it again after any later change except documentation, including a merge. Checking each worktree on its own does not replace it.

# Backlog

[docs/BACKLOG.md](docs/BACKLOG.md) lists the known issues that are not fixed. Keep it short.

- Read it before you look for, report or fix defects. Do not report an issue that is already listed.
- **Ready**: the correct behavior is clear. You can start without asking.
- **Needs decision**: the fix would define a specification, or change a contract between programs or a stored file format. Do not fix it before the owner decides. Then fix it, or move it to Ready.
- Fix what you find in the unit you are working on. Add only issues that remain, in one row each, with the next number that is not used in either file. If two worktrees used the same number, renumber one when you combine them.
- When an item is resolved, move it to [docs/BACKLOG-DONE.md](docs/BACKLOG-DONE.md) in the same unit of work, with the result in one row. If a part remains, add that part as a new item.

# Agents

- Assign each unit's first review to a new agent who took no part in its design or implementation. Where possible, return fixes and re-reviews to the original implementers and reviewers.
- After the first round, work only on the difference. Never start over or repeat a check on unchanged inputs. Check the whole unit once, before landing.
- After a second rejection, stop patching the symptom and look for the cause one level up. After a third rejection, put the unit on hold, ask the owner for a decision and continue with other work.
- Present one proposal to the owner. Choose the best approach, show what changes with a short example, explain the cost and ask whether you may proceed. Do not offer a list of options.
- You may change SPEC and the design documents without prior approval to resolve an ambiguity or implement an approved feature. Always ask first if the change would break a use that works today, such as an argument, an exit code, an event name or a registration file. Independent review remains mandatory.

# Documents

| Document | Question it answers | Decided by | Updated when |
| --- | --- | --- | --- |
| `AGENTS.md` | How to work | Owner | The policy changes |
| [docs/GUIDE.md](docs/GUIDE.md) | Where things are, and how to build, test and run | AI may update it | The structure or a command changes |
| [docs/SPEC.md](docs/SPEC.md) | What is correct across components, and which design document specifies each component | Owner | A specification is decided |
| Design documents, listed in [SPEC](docs/SPEC.md#2-components) | What is correct inside one component, and why | Owner | The design of the component changes |
| [docs/BACKLOG.md](docs/BACKLOG.md) | What is known, but not fixed | AI may update it; the owner decides the items under Needs decision | An issue is found, decided or resolved |
| [docs/BACKLOG-DONE.md](docs/BACKLOG-DONE.md) | What was resolved, and how | AI may update it | An item is resolved |

Read GUIDE before building, testing or running a program. Read SPEC and the design document of a component before changing its behavior.
