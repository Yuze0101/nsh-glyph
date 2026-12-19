# Snapshots

Visual baselines for `nsh-glyph`. See [../../docs/SNAPSHOTS.md](../../docs/SNAPSHOTS.md)
for the matrices, naming convention, role files and review workflow.

```sh
python3 examples/snapshots/tools/snapshot.py check
python3 examples/snapshots/tools/snapshot.py check --wave l0
python3 examples/snapshots/tools/snapshot.py check --wave l1
python3 examples/snapshots/tools/snapshot.py update --wave l1
```

The L0 core-control goldens live in `l0/` (`App.tsx`, `src/specimen.tsx`,
`tests/l0.test.tsx`). The P0/L1 wave lives in `l1/` (`L1App.tsx`,
`src/l1-specimen.tsx`, `tests/l1.test.tsx`). Each wave has its own `matrix.json`
and `manifest.json`; `l2/` remains reserved for a later wave.

Each app renders one specimen at a time through its host scenario event, so
the same Rust implementation is captured in both presentation dialects.
