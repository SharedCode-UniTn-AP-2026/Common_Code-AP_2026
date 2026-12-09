Main requests, translated from Italian.

1. Give a more concrete example of how the Admiralty uses `relayed`.

2. Is it necessary to include the clues in `relayed`? Do Main and Protocol require it, or was it only an idea?

3. How hard would it be to add the clues in the future?

4. How should we count `ExpireTurn` and too many letters: as a missed deadline, as rejected, or both?

5. Messages and letters are written at `DEBUG`, so a filter of `info` hides them. Do Main and Protocol give a level for them? 

6. Can the logs be written on a file? Who opens the file: the crate or the harness?

7. Now that `relayed` does not take the clues, can they still appear in the log through `Loggable::log`, which writes the `Debug` of the message?

8. How can we test `init_with` without opening a real file?

