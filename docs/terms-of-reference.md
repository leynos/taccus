# Taccus — terms of reference

Draft v0.1, 23 December 2026. For the df12 maintainer, reviewers, and
implementers. Companion documents are the [technical design](taccus-design.md)
and [roadmap](roadmap.md).

## 1. Background and motivation

A maintainer can settle a design question in a GitHub issue from a phone.
Today, continuing that work in a planning session on rohga means finding the
session, transferring the decision, and reporting back. A later reader may find
the original proposal in the plan and the correction only in a comment. The
cost falls on whoever implements the wrong version.

df12 already has a common planning practice and a proposed route for issue
events to reach rohga.[^1][^2] The missing piece is continuity between a
question in the issue and the plan that depends on its answer.

## 2. Domain

An **ExecPlan** is a living execution plan that a newcomer can follow using
only the repository and the plan. It records decisions, constraints, work, and
observable evidence of success.[^1] A **planning conversation** covers one
issue, including corrections made between visits. A **handoff** occurs when
another person or agent can take up the work without private session history.
These terms form the initial project glossary.

## 3. Market context

The immediate alternative is to run Codex manually and copy each decision
between the issue and the plan. GitHub Copilot also accepts issue assignments
and opens a pull request.[^3] Here the maintainer may still be deciding whether
a change belongs in the repository. A useful outcome can be a well-founded
question or a decision to abandon the proposal before anyone opens a branch for
review.

## 4. Users and stakeholders

| Role                          | Current practice                      | What matters                                                    |
| ----------------------------- | ------------------------------------- | --------------------------------------------------------------- |
| Primary user, df12 maintainer | Reopens a session on rohga            | Settle scope in the issue without repeating earlier answers.    |
| Secondary user, implementer   | Reconstructs intent from comments     | Work from one plan with explicit tests and tolerances.          |
| Secondary user, reviewer      | Compares the draft with issue history | Trace a disputed choice to the decision that settled it.        |
| Stakeholder, operator         | Checks agent runs on rohga            | Distinguish a waiting question from a failed run.               |
| Non-user, other commenter     | Contributes evidence to the issue     | Participate without commissioning work or spending model quota. |

_Table 1: Participants in a planning conversation._

## 5. Job to be done

When an issue needs a decision before implementation, the maintainer wants to
resolve it where the team already discusses the work, so that the next
implementer can act on the agreed scope without reopening the debate.

## 6. Scope

### 6.1. Goals

- **G1.** The maintainer can request a repository-specific plan in an issue
  and receive a draft or a precise question there.
- **G2.** A later answer updates the same plan, including after an
  interruption. A repeated delivery creates no additional planning request.
- **G3.** A reviewer can inspect the complete plan and its decisions before
  the maintainer commissions a planning pull request.

### 6.2. Non-goals

- Taccus does not implement features, merge changes, dispatch implementation
  agents, or supervise their work.
- It does not process every comment as an instruction, manage a team of
  approvers, or provide a separate chat interface.
- It does not replace the project's planning standard, classify repositories
  independently of Concordat, or operate a public webhook service.

## 7. Success criteria

- **User outcome (G1).** In a trial issue with two incompatible readings,
  the maintainer can identify the choice, its consequence, and the agent's
  recommendation from the first reply.
- **Operational outcome (G2).** Repeat the request, restart the service,
  and answer the question. The history shows one initial request and one
  revision. Another issue retains its own decisions.
- **Handoff outcome (G3).** Give a fresh reviewer the checkout and plan.
  They can name the agreed behaviour, excluded work, failure case, and
  acceptance check without consulting the planner. The planning change contains
  only the requested documentation.

## 8. Constraints and assumptions

### 8.1. Hard constraints

Only the designated maintainer may invoke Taccus. Discussion can inform a plan
without conferring authority. A reply must stay within the visibility of its
destination. Approval of a plan grants no implementation authority.

### 8.2. Assumptions

One maintainer and one planning conversation per issue suffice for the initial
deployment. The maintainer can grant repository access on rohga and review a
draft before publication as a pull request.

### 8.3. Dependencies

The pilot depends on Crystal, GitHub issue access, a resumable planning agent
on rohga, and the repository's applicable skills. A change to the draft Crystal
contract requires a compatibility check before rollout.

## 9. Open questions

Which Concordat record should supply the ecosystem set for a mixed repository?
Before enabling automatic selection, the operator and maintainer should verify
the source against one single-ecosystem repository and one mixed repository. An
explicit operator mapping suffices for the pilot.

## References

Sources consulted on 23 December 2026.

[^1]: df12,
      [ExecPlan requirements](https://github.com/leynos/agent-helper-scripts/blob/fa0996b22352d4632dc4dba6006a08ddef1b78f5/skills/execplans/SKILL.md).
[^2]: df12, [Crystal relay proposal](https://github.com/leynos/crystal/pull/7).
[^3]: GitHub,
      [starting a Copilot task](https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/kick-off-a-task).
