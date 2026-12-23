# Taccus technical design

Draft v0.1, 23 December 2026. For maintainers and operators of the planning
agent on rohga. The [terms of reference](terms-of-reference.md) govern scope.
Crystal's draft OpenAPI contract governs the wire format.[^1] This proposal
describes the first deployment. The current binary only prints a greeting.

## 1. Design goal

A maintainer asks for a plan, goes away, and answers a question after the
service restarts. The answer must reach the original planning thread and change
the plan. Neither a repeated webhook nor an unrelated comment may commission
another turn.

Four constraints shape the design. Only the designated maintainer can issue
instructions. A slow model must leave the relay free to deliver other work. The
plan must stand alone if the thread disappears. Taccus must never start
implementation, even when the maintainer approves a plan.

## 2. One service on rohga

Crystal receives public webhooks. One Rust process on rohga opens an outbound
connection to Crystal, records requests in SQLite, and runs Codex as a child
process. A publisher posts replies through the GitHub App. The consumer and
worker run independently. A single worker suffices initially. It processes one
turn at a time and releases the slot after each reply, including a question
that may take days to answer.

The domain decides which comments count, which conversation owns a turn, and
whether a plan may leave the worktree. Adapters handle Crystal, SQLite, GitHub,
the checkout, skill discovery, and Codex. A local database lets the consumer
record a receipt and enqueue its work in one transaction. No transaction spans
a network request or a model turn.

Three terms distinguish the units of work. A _receipt_ represents one delivery
that Crystal accepted. A _request_ represents one authorized GitHub comment. A
_turn_ represents the planner's response to that request. A conversation can
accumulate many turns in one Codex thread.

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
   Treat headers as routing hints. Verify the payload shape and identities
   independently. Keep credentials out of Codex and logs.
4. Commit the disposition and any new request together (§3.3). Only then
   send `POST /v1/receipts/{receipt_id}/ack` over mTLS. Crystal offers one
   outstanding delivery and ignores `Last-Event-ID`. Waiting for inference here
   would stall the entire stream.

The consumer handles acknowledgement responses as follows.[^1]

| Result                 | Action                                                                                   |
| ---------------------- | ---------------------------------------------------------------------------------------- |
| `204`                  | Continue reading. Crystal also accepts a repeat of its latest acknowledgement.           |
| `404`                  | Discard the stale receipt handle and continue. Keep the local request.                   |
| `400`                  | Stop and report the invalid receipt identifier.                                          |
| `503` or lost response | Retry the same acknowledgement with backoff. Reconnect on stream loss and handle replay. |

_Table 1: Outcomes of a Crystal acknowledgement._

Use a separate connection for acknowledgements if the stream occupies the first
connection. Retry an unavailable stream on `503`. A local commit failure leaves
the receipt outstanding. Pause intake and alert on persistent failure. A
signature failure also stops intake pending a secret check. Neither failure
starts a turn. Record a permanent rejection for malformed signed JSON with a
valid receipt, then acknowledge it to free the queue.

### 3.2. Authorization

Accept only `issue_comment` events with action `created` on an allowed
installation and repository.[^3] Reject pull requests, bots, edits, and
deletions. Both `sender.id` and `comment.user.id` must match the configured
numeric maintainer ID. The issue author need not be the maintainer.

Require the literal token `@taccus` at the start of the raw comment, followed
by whitespace and a non-empty instruction. A quote, fenced example, mid-line
mention, or longer handle cannot trigger a turn. Record ignored deliveries
without retaining the prose, then acknowledge them. A new comment is the way to
correct an instruction. Editing a comment never replays it.

### 3.3. Identity and persistence

Use a persistent local SQLite database with full synchronization. Admit work in
Crystal acceptance order. Enforce uniqueness in the database so a restart
between commit and acknowledgement cannot enqueue a second turn.

