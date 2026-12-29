# Taccus technical design

Draft v0.1, 23 December 2026. For maintainers and operators of the planning
agent on rohga. The [terms of reference](terms-of-reference.md) govern scope.
Crystal's draft OpenAPI contract governs the wire format.[^1]
[Architecture Decision Record (ADR) 0001](adrs/adr-0001-core-package-and-ports.md)
records the boundary between policy and infrastructure.
[ADR 0002](adrs/adr-0002-agent-port-and-engines.md) records how Taccus controls
its planning agent. [ADR 0003](adrs/adr-0003-flow-checks-with-paralegal.md)
records how to check where sensitive data flows.
[ADR 0004](adrs/adr-0004-single-service-with-sqlite.md) records the
single-service, SQLite-backed deployment. This proposal describes the first
deployment. The current binary only prints a greeting.

## 1. Design goal

A maintainer asks for a plan, goes away, and answers a question after the
service restarts. The answer must reach the original planning session and
change the plan. Neither a repeated webhook nor an unrelated comment may
commission another turn.

Four constraints shape the design. Only the designated maintainer can issue
instructions. A slow model must leave the relay free to deliver other work. The
plan must stand alone if the session disappears. Taccus must never start
implementation, even when the maintainer approves a plan.

## 2. One service on rohga

Crystal receives public webhooks. One Rust process on rohga opens an outbound
connection to Crystal, records requests in SQLite, and runs Codex as a child
process over the Agent Client Protocol (ACP). A publisher posts replies through
the GitHub App. The consumer and worker run independently. A single worker
suffices initially. It processes one turn at a time and releases the slot after
each reply, including a question that may take days to answer.

A local database lets the consumer record a receipt and enqueue its work in one
transaction. No transaction spans a network request or a model turn.
[ADR 0004](adrs/adr-0004-single-service-with-sqlite.md) records this deployment
shape and its alternatives.

Three terms distinguish the units of work. A _receipt_ represents one delivery
that Crystal accepted. A _request_ represents one authorized GitHub comment. A
_turn_ represents the planner's response to that request. A conversation can
accumulate many turns in one agent session.

### 2.1. The boundary

Policy lives in a core package. Everything that speaks a protocol lives outside
it and depends inwards. ADR 0001 gives the reasons and the package split.

| Layer            | Owns                                                                                                                                             | May depend on          |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------- |
| Domain           | Authorization, mention grammar, conversation and approval state, skill selection, acceptance of plan changes, and the meaning of a retry.        | Nothing outside itself |
| Application      | The use cases in table 2 and the port traits in table 3.                                                                                         | Domain                 |
| Adapters         | Crystal, SQLite, GitHub, Git, the skill catalogue, the planning agent, and the operator command. Translation, credentials, and transport timing. | Application and domain |
| Composition root | Configuration, construction, task supervision, and shutdown.                                                                                     | All of the above       |

_Table 1: Layers and the direction of dependency._

Domain and application code never see JSON, HTTP status codes, SQL, process
handles, or credentials. An adapter never calls another adapter. If two
adapters must act in sequence, a use case calls each in turn. Session
identifiers, receipt identifiers, and worktree locations cross the core as
opaque values that it stores and compares without parsing.

### 2.2. Use cases

Each inbound adapter calls one use case and translates the result.

| Use case             | Called by                       | Result                                                                                    |
| -------------------- | ------------------------------- | ----------------------------------------------------------------------------------------- |
| `AdmitDelivery`      | Crystal consumer                | `Settled` once the disposition is durable. An error means that no acknowledgement is due. |
| `ProcessNextRequest` | Worker                          | Completes, pauses, or holds one request. Approval and publication requests start no turn. |
| `DeliverReplies`     | Publisher                       | Posts pending reply parts in order and records each outcome.                              |
| `RecoverInterrupted` | Composition root, before intake | Holds each turn that a previous process left running.                                     |
| `ResolveHeldWork`    | Operator command                | Retries or abandons one held turn, reply part, or pull request. Records the decision.     |

_Table 2: Use cases that drive the core._

_Held_ work has an uncertain outcome and waits for the operator. It blocks its
own conversation only. The operator command is a subcommand of the same binary.
Without it, clearing a hold would mean editing SQLite by hand and bypassing the
transition rules.

