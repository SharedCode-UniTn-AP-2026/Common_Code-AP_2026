# Initial prompt

> /egm:egm-review-loop /rust-skills /ponytail Update and clean up the conformance suite suite tests (src/conformance/src/chart/conformance).
>
> * Helpers functions that are used only once should be only inside that file and not scattered around multiple files.
> * Each test should test only one method of `Chart` if it makes sense to test it
> * Test and function scope should be small in size, so that it can be easy to reason about

Follow-up:

> just read it, if you need to create to create files just generate a .patch file and i'll apply it myself
