# The modules

| Module | Holds |
|---|---|
| `BackEnd.tla` | the whole back end: its variables, everything computed from them, every way they change, and what must always be true. No TLC check runs it. |
| `PartsOfFloorConfiguration.tla` | what a floor configuration is made of |
| `PartsOfSyncedFloor.tla` | what is kept of GitLab and of the copying from it |
| `BackEndDeclared.tla` | what the back end computes and whose rule is not written in TLA+ yet; only `BackEnd.tla` may extend it, since TLC wants a value for each |
| `LineOfWorkItem.tla` | how a work item gets its line, for `BackEnd.tla` and `DetailedFloor.tla` alike |
| `DetailedFloor.tla` | the part of the back end that TLC checks: how a work item gets its line |
| `SimpleFloor.tla` | what the product promises, which `DetailedFloor.tla` is checked against |
| `DetailedFloorAnswers.tla` | writes out the answers of the model for the Rust tests |

# Checks of the TLA+ models

Run from this folder, in Git Bash. `TLC` leaves its files in the scratch folder, none here.

```sh
SCRATCH=F:/Projects/code-maintainability/scratch/tlc
mkdir -p $SCRATCH/tmp
TLA="java -Djava.io.tmpdir=$SCRATCH/tmp -XX:+UseParallelGC -cp F:/Tools/tla/tla2tools.jar"
```

Every module is well written. Expected: `well written` for each. The parser ends without a failure even when it finds an error, so its text is searched.

```sh
for MODULE in *.tla; do timeout 120 $TLA tla2sany.SANY $MODULE | grep -i -A 5 -e error || echo "$MODULE: well written"; done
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

# The code gives the answers of the model

`DetailedFloorAnswers.tla` makes TLC write out what `DetailedFloor` answers for every configuration of four small sizes, sound or not, and for every work item. The files are in `answers/`, and three tests of `backend/crates/flow/src/test_model_answers.rs` ask the code the same questions; they need no Java.

Compare, from `backend/`:

```sh
cargo test -p factory-flow --lib test_model_answers -- --nocapture
```

After a change of `DetailedFloor.tla` or `LineOfWorkItem.tla`, write the answers again, from this folder, with `SCRATCH` and `TLA` set as above. Expected: one `end` row for each size.

```sh
write_answers() {
  mkdir -p "$1"
  for SIZE in three_main_labels two_clients_on_three_lines client_and_email_on_three_lines every_restriction_on_two_lines; do
    timeout 600 $TLA tlc2.TLC -workers 1 -metadir $SCRATCH/DetailedFloorAnswers -config DetailedFloorAnswers_$SIZE.cfg DetailedFloorAnswers.tla \
      | sed -n -e 's/\r$//' -e 's/^"\(.*\)"$/\1/p' > "$1/$SIZE.txt"
    tail -n 1 "$1/$SIZE.txt"
  done
}
write_answers answers
```

Check that the committed answers are those of the model as it stands. Expected: `fresh`, and no difference.

```sh
write_answers $SCRATCH/fresh_answers && diff -r answers $SCRATCH/fresh_answers && echo fresh
```

Compare the code with answers written elsewhere, for example those of a model being changed: set `MODEL_ANSWERS_FOLDER` to the absolute path of their folder before `cargo test`.

The sizes, each with every priority list (a label twice or of no line included):

| File | Lines | Main labels | Clients | Restriction by e-mail |
|---|---|---|---|---|
| `three_main_labels.txt` | 1 to 3 | 3 | none | no |
| `two_clients_on_three_lines.txt` | 1 to 3 | 2 | 2 | no |
| `client_and_email_on_three_lines.txt` | 1 to 3 | 2 | 1 | yes |
| `every_restriction_on_two_lines.txt` | 1 to 2 | 2 | 2 | yes |

Left out for the size of the file: three lines with two clients and e-mail at once.

The columns of a row are separated by ` | `, the parts of a column by ` ; `, and `none` stands for an absent value:

- `work item | number | labels | client | created by e-mail | state`
- `configuration | lines | priority | verdict | main labels chosen | lines holding`. A line is its key, its main label, and the client and the origin it is restricted to. The verdict is `accepted`, or `refused` and the checks that refuse. The last two columns, only of an accepted configuration, give each answer followed by the numbers of the work items it is for: `ok` and the main label or the line key, or `err` and the reason.
- `end | number of configurations`

The model gives the client of a work item, where the code computes it (`client_of`): the test puts the work item in a project of that client. The model has two of the checks of `validate_floor_configuration`, the clash of lines and the priority; the others are not compared.
