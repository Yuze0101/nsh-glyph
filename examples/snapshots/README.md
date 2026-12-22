# Snapshots

Visual baselines for `nsh-glyph`. See [../../docs/SNAPSHOTS.md](../../docs/SNAPSHOTS.md)
for the matrices, naming convention, role files and review workflow. These are
optional local checks, not CI gates.

```sh
python3 examples/snapshots/tools/snapshot.py check
python3 examples/snapshots/tools/snapshot.py check --wave l0
python3 examples/snapshots/tools/snapshot.py check --wave l1
python3 examples/snapshots/tools/snapshot.py update --wave l1
```

The L0 core-control goldens live in `l0/` (`App.tsx`, `src/specimen.tsx`,
`tests/l0.test.tsx`) and cover 8 components across 6 states (444 artifacts).
The L1 goldens live in `l1/` (`L1App.tsx`, `src/l1-specimen.tsx`,
`tests/l1.test.tsx`) and cover 24 components across 36 states (780 artifacts).
Each wave has its own `matrix.json` and `manifest.json`.

Each app renders one specimen at a time through its host scenario event, so
the same Rust implementation is captured in both presentation dialects.
