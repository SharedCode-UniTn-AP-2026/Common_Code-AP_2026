# Plan

1. Inspect rust-doc comments and current diffs under `src/messages`, identifying already-documented items only.
2. Refine existing comments without changing their subject or meaning; use a consistent title, explanation, inputs, and returns structure where relevant, and include documented panics, variants, fields, and trait requirements when supported by the code.
3. Do not add rust-doc comments to previously undocumented items, change behavior, or fix compiler/documentation errors.
4. Validate formatting and review the final diff, then record changes and validation in `result.md`.
