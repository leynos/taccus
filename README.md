# Taccus

Taccus is a planning agent for GitHub issues. Mention `@taccus` to ask for an
execution plan (ExecPlan), answer its questions in the same issue, and hand the
resulting plan to someone who has never seen the conversation.

**Status: design proposal.** The Rust executable currently prints a greeting.
The following exchange illustrates the intended behaviour.

## Planning a change

On an issue about importing records, you might write:

> @taccus Plan the importer. Keep the existing file format.

Taccus reads the issue, the repository, and its planning guidance. It replies
on the issue when a decision would change the implementation.

> The current reader stops at the first malformed record. Should the import
> keep earlier records or leave the database unchanged? I recommend the
> latter because the existing retry command reads the whole file again.

You can come back later and reply:

> @taccus Leave the database unchanged. Include a test for a bad last record.

Taccus resumes that issue's Codex session and revises the plan. The plan now
explains the retry behaviour and how to prove that a failed import writes
nothing. Other people can contribute context without starting a model turn.

Review the plan in the issue. Reply with `@taccus approve` to accept the
current draft, then `@taccus publish` to request a planning pull request. A
revision needs fresh approval. Taccus never implements the change.

## How it fits together

[Crystal](https://github.com/leynos/crystal/pull/7) relays GitHub events to
Taccus on rohga. Taccus records each request, runs Codex over the Agent Client
Protocol with the repository's skills, and posts the final reply as a GitHub
App. No process needs to keep a model session open while you think.

## Documentation

- [Terms of reference](docs/terms-of-reference.md) define who can commission
  a plan and what makes it useful.
- [Technical design](docs/taccus-design.md) covers delivery, session recovery,
  and publication.
- [Roadmap](docs/roadmap.md) tracks the first working conversation and handoff.
- [Documentation contents](docs/contents.md), [user guide](docs/users-guide.md),
  and [developer guide](docs/developers-guide.md) cover the repository.

The project uses the Polonius alpha borrow checker on the nightly pinned in
`rust-toolchain.toml`. See the [Polonius policy](docs/polonius.md) for the
compiler and API contract.
