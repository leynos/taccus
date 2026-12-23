# Architectural decision record (ADR) 0001: Core package and ports

## Status

Accepted on 2026-12-23. The domain, use cases, and ports live in `taccus-core`.
Adapters and the composition root live in `taccus`.

## Date

2026-12-23.

## Context and problem statement

Taccus sits between four systems it does not control: Crystal, GitHub, Codex,
and the checkout. Crystal's contract is a draft and agent interfaces change
often. The rules that matter belong to Taccus. Only the maintainer may
commission work, a repeated delivery starts no second turn, and only an
approved revision may be published.

The first draft of the [technical design](../taccus-design.md) assigned
decisions to a domain and protocols to adapters, but named no interfaces
between them. Several steps would have crossed that line in practice. The
Crystal consumer would have applied the authorization rules. The agent runner
would have written session identifiers to SQLite. The GitHub publisher would
have read SQLite for its pending work. Where should the boundary run, and what
keeps it in place?

## Decision drivers

- Authorization and approval rules must be testable without a relay, database,
  or model.
- A change to Crystal's draft contract should touch one adapter.
- The receipt and its request must commit together, as must a turn's revision
  and its reply parts.
- The repository's own guidance warns against speculative layers.

## Options considered

### Option A: One package with module conventions

Keep `domain`, `application`, and `adapters` modules in the existing package.
Nothing stops a domain module from importing the SQLite client. Review alone
would have to catch it.

### Option B: One core package and one service package

Put the domain, use cases, and port traits in `taccus-core`. Keep adapters and
the composition root in `taccus`. The core cannot import a client that its
manifest omits.

### Option C: One package per layer and adapter

Separate the domain, application, and each adapter. This also stops adapters
from importing each other, at the cost of around eight manifests for a service
with one worker.

| Topic                              | Option A | Option B | Option C |
| ---------------------------------- | -------- | -------- | -------- |
| Core cannot import a client        | Review   | Compiler | Compiler |
| Adapters cannot import one another | Review   | Review   | Compiler |
| Domain cannot import use cases     | Review   | Review   | Compiler |
| Packages to maintain               | One      | Two      | About 8  |

_Table 1: What enforces each rule._

## Decision outcome

Adopt option B. It enforces the boundary that protects the authorization and
approval rules, and adds one manifest.

- **Scope.** One bounded context covers planning conversations, from an
  admitted delivery to a planning pull request.
- **Ownership.** The core defines the ports and their failure types. Adapters
  implement them. Only use cases call them, and only the composition root
  constructs adapters.
- **Granularity.** A port matches what one use case needs and each atomic group
  is one method. Storage therefore has three ports and one adapter.
- **Errors.** A port reports `Unavailable`, `Rejected`, or `Uncertain`. The
  names tell the use case whether to retry, report, or reconcile.
- **Events.** Work passes between the consumer, worker, and publisher through
  stored state. There is no event bus. Wake-up signals between tasks are hints,
  and losing one delays work without dropping it.
- **Queries.** Reads and writes share one model and one database.

Group modules inside the core by feature, such as intake, conversation, and
publication, with each port beside the use cases that call it. The
[technical design](../taccus-design.md#23-ports) lists the ports.

The standard library still offers files, sockets, processes, environment
variables, and the system clock. Give `taccus-core` its own `clippy.toml` that
disallows them. Clippy reads one configuration file per package, so copy the
root settings into it.

Whitaker plans a lint, `arch_hexagonal_layer_boundary`, that forbids chosen
imports between directories.[^1] It absorbs the `syn`-based checker that
Wildside carries. Taccus already runs Whitaker in `make lint`, so wait for that
lint and do not copy the Wildside checker here. To prepare, give each adapter
its own directory directly under `src/`. The lint infers a layer from that
path, so it can then forbid each adapter from importing the others. Review
covers the rule until then.

The package split governs imports.
[ADR 0003](adr-0003-flow-checks-with-paralegal.md) covers where data may flow.

## Goals and non-goals

- Goals:
  - Test every authorization, approval, and retry rule without infrastructure.
  - Confine each external contract to one adapter.
- Non-goals:
  - Support alternative databases, forges, or planning agents.
  - Publish `taccus-core` for use by other projects.

## Migration plan

1. Roadmap task 1.1.1 creates the workspace and `taccus-core` with the intake
   ports. In the same change, add `--workspace` to the Cargo flags and the
   `cargo doc` call in the `Makefile`, and move the lint tables to
   `[workspace.lints]` so that both packages inherit them. Otherwise Cargo
   selects only the root package and the gates skip the core.
2. Each later task adds the ports that it uses and their adapters. Do not
   define a port before a use case calls it.

## Known risks and limitations

- Review must catch one adapter importing another until Whitaker's lint is
  available. If that happens often in the meantime, reconsider option C for the
  adapters concerned.
- The in-memory ports can drift from SQLite. The shared contract suite in the
  [technical design](../taccus-design.md#6-verification-and-operation) guards
  against this.
- The two `clippy.toml` files can drift apart.

[^1]: Whitaker,
      [roadmap task 12.2.1](https://github.com/leynos/whitaker/blob/4f1f8ceb4ad5f2e4ba1805bf2a175771f2999847/docs/roadmap.md)
      and
      [lint design §4.3.5](https://github.com/leynos/whitaker/blob/4f1f8ceb4ad5f2e4ba1805bf2a175771f2999847/docs/whitaker-and-cargo-compile-hygiene-technical-design.md).
