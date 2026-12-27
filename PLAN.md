# Plan

What is decided to be built and is not built yet. Each entry is stated on the model (`model/model.toml`) first:
what changes among the variables, actions, state functions and invariants, then the code that follows.

## Several floors in one instance

Asked on 2026-12-27. Not started.

**Today.** One instance holds one floor configuration in force, so one floor. That floor may read several GitLab
groups and projects and hold several factories, but there cannot be two independent floors, two views of the same
work items, or a floor per customer kept apart from the others.

**The change, on the model.**

| Element | Today | With several floors |
|---|---|---|
| Variables | the floor configuration, the synced floor, the last reading, the sync runs | the same four, one of each per floor name |
| Actions | save a configuration | create a floor; save the configuration of a floor; delete a floor |
| State functions | read the one configuration | each takes a floor |
| Invariants about one configuration | hold for the one | hold for each, unchanged |
| New invariant | | no two floors have the same name |
| Routes | `/api/floor-configuration`, `/api/floor` | `/api/floors/{name}/configuration`, `/api/floors/{name}` |

The configuration stays one aggregate, saved and checked whole; there are now several of them. Its checks and the
functions that say where a work item is do not change.

**Decided on 2026-12-27: separate floors.** Each floor has its own copy of GitLab, with its own scope, sync and
token; floors are fully independent, and a work item read by two floors is stored twice. The page has a switch to
go from one floor to another.

**Also to decide.**

- What the page opens on when there are several floors (a floor is chosen with the switch).
- What happens to the stored configuration and its history when this version first starts: it becomes the
  configuration of one floor, whose name must be given.
- Whether `factory.yaml` holds one floor or several.

**Order when started.** The model file and the TLA+ model first, with the new invariant; then the store and the
routes; then the front end.

## The configuration has one address

Asked on 2026-12-27. Not decided.

Today the configuration is read at `/api/floor-configuration` (checked, for drawing) and both read and saved at
`/api/floor-configuration/written` (as written, for the editor). On the model there is one variable and one state
function of it, its faults, which gives: `GET` and `PUT /api/floor-configuration` for the configuration as written,
and `GET /api/floor-configuration/faults`. To check first: where the front end uses the checked form. If several
floors are built, this is done as part of it.
