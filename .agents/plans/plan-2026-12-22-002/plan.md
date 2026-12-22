# Plan: `AllSunk` and rankings in the `outcome` check

Follows plan-2026-12-22-001, which left these out. Today `outcome` only covers a game where everyone holds.

1. `ends_when_every_ship_has_sunk`: the six ships sink on rocks, highest id first. No outcome before the last one;
   then `Outcome::AllSunk` at once, ranked by id, with the round each sank in (**Main 6.6**, **Protocol 8**).
2. `ranks_by_full_clues_held`: one ship collects the full clue of both islands; one is sent one of them twice and is
   then sunk by a rival; one is sent a true clue nobody issued. At the round cap the ranking must count each issued
   clue once, whether earned, sent or inherited, ignore the invented one, and keep the sunk ship on the count it had.
3. `all.rs`: `outcome` runs after `advance_round`, whose reports it now reads.
4. Run on the throwaway chart of the previous plan, with ranking bugs planted. Write `result.md`. No commit.

The winning `Declare` stays in `apply`, which already checks it.
