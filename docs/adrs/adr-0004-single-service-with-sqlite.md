# Architectural decision record (ADR) 0004: Single service with SQLite

## Status

Accepted on 2026-12-24. One Rust service on rohga runs the Crystal consumer,
worker, and publisher as independent tasks over a local SQLite database. The
queue is an implementation detail of the SQLite adapter.

## Date

2026-12-24.

## Context and problem statement

Taccus must receive GitHub events from Crystal, record them durably, run Codex
planning turns, and post replies. Crystal keeps one delivery outstanding on the
stream, so a slow planning turn must not hold up intake. A crash between
recording a delivery and acknowledging it must not create a second planning
request. Where should the consumer, worker, and publisher run, and what should
hold their shared state?

[ADR 0001](adr-0001-core-package-and-ports.md) separates policy from
infrastructure. The [technical design](../taccus-design.md) §2 proposes the
deployment described here.

## Decision drivers

- Intake must keep advancing while a planning turn waits for the model or the
  maintainer.
- A receipt and its request must commit together, as must a turn's revision
  and its reply parts.
- One operator deploys, observes, and backs up the service on rohga.
- The pilot has one repository and one worker, so a broker or several
  deployments would add cost without evidence that it is needed.
- Storage and protocol details stay behind ports so the core remains testable
  without infrastructure.

## Options considered

### Option A: Separate services with a message broker

Run the consumer, worker, and publisher as separate services over a broker.
Each can scale independently, but the pilot gains a broker to deploy and
operate, and still needs durable request records and an outbox to avoid
duplicate work.

### Option B: One service with SQLite as the queue

Run one Rust process with three independent tasks and a local SQLite database.
The database holds receipts, requests, conversations, and the reply outbox.
Each atomic group is one transaction, and tasks hand work to each other through
stored state.

### Option C: One service with a Redis queue

Run one Rust process with a local SQLite database and a Redis queue. This
rejects the option. With Redis beside SQLite, a receipt and its request can no
longer commit together, nor can a turn's revision, reply parts, and request
state. An outbox in SQLite would be needed to feed the queue.

Redis as the only store could commit atomically on one instance with
`MULTI`/`EXEC` or a Lua script. Durability before acknowledging Crystal would
require the append-only file with `appendfsync always`; `everysec` can lose
about a second of writes, including acknowledged receipts. Unique keys and
conversation queries would have to be built by hand. Either form adds a second
service to run, secure, and monitor.

Redis's strengths, such as fast blocking hand-off, consumer groups, and sharing
work between hosts, do not help one worker whose turns are dominated by the
model. Redelivery of unacknowledged jobs does not suit Taccus, because an
interrupted turn must be held for the operator. Reconsider Redis if workers are
needed on several hosts, and compare PostgreSQL first, because it keeps the
queue and the records in one transaction.

### Option D: One service with an in-memory queue

Keep admitted work in memory until a task takes it. This is the smallest
deployment, but a restart loses admitted requests and cannot preserve the order
between persistence and acknowledgement.

| Topic                            | Option A           | Option B        | Option C                       | Option D  |
| -------------------------------- | ------------------ | --------------- | ------------------------------ | --------- |
| Durable across a restart         | Broker             | SQLite          | Redis append-only file         | No        |
| Receipt and request commit once  | Broker plus outbox | One transaction | No, or one store with a script | No        |
| Components to deploy and operate | Three plus broker  | One             | One plus Redis                 | One       |
| Test without infrastructure      | Broker stub        | Storage double  | Redis instance                 | In-memory |

_Table 1: Comparison of deployment shapes._

## Decision outcome

Adopt option B. The queue is an implementation detail of the SQLite adapter.
The core sees only the three storage ports in ADR 0001, and there is no general
queue port. One Rust service on rohga runs three independent tasks:

- **Crystal consumer.** Opens the outbound mutual Transport Layer Security
  (mTLS) stream, verifies and translates deliveries, admits them through
  `AdmitDelivery`, and acknowledges only after a `Settled` result (§3.1).
- **Worker.** Claims one authorized request at a time, runs the agent through
  `AgentPort`, and commits the reply and plan revision. It releases its slot
  after each reply, including a question that waits days for an answer.
- **Publisher.** Reads pending reply parts from the outbox and posts them
  through the GitHub App, recording each outcome (§5).

The service makes no inbound network connection. Crystal delivers events on the
outbound stream, and GitHub replies use outbound HTTPS.

SQLite is the only durable store. The consumer records a receipt, its
disposition, and any new request in one transaction. The worker commits a
turn's revision, reply parts, and request state in one transaction. No
transaction spans a network request or a model turn. Tasks exchange work
through stored state; wake-up signals are hints, and losing one delays work
without dropping it.

Codex runs as a child process of the agent adapter, not as a separate service.
The adapter starts one `codex-acp` process per turn and stops it afterwards, so
nothing runs while a question waits.
[ADR 0002](adr-0002-agent-port-and-engines.md) defines the port and the engine
contract. The operator command is a subcommand of the same binary and resolves
held work (§2.2).

## Goals and non-goals

- Goals:
  - Keep intake responsive during long planning turns.
  - Recover admitted work after a restart without creating duplicate requests.
  - Keep one deployable unit and one database for the pilot.
- Non-goals:
  - Support several hosts, workers, or consumers.
  - Replace SQLite with a server database or message broker.
  - Define a general queue port.
  - Run Codex as a separately managed service.

## Migration plan

1. Roadmap task 1.1.1 creates the `taccus` service and the SQLite adapter for
   intake, and runs the consumer against a fake relay.
2. Tasks 1.1.2–1.1.3 add the worker and publisher and complete one turn end to
   end.
3. Tasks 2.1.1–2.1.2 add session resume, the operator command, and the
   planning pull request.

The [roadmap](../roadmap.md) sequences these tasks.

## Known risks and limitations

- SQLite allows one writer at a time. One worker and one repository keep
  contention low; revisit before adding workers.
- One service is one failure domain. The systemd unit restarts it, and
  `RecoverInterrupted` holds turns that a previous process left running.
- The state directory holds conversations and the outbox. Back it up and keep
  it separate from planning worktrees and credentials.
- One worker can delay a second issue. Measure queue age before adding
  concurrency.
