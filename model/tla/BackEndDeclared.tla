---------------------------- MODULE BackEndDeclared ----------------------------
(* What the back end computes on texts, whose rule is not written in TLA+: only *)
(* its name is given. A run of TLC puts a simple rule in its place, told in the *)
(* last section of BackEnd.tla.                                                 *)

\* The configuration rewritten the way this version of the program writes it; one written by this version stays as it is.
\* @state_function
\* @reads floorConfiguration
\* @code backend/crates/config/src/document_converted_to_this_version.rs::document_converted_to_this_version
CONSTANT ConvertedToThisVersion(_)

\* Whether the pattern of a check, a regular expression, is found in a text.
\* @state_function
\* @code backend/crates/flow/src/compiled_checks.rs::CompiledChecks
CONSTANT PatternIsFoundIn(_, _)
================================================================================
