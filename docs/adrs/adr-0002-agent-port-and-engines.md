# Architectural decision record (ADR) 0002: Agent port and engines

## Status

Accepted on 2026-12-23. The core owns a turn-level `AgentPort`. The `acpsdk`
engine implements it first and `magitek` follows.

## Date

2026-12-23.

## Context and problem statement

Taccus needs an agent that can hold a session, answer a prompt, and pick up the
same session days later. The first draft drove `codex exec` directly and read
its event stream. That tied session recovery, cancellation, and the final reply
to one command line.

The Agent Client Protocol (ACP) offers a common interface to coding agents.
Youxia already proposes an application-owned ACP port with an `acpsdk` adapter
first and a `magitek` adapter later.[^1] Magitek is a bounded ACP host that has
yet to ship a qualified runtime, and its own design expects the application to
own the port.[^2] How should Taccus control its agent now without having to
rework its planning rules when Magitek arrives?

## Decision drivers

- Resuming a named session after a restart is essential to Taccus.
- The pilot should not wait for Magitek.
- An uncertain turn must never be repeated without an operator's decision.
- Taccus and Youxia should mean the same thing by the same evidence.

## Options considered

### Option A: Keep driving `codex exec`

This needs the fewest parts. Moving to ACP later would replace the adapter and
its tests, and would share nothing with Youxia.

### Option B: Adopt Youxia's port unchanged

Youxia hosts live, interactive sessions. Its port covers streamed updates,
permission exchanges, host services, and generation fencing. Taccus runs one
unattended turn at a time and would leave most of that unused in its core.

### Option C: Own a turn-level port with ACP engines behind it

Taccus defines only the operations that it uses and keeps ACP inside the
adapter. Failure classes keep the meaning that Youxia and Magitek give them.

| Topic                   | Option A | Option B | Option C        |
| ----------------------- | -------- | -------- | --------------- |
| Protocol terms in core  | None     | Many     | None            |
| Can adopt Magitek       | Rewrite  | Yes      | Yes             |
| Evidence matches Youxia | No       | Yes      | Yes, by table 2 |
| Operations to implement | Two      | Many     | Two             |

_Table 1: Comparison of ways to control the agent._

## Decision outcome

Adopt option C. The core owns `AgentPort`, with one operation to open a session
and one to run a turn. The [technical design][design] §4.2 states its contract.

Two engines implement it, both as modules of the `taccus` package:

- `acpsdk` comes first and uses the official Rust crate,
  `agent-client-protocol`. Pin the crate and the `codex-acp` agent server.
- `magitek` comes later and uses Magitek's public interface.

ACP suits this order of events. The agent returns a session identifier before
it receives a prompt, so Taccus can store the identifier before any turn
starts.[^3]

| Taccus                      | Youxia and Magitek | Meaning                                        |
| --------------------------- | ------------------ | ---------------------------------------------- |
| `Unavailable` or `Rejected` | `NotSubmitted`     | The prompt definitely did not reach the agent. |
| `Uncertain`                 | `OutcomeUnknown`   | The prompt may have reached the agent.         |
| A reply or a stop reason    | `PeerResult`       | The agent answered this prompt.                |

_Table 2: How Taccus failure classes correspond to Youxia's evidence._

The engine never retries a prompt. Taccus owns the agent process and supplies
byte streams to either engine, as Youxia does through `arun`. Taccus does not
need `arun` itself, because it holds an interrupted turn and does not try to
reattach to it.

## Goals and non-goals

- Goals:
  - Change engines without changing the core or stored conversations.
  - Learn from a real pilot before Magitek is ready.
- Non-goals:
  - Share a port crate with Youxia. Revisit this if the two ports converge.
  - Stream progress to the issue, or steer a running turn.
  - Support several agents at once.

## Migration plan

1. Define the port, an in-memory agent, and the contract suite. Add the
   `acpsdk` engine and test it against a scripted ACP agent.
2. Connect the engine to `codex-acp` and verify session recovery on rohga.
3. Add the `magitek` engine once Magitek completes its host-capability and
   lifecycle qualification. Run the same suite, continue a session that
   `acpsdk` opened, and then change the default. Remove `acpsdk` when nothing
   depends on it.

The [roadmap](../roadmap.md) assigns these to tasks 1.1.2, 1.1.3, and 3.1.1.

## Known risks and limitations

- `codex-acp` adds a Node.js process and another version to pin between Taccus
  and Codex.
- The SDK may queue updates without a limit that Taccus can see. A memory limit
  on the service contains the failure but does not prevent it.
- ACP asks agents to report an unknown session with a specific error but does
  not require it. An agent that reports something else causes a held or failed
  request, never a silent replacement.
- ACP streams an agent's messages without marking one as final. The engine must
  separate the closing reply from earlier commentary.

## Outstanding decisions

Roadmap task 1.1.3 settles both of these on rohga.

- Confirm with the installed `codex-acp` how to identify the closing reply. If
  the stream does not settle it, have the agent write its reply to the staging
  directory.
- Confirm that a Codex permission profile can allow reads of the worktree,
  allow writes to staging only, and deny the service's credentials.

[^1]: Youxia,
      [proposed ACP host port contract](https://github.com/leynos/youxia/blob/284127edaf6b78e9db7a504dc4215c7ac5ef016f/docs/contracts/acp-host-port.md).
[^2]: Magitek,
      [ADR 0002](https://github.com/leynos/magitek/blob/16010957cf18f3f07e55e887341a5be08fa41d7c/docs/adrs/adr-0002-support-application-owned-acp-host-ports.md).
[^3]: Agent Client Protocol,
      [session setup](https://agentclientprotocol.com/protocol/v1/session-setup).

[design]: ../taccus-design.md
