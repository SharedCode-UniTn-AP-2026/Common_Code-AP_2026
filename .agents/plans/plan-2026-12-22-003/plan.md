# Plan: a false failure in `outcome`, and the checks a review found missing

A review ran the suite on a throwaway chart with planted bugs. It found one check that can fail a correct chart, and
bugs that no check notices.

## 1. False failure

`ranks_by_full_clues_held` leaves ship 5 parked beside an Island. In rare seas that cell is the only way through, so
ship 0 finds no route. Ship 5 returns to its corner, which never cuts the sea: the three neighbours of a corner are
clear water and touch each other.

## 2. Missing checks

- `outcome`: the Clues of all Islands leave one water cell, and declaring there wins (**Main 4.3**, **Main 10.5**).
  A sunk ship's view shows the count of the ranking.
- `view_for`, `apply`: hull strengths other than 3. `view_for`: no view for a ship outside the roster.
- `map`: footprints of one to three cells (**Main 10.2**).
- `validate`: a ship outside the roster is rejected; an Island nobody is moored at cannot answer `NoBerth`.
- `apply`: a berth is freed by leaving and by sinking; a repair never lowers a hull nor exceeds hull strength, and is
  reported.
- `advance_round`: visits told by an Island really happened and are private; after each round the spectator view embeds
  the ships' views and holds the reports of the round; a sunk ship sees nobody.
- `learn`: every clue of one call is kept, and an ally does not get them.

## 3. Left out, because a correct chart could fail

- Actions after a win: the spec does not say whether the Chart or the Admiralty stops them.
- Berth limits, repairs or histories that go missing: an Island may have any number of berths and offer no service.
- Generation that rarely succeeds: returning an error is legal.

## 4. Validation

Run on the throwaway chart: all planted bugs, the alternative readings of the spec, and long loops on the correct chart.