Two steps must never run early, so the core makes each depend on a value that
only the step before it can produce.

- `Settled` names one receipt. Only `AdmitDelivery` creates it, after the
  ledger commits. The consumer cannot send an acknowledgement without it.
- `SavedSession` names one agent session. Only the core creates it, after
  `Conversations` saves the identifier. `AgentPort` cannot run a turn without
  it.

Neither has a public constructor or can be loaded from storage, so code that
skips the earlier step does not compile. The contract suite in §6 checks that
the adapter really committed before it reported success.

### 2.3. Ports

The core defines each port in its own vocabulary. An adapter implements it.

| Port                   | Promise to the core                                                                                                                                                                                                                                                                                                                                    | Adapter                 |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------- |
| `IntakeLedger`         | Record a receipt, its disposition, and any new request as one atomic operation. Report a known receipt or an existing request.                                                                                                                                                                                                                         | SQLite                  |
| `Conversations`        | Load a conversation and claim its next request. Save an agent session or approval. Commit a turn's revision, reply parts, and request state as one atomic operation. Pause, hold, or release a request.                                                                                                                                                | SQLite                  |
| `Outbox`               | Return the next pending reply part. Record it as posted or held. Release or abandon a held part.                                                                                                                                                                                                                                                       | SQLite                  |
| `IssueDiscussion`      | Return the issue body and the comments through a given comment, each with its author.                                                                                                                                                                                                                                                                  | GitHub                  |
| `ReplyChannel`         | Post one part with its marker. Find an earlier post by marker.                                                                                                                                                                                                                                                                                         | GitHub                  |
| `PlanningPullRequests` | Describe the issue's planning branch as facts: its head commit and the paths it changed since a base, or that it is absent. Write the approved plan to the issue's branch and PR with a commit and an expected-head ref update. Return the PR link or the current branch facts if the head did not match. Reconcile a repeat after an uncertain write. | GitHub                  |
| `Workspaces`           | Prepare a worktree and record its base. Describe base changes and staged output as facts. Install an accepted plan. Release the worktree.                                                                                                                                                                                                              | Git, files              |
| `SkillCatalogue`       | Return a repository's ecosystems, each ecosystem's skill set, and the installed skill names.                                                                                                                                                                                                                                                           | Skill files and mapping |
| `AgentPort`            | Open a new or existing session and return its identifier. Run one turn in a `SavedSession` within a budget and return one outcome (§4.2).                                                                                                                                                                                                              | ACP engine              |
| `Clock`                | Return the current time for stored timestamps and queue age.                                                                                                                                                                                                                                                                                           | System clock            |

_Table 3: Ports that the core requires._

One SQLite adapter implements the three storage ports. They stay separate
because the consumer, worker, and publisher need different operations. Each
atomic group is a single method, so no transaction handle appears in a
signature. Splitting storage into one repository per table would lose that
guarantee.

A port reports failure by what the caller may do next:

- `Unavailable`: nothing happened. The use case may retry with backoff.
- `Rejected`: the request can never succeed as given. Report it.
- `Uncertain`: an external effect may have happened. Reconcile it first, and
  hold the work if that fails. Reads never return this.

Adapters attach a diagnostic for logs, stripped of credentials and issue text.
They do not retry writes, because the use case decides whether a repeat is
safe. The Crystal consumer owns reconnection and repeated acknowledgement
because those belong to Crystal's protocol.

Structured logging, SSE parsing, signature checks, HTTP clients, and process
control need no port. They stay inside the adapter that uses them. Add a port
only when a use case needs a new external capability.

## 3. Receiving a request

### 3.1. Crystal consumer

The reference is Crystal pull request (PR) 7 at `15f7998`, contract version
`0.1.0`.[^1] Pin fixtures to that revision and compare the contract again
before deployment. Taccus uses only the consumer origin. Keep the client
certificate and key outside planning worktrees.

1. Open `GET /v1/events` with an allowlisted mutual Transport Layer Security
   (mTLS) certificate. Parse Server-Sent Events (SSE) across arbitrary read
   boundaries. Count idle comments as activity. Crystal sends them every 15
   seconds. Reconnect after 45 seconds without bytes or an ordinary disconnect,
   with bounded backoff. On `superseded`, stop the consumer and alert the
   operator. Suppress automatic restarts until the operator resolves the
   competing connection.
