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
| Common governance | [GOVERNANCE.md](../GOVERNANCE.md), [AGENTS.md](../AGENTS.md), [SECURITY.md](../SECURITY.md), [VERIFICATION.md](../VERIFICATION.md) | Actual PR evidence, applicable required checks, migration qualification |

Update affected entries when source boundaries change. Never hand-edit model-generated evidence or replace an accepted source with its projection. This initial register is bounded; completeness, effective enforcement and accountable appointments require separate evidence.
