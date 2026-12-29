# GrimoireLab Discord contribution architecture

This repository models an upstream contribution, not an accepted upstream release.

| Boundary | Canonical source | Responsibility |
| --- | --- | --- |
| Handwritten model | [app/prompt.json](../../app/prompt.json) | Sole handwritten application model |
| Generator and pin | [prism/build.sh](../../prism/build.sh), [builder lock](../../prism/builder.lock.json) | Generate and verify model-derived outputs |
| Generated behavior and claims | [app/src](../../app/src/), [model](../../model/), [features](../../features/), [CONFORMANCE.md](../../CONFORMANCE.md) | Model-derived evidence; not independent sources |
| Verification | [Justfile](../../Justfile), [bootstrap](../../.github/workflows/bootstrap.yml), [prism-build](../../.github/workflows/prism-build.yml), [prismpm.lock](../../prismpm.lock) | Locked native and generated-artifact checks; the workflows do not run from this directory |
| Upstream review | [Perceval draft](../../upstream/perceval-pr.md), [Chronicler draft](../../upstream/chronicler-pr.md) | Review against actual upstream acceptance before submission |
| Publication | [Pages workflow](../../.github/workflows/pages.yml), [site](../../site/) | The former repository's proof-bearing page publication; it does not run from this directory |

Preserve original attribution, upstream license rights, sensitive data boundaries and model-generated output. Accountable owner remains NOT_ESTABLISHED. Source integration does not establish upstream acceptance or deployment.
