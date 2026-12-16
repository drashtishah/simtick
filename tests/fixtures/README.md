# Hand-checkable examples

A fixture is a small set of fixed inputs we can reuse. Keep each example with the question it tests, the expected answer, the arithmetic and a note about which mistake it would catch.

## Can the current build still read the last release?

[0.2.1](0.2.1) is a complete fictional search written by [ec197ad](https://github.com/drashtishah/simtick/tree/ec197adb8b9924023e3ce30fbf24444f43965742) using Rust 1.100.1 on Intel macOS. The public `search --example` declaration was shortened to the first phase, one month, seed 7 and one holdout history. The old executable assigned the IDs and drew the holdout. Keep the bytes fixed, including the old build records and review prompts. No user study was used.

The 40% cap gives squared opening weights of 0.16, 0.04, 0.04 and 0.04. The sum is 0.28 HHI units. The 30% cap gives 0.253333… so the second candidate wins. With a single seed, sample standard deviation is unknown. Run `cargo test --locked --test compatibility` to catch changes to the historical reader, serializer, ranking or arithmetic. This example covers one path per rule, not every possible cross-platform rounding difference.

A second 0.2.1 fixture uses `example carbon` with equal weights for two rally months on seeds 7 and 19. Each variant charges $50 per tonne, while each control charges zero. The return effect is negative. This exercises four market files and a nonzero standard error equal to the sample standard deviation divided by √2. Two histories suffice to test the arithmetic and cannot establish an economic conclusion.

## Can we still follow a reproduction back to its source?

The [0.3.0 project](0.3.0) holds one reproduction made by [b4f6d58](https://github.com/drashtishah/simtick/tree/b4f6d583e0218d4ecd139276208b4a185e56297c) on Intel macOS using the public 0.2.1 search above. Its first candidate held the largest stock at 40% for one month. The primary measure is 0.28 HHI for that portfolio. The same saved seed and rules give a difference of zero HHI units between the two builds. The test follows the recorded source, verifies the files and compares the portfolios. It cannot establish how a newly sampled market would behave.

```sh
cargo test --locked --test compatibility reproduction_from_030
```
