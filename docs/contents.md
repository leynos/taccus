# Documentation contents

[Documentation contents](contents.md) indexes the Taccus documentation.

## Planning and design

- [Terms of reference](terms-of-reference.md) define the planning problem,
  scope, and success criteria.
- [Technical design](taccus-design.md) describes how a mention becomes a
  reviewed execution plan.
- [ADR 0001: Core package and ports](adrs/adr-0001-core-package-and-ports.md)
  records how policy stays independent of Crystal, GitHub, SQLite, and the
  agent.
- [ADR 0002: Agent port and engines](adrs/adr-0002-agent-port-and-engines.md)
  records one port for the planning agent, with the ACP SDK behind it first and
  Magitek later.
- [ADR 0003: Flow checks with
  Paralegal](adrs/adr-0003-flow-checks-with-paralegal.md) records how to catch
  credentials or issue text reaching the wrong place.
- [ADR 0004: Single service with
  SQLite](adrs/adr-0004-single-service-with-sqlite.md) records the
  single-service, SQLite-backed deployment.
- [Roadmap](roadmap.md) sequences the work and its acceptance checks.

## Project guides

- [User guide](users-guide.md) explains how to use the generated project and
  its public build and test commands.
- [Developer guide](developers-guide.md) explains the local workflow and
  implementation tooling for contributors.
- [Repository layout](repository-layout.md) explains the generated project's
  top-level files, directories, and ownership boundaries.
- [Documentation style guide](documentation-style-guide.md) defines the
  spelling, structure, Markdown, Architecture Decision Record (ADR), Request
  for Comments (RFC), and roadmap conventions used by this documentation set.
- [Polonius borrow-checker policy](polonius.md) records the nightly compiler
  contract, borrow-centric design rules, and audit tags used by this project.

## Rust reference material

- [Reliable testing in Rust via dependency injection](reliable-testing-in-rust-via-dependency-injection.md)
  explains how to keep tests deterministic by injecting environment, clock,
  filesystem, and other external dependencies.
- [Rust doctest Don't Repeat Yourself guide](rust-doctest-dry-guide.md)
  explains how to write maintainable, executable Rust documentation examples.
- [Rust testing with `rstest` fixtures](rust-testing-with-rstest-fixtures.md)
  explains fixture-based, parameterized, and asynchronous testing with `rstest`.

## Engineering practice

- [Complexity antipatterns and refactoring strategies](complexity-antipatterns-and-refactoring-strategies.md)
  explains cognitive complexity, the bumpy-road antipattern, and refactoring
  approaches for maintainable code.
- [Scripting standards](scripting-standards.md) explains the preferred Python
  scripting stack, command execution patterns, and test expectations for helper
  scripts.