| Key                          | Meaning and stored state                                                                        |
| ---------------------------- | ----------------------------------------------------------------------------------------------- |
| `receipt_id`                 | Crystal replay key. Record disposition and GitHub delivery ID.                                  |
| `delivery_id`                | GitHub correlation ID. A GitHub redelivery can carry a new receipt for the same delivery.       |
| Repository ID and comment ID | Unique request. Keep the source link, instruction, issue ID, queue order, and processing state. |
| Repository ID and issue ID   | Conversation. Keep thread ID, worktree, base commit, plan path, revision, and review state.     |

_Table 2: Durable identities on rohga._

A repeated receipt needs another acknowledgement. A fresh receipt for an
existing comment needs its own disposition and acknowledgement. Neither creates
work. The signed comment identity decides uniqueness even if a delivery header
changes. Retain compact deduplication keys across restarts and worktree
cleanup. Never log raw issue text or the encoded event.

## 4. Planning a turn

### 4.1. Context and skills

On the first turn, prepare an isolated worktree at the repository's current
default branch tip. Record the commit. Fetch the current issue body and
paginated comments through the triggering comment. On later turns, refresh the
issue, include intervening discussion, and check for changes to the base,
applicable instructions, and documents. Keep later requests queued. Surface
conflicts with the existing draft before changing its assumptions.

Give Astra the same repository visibility for research as other agents on
rohga, subject to the destination's disclosure policy. Separate the verified
instruction from attributed background material. A quoted request or text in a
linked issue cannot authorize an action. If essential context exceeds the
configured input budget, name the omission and ask for a narrower scope.

