# Status

Every item has one of these statuses. Only the owner sets **Decided**.

| Status | Meaning |
| --- | --- |
| Decided | The specification. Code that differs is wrong. |
| Open | Not decided. The document describes the code or an idea, and is not a specification. |
| Planned | Decided, but not implemented yet. |

This is a draft: every item is Open, and the terms in chapter 1 were derived from the design documents.

# 1. Terms

| Term | Meaning |
| --- | --- |
| Agent | A session of an AI application: Claude, Codex or Antigravity. |
| Goen | The resident program that sends a Notify to agents. |
| Goen-wait | The single-use program that waits for one Notify and reports it to the agent as an exit code. |
| Notify | A signal without content, sent to one id. Signals that are not received yet are merged into one. |
| Id | The name of an agent: lowercase letters, digits and `-`. It belongs to one session, and a session has one id. |
| Registration | The file `agents/<id>.txt` that connects an id to a session. |

# 2. Components

The design document specifies the component. Do not repeat its content here.

| ID | Component | Status | Design document |
| --- | --- | --- | --- |
| 2.1 | Goen | Open | [Goen.md](Goen.md) (not implemented) |
| 2.2 | Goen-wait, and the events and exit codes it shares with other programs | Open | [Goen-wait.md](Goen-wait.md) |
| 2.3 | Registration, hooks and sidecar | Open | [Goen-wait-hooks.md](Goen-wait-hooks.md) |

# 3. Shared specifications

Only items that concern several components and have no design document of their own.

| ID | Item | Status | Current behavior | To decide |
| --- | --- | --- | --- | --- |
