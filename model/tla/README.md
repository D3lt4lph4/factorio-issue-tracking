# The model

The model is `BackEnd.tla`, one description of the whole back end. It only puts together its parts, each in the folder of its kind:

```
BackEnd.tla
actors/       who does the actions and reads what is served
state/        what is kept, and the shapes it is made of
computed/     what is worked out from the state
actions/      the ways the state changes
invariants/   what must always be true, and what must happen sooner or later
actions_in_steps/   not the model: the same actions the way a program performs them, a look and later a change, to check what makes them safe
runs/         not the model: the small world TLC tries, the runs, and the answers written out for the Rust tests
```

`actions/` is cut into areas. An area is a group of aggregates that some action changes together, and every action belongs to exactly one:

| File of `actions/` | Variables | Actions |
|---|---|---|
| `ActionsOnFloorConfiguration.tla` | `floorConfiguration` | `ImportFirstConfiguration`, `SaveConfiguration` |
| `ActionsOnCopyOfGitlab.tla` | `syncedWorkItems`, `features`, `lastReadingsOfGitlab` | `SaveSyncedWorkItem`, `SaveOpenFeatures`, `NoteReadingOfGitlab`, `FillWithSampleWorkItems` |
| `ActionsOnSyncRuns.tla` | `syncRuns` | `StartSyncRun`, `EndSyncRun`, `FailInterruptedSyncRuns` |

`actions/Actions.tla` puts the areas together: how the state starts (`Init`), every way it changes (`Next`) and `Spec`.

The files use one another in this direction only, `computed/` also within itself:

```
runs  ->  actions_in_steps  ->  BackEnd  ->  actions, invariants  ->  computed  ->  state
```

`actors/Actors.tla` stands apart: only `BackEnd` uses it, and it uses nothing.

A variable is one aggregate, or a collection of aggregates of one kind. An aggregate is what is loaded and saved as one, and each action replaces whole aggregates:

| Variable | Its aggregate |
|---|---|
| `floorConfiguration` | the one `FloorConfiguration` in force, or none |
| `syncedWorkItems` | a `SyncedWorkItem`: a work item with its label changes, its merge requests and its feature memberships |
| `features` | a `Feature` |
| `lastReadingsOfGitlab` | a `LastReadingOfGitlab` |
| `syncRuns` | a `SyncRun` |

Saving a work item read from GitLab replaces several aggregates in one transaction: its `SyncedWorkItem` and the features it names. A merge request linked to several work items is held by each of them, as it was when that work item was last read: saving one changes no other, and two copies can differ until both are read again. `computed/SyncedFloor.tla` gives everything copied from GitLab as flat lists, which the rules of the floor read.

`computed/DeclaredRulesOnTexts.tla` holds the one rule that is not written in TLA+, the finding of a pattern in a text.

# Decisions

- **A read may mix two moments** (the owner, 2026-12-29). The model treats a read as instantaneous. The code does not, on purpose: the floor is loaded in six queries, the configuration in force first, and the page asks for the latest sync run and for the last one that succeeded in two requests, each query seeing the state of its own moment, so a display can show a work item as it was with a label change that came after. It is right again at the next refresh, and nothing is saved from it. Decided for these two displays; a read whose answer feeds a save is another question.
- **A stored configuration with a fault stops the program at its start** (the owner). `ConfigurationInForceHasNoFault` holds because every action that saves a configuration checks it first. One written from outside, by hand or by an earlier version with weaker checks, is excluded by the assumption `StoredConfigurationPassesTheChecks` of `state/Variables.tla`, which the start makes a fact: it refuses, names the faults and tells how to repair the row. It can no longer be repaired on the page.
- **The program keeps no copy of the configuration in force**: each request loads the stored one and checks it. A sync run keeps the one it started with, to its end, whatever the owner saves meanwhile; the next run takes the new one.
- **An interrupted sync run is marked as failed when a sync is asked for**, not only when the program starts. A sync run noted as running is interrupted when the program is not performing it. The variables hold what is stored, so the model does not say who performs a sync run: in `ActionsOnSyncRuns.tla` any running one can be marked as failed at any time, which is more than the program does, and what TLC finds true of it is true of the program. `FailInterruptedSyncRunsInSteps.tla` holds what the program knows in its memory, and the guard.
- **One copy of the program** (the owner). Four guards are covered by a lock taken at the start in place of a check each: see "The actions in steps".

# The runs of TLC

Run from this folder, in Git Bash. TLC leaves its files in the scratch folder, none here. The tools find a module of a sub-folder only when `TLA-Library` lists that folder; on Windows the separator is `;`.

