# Restoring imported main histories

Run from the repository root in a clean checkout. Each bundle preserves the original commit IDs and parent links through the listed source main. Nested workflows are retained as source files and do not run here. The comparison is against the import commit, not `HEAD`, because files under `q/` change after the import and the bundle does not.

## UOR-Foundation/q at 93564861ce4583aa5b45420accd516d425e87df5

```sh
cat migration-history/q.bundle.part-0[0-6] > q.bundle
echo "958c14bf6de778ac15edc07d4034c9894bdab48a559615868d6e687f1906e03f  q.bundle" | sha256sum -c -
git bundle verify q.bundle
git fetch q.bundle refs/heads/main
test "$(git rev-parse FETCH_HEAD)" = "93564861ce4583aa5b45420accd516d425e87df5"
git diff --exit-code FETCH_HEAD 6fbeea8e5fc3faaba123919274e5157c5277a8c7:q
```
