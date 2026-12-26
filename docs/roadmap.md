# Taccus roadmap

The [terms of reference](terms-of-reference.md) set three goals. This roadmap
follows Goals, Ideas, Steps, and Tasks (GIST). Each phase tests one idea, each
step answers a question, and each task has an observable result. The
[technical design](taccus-design.md) defines the proposed behaviour. The
sequence makes no date commitments.

## 1. Answer a planning request (G1)

Idea: a maintainer can resolve a real ambiguity without leaving the issue.

Start with one repository and one worker. The first reply exercises the whole
route from [Crystal](https://github.com/leynos/crystal/pull/7) to the
maintainer.

### 1.1. Get a useful answer on the original issue

Can a verified mention produce a specific question while other deliveries keep
moving? This establishes the request boundary for follow-ups.

- [ ] 1.1.1. Accept a signed mention into the local inbox.
  - See [technical design](taccus-design.md) §§2–3 and §6, and
    [ADR 0001](adrs/adr-0001-core-package-and-ports.md).
  - Success: replay across a restart leaves one request. Ignored comments
    advance the stream. A failed commit sends no acknowledgement. Code
    that acknowledges without a `Settled` value does not compile. The core
    package passes its admission tests without SQLite or a relay, and the
    gates reject a direct filesystem, network, process, or environment call
    added to it.
- [ ] 1.1.2. Run a scripted agent through the agent port.
  - Requires 1.1.1. See [technical design](taccus-design.md) §2.3 and §4.2, and
    [ADR 0002](adrs/adr-0002-agent-port-and-engines.md).
  - Success: the in-memory agent and the `acpsdk` engine pass the same contract
    suite. It covers a resumed session, a missing session, a cancelled turn,
    and an uncertain one. No ACP or SDK type appears in the core package.
- [ ] 1.1.3. Run Astra with the issue, checkout, and applicable skills.
  - Requires 1.1.2. See [technical design](taccus-design.md) §2 and §§4–6, and
    [ADR 0004](adrs/adr-0004-single-service-with-sqlite.md).
  - Success: the bot posts a repository-specific question and recommendation.
    A second delivery clears Crystal while the first turn runs. Codex's own
    sandbox works inside Taccus's outer mount and user namespace on rohga. One
    worker meets the pilot's queue-age expectation, and the SQLite state
    directory fits the operator's backup policy. The two checks left open in
    [ADR 0002](adrs/adr-0002-agent-port-and-engines.md) are settled.

### 1.2. Check where sensitive data flows

Can Paralegal analyse Taccus with the compiler that Taccus needs, and catch a
leak that the tests miss? The answer decides whether the check becomes
required. See [ADR 0003](adrs/adr-0003-flow-checks-with-paralegal.md). The rest
of the pilot does not wait for this step.

- [ ] 1.2.1. Try Paralegal on the admission path.
  - Requires 1.1.1.
  - Success: the trial records whether Paralegal analyses the production build
    with the pinned compiler. If it does, a deliberate leak of the webhook
    secret or a comment into a log fails the check and the correct code passes.
    If it does not, the ADR records the cause and the check stays off.
- [ ] 1.2.2. Extend the policies to the agent and decide on the gate.
  - Requires 1.1.3 and a compatible result from 1.2.1.
  - Success: the check rejects a credential in the agent's environment and
    another commenter's text used as an instruction. It fails when a marker is
    missing. The ADR records whether the check is now required.

## 2. Revise and hand off the plan (G2, G3)

Idea: an answer after a restart can change the plan without the maintainer
repeating the original request.

Use the first question to prove continuity, then test the result with a
reviewer who has no access to Codex history.

### 2.1. Carry a decision through to review

Does the plan alone preserve the decision? The handoff test determines whether
the pilot is complete.

- [ ] 2.1.1. Resume the issue's session and publish the revised draft.
  - Requires 1.1.3. See [technical design](taccus-design.md) §2 and §§4–6.
  - Success: the [example](../README.md) survives a restart and a second
    issue. Losing a reply acknowledgement triggers no extra model turn. The
    operator can retry or abandon a held turn without editing the database.
- [ ] 2.1.2. Publish an approved plan to a planning pull request.
  - Requires 2.1.1. See [technical design](taccus-design.md) §§5–6.
  - Success: a fresh reviewer can verify the agreed failure case from the
    plan alone. Stale approval and unrelated edits, including changes on the
    planning branch beyond the plan path, both block publication. The domain
    decides both checks, and an update is conditional on the branch head it
    checked through GitHub's expected-head ref update. A second publication
    updates the existing branch and PR with the approved revision, and an
    uncertain write is reconciled before success is reported.

## 3. Replace provisional parts (G2)

Idea: shared df12 tools can replace the pilot's stopgaps without changing how
planning works.

The pilot does not wait for this phase. Each step starts when its upstream
project delivers.

### 3.1. Qualify Magitek behind the agent port

Can the engine change without a change to the core or to stored conversations?
The answer shows whether the port isolates the agent. Magitek's work waits in
turn on Wireframe, so `acpsdk` may serve for some time.

- [ ] 3.1.1. Add the `magitek` engine and make it the default.
  - Requires 2.1.1 and depends on Magitek 3.3.2. See
    [ADR 0002](adrs/adr-0002-agent-port-and-engines.md).
  - Success: `magitek` passes the contract suite that `acpsdk` passes. A
    session opened under `acpsdk` continues under `magitek` after a restart.
    The change touches no file in the core package.

### 3.2. Enforce adapter isolation with Whitaker

Can a shared lint take over a rule that review has enforced so far?

- [ ] 3.2.1. Turn on `arch_hexagonal_layer_boundary`.
  - Requires 1.1.3 and depends on Whitaker 12.2.1. See
    [ADR 0001](adrs/adr-0001-core-package-and-ports.md).
  - Success: `make lint` rejects a deliberate import of one adapter by another
    and passes on the existing code.

## 4. Deferred extensions

Idea: the pilot may be sufficient with one worker. No further work is
scheduled. Revisit [technical design](taccus-design.md) §6 only if queue age
shows that unrelated requests routinely delay planning.