```sh
SCRATCH=F:/Projects/code-maintainability/scratch/tlc
mkdir -p $SCRATCH/tmp
LIBRARY=".;actors;state;computed;actions;invariants;actions_in_steps;runs"
TLA="timeout 600 java -Djava.io.tmpdir=$SCRATCH/tmp -XX:+UseParallelGC -DTLA-Library=$LIBRARY -cp F:/Tools/tla/tla2tools.jar"
```

The TLA+ extension of VS Code needs the same list, with the absolute path of each folder: put `-DTLA-Library=<folder>;<folder>;...` in its setting for the Java options (`tlaplus.java.options`).

TLC starts on `runs/SmallWorld.tla`, which extends `BackEnd.tla`: a run can only put in the place of the model what the module it starts on knows, and so nothing of the runs is in the model.

Every module is well written. The parser wants the name of a module without its folder. Expected: `well written` for each. The parser ends without a failure even when it finds an error, so its text is searched.

```sh
for MODULE in $(find . -name '*.tla' -printf '%f\n'); do $TLA tla2sany.SANY $MODULE | grep -i -A 5 -e error || echo "$MODULE: well written"; done
```

Every invariant is kept, each run on another small world. Expected: `No error has been found` for each.

```sh
for WORLD in every_fault every_restriction every_place every_action; do
  $TLA tlc2.TLC -workers auto -metadir $SCRATCH/BackEnd_$WORLD -config runs/BackEnd_$WORLD.cfg runs/SmallWorld.tla \
    | grep -E "No error|^Error|distinct states found, 0|^Finished in"
done
```

| Run | Its small world | Invariants | Distinct states | Duration on 8 cores |
|---|---|---|---|---|
| `every_fault` | 10,129 configurations, 334 of them sound: factories, feeds, labels within a line, names of things, main labels and priority, each with its faults | the shape, and those of the configuration | 335 | about 30 s |
| `every_restriction` | 43,218 configurations of one to three lines with two main labels, every restriction and every priority, 14,574 of them sound; one work item with every value of what decides its line | the shape, and those of the floor | 728,701 | about 1 min 15 s |
| `every_place` | 4 configurations of two lines, the first with two steps, a storage, a parked tank and an exit; three work items | the shape, those of the floor, and that everything computed has a value | 10,709 | about 35 s |
| `every_action` | 5 configurations, two work items read again and again, two made-up floors, two sync runs, in any order | all | 102,607 | about 40 s |

About 20 seconds of each run go to building the worlds, those of the other runs too.

The check finds the fault the code once had, a save that compares a line only with the one before it. Expected: `Invariant AtMostOneLine is violated`, with three lines.

```sh
$TLA tlc2.TLC -workers 1 -metadir $SCRATCH/BackEnd_neighbours_only -config runs/BackEnd_neighbours_only.cfg runs/SmallWorld.tla | grep -E "violated|^Finished in"
```

## The actions in steps

An action of the model looks and changes in one instant. A program looks, and changes later. Each module of `actions_in_steps/` tells one action so, with two callers that can come between each other, and the guard that makes it safe. With the guard TLC finds no error; without it, it must find one.

Expected: `No error` for each `with_guard` and for `every_sync_run_ends`, `violated` for each other. One worker, so that the counterexample is always the same.

```sh
for ACTION in StartSyncRun EndSyncRun FailInterruptedSyncRuns ImportFirstConfiguration SaveSyncedWorkItem SaveOpenFeatures NoteReadingOfGitlab FillWithSampleWorkItems; do
  for RUN in runs/${ACTION}InSteps_*.cfg; do
    echo "$RUN"
    $TLA tlc2.TLC -workers 1 -metadir $SCRATCH/$(basename $RUN .cfg) -config $RUN runs/SmallWorldOf${ACTION}InSteps.tla \
      | grep -E "No error|violated|distinct states found, 0"
  done
done
```

Each run takes about 5 seconds. To see a counterexample, take away the last `grep`.

| Action | The guard | Distinct states with it | Without it TLC finds | What realises the guard in the code |
|---|---|---|---|---|
| `StartSyncRun` | no sync run is running | 189 | two sync runs running: `AtMostOneSyncRunRunning` | the unique index `sync_run_one_running` |
| `EndSyncRun` | the sync run of the caller is still running | 254 | a sync run marked as failed becomes succeeded | the update itself, which finds only a running sync run |
| `FailInterruptedSyncRuns` | the program performs no sync run | 104 | the sync run a program has just started marked as failed: `PerformedSyncRunIsRunning` | a lock in the memory of the program, held from the look until the new sync run is performed |
| `ImportFirstConfiguration` | no configuration was ever saved | 16 | a late import replaces the configuration in force | covered: only one copy of the program runs |
| `SaveSyncedWorkItem` | the sync run of the caller is still running | 924 | a work item saved for a failed sync run | covered: only one copy of the program runs |
| `SaveOpenFeatures` | the same | 1,560 | the open features saved for a failed sync run | covered: only one copy of the program runs |
| `NoteReadingOfGitlab` | the same | 900 | a reading noted for a failed sync run | covered: only one copy of the program runs |
| `FillWithSampleWorkItems` | no work item is stored | 81 | made-up work items beside those of GitLab | the look and the save in one transaction, which first locks the table `work_item` |

