----------------------- MODULE PartsOfFloorConfiguration -----------------------
(* What a floor configuration is made of, as the owner writes it: it can still *)
(* have faults, which ChecksOfConfiguration.tla tells. Something left out or   *)
(* blank is `None`. The path of a group or project of GitLab is the list of    *)
(* the names in it.                                                            *)
EXTENDS Naturals, Sequences

CONSTANT
    ClientKeys              \* The clients the owner can write in a configuration, by their key.

CONSTANTS
    Texts,                  \* Every name, key and other text the owner can write.
    Labels                  \* Every label of GitLab.

\* A run gives each of these two a value of its own, equal to nothing else.
CONSTANTS
    None,                   \* Stands for something absent.
    AllLines                \* What a check applies to when it is for every line, in place of the key of one; no line may have it as its key.

--------------------------------------------------------------------------------
(* A line *)

\* The restriction of a line: the client and the origin (by e-mail or not) of the work items it takes, none for any.
\* @code backend/crates/domain/src/aggregates/floor_configuration/line_only.rs::LineOnly
LineOnly == [client : ClientKeys \cup {None}, byEmail : {"true", "false", None}]

\* One stage of a line: the label that puts a work item there, how many can be worked on at once, the days expected, and what a work item must have. The days are whole numbers here.
\* @code backend/crates/domain/src/aggregates/floor_configuration/step.rs::Step
\* @code backend/crates/domain/src/aggregates/floor_configuration/step_requirement.rs::StepRequirement
Step ==
    [name : Texts \cup {None},
     label : Labels \cup {None},
     placeCount : Nat,
     expectedDays : Nat,
     requires : SUBSET {"merge_request", "reviewer"}]

\* The tank before the first step, where the work items not started wait; its capacity may be left out.
\* @code backend/crates/domain/src/aggregates/floor_configuration/storage.rs::Storage
Storage ==
    [name : Texts \cup {None},
     label : Labels \cup {None},
     capacity : Nat \cup {None},
     priorityPrefix : Texts]

\* A tank beside a line for its work items set aside, to be handled later.
\* @code backend/crates/domain/src/aggregates/floor_configuration/parked_tank.rs::ParkedTank
ParkedTank == [name : Texts \cup {None}, label : Labels \cup {None}]

\* A way out of a line that is not its last step.
\* @code backend/crates/domain/src/aggregates/floor_configuration/exit.rs::Exit
Exit == [name : Texts \cup {None}, label : Labels \cup {None}]

\* A line of the floor. It feeds the line whose key it gives, or it ends when it feeds none; its key is that of no other line. Left out here: the name of its final state.
\* @code backend/crates/domain/src/aggregates/floor_configuration/line.rs::Line
\* @code backend/crates/domain/src/aggregates/floor_configuration/shipping.rs::Shipping
Line ==
    [key : Texts,
     name : Texts,
     factoryName : Texts \cup {None},
     mainLabel : Labels \cup {None},
     only : LineOnly,
     steps : Seq(Step),
     storage : Storage \cup {None},
     parkedTanks : Seq(ParkedTank),
     exits : Seq(Exit),
     feeds : Texts \cup {None},
     shipsBy : {"rocket", "train", None},
     group : Texts \cup {None}]

--------------------------------------------------------------------------------
(* What stands around the lines *)

\* A factory of the floor: its name, the zone it stands in, for example B2, and the way its lines run.
\* @code backend/crates/domain/src/aggregates/floor_configuration/factory.rs::Factory
\* @code backend/crates/domain/src/aggregates/floor_configuration/factory_flow.rs::FactoryFlow
Factory ==
    [name : Texts \cup {None},
     zone : Texts \cup {None},
     flows : {"right", "down", "up"}]

\* A client the work is done for, told by a label on its work items or by the projects they are in.
\* @code backend/crates/domain/src/aggregates/floor_configuration/client.rs::Client
Client ==
    [key : ClientKeys,
     name : Texts,
     label : Labels \cup {None},
     projects : SUBSET Seq(Texts)]

\* A requirement on work items, a pattern to find in their title or description, for all lines or for the line whose key it gives.
\* @code backend/crates/domain/src/aggregates/floor_configuration/check.rs::Check
Check == [name : Texts, appliesTo : Texts \cup {AllLines}, pattern : Texts]

\* A group, read with its subgroups, or a project of GitLab, by its full path.
\* @code backend/crates/domain/src/aggregates/floor_configuration/gitlab_scope_part.rs::GitlabScopePart
GitlabScopePart == [kind : {"group", "project"}, path : Seq(Texts)]

\* What is read from GitLab: whole groups, and projects one by one.
\* @code backend/crates/domain/src/aggregates/floor_configuration/gitlab_scope.rs::GitlabScope
GitlabScope == [groups : Seq(Seq(Texts)), projects : Seq(Seq(Texts))]

--------------------------------------------------------------------------------
(* The whole *)

\* The whole configuration of the floor; no ore is shown when no factory is given for it.
\* @code backend/crates/domain/src/aggregates/floor_configuration.rs::FloorConfiguration
\* @code backend/crates/domain/src/aggregates/floor_configuration/feature_source.rs::FeatureSource
\* @code backend/crates/domain/src/aggregates/floor_configuration/feature_source_kind.rs::FeatureSourceKind
FloorConfiguration ==
    [gitlab : GitlabScope,
     featureSource : {"epic", "label_prefix", "parent"},
     factories : Seq(Factory),
     lines : Seq(Line),
     mainLabelPriority : Seq(Labels),
     checks : Seq(Check),
     clients : Seq(Client),
     oreFactoryName : Texts \cup {None}]
================================================================================