2. For `webhook`, parse the JSON data, ignore unknown fields, and check the
   event ID against `receipt_id`. A single data line can exceed 33 MiB. Start
   with a 40 MiB event limit and a 25 MiB decoded body limit. Count bytes while
   reading. An oversized or unidentifiable frame stops intake with a diagnostic
   so an operator can resolve the contract mismatch.
3. Decode standard padded `body_base64`. Verify `signature_256` over those
   exact bytes with the webhook secret before parsing the GitHub body.[^2]
   Treat headers as routing hints. Verify the payload shape independently. Keep
   credentials out of the agent and logs.
4. Translate the payload into a delivery and pass it to `AdmitDelivery`. A
   delivery holds the receipt identifier, the GitHub delivery identifier, and
   either a new comment, an unsupported event, or malformed content. The GitHub
   JSON goes no further than this adapter.
5. Send `POST /v1/receipts/{receipt_id}/ack` over mTLS only when
   `AdmitDelivery` returns `Settled`. That result follows the commit in §3.3.
   Crystal offers one outstanding delivery and ignores `Last-Event-ID`. Waiting
   for inference here would stall the entire stream.

The consumer handles acknowledgement responses as follows.[^1]

| Result                 | Action                                                                                   |
| ---------------------- | ---------------------------------------------------------------------------------------- |
| `204`                  | Continue reading. Crystal also accepts a repeat of its latest acknowledgement.           |
| `404`                  | Discard the stale receipt handle and continue. Keep the local request.                   |
| `400`                  | Stop and report the invalid receipt identifier.                                          |
| `503` or lost response | Retry the same acknowledgement with backoff. Reconnect on stream loss and handle replay. |

_Table 4: Outcomes of a Crystal acknowledgement._

Use a separate connection for acknowledgements if the stream occupies the first
connection. Retry an unavailable stream on `503`. A local commit failure leaves
the receipt outstanding. Pause intake and alert on persistent failure. A
signature failure also stops intake pending a secret check. Neither failure
starts a turn. Signed JSON that fails to parse still reaches `AdmitDelivery` as
malformed content if its receipt is valid. The use case records a permanent
rejection, and the consumer acknowledges it to free the queue.

### 3.2. Authorization

The consumer checks that a delivery is authentic. The domain decides whether
its author may commission work. The consumer maps an `issue_comment` event with
action `created` to a new comment and any other event, including an edit or
deletion, to an unsupported event.[^3] It copies the identities and the pull
request and bot flags without judging them.

Accept only a new comment on an allowed installation and repository. Reject
pull requests and bots. Both `sender.id` and `comment.user.id` must match the
configured numeric maintainer ID. The issue author need not be the maintainer.

Require the literal token `@taccus` at the start of the raw comment, followed
by whitespace and a non-empty instruction. A quote, fenced example, mid-line
mention, or longer handle cannot trigger a turn. The domain parses the
instruction once into a planning request, an approval, or a publication request
(§5). Record ignored deliveries without retaining the prose, then acknowledge
them. A new comment is the way to correct an instruction. Editing a comment
never replays it.

### 3.3. Identity and persistence

Use a persistent local SQLite database with full synchronization. Admit work in
Crystal acceptance order. Enforce uniqueness in the database so a restart
between commit and acknowledgement cannot enqueue a second turn. The adapter
reports a violated key as an existing request, and the core never sees a
constraint error.

| Key                          | Meaning and stored state                                                                            |
| ---------------------------- | --------------------------------------------------------------------------------------------------- |
| `receipt_id`                 | Crystal replay key. Record disposition and GitHub delivery ID.                                      |
| `delivery_id`                | GitHub correlation ID. A GitHub redelivery can carry a new receipt for the same delivery.           |
| Repository ID and comment ID | Unique request. Keep the source link, instruction, issue ID, queue order, and processing state.     |
| Repository ID and issue ID   | Conversation. Keep the agent session, worktree, base commit, plan path, revision, and review state. |

_Table 5: Durable identities on rohga._

