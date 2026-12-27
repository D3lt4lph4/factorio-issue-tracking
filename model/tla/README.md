# Checks of the TLA+ models

Run from this folder, in Git Bash. `TLC` leaves its files in the scratch folder, none here.

```sh
SCRATCH=F:/Projects/code-maintainability/scratch/tlc
mkdir -p $SCRATCH/tmp
TLA="java -Djava.io.tmpdir=$SCRATCH/tmp -XX:+UseParallelGC -cp F:/Tools/tla/tla2tools.jar"
```

`SimpleFloor` alone: every open work item is in exactly one place. Expected: no error.

```sh
timeout 600 $TLA tlc2.TLC -workers auto -metadir $SCRATCH/SimpleFloor -config SimpleFloor.cfg SimpleFloor.tla
```

`DetailedFloor` keeps its invariants and implements `SimpleFloor`, whatever sound configuration is saved. Expected: no error.

```sh
timeout 600 $TLA tlc2.TLC -workers auto -metadir $SCRATCH/DetailedFloor -config DetailedFloor.cfg DetailedFloor.tla
```

The invariants of `DetailedFloor` with restrictions by e-mail and two clients. Expected: no error.

```sh
timeout 600 $TLA tlc2.TLC -workers auto -metadir $SCRATCH/DetailedFloor_every_restriction -config DetailedFloor_every_restriction.cfg DetailedFloor.tla
```

The fault the code once had, a save that compares neighbouring lines only. Expected: `Invariant AtMostOneLine is violated`, with three lines.

```sh
timeout 600 $TLA tlc2.TLC -workers 1 -metadir $SCRATCH/DetailedFloor_neighbours_only -config DetailedFloor_neighbours_only.cfg DetailedFloor.tla
```
