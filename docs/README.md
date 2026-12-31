# Documentation and source ownership register

Source ownership identifies the authoritative input, not a new maintainer appointment. Human appointment and review scope remain as recorded in [MAINTAINERS.md](../MAINTAINERS.md).

| Area | Authoritative source or boundary | Qualification route |
| --- | --- | --- |
| Community decisions and router | [apps/set.json](../apps/set.json), [apps/build.sh](../apps/build.sh), [app/src](../app/src), [ADR 0001](decisions/0001-one-app-many-decisions.md) | Generated app parity, locked SDK `just vv` |
| CHAOSS definitions and mapping | [chaoss/sources.json](../chaoss/sources.json), [chaoss/register.json](../chaoss/register.json), [chaoss/project.mjs](../chaoss/project.mjs) | Registered claims and explicit open mappings |
| Accessibility and best-practice records | [accessibility](../accessibility), [bestpractices](../bestpractices) | Source pins, generated record checks |
| Repository norms and conventions | [conventions](../conventions), [governance](../governance), [Foundation policy](https://github.com/UOR-Foundation/.github/blob/main/governance/GOVERNANCE.md) | Model checks; actual Foundation decisions remain authoritative |
| Automation and intervention | [automation](../automation), [automation/AUTOMATION.md](../automation/AUTOMATION.md), [workflows](../.github/workflows) | Actual approval, least privilege and applicable acceptance; no implied live authority |
| Evidence and implementation | [model](../model), [features](../features), [CONFORMANCE.md](../CONFORMANCE.md), [Justfile](../Justfile) | `just vv`, locked SDK, CP-01 OSCAL oracle |
| GrimoireLab Discord contribution, folded in | [grimoirelab-discord](../grimoirelab-discord), [its register](../grimoirelab-discord/docs/README.md) | Its own `just vv` and `prism/build.sh --check`, run from its folder; root checks and workflows do not cover it |
| Q, the Discord assistant, folded in | [q](../q), [its register](../q/docs/README.md) | Its own `prism-code` and host checks, run from its folder; root checks and workflows do not cover it |
| Reorganization plan V1 | [reorg/plan.md](../reorg/plan.md), generated from the 2026-11-15 snapshot | A staged proposal, not a record of what happened. The December 2026 decisions are in the [Foundation decision log](https://github.com/UOR-Foundation/.github/blob/main/toc/decisions.md) |
| Imported histories | [migration-history](../migration-history/README.md) | Bundle checksum and restore check |
| Common governance | [GOVERNANCE.md](../GOVERNANCE.md), [AGENTS.md](../AGENTS.md), [SECURITY.md](../SECURITY.md), [VERIFICATION.md](../VERIFICATION.md) | Actual PR evidence, applicable required checks, migration qualification |

Update affected entries when source boundaries change. Never hand-edit model-generated evidence or replace an accepted source with its projection. This initial register is bounded; completeness, effective enforcement and accountable appointments require separate evidence.

## Repository implementation boundaries

- [Repository architecture and source boundaries](architecture/repository-boundaries.md).

## Embedded architecture registers

These are existing component entrypoints and retain their own local verification scope. They do not inherit root qualification.

- [grimoirelab-discord/ARCHITECTURE_INDEX.md](../grimoirelab-discord/ARCHITECTURE_INDEX.md)
- [q/ARCHITECTURE_INDEX.md](../q/ARCHITECTURE_INDEX.md)
