<picture>
  <source srcset="assets/readme-banner.webp" type="image/webp">
  <img src="assets/readme-banner.png" alt="Community: Modeled community decisions, UOR Foundation" width="100%">
</picture>

# UOR Foundation Community

**A modeled set of Foundation community decisions and operational rules.** The source distinguishes its formal application model from the website and its real-world governance outcomes.

[What is included](#what-is-in-it) · [CHAOSS model](#the-chaoss-register) · [Decision apps](#the-decision-apps) · [Roadmap and open claims](#where-this-is-going) · [Product facets](#product-facets) · [Conformance evidence](CONFORMANCE.md)

[![Verification evidence](https://img.shields.io/badge/evidence-conformance-718096)](CONFORMANCE.md)


The community model of the UOR Foundation, as a Prism application. It brings
the Foundation's own norms (the Bylaws, the governance framework, the TOC
lifecycle, the repository standards and the Code of Conduct) together with
[CHAOSS](https://chaoss.community), the Linux Foundation's community health
metrics and metrics models. The formal application is designed to be checked by the Lean kernel
in the SDK that `prismpm.lock` pins. The [conformance register](CONFORMANCE.md) distinguishes constructed evidence, imported facts and open claims; it is not evidence that every community outcome is achieved.

**Start here:** Read the [decision-app overview](#the-decision-apps), then open the [conformance register](CONFORMANCE.md) and locate `CC-03` under **chaoss**. The entry explains how unmatched definitions remain explicit open claims rather than being guessed. This is a document-first evaluation, not a live decision execution.

**Published site:** https://uor-foundation.github.io/community/

## What is in it

| Part | What it is | Where |
| --- | --- | --- |
| Decision apps | 35 prompt definitions in the current [application set](apps/set.json), among them the TOC lifecycle, the repository files, protection, standards and naming norms, the Code of Conduct ladder, PROV-O contribution attribution, the Discord read policy, CHAOSS observation admission, and one ISO/IEC 15939 indicator per CHAOSS metrics model. A router answers `<app> <fields>` | `apps/*.prompt.json`, `app/src/Uor*.lex.tex`, `app/src/Chaoss*.lex.tex` |
| Community facet | `Foundation.Community.V1`: CHAOSS metrics, metrics models, working groups, the release they come from and open claims, with the validity check of the register | `app/src/Foundation/Community/V1/Model.lex.tex` |
| CHAOSS register | Every released CHAOSS metric (98) and metrics model (19), each read from its working group's repository at a pinned commit and addressed by its sha256 | `chaoss/register.json`, `app/src/Chaoss.lex.tex` |
| Facets | Architecture (ISO/IEC/IEEE 42010), design (OPM, UML), features and journeys, security (STRIDE), quality (ISO/IEC 25010) and compliance | `app/src/*.lex.tex` |
| Claims | Every claim registered with its honesty level, scenario and test | `model/`, `features/`, `CONFORMANCE.md` |

## The CHAOSS register

The released set is the CHAOSS knowledge-base sitemap (`chaoss/sitemap.json`).
`chaoss/project.mjs` matches each released metric and metrics model to its
definition in the `chaoss/wg-*` repository that `chaoss/sources.json` pins.
It matches by slug, then by title, then by `chaoss/aliases.json`. Each alias
there cites where CHAOSS records the correspondence, such as "This metric was
previously called Bus Factor". An item it cannot match becomes an open claim
(`CC-03`) and is never dropped or guessed. `chaoss/catalog.mjs` writes
`app/src/Chaoss.lex.tex` from the register, and Lean proves the register valid
(`CC-01`).

```sh
# check out every pinned working group under target/chaoss, then
node chaoss/project.mjs target/chaoss          # rewrite chaoss/register.json
node chaoss/catalog.mjs                        # rewrite app/src/Chaoss.lex.tex
just vv                                        # the whole gate, in the locked SDK
```

## The decision apps

Each decision is one `prism/prompt/1` in `apps/`: a DMN 1.5 decision table, an
XACML 3.0 policy decision or a UML 2.5.1 state machine, every rule citing its
source. `apps/indicators.mjs` writes one indicator prompt per CHAOSS metrics
model from the register, and the Prism-DevRel builder's `build-set` writes
every app into the one `app/`, with a router as the project's application
root, so the template's own gate verifies and publishes all of them
([ADR 0001](docs/decisions/0001-one-app-many-decisions.md)).

```sh
apps/build.sh            # regenerate every app, in the locked SDK
apps/build.sh --check    # fail if a generated file is stale
```

## Where this is going

The original next steps were the ISO/IEC 15939 measurement mapping and the GrimoireLab oracle. The current [CHAOSS conformance register](CONFORMANCE.md#chaoss) now records both as scoped obligations (`CC-04` through `CC-08`), including typed open claims, drafted upstream contributions and proposed bindings. Registration is not a claim that all mappings are settled or that the current build has passed. The project tracks the remaining facet and stakeholder work.

Built from [UOR-Foundation/template](https://github.com/UOR-Foundation/template);
[AGENTS.md](AGENTS.md) holds rules R1 to R6. Licensed under
[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).

## Product facets

The facet modules (`app/src/Quality.lex.tex`, `Security.lex.tex`, `Compliance.lex.tex`) are written by the prism-devrel builder (`build-set`) over every app of the community application, from the prompts in `apps/` (`apps/build.sh`). Quality declares the whole ISO/IEC 25010:2023 model (9 characteristics, 40 subcharacteristics) and proves each subcharacteristic is stated by a requirement or listed open. Security enumerates STRIDE per element over every component and data flow and proves each pair is answered by a threat or stated open; the open count is pinned by `strideOpenCount`. Compliance re-proves every facet predicate it cites. `just app` then runs the locked `oscal-1.1.0-structural` oracle on the OSCAL 1.1.0 component definition the verified build emits (`CP-01`).

Planted defect for `CP-01`: the emitted `oscal/component-definition.json` with `"oscal-version":"1.1.0"` changed to `1`. `oscal-validator` printed "OSCAL 1.1.0 JSON structural validation rejected the subject" and exited 4, which fails `just app`. With the file restored, it reports `"valid":true` and `just vv` passes.

## Repositories folded in

Use the local folder for current work. The archive preserves the original repository at the time of migration.

| Current folder | Archived source | Source commit | Notes |
| --- | --- | --- | --- |
| [`grimoirelab-discord/`](grimoirelab-discord/) | [grimoirelab-discord](https://github.com/The-UOR-Foundation-Archive/grimoirelab-discord) | `85c81e7c9932` | App folded in from its own repository. Its own CI and site are not ported yet. |
| [`q/`](q/) | [q](https://github.com/The-UOR-Foundation-Archive/q) | `93564861ce45` | The Q app, folded in from its own repository. Its `main` history is kept as a Git bundle; [`migration-history/`](migration-history/README.md) shows how to restore it. Its workflows under `q/.github/` don't run from a subfolder. |
