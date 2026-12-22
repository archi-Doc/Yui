# Language

- Write code comments in English.
- Design documents may be written in any language.

# Implementation Design

Write code that is **consistent, short and fast**, in that order:

- **Consistent:** each concept has one owning component, one representation, one canonical path and one name.
- **Short:** the least code that does the job coherently, counting deletions; no speculative mechanisms, wrappers without semantics, single-implementation interfaces or utility bags.
- **Fast:** shown by measurement.

- **Fix causes in shared structure,** not symptoms. Each decision is made once, by its owning component; a consumer lacking a fact has the owning component publish it.
- **Share by meaning.** Decisions with the same meaning and contract share one owning component; a similar shape under another contract stays separate. A new concept answers a recurring decision or an unowned responsibility, states what it removes and replaces every existing use in the same change.
- **Symptom fixes** (stop and redo the analysis): a clause or switch arm for one form; a bool, mode or optional parameter steering a function; a side table for one feature; suppressing duplicate reports afterwards; a second copy of a rule; a try-then-fallback chain; a catch-all, silent default or fallback that hides a failure; a temporary structure without a removal condition.
- Before the first fix of a defect, sweep its family: every path and form into the same decision, fixed together by one rule in the component that owns it. A second fix for a related symptom means the cause was missed: analyze one level higher and replace both. A local patch is allowed only for wrong code that cannot wait, with its removal condition.
- **Structure.** A responsibility's code lives in its owning component's files. Split a member by responsibility before it grows too large.
- **Separate commits.** When a change does not fit the current structure as one row or function, first commit the restructuring with behavior unchanged, then the behavior change. Remove what the change makes redundant in the same change.
