------------------------- MODULE DeclaredRulesOnTexts --------------------------
(* What the back end computes on texts, whose rule is not written in TLA+:     *)
(* only its name is given. A run of TLC puts a simple rule in its place, told  *)
(* in SmallWorld.tla.                                                          *)

\* Whether the pattern of a check, a regular expression, is found in a text.
\* @state_function
\* @code backend/crates/flow/src/compiled_checks.rs::CompiledChecks
CONSTANT PatternIsFoundIn(_, _)
================================================================================
