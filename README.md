<picture>
  <source srcset="assets/readme-banner.webp" type="image/webp">
  <img src="assets/readme-banner.png" alt="GrimoireLab Discord: Discord data integration, UOR Foundation" width="100%">
</picture>

*Foundation repository artwork, not an official CHAOSS or GrimoireLab mark or endorsement.*

# GrimoireLab Discord

**Modeling a Discord contribution for GrimoireLab, with an inspectable path from design to verification and upstream review.**

[Why this exists](#why-this-exists) · [Scope and status](#scope-and-status) · [Verify](#verify-the-model) · [Artifacts](#model-and-evidence-artifacts) · [Upstream changes](#upstream-code-and-pull-requests) · [License](#license-and-attribution)

[![Bootstrap acceptance](https://github.com/UOR-Foundation/grimoirelab-discord/actions/workflows/bootstrap.yml/badge.svg?branch=main)](https://github.com/UOR-Foundation/grimoirelab-discord/actions/workflows/bootstrap.yml)
[![Generated artifact check](https://github.com/UOR-Foundation/grimoirelab-discord/actions/workflows/prism-build.yml/badge.svg?branch=main)](https://github.com/UOR-Foundation/grimoirelab-discord/actions/workflows/prism-build.yml)

**Start here:** Open [CONFORMANCE.md](CONFORMANCE.md#perceval_discord) and find `PD-01` and `PD-02`. They register rejection of foreign and stale paging responses. This is a document-first review of modeled behavior, not a new test execution or evidence of upstream acceptance.

## Why this exists

Discord activity can inform a software project's contribution history, but importing it responsibly means preserving paging behavior, identifiers, security boundaries, and the upstream project's data model. This repository explores that work as a modeled contribution to [GrimoireLab](https://chaoss.github.io/grimoirelab/) 2.0. **The repository is not an official CHAOSS release or evidence that upstream changes have been accepted.**

The intended contribution has two separately reviewable parts:

- A [Perceval](https://github.com/chaoss/grimoirelab-perceval) backend reading a Discord guild channel through Discord API v10.
- A [Chronicler](https://github.com/chaoss/grimoirelab-chronicler) eventizer converting the imported items into CloudEvents.

The model represents backend paging as a state machine and contains Lean 4 proofs and security, threat, quality, and compliance models. Those artifacts do not by themselves establish that an upstream integration has been merged or deployed.

## Scope and status

This is **modeled contribution and upstream-preparation work**. The source describes behavior and evidence; the complete implementation's acceptance status must be determined from the exact pinned toolchain and upstream tests.

The generated source includes Discord pagination and cursor handling, rate-limit behavior, failure cases, and stakeholder-specific architectural views. CHAOSS naming and licensed upstream assets remain separate from the Foundation's repository banner.

## Verify the model

`app/prompt.json` is the **sole handwritten application model**. The builder pinned in `prism/builder.lock.json` generates `app/src/`, `site/brand/upstream/`, `features/`, and `model/`. Do not edit those outputs as independent sources.

```sh
prism/build.sh          # regenerate from app/prompt.json
prism/build.sh --check  # fail when generated outputs drift
just vv                 # normative verification through the locked PrismPM SDK
```

The [prism-build workflow](.github/workflows/prism-build.yml) checks generated files when its modeled inputs change. [Bootstrap acceptance](.github/workflows/bootstrap.yml) is a separate verification boundary; a badge or source file is not a substitute for its successful result on the relevant commit.

## Model and evidence artifacts

| Stakeholder concern | Model artifact |
| --- | --- |
| Discord behavior: paging, cursors, rate limits, refusals | `app/src/PercevalDiscord.lex.tex`; proofs in `app/src/PercevalDiscordProofs.lex.tex` |
| Security and modeled STRIDE threats | `app/src/Security.lex.tex` |
| Quality: ISO/IEC 25010 | `app/src/Quality.lex.tex` |
| Compliance: DCO, changelog, tests, documentation, lint, advisories | `app/src/Compliance.lex.tex` |
| Architecture and stakeholder views | `app/src/Architecture.lex.tex`, `app/src/Design.lex.tex` |
| Upstream visual assets and attribution | `site/brand/upstream/` |

These are paths to reviewable artifacts, not claims that an external conformance authority has certified the output.

## Upstream code and pull requests

The related upstream-oriented implementation and tests are recorded in [UOR-Foundation/community's GrimoireLab oracle tree](https://github.com/UOR-Foundation/community/tree/claude/project-thread-3qbcxu/oracles/grimoirelab):

- `perceval-discord/`: backend, 28 tests including archive replay, and a changelog entry.
- `chronicler-discord/`: eventizer, 27 tests, and documentation.
- `upstream.patch`: the proposed Perceval README and help-text changes.

The figures describe that recorded test inventory. **They do not establish a current upstream CI pass** without a matching test receipt.

Draft submission texts are in `upstream/perceval-pr.md` and `upstream/chronicler-pr.md`. Review those bodies and the current upstream acceptance requirements before proposing them to maintainers.

## License and attribution

Repository code: **MIT OR Apache-2.0**. Vendored CHAOSS marks retain their own licenses. The Foundation repository banner is separate from CHAOSS project assets and does not imply CHAOSS endorsement.