`FillWithSampleWorkItemsInSteps_one_by_one` has the guard and must fail too: it saves the made-up work items in one transaction each, as the code once did, and a program that stops after the first leaves a part of the floor for good.

**Covered** says that nothing in the code checks the guard, because what would break it needs a second copy of the program. In each of the four counterexamples that is one step: another program, which does not perform the running sync run, marks it as failed (`FailInterruptedSyncRuns`), or imports its own first configuration. The assumption `OnlyOneCopyRuns` of `state/Variables.tla` excludes it, and the program makes it a fact: before it touches the database it takes a lock there, a second copy that finds it taken stops, and a program that loses it stops too. It looks at its lock every second: between losing it and seeing so, nothing covers these four guards.

`SaveConfiguration` is not told in steps; a line `@one_step` above it says why.

`EndSyncRun` was covered too, until an end came to be recorded again when the database does not answer: the first try can have been kept, so the program itself records twice. Its guard is now in the update.

What no run of these tries: more than two callers, a caller that acts twice, and a third sync run.

## Every sync run ends

`EverySyncRunEnds` (`invariants/WhatEventuallyHappens.tla`) says what must happen sooner or later: a sync run that starts ends one day. It is no invariant, since no single moment breaks it, and it is only true of a program that keeps going. Two more runs of `FailInterruptedSyncRunsInSteps`, where an end can stay unrecorded (`LeaveUnended`), show it; the loop above runs them too:

| Run | What is promised | Expected |
|---|---|---|
| `every_sync_run_ends` | the program performs no sync run for ever, and somebody asks for a sync again one day, or starts the program again | `No error`, 104 states |
| `nothing_fails_it` | only the first, and asking for a sync marks no sync run as failed, as the program once was | `Temporal properties were violated`: a sync run starts, its end is not recorded, and nothing changes any more |

What is promised is written as fairness (`WF_`) in `runs/SmallWorldOfFailInterruptedSyncRunsInSteps.tla`. That an end is always recorded is not promised: that is the point.

## What the runs leave out

What a run puts in the place of the model, told in `runs/SmallWorld.tla`: a few numbers, texts and labels for all of them; a few configurations and readings of GitLab for all of them; for the rule of `DeclaredRulesOnTexts.tla`, a stand-in. Every other line of the model is run as it is written.

What no run tries: more than three lines, two factories, two clients, three work items or two sync runs; two steps in more than one line; more than one group and one project; two lines with the same key; a pattern that is more than a whole text.

# The code gives the answers of the model

`runs/AnswersOfLineOfWorkItem.tla` makes TLC write out what the rules of `computed/LineOfWorkItem.tla`, those `BackEnd.tla` uses, answer for every configuration of four small sizes, sound or not, and for every work item. The files are in `runs/answers/`, and three tests of `backend/crates/domain/src/test_model_answers.rs` ask the code the same questions; they need no Java.

Compare, from `backend/`:

```sh
cargo test -p factory-domain --lib test_model_answers -- --nocapture
```

After a change of `LineOfWorkItem.tla`, write the answers again, from this folder, with `SCRATCH`, `LIBRARY` and `TLA` set as above. Expected: one `end` row for each size.

```sh
write_answers() {
  mkdir -p "$1"
  for SIZE in three_main_labels two_clients_on_three_lines client_and_email_on_three_lines every_restriction_on_two_lines; do
    $TLA tlc2.TLC -workers 1 -metadir $SCRATCH/AnswersOfLineOfWorkItem -config runs/AnswersOfLineOfWorkItem_$SIZE.cfg runs/AnswersOfLineOfWorkItem.tla \
      | sed -n -e 's/\r$//' -e 's/^"\(.*\)"$/\1/p' > "$1/$SIZE.txt"
    tail -n 1 "$1/$SIZE.txt"
  done
}
write_answers runs/answers
```

Check that the committed answers are those of the model as it stands. Expected: `fresh`, and no difference.

```sh
write_answers $SCRATCH/fresh_answers && diff -r runs/answers $SCRATCH/fresh_answers && echo fresh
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

The model gives the client of a work item, where the code computes it (`client_of`): the test puts the work item in a project of that client. The answers are about two of the checks of `validate_floor_configuration`, the clash of lines and the priority; the others are not compared.
