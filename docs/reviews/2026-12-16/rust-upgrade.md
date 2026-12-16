# Rust 1.100.1 and saved experiments

16 December 2026. Can we change the compiler, reproduce earlier results and tell when the project requests a different version?

Starting at [e547611](https://github.com/drashtishah/simtick/tree/e54761164af04effb139dd8b7213f5e603f977c4), [75dd6ea](https://github.com/drashtishah/simtick/commit/75dd6ea8c27a05eb8217792a1498d01c230a7cd4) selected [Rust 1.100.1](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/) for local builds and GitHub. A change to the [toolchain file](../../../rust-toolchain.toml) alone triggers verification on main. [6d54449](https://github.com/drashtishah/simtick/commit/6d54449cd07f893ff051727f5aa1493d11f570f8) included that file in the [build fingerprint](../../../build.rs). The Rust 2024 edition, dependencies, financial formulas and saved JSON fields stayed the same.

## A small check

The compiler translates the source into an executable. The edition selects the language rules. A toolchain bundles the compiler, Cargo and tools such as rustfmt and Clippy.

Four fictional firms worth 24, 6, 6 and 6 million give the largest firm 24/42 of the uncapped portfolio. With a 40% cap the weights become 40%, 20%, 20% and 20%. The sum of their squares is 0.28 HHI units. Both compilers passed this flat-price test.

```sh
rustup show active-toolchain
rustc --version
cargo test --locked --test experiment static_prices_and_phase_boundaries
```

## Review and corrections

Two GPT-6.3 Astra reviewers independently examined the existing build and proposed configuration. An isolated `gemini-4-neon-medium` review read the three-file proposal, workflow, toolchain file, Cargo manifest, build script, calendar harness and interaction tests. Private studies were excluded. A third Astra review checked the subsequent fingerprint change.

- **Compiler selection.** A rustup [override](https://rust-lang.github.io/rustup/overrides.html) can take precedence. I reproduced this with `RUSTUP_TOOLCHAIN=stable`. The [setup guide](../../../README.md#run-your-first-experiment) prints the compiler version and uses the [rustup installation fallback](https://blog.rust-lang.org/2025/03/02/Rustup-1.28.0/). The digest reflects the requested toolchain. Actual overrides and compiler flags remain outside it.
- **Build identity.** One reviewer favored preserving the old digest for fee comparisons. Neon found that changing only the toolchain file could keep both the old digest and the clean Git revision. I reproduced this. The build script now uses one list for hashing, rebuilds and Git status.
- **Incremental rebuild.** In a disposable checkout, save `simtick capabilities`, add a comment to the toolchain file, rebuild and compare. Restore and rebuild once more. Only the edited build had a different digest and no revision. An independent SHA-256 calculation matched after I corrected my check to sort by path components, which changed the order of `search.rs` and `search/design.rs`.
- **Fees.** The compiler-only build could reuse a copy of a previous baseline. After the fingerprint fix, the same request returned `different_build` before writing a run. Run the original plan again with the upgraded build before comparing fees.

## Verification and limits

On Intel macOS, formatting, strict Clippy, 82 default Rust tests, separate release calibration and the [Python checks](../../../tests/README.md) passed. The [hosted run](https://github.com/drashtishah/simtick/actions/runs/49780470897) reports Linux, macOS and the calendar proof separately. Kani uses its own compiler for the proof.

The previous executable generated four public examples, a 25 basis point follow-up and a separate two-candidate search. All 255 compared responses matched byte for byte, including validation failure, regeneration, replay, inspection and search verification. All 191 reference files remained unchanged. Five fresh runs reproduced every market, portfolio and paired result. IDs, paths and build records can differ. An early debug check overlapped a rebuild that replaced the executable. Retesting a fixed copy and the finished release passed.

I timed `search --verify` on the same three runs before the fingerprint change. After two warm-up pairs, I alternated which release build ran first for 24 pairs. Median elapsed time was 32.70 ms with Rust 1.93.0 and 32.51 ms with Rust 1.100.1. The ranges overlapped. This short test includes process startup and file access. It gives no evidence of a meaningful speed change.

Repeat the [small replay check](naming-refactor.md#repeat-a-small-compatibility-check) with two executables on one machine. Simtick 0.2.0 archives still verify and regenerate. Exact replay needs their original executable because the saved planning text differs. An existing executable runs without the old compiler.
