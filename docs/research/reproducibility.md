# How can another agent check the analysis?

## Preserve the experiment

[Sandve and colleagues, rules 1–4](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1003285) discuss how to reconstruct computational results. Simtick writes the resolved plan and the planning questions before it runs any seed. A completed experiment stores the observed markets alongside the results, decisions, cost charges, versions and hashes. An exact seed alone would leave the output dependent on a particular generator.

There are three checks. `verify` compares the saved files with their recorded hashes. `replay` executes the same Rust calculation again on the saved inputs. [The Python tests](../../verification/oracle.py) use a different representation and method for selected small examples. The first two can agree even when an implementation bug is present. The third can share a mistaken economic assumption. Keep that distinction visible in a report.

For independent replication preserve the Git revision and lockfile alongside the run, especially when testing a modified build. The manifest identifies a package and generator version. It cannot identify every local source edit.

## Test the handoff

[Yang and colleagues (2024)](https://papers.nips.cc/paper_files/paper/2024/file/5a7c947568c1b1328ccc5230172e1e7c-Paper-Conference.pdf) studied interface design on software engineering tasks. We used their work as a reason to test a small, discoverable interface in this setting. It gives no estimate of a finance agent's accuracy.

Give a reviewer just the project path, the executable and the question. Ask them to identify the changed rule, recover one month's weights and costs, challenge the result on a different seed and repair a broken input using only CLI feedback. Record missed issues and false alarms. In the first trial a fresh agent reconstructed a stock sale, but its attempt to cite the manifest as evidence was rejected. The review command now lists acceptable citations and accepts the manifest. [CLI tests](../../tests/cli.rs) check this and several forms of damaged evidence.

## Test the checks

[Just and colleagues (2014)](https://homes.cs.washington.edu/~rjust/publ/mutants_real_faults_fse_2014.pdf) studied whether detecting small deliberate changes relates to detecting real defects. This motivates [targeted mutation testing](../../tests/README.md) alongside hand calculations and independent implementations. A clean mutation run says only that this test suite detected these particular changes.

For the market generator one mutation reversed the sign of phase growth. Checks on the stored random shocks alone still passed. A hand calculation now compares actual revenue with the intended growth path over every phase. [Lean proofs](../../verification/lean/README.md) answer a different question about exact arithmetic in cap feasibility and carbon costs.
