# Simtick

Simtick is a backtesting engine built in Rust for AI agents. It helps you and your agent test an investment idea and ask better questions before trying it on historical data.

Change one rule at a time. Run the original strategy and the new one through the same fictional markets. Compare returns after fees and trace the difference back to individual trades.

## Designed for AI agents

- **Plan a test.** `simtick capabilities` lists available commands. `simtick schema` shows which inputs the engine accepts.
- **Catch mistakes.** `simtick validate plan.json` flags a strategy comparison that changes more than one rule. Errors include a hint for fixing the problem.
- **Follow the evidence.** Results come back as JSON with suggested next commands. An agent can inspect a trade, replay a saved run or pick up where another agent left off.

## Run your first experiment

Install [Rust](https://rustup.rs/) and run these commands from the project folder in Bash.

```sh
cargo build --locked --release
./target/release/simtick example cap | ./target/release/simtick run -
```

This example tests whether limiting each stock to 40% spreads the money more evenly across four companies.

[Getting started](docs/guide.md) · [Agent workflow](src/cli/README.md) · [Model assumptions](docs/research/README.md)

[Why am I building Simtick?](https://youtu.be/xSt7gUmi-CI) · [YouTube playlist](https://www.youtube.com/playlist?list=PLNFjZcL79bDY)
