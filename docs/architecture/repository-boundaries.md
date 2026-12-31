# Community decision application and evidence

Status: implemented

Source inventory observed at `5b5c226bbc610b0ea9d0c166e8f9353d5c780683`. This status describes existing source boundaries, not a new design approval, claim of correctness or qualification.

The accepted ADR defines the app/router relationship. Source definitions and model proofs feed generated application outputs; measurement projections and actual external intervention are separate. A model verdict is not Foundation authorization.

| Boundary | Existing owning source |
| --- | --- |
| Accepted router design | [docs/decisions/0001-one-app-many-decisions.md](../decisions/0001-one-app-many-decisions.md) |
| Application inputs and build | [apps/set.json](../../apps/set.json), [apps/build.sh](../../apps/build.sh), [app/src](../../app/src) |
| Claim and model boundaries | [model](../../model), [features](../../features), [CONFORMANCE.md](../../CONFORMANCE.md) |
| Measurement definitions and projection | [chaoss/sources.json](../../chaoss/sources.json), [chaoss/register.json](../../chaoss/register.json), [chaoss/project.mjs](../../chaoss/project.mjs) |
| Automation scope | [automation/AUTOMATION.md](../../automation/AUTOMATION.md) |
| Independent imported applications | [grimoirelab-discord/ARCHITECTURE_INDEX.md](../../grimoirelab-discord/ARCHITECTURE_INDEX.md), [q/ARCHITECTURE_INDEX.md](../../q/ARCHITECTURE_INDEX.md) |

Follow the existing [verification map](../../VERIFICATION.md) and [repository governance](../../GOVERNANCE.md). Record exact-revision tests separately; this page does not change product gates.
