-------------------------------- MODULE BackEnd --------------------------------
(* The whole back end: the floor configuration, the copy of GitLab and the     *)
(* sync runs, with everything computed from them, every way they change and    *)
(* what must always be true. Each is in the folder of its kind: state,         *)
(* computed, actions, invariants. TLC checks it on small worlds, all told in   *)
(* runs/.                                                                      *)
EXTENDS Actions, ServedFloor, InvariantsOfShape, InvariantsOfConfiguration, InvariantsOfCopyOfGitlab, InvariantsOfFloor, WhatEventuallyHappens
================================================================================
