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
| Variable | the floor configuration | the floor configurations, one per floor name |
| Actions | save a configuration | create a floor; save the configuration of a floor; delete a floor |
| State functions | read the one configuration | each takes a floor |
| Invariants about one configuration | hold for the one | hold for each, unchanged |
| New invariant | | no two floors have the same name |
| Routes | `/api/floor-configuration`, `/api/floor` | `/api/floors/{name}/configuration`, `/api/floors/{name}` |

The configuration stays one aggregate, saved and checked whole; there are now several of them. Its checks and the
functions that say where a work item is do not change.

**To decide before any code: the copy of GitLab (the synced floor).**

- *One shared copy, several floors over it.* Each floor is a view of the same work items under its own rules. One
  sync, which reads the union of what the floors ask for; the GitLab scope of a floor becomes a filter on the copy.
  This is the option that gives two views of the same projects.
- *One copy per floor.* Floors are fully independent, each with its own scope, sync and token. Simpler to reason
  about and to keep apart; a work item read by two floors is stored twice.

The choice depends on the need: several views of the same projects, or separate floors for teams or customers that
must not see each other.

**Also to decide.**

- What the page opens on when there are several floors, and how a floor is chosen.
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
