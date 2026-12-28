------------------------------ MODULE WorkingTime ------------------------------
(* The working time between two moments.                                       *)
EXTENDS Naturals

\* A day has 1440 minutes.
\* @checking
MinutesPerDay == 24 * 60

\* The working time between two moments, weekends left out, zero when the second is not after the first. It is in minutes here, where the code counts days and parts of a day.
\* @code backend/crates/domain/src/computed/working_time.rs::working_days_between
WorkingMinutesBetween(from, to) ==
    LET workingMinutesBefore(moment) ==
            LET day == moment \div MinutesPerDay
                dayOfWeek == day % 7
            IN  (day \div 7) * 5 * MinutesPerDay
                    + (IF dayOfWeek < 5
                       THEN dayOfWeek * MinutesPerDay + (moment % MinutesPerDay)
                       ELSE 5 * MinutesPerDay)
    IN  IF to <= from THEN 0 ELSE workingMinutesBefore(to) - workingMinutesBefore(from)
================================================================================
