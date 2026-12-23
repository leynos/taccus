# Architectural decision record (ADR) 0003: Flow checks with Paralegal

## Status

Accepted on 2026-12-23. Try Paralegal for three data-flow policies without
blocking merges. Require it only once it meets the conditions below.

## Date

2026-12-23.

## Context and problem statement

[ADR 0001](adr-0001-core-package-and-ports.md) lets the compiler stop the core
from importing a client. It says nothing about where data goes. An adapter
could still copy a credential into a log, or a use case could treat another
commenter's text as an instruction. What should catch that?

Paralegal is a static analyser for Rust. It builds a graph of how values depend
on each other and checks it against a written policy. Developers mark the
sources and destinations that matter.[^1]

Netsuke has proposed a trial of Paralegal, with adoption to follow only from
measured evidence.[^2] Nobody has run it on Taccus, which has no code to
analyse yet.

## Decision drivers

- Credentials and issue text must stay out of logs, and credentials must stay
  away from the agent.
- Only the maintainer's comment may become an instruction.
- Taccus needs `nightly-2026-08-06` or later for the
  [Polonius policy](../polonius.md). Paralegal pins `nightly-2026-04-20`.
- A check that silently analyses nothing is worse than no check.

## Options considered

### Option A: Types, packages, and tests only

This needs no new tool. Types stop code from passing the wrong value, but not
from formatting a secret into a string. Tests cover only the paths they run.

### Option B: Paralegal for every architectural rule

One tool would cover imports, ordering, and data flow. Paralegal does not check
imports. It also has open reports of missing the influence of a check on later
code across `?`, `match`, and async functions.[^3] Taccus uses all three, so a
rule such as "authorize before enqueueing" could give wrong answers.

### Option C: Paralegal for data flow, with the compiler for the rest

Give each mechanism the rules that it can check reliably.

| Rule                                                   | Mechanism                        |
| ------------------------------------------------------ | -------------------------------- |
| The core imports no client                             | Package split (ADR 0001)         |
| The core makes no direct system call                   | Clippy (ADR 0001)                |
| Only an approved plan reaches a pull request           | The `ApprovedPlan` type          |
| A session is saved before its prompt                   | The `SavedSession` type          |
| A delivery is settled before its acknowledgement       | The `Settled` type               |
| Any other required order                               | Application tests                |
| No adapter imports another                             | Review, then Whitaker (ADR 0001) |
| Credentials and issue text reach only permitted places | Paralegal                        |
| Background text never becomes an instruction           | Paralegal, behind the types      |

_Table 1: Which mechanism enforces each rule._

## Decision outcome

Adopt option C. Start with three policies, each of which forbids a flow of data:

1. **Credentials.** No Crystal key, webhook secret, or GitHub key reaches a
   log, a reply, a stored diagnostic, or the agent's prompt or environment.
2. **Issue text.** No comment, issue body, or encoded event reaches a log.
3. **Authority.** No text from `IssueDiscussion` reaches the value that
   authorizes a turn, an approval, or a publication.

Analyse from the composition root, where every port has a concrete type.
Paralegal currently panics when its starting point is generic over a trait with
an `async fn`, which describes the use cases.[^4]

Make the check required once it meets all of these conditions on Taccus's own
code:

- It analyses the production build with the repository's pinned compiler.
- Each policy fails on a deliberate violation and passes on correct code. Keep
  both cases as permanent tests.
- The run fails if a marked source or destination is missing from the graph.
- It runs within an agreed time on continuous integration.

Until then, run it without blocking a merge. Do not change the compiler pin,
rewrite production code, or weaken a policy to make the tool pass. If the
compiler versions cannot be reconciled, leave the check off and record why.

## Goals and non-goals

- Goals:
  - Catch a leak of data that types and tests would miss.
  - Share findings with Netsuke, which faces the same compiler gap.
- Non-goals:
  - Prove that authorization, approval, or ordering is correct.
  - Maintain a private port of Paralegal.

## Migration plan

1. Roadmap task 1.2.1 tries Paralegal on the admission path, with the
   credential and issue text policies.
2. Roadmap task 1.2.2 adds the authority policy and the agent's prompt and
   environment, then decides whether the check becomes required.

## Known risks and limitations

- The compiler gap may stop the first trial. Newer borrow-checker behaviour is
  the likeliest cause.
- A shared database handle can appear to connect unrelated values.[^5] This
  could cause false alarms at the SQLite adapter.
- Another open report describes lost connections between values in async
  functions.[^6] A passing result therefore supports the tests and does not
  replace them.
- Markers can be removed along with the code they describe. Review marker and
  policy changes as changes to the architecture.

## Outstanding decisions

- Agree the time limit for the check before the trial begins.
- Decide whether Taccus or Netsuke runs the first compatibility trial. Taccus
  will have less code to analyse.

[^1]: [Paralegal at the reviewed revision](https://github.com/brownsys/paralegal/tree/4f8e7587eef0a22e20fc669bc5a182d10c7e38fc).
[^2]: Netsuke,
      [ADR 0037](https://github.com/leynos/netsuke/blob/5a690ecd7625e8327f3d63f5d85773050e346ae9/docs/adrs/adr-0037-gate-paralegal-adoption-on-measured-evidence.md)
      and
      [RFC 0028](https://github.com/leynos/netsuke/blob/5a690ecd7625e8327f3d63f5d85773050e346ae9/docs/rfcs/rfc-0028-evaluate-paralegal-for-architectural-flow-checks.md).
[^3]: Paralegal issues [60](https://github.com/brownsys/paralegal/issues/60),
      [105](https://github.com/brownsys/paralegal/issues/105), and
      [112](https://github.com/brownsys/paralegal/issues/112), all open on 23
      December 2026.
[^4]: Paralegal issue [207](https://github.com/brownsys/paralegal/issues/207).
[^5]: Paralegal issue [58](https://github.com/brownsys/paralegal/issues/58).
[^6]: Paralegal issue [144](https://github.com/brownsys/paralegal/issues/144).
