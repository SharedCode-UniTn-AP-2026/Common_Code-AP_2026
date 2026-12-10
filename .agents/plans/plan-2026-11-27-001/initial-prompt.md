Main requests, translated from Italian and edited for clarity.

1. Our group is in charge of logging in Rust. Analyze the documents and the code, and give us some ideas on how we can implement logging for the project. If you have questions, ask before going on.

2. We were thinking of implementing a trait for logging, so that we avoid a single function with too many parameters and each struct can be logged in its own way. Is it feasible? Give us an objective opinion, compare it with the issue, whose proposals are binding, and propose a version that takes the best of the ideas. If you have any doubt, ask.

3. Our idea is to use events for what happens at a specific moment, spans for what happened since the start of the round, and wide events for what happened since the start of the game. Does it make sense? Is it correct that the span collects the data of each round and the wide event prints it at the end?

4. In the trait-based design, isn't it inconvenient to pass all the data every time? Wouldn't it be enough to pass an object? Do we lose anything?

5. Tell us if we understood the design correctly: a Loggable trait implemented on the structs we want to log, so that people use our wrapper instead of writing tracing macros directly. Is it a good idea? Find the existing structs and give examples.

6. Now that we have discussed and revised the trait-based design, guide us step by step through its implementation.

7. Aren't we over-engineering the logging, or is it fine like this?