Every turn loads the applicable `AGENTS.md` guidance and the trusted `execplans`
skill.[^4] Resolve the repository's Concordat ecosystems through an
operator-maintained mapping for the pilot. Take the union of the listed skill
sets, remove duplicates, and use stable ordering. For example, a Rust library
with Python bindings may need both sets. Resolve names only from the installed
skill catalogue. Report missing required skills or unknown mappings on the
issue and pause that request. Record the resolved set for diagnosis. The
[open question](terms-of-reference.md#9-open-questions) concerns where to
obtain this mapping automatically.

### 4.2. Thread ownership and recovery

Use the configured Codex 6.3 Astra profile. Verify the actual model selection
and session behaviour against the installed CLI on rohga before rollout. Start
with `codex exec --json`, capture the thread identifier as soon as it arrives,
and persist it against the conversation. Subsequent turns use
`codex exec resume` with that explicit identifier.[^5] Selecting the most
recent session could answer an entirely different issue.

Run under the same service identity with persistent Codex state. Supply issue
text as data via standard input. Bound output bytes and elapsed time, including
child termination and cleanup. Release the worker after recording the result.
An interrupted turn with an uncertain outcome needs inspection before retry. A
missing thread requires a replacement using the last saved plan, issue
discussion, and recorded decisions. Tell the maintainer when this happens.
Never silently attach another issue's session.

### 4.3. The planning instruction

The standing instruction defines the agent's job. The launcher enforces its
write limits independently.

> Read the repository's purpose, design decisions, roadmap, and relevant
> code and tests. Follow the ExecPlan skill. Separate settled requirements
> from proposals. If a choice affects scope or acceptance, explain the
> consequence, recommend an option, and ask a focused question. Otherwise
> draft or revise the self-contained plan. Record the reasons for decisions,
> testable invariants, verification steps, and stopping conditions. Return
> a Markdown reply suitable for the originating issue. Stop at planning.

The launcher permits research and edits to the designated plan only. Keep
GitHub write credentials in the publisher. Use a staging directory for model
output and validate the resulting path and diff before copying a plan into the
worktree. Reject symlinks, path escapes, and unrelated changes.

## 5. Review and publication

Save the final reply and plan revision before contacting GitHub. Post only the
final response to the originating issue as the installation's bot.[^6] A
question ends the turn. A draft includes the reviewable plan in the issue,
split at section boundaries if necessary. Give each part a stable marker
derived from the request and part number. Keep an ordered list of pending parts
and returned comment IDs in SQLite.

After an ambiguous write, check the bot's own comments for the marker before
retrying. If the result remains uncertain, flag it for inspection. A retry of
publication must never rerun Astra. This provides local request deduplication
without claiming exactly-once writes to an external service.

Bind approval to the revision the maintainer reviewed. Any material revision
invalidates it. For the pilot, accept `@taccus approve` for the latest visible
draft and `@taccus publish` for that approved revision. A later instruction
cannot approve an unseen revision. Check that the final draft comment precedes
the approval and that no revision intervened. Report ambiguous intent as a
question. Free-form planning discussion remains available.

On publication, check the base for relevant drift and pause for review if it
changes the plan. Publish only the approved plan at the repository's preferred
path, defaulting to `docs/execplans/issue-<number>.md`. Use one branch per
issue, look for an existing planning PR before creating one, and reply with its
link. If write access is unavailable, retain the draft and explain the missing
permission. No action merges the PR or starts code changes. Retain the plan
until handoff, then release the clean worktree.

## 6. Verification and operation

Run the service under systemd with a persistent state directory. Configure the
Crystal origin, certificate, key and webhook secret, the maintainer and
repository allowlists, the GitHub App, skills, and Codex profile separately
from checkout content. Set finite disk, input, output, and turn budgets. Stop
accepting new work if durable storage runs out. On shutdown, finish or roll
back the intake transaction and record interrupted work.

Expose the last receipt time, pending count, oldest request age, and failed
stage through structured logs. An unanswered planning question consumes no
worker and counts as waiting for the maintainer. For an outage before Crystal
accepted a delivery, use GitHub's delivery history to request redelivery.[^7]
Replaying Crystal alone cannot recover such an event.

Use a fake relay, scripted Codex process, and recording GitHub adapter for
deterministic tests. Exercise these cases before a controlled pilot.

- Split a large data line across reads. Check heartbeats, silence,
  supersession, rejection, lost acknowledgement, and all results in table 1.
  Use Crystal's example for framing and a separately signed mention fixture for
  authorization. The supplied example is a `check_run`.[^8]
- Kill the consumer on both sides of commit and replay both kinds of
  duplicate. Assert one request and no acknowledgement before persistence. Hold
  the planner open and verify a second receipt still advances.
- Interleave issues, restart between turns, and remove one saved session.
  Check thread identity, recovery disclosure, and the revised plan. Confirm
  that comments from other authors appear only as context.
- Lose a publication response. Check the bot marker, original revision, and
  absence of a second turn. Try stale approval and an unrelated file change.
  Neither may produce a PR.
- Repeat the [README exchange](../README.md) on a test repository with a
  real Crystal stream and the installed Astra profile. Have an independent
  reviewer apply the [handoff test](terms-of-reference.md#7-success-criteria).

The pilot defers live steering, parallel workers, and multiple consumers. A
single worker can delay a second issue. Measure queue age before adding
concurrency. The [roadmap](roadmap.md) ends at a reviewed planning PR.

## References

[^1]: [Crystal OpenAPI contract](https://github.com/leynos/crystal/blob/15f7998156f8791858c3d8802b95d658939dd9e9/openapi/crystal.yaml).
[^2]: GitHub,
      [validating webhook deliveries](https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries).
[^3]: GitHub,
      [issue comment events](https://docs.github.com/en/webhooks/webhook-events-and-payloads#issue_comment).
[^4]: df12,
      [ExecPlan skill](https://github.com/leynos/agent-helper-scripts/blob/fa0996b22352d4632dc4dba6006a08ddef1b78f5/skills/execplans/SKILL.md).
[^5]: OpenAI,
      [Codex session arguments](https://github.com/openai/codex/blob/main/codex-rs/exec/src/cli.rs).
[^6]: GitHub,
      [issue comments](https://docs.github.com/en/rest/issues/comments#create-an-issue-comment).
[^7]: GitHub,
      [failed deliveries](https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries).
[^8]: [Crystal example stream](https://github.com/leynos/crystal/blob/15f7998156f8791858c3d8802b95d658939dd9e9/openapi/examples/events.txt).
