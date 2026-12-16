# Hand-checkable examples

A fixture is a small set of fixed inputs we can reuse. Keep each example with the question it tests, the expected answer, the arithmetic and a note about which mistake it would catch.

## Can the current build still read the last release?

[0.2.1](0.2.1) is a complete fictional search written by [ec197ad](https://github.com/drashtishah/simtick/tree/ec197adb8b9924023e3ce30fbf24444f43965742) using Rust 1.100.1 on Intel macOS. The public `search --example` declaration was shortened to the first phase, one month, seed 7 and one holdout history. The old executable assigned the IDs and drew the holdout. Keep the bytes fixed, including the old build records and review prompts. No user study was used.

The 40% cap gives squared opening weights of 0.16, 0.04, 0.04 and 0.04. The sum is 0.28 HHI units. The 30% cap gives 0.253333… so the second candidate wins. With a single seed, sample standard deviation is unknown. Run `cargo test --locked --test compatibility` to catch changes to the historical reader, serializer, ranking or arithmetic. This example covers one path per rule, not every possible cross-platform rounding difference.

A second 0.2.1 fixture uses `example carbon` with equal weights for two rally months on seeds 7 and 19. Each variant charges $50 per tonne, while each control charges zero. The return effect is negative. This exercises four market files and a nonzero standard error equal to the sample standard deviation divided by √2. Two histories suffice to test the arithmetic and cannot establish an economic conclusion.
