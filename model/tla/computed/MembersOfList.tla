----------------------------- MODULE MembersOfList -----------------------------
(* The values of a list, whatever their order.                                 *)

\* The set of the values of a list.
\* @checking
Members(list) == {list[position] : position \in DOMAIN list}
================================================================================
