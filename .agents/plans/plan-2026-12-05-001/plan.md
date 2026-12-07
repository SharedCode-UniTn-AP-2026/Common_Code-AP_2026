# Plan: complete the `logging` crate (issue #101)

1. Add `init_with`, to write the logs on a file.
2. Replace `details` with filterable `Fields`; make `dir` optional.
3. Add `error`, `warn`, `info` and `trace`.
4. Add `relayed` for forwarded letters, without clues.
5. Add `GameScope`, `RoundScope` and `ShipRound`. `rejected`, `deadline_missed`
   and `sunk` count and log in one call. Summaries hold counters only.
6. Document the crate in `lib.rs`.


