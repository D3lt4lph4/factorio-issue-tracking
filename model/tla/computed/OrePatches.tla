------------------------------ MODULE OrePatches -------------------------------
(* The ore.                                                                    *)
EXTENDS PlaceOfWorkItem

\* The name of the patch a work item lies in: the subgroup or project directly inside the deepest group read that contains its project, or the whole path when none does.
\* @code backend/crates/domain/src/computed/ore_patches.rs::patch_name
NameOfPatch(workItem) ==
    LET path == workItem.projectPath
        depths == {Len(groupPath) : groupPath \in
            {anyPath \in Members(floorConfiguration.gitlab.groups) : PathContains(anyPath, path)}}
        greatestDepth == CHOOSE depth \in depths : \A otherDepth \in depths : otherDepth <= depth
    IN  IF depths = {} THEN path ELSE <<path[greatestDepth + 1]>>

\* The open work items no line holds, each with the reason, grouped by where their projects are. There is none when no ore is shown.
\* @code backend/crates/domain/src/computed/ore_patches.rs::ore_patches
\* @code backend/crates/domain/src/computed/ore_patches/ore_work_item.rs::ore_work_item
OrePatches ==
    LET ore == {workItem \in WorkItems : IsOre(floorConfiguration, WorkItemWithClient(workItem))}
        oreWorkItem(workItem) ==
            [workItem |-> workItem,
             noLineReason |-> NoLineReason(floorConfiguration, WorkItemWithClient(workItem))]
        patch(patchName) ==
            [name |-> patchName,
             oreWorkItems |-> {oreWorkItem(workItem) : workItem \in
                {anyWorkItem \in ore : NameOfPatch(anyWorkItem) = patchName}}]
    IN  IF floorConfiguration.oreFactoryName = None
        THEN {}
        ELSE {patch(patchName) : patchName \in {NameOfPatch(workItem) : workItem \in ore}}
================================================================================
