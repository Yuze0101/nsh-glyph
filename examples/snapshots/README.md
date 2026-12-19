# Snapshots

Visual baselines for `nsh-glyph`. See [../../docs/SNAPSHOTS.md](../../docs/SNAPSHOTS.md)
for the matrix, naming convention, role files and review workflow.

```sh
python3 examples/snapshots/tools/snapshot.py check
python3 examples/snapshots/tools/snapshot.py update
```

The L0 goldens live in `l0/`; `l1/` and `l2/` are reserved for later waves.
The app renders one specimen at a time through `host.send("l0:scenario", …)`,
so the same Rust implementation is captured in both presentation dialects.