A repeated receipt needs another acknowledgement. A fresh receipt for an
existing comment needs its own disposition and acknowledgement. Neither creates
work. The signed comment identity decides uniqueness even if a delivery header
changes. Retain compact deduplication keys across restarts and worktree
cleanup. Never log raw issue text or the encoded event.

## 4. Planning a turn

### 4.1. Context and skills

On the first turn, prepare an isolated worktree at the repository's current
default branch tip. Record the commit. Authenticate the clone through a
credential helper or `GIT_ASKPASS` outside the repository, so the worktree's
remote URLs and `.git/config` contain no credentials. Fetch the current issue
body and paginated comments through the triggering comment. On later turns,
refresh the issue, include intervening discussion, and check for changes to the
base, applicable instructions, and documents. Keep later requests queued.
Surface conflicts with the existing draft before changing its assumptions.

Give Astra the same repository visibility for research as other agents on
rohga, subject to the destination's disclosure policy. Separate the verified
instruction from attributed background material. Give the two distinct types,
and create an instruction only through the authorization check in §3.2. Text
from `IssueDiscussion` is always background. A quoted request or text in a
linked issue cannot authorize an action. If essential context exceeds the
configured input budget, name the omission and ask for a narrower scope.

Every turn loads the applicable `AGENTS.md` guidance and the trusted `execplans`
skill.[^4] Resolve the repository's Concordat ecosystems through an
operator-maintained mapping for the pilot. Take the union of the listed skill
sets, remove duplicates, and use stable ordering. For example, a Rust library
with Python bindings may need both sets. `SkillCatalogue` supplies the facts
and the domain performs this selection. Resolve names only from the installed
skill catalogue. Report missing required skills or unknown mappings on the
issue, through the outbox, and pause that request. Record the resolved set for
diagnosis. The [open question](terms-of-reference.md#9-open-questions) concerns
where to obtain this mapping automatically.

### 4.2. The agent port and session recovery

`AgentPort` isolates the core from the agent, its protocol, and the library
that speaks it. The first engine behind the port is `acpsdk`, which uses the
official Rust ACP SDK.[^5] A `magitek` engine follows once Magitek has a
qualified release. ADR 0002 records the choice, which follows Youxia's ACP host
port.[^6] Neither engine's types appear in the core or in stored records.

The port has two operations.

1. _Open_ a session in a given worktree, either new or continuing a stored one.
   It returns the session identifier, or reports that the stored session is
   missing. `ProcessNextRequest` saves the identifier, new or not, and obtains a
   `SavedSession`. A crash in between leaves an unused session and starts no
   turn.
2. _Run_ one turn with a `SavedSession`, a prompt, and a budget. It returns the
   final reply, or the reason that the agent stopped without one. An
   interruption after the prompt may have been sent reports `Uncertain`. A
   failure before that point reports `Unavailable` or `Rejected`.

Codex speaks ACP through the `codex-acp` agent server.[^7] The adapter runs one
server process for each turn and stops it afterwards, so nothing runs while a
question waits. Every engine follows these rules.

- **Continuation.** Use `session/resume` with the stored identifier. If the
  agent does not advertise it, use `session/load`, which replays the
  conversation as updates.[^5] Keep replayed text out of the new reply. If the
  agent advertises neither, return `Rejected` before the first turn, because
  Taccus cannot keep a conversation with it. Never select the most recent
  session, because it could answer a different issue.
- **Missing sessions.** Report one only when the agent says that the session
  does not exist. Any other failure keeps its own class, so a transient fault
  cannot discard a conversation.
- **Agent profile.** Select the configured Codex 6.3 Astra model and permission
  profile through session options. Confirm the values that the agent reports
  before prompting and return `Rejected` if they differ.
- **Permissions.** Decline every permission request. Do not advertise file or
  terminal services to the agent. It works through its own tools within its
  sandbox.
- **Limits.** Count output bytes and elapsed time. When either budget runs out,
  cancel the turn, allow a short grace period, and then end the process and its
  children. A confirmed cancellation is a stop. Anything less is `Uncertain`.
- **Completion.** Only a normal end of turn yields a reply. A refusal or an
  exhausted token limit is a stop, and its staged output is discarded.

A process module inside the agent adapter owns the child and gives the engine
its byte streams. Both engines share it, and neither starts a process itself.
Run the child in a read-restricted sandbox. Start it in a new mount and user
namespace. Its filesystem view contains the worktree, the staging directory,
the installed skills, the permitted research checkouts from §4.1, the
worktree's Git data, Codex state, and the runtime it needs. Mount the research
checkouts and the worktree's Git data read-only, so the agent can inspect them
and run Git commands in a linked worktree. Do not mount the service's state
directory, configuration, Crystal certificate and key, webhook secret, or
GitHub App key, so the child cannot read them. Before mounting the worktree's
Git data, confirm that its remote URLs and `.git/config` contain no
credentials, and fail closed if they do. The planning clone authenticates
through the external helper described in §4.1, using a short-lived installation
token that the Git adapter holds outside the worktree and never provides to the
child. Before adding a research checkout, confirm that its Git remote URLs and
`.git/config` contain no credentials. Give the child a scrubbed environment
built from an explicit allowlist. It excludes those credentials, the SQLite
path, and the service's systemd credentials, and sets only the values Codex
needs, including its own short-lived model credential. Give the child a network
namespace whose only reachable destination is the configured model endpoint;
GitHub, the Crystal origin, the local network, and other hosts are unreachable.
The Codex permission profile enforces the child's read and write limits
independently. Test the denial from inside a turn by attempting to read each
service credential path and environment variable, and by attempting to reach
GitHub and the Crystal origin.

The composition root selects the engine from configuration. A change takes
effect at the next turn and never during a running or held one. Record the
agent, engine, and versions with each turn. A session belongs to the agent that
issued it, so a different engine may continue it. After a change of agent,
treat the stored session as missing.

Keep Codex state on persistent storage. Release the worker after recording the
result. Hold an interrupted turn until the operator resolves it (§2.2). A
missing session requires a replacement using the last saved plan, issue
discussion, and recorded decisions. Tell the maintainer when this happens.
Verify the model selection and session behaviour against the installed
`codex-acp` on rohga before rollout.

### 4.3. The planning instruction

The standing instruction defines the agent's job. The permission profile
enforces its write limits independently.

> Read the repository's purpose, design decisions, roadmap, and relevant
> code and tests. Follow the ExecPlan skill. Separate settled requirements
> from proposals. If a choice affects scope or acceptance, explain the
> consequence, recommend an option, and ask a focused question. Otherwise
> draft or revise the self-contained plan. Record the reasons for decisions,
> testable invariants, verification steps, and stopping conditions. Return
> a Markdown reply suitable for the originating issue. Stop at planning.

The profile permits reading for research and writing to a staging directory
only. Keep GitHub write credentials in the GitHub adapter. `Workspaces` lists
every staged change with its repository path and file kind, and never follows a
symlink. The domain accepts the change only if it is one regular file at the
designated plan path. Any symlink, path escape, or unrelated change rejects the
whole output. Store the accepted revision, then copy it into the worktree. The
stored text is authoritative, so the next turn restores the copy if a crash
separates the two.

## 5. Review and publication

Save the final reply and plan revision before contacting GitHub. The worker
writes them through `Conversations`. The publisher reads them later through
`Outbox`, so the two share stored state and never call each other. Post only
the final response to the originating issue as the installation's bot.[^8] A
question ends the turn. A draft includes the reviewable plan in the issue,
split at section boundaries if necessary. The domain splits the reply and gives
each part a stable marker derived from the request and part number. Keep an
ordered list of pending parts and returned comment IDs in SQLite.

After an ambiguous write, check the bot's own comments for the marker before
retrying. If the result remains uncertain, hold the part for the operator. A
retry of publication must never rerun Astra. This provides local request
deduplication without claiming exactly-once writes to an external service.

Bind approval to the revision the maintainer reviewed. Any material revision
invalidates it. For the pilot, accept `@taccus approve` for the latest visible
draft and `@taccus publish` for that approved revision. A later instruction
cannot approve an unseen revision. Check that the final draft comment precedes
the approval and that no revision intervened. Report ambiguous intent as a
question. Free-form planning discussion remains available.

The check is a domain function over the stored revision, the posted comments,
and the approval. It alone can produce an `ApprovedPlan`, which holds the
repository ID, issue ID, plan text, revision, path, and base commit. Run the
check again at publication and never load an `ApprovedPlan` from storage. No
caller can then hand the port a stale or unapproved draft.

On publication, ask `Workspaces` what changed in the worktree since the base,
and ask `PlanningPullRequests` to describe the issue's planning branch: its
head commit and the paths it changed since the base, or that it is absent. The
domain alone decides what blocks publication. If local drift changes the plan,
pause for review. If the worktree has an unrelated change outside the plan
path, hold the publication for the operator. If the branch exists and any path
other than the approved plan path changed, hold the publication for the
operator. Otherwise, the domain keeps the branch head it checked, or none for a
new branch, and calls `PlanningPullRequests` with the `ApprovedPlan` and that
expected head.

`PlanningPullRequests` selects the branch from the repository ID and issue ID
in the plan and writes only the approved plan at the repository's preferred
path, defaulting to `docs/execplans/issue-<number>.md`, on one branch per
issue. It writes the commit first, then moves the branch with GitHub's GraphQL
`updateRefs` mutation and its `beforeOid` field, which GitHub applies only
while the ref still points to the expected object ID.[^9] When the expected
head is absent, `beforeOid` is the all-zero object ID, so the update succeeds
only while the branch is still absent; otherwise `beforeOid` is the expected
head. `force` is false, so a rewind to an ancestor also fails the check. If
GitHub rejects the update because the branch appeared, advanced, or was
rewound, the adapter writes nothing further to the branch or PR and returns the
current branch facts. The domain repeats the path check against those facts and
holds if any other path changed or the head keeps moving. The port returns the
PR's link, and the core replies with it. The GitHub adapter works from the
`ApprovedPlan`, the expected head, and the branch facts alone and needs no
access to the worktree. A repeat after an `Uncertain` write reconciles the
branch and PR before reporting success; if the outcome remains uncertain, hold
the publication for the operator. If write access is unavailable, retain the
draft and explain the missing permission. No action merges the PR or starts
code changes. Retain the plan until handoff, then release the clean worktree.

## 6. Verification and operation

Run the service under systemd with a persistent state directory. Configure the
Crystal origin, certificate, key and webhook secret, the maintainer and
repository allowlists, the GitHub App, skills, and the agent engine and profile
separately from checkout content. Only the composition root reads this
configuration. It validates every value before intake starts and gives each
adapter its own credentials and no others. Set finite disk, input, output, and
turn budgets. Set a systemd memory limit as well, because Taccus cannot measure
what the ACP SDK queues internally. Stop accepting new work if durable storage
runs out. On shutdown, finish or roll back the intake transaction and record
interrupted work.

Expose the last receipt time, pending count, oldest request age, and failed
stage through structured logs. An unanswered planning question consumes no
worker and counts as waiting for the maintainer. For an outage before Crystal
accepted a delivery, use GitHub's delivery history to request redelivery.[^10]
Replaying Crystal alone cannot recover such an event.

Test each layer at its own boundary.

| Layer       | Test with                                                                     | Establishes                                                              |
| ----------- | ----------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| Domain      | Values only, with no fakes.                                                   | Authorization, grammar, approval, plan acceptance, and skill selection.  |
| Application | In-memory ports that can fail at each call.                                   | Ordering, retry, holds, and what remains stored after a partial failure. |
| Adapters    | A temporary SQLite file or repository, a fake relay, or a scripted ACP agent. | Translation, limits, atomicity, and the three failure classes.           |
| Service     | The binary with a fake relay, a scripted ACP agent, and a recording GitHub.   | Wiring, restart, and shutdown.                                           |

_Table 6: Tests at each layer._

Run one shared contract suite against both the in-memory storage ports and the
SQLite adapter. Do the same for the agent port, with an in-memory agent and
each engine. Otherwise the application tests could rely on behaviour that a
real adapter lacks. Check data flow with Paralegal as well. Its policies forbid
credentials and issue text from reaching a log, credentials from reaching the
agent, and background text from becoming an instruction. ADR 0003 sets the
conditions for making the check required. It supports these tests and does not
replace them.

Use property-based tests for the rules that constrain sequences of events.
Generate sequences of draft, revision, approval, and publication events, and
assert that approval applies only to the latest reviewed revision and that any
material revision invalidates it. Generate duplicate and reordered deliveries,
and assert that each receipt and comment identity yields one request and the
required acknowledgements. These tests cover the approval rules in §5 and the
replay rules in §3. A bounded model checker such as `kani` or a proof such as
`verus` is required only if one of these rules becomes a formal lemma;
otherwise the property-based tests suffice for the pilot. The scripted cases
below complement them and do not replace them.

Exercise these cases before a controlled pilot.

- Split a large data line across reads. Check heartbeats, silence,
  supersession, rejection, lost acknowledgement, and all results in table 4.
  Use Crystal's example for framing and a separately signed mention fixture for
  authorization. The supplied example is a `check_run`.[^11]
- Kill the consumer on both sides of commit and replay both kinds of
  duplicate. Assert one request and no acknowledgement before persistence. Hold
  the planner open and verify a second receipt still advances.
- Interleave issues, restart between turns, and remove one saved session.
  Check session identity, recovery disclosure, and the revised plan. Confirm
  that comments from other authors appear only as context.
- Script an agent that replays history, omits a capability, reports the wrong
  model, asks for permission, ignores cancellation, and exits after accepting a
  prompt. Check the outcome and what remains stored in each case.
- Lose a comment publication response. Check the bot marker, original revision,
  and absence of a second turn. Leave the outcome uncertain and check that only
  the operator command clears the hold. Lose a planning pull request response,
  repeat the publication, and check that the branch and PR reconcile to the
  approved revision without a second turn. Publish a revised approval and check
  that the existing branch and PR receive it. Put an unrelated commit on the
  planning branch before a second publication and check that the domain holds
  publication and the PR is not updated. Move the planning branch head between
  the branch check and the ref update, both by a concurrent advance and by a
  rewind to an ancestor. Record the head after the competing move and check
  that the rejected publication attempt leaves that head and the PR unchanged
  before the domain repeats the check, and that the publication is held when
  another path changed. Publish from two issues with the same plan path and
  check that each targets its own issue's branch. Try stale approval and an
  unrelated file change. Neither may produce a PR.
- Repeat the [README exchange](../README.md) on a test repository with a
  real Crystal stream and the installed Astra profile. Have an independent
  reviewer apply the [handoff test](terms-of-reference.md#7-success-criteria).

The pilot defers live steering, parallel workers, and multiple consumers. A
single worker can delay a second issue. Measure queue age before adding
concurrency. The pilot ends at a reviewed planning PR. The
[roadmap](roadmap.md) then replaces the provisional agent engine.

## References

[^1]: [Crystal OpenAPI contract](https://github.com/leynos/crystal/blob/15f7998156f8791858c3d8802b95d658939dd9e9/openapi/crystal.yaml).
[^2]: GitHub,
      [validating webhook deliveries](https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries).
[^3]: GitHub,
      [issue comment events](https://docs.github.com/en/webhooks/webhook-events-and-payloads#issue_comment).
[^4]: df12,
      [ExecPlan skill](https://github.com/leynos/agent-helper-scripts/blob/fa0996b22352d4632dc4dba6006a08ddef1b78f5/skills/execplans/SKILL.md).
[^5]: Agent Client Protocol,
      [session setup](https://agentclientprotocol.com/protocol/v1/session-setup)
      and [Rust SDK](https://github.com/agentclientprotocol/rust-sdk).
[^6]: Youxia,
      [proposed ACP host port contract](https://github.com/leynos/youxia/blob/284127edaf6b78e9db7a504dc4215c7ac5ef016f/docs/contracts/acp-host-port.md).
[^7]: [`codex-acp` at the reviewed revision](https://github.com/agentclientprotocol/codex-acp/tree/75dccc14b476b955c768450f7e635619d5131bae).
[^8]: GitHub,
      [issue comments](https://docs.github.com/en/rest/issues/comments#create-an-issue-comment).
[^9]: GitHub,
      [`updateRefs` mutation](https://docs.github.com/en/graphql/reference/git#mutation-updaterefs).
[^10]: GitHub,
      [failed deliveries](https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries).
[^11]: [Crystal example stream](https://github.com/leynos/crystal/blob/15f7998156f8791858c3d8802b95d658939dd9e9/openapi/examples/events.txt).
