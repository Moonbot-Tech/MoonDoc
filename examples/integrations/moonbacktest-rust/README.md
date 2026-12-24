# MoonBacktest in Rust

Run two MoonStrike settings against the same four trades. The example loads a local MoonBacktest library, sends [strategy text](strike.txt) and reads the deals and chart events. It needs no exchange keys, running core or network connection for the calculation.

## Run the comparison

Use Rust 1.88 or later with Cargo and a 64-bit **x86-64** MoonBacktest library supporting [strategy text, run flag 8](../../../reference/moonbacktest.md#strategy-payload). [Download and verify the library](../../../reference/moonbacktest.md#obtain-the-library) before loading it. Pass its path as the first argument. The example loads native code from that path and does not download software.

From the MoonDoc repository root, change to `examples/integrations/moonbacktest-rust`. Run the command for your platform.

**Windows (PowerShell)**

```powershell
cargo run --locked -- C:\MoonBacktest\MoonBacktest.dll
```

**Linux (glibc)**

```sh
cargo run --locked -- ./libMoonBacktest.so
```

The first build fetches the crates listed in `Cargo.lock`. The included tape moves from 100 to 90, then to 89 and back to 100 within 350 ms. This test fixes the seed, clock phase and trade delay, isolates the depth threshold from unrelated filters and sets trading fees to zero.

| Depth | Expected result |
| --- | --- |
| 5% | One deal. The signal sets key 5. The purchase notification sets key 8. |
| 12% | No deal. The fall is too small to qualify. |

The second request changes only `MStrikeDepth` and uses `History::Reuse`. It starts again with the initial balance and fresh order state. The program exits with an error if the deal counts or the key sequence differ. A note about modeled bid and ask is expected because the demo supplies only trades. The included strategy is a test fixture with automatic buying enabled. Keep it in the calculator.

## Run your own recording

```text
cargo run --locked -- LIB STRATEGIES BIN VENUE SYMBOL FROM_US TO_US OFFSET_MIN
```

For example, given a recording covering this UTC interval and a UTF-8 Moonbot export with checked strategies, run the following from this directory.

```sh
cargo run --locked -- ./libMoonBacktest.so ./strategies.txt ./ETH.bin Binance ETHUSDT 1700000000000000 1700003600000000 0
```

- `FROM_US` and `TO_US` are UTC Unix **microseconds**. The end is exclusive. Set `OFFSET_MIN` to the recording machine's offset east of UTC in minutes. Use zero for exchange archives converted in UTC. The CLI also uses this offset for strategy schedules.
- The example runs one spot market with 1,000 account units, zero fees, a 0.01 price step, a 0.001 quantity step and minimum quantity, and a minimum notional of 1. **Adjust the market and account settings in [main.rs](src/main.rs) before evaluating performance.** Passing a symbol alone cannot supply exchange rules or account fees.
- The CLI starts trading at the beginning of the interval. For indicator warmup, include earlier history and set `warmup_us` and the segment start before `start_us`. Supply background markets or auxiliary series when required. Read the notes for missing inputs or ignored fields.
- File runs use randomized timing. The CLI prints the summary, up to five deals and five key events, and all notes. The returned report contains the complete deal and event lists.

## Reuse the client

The file command accepts a Moonbot `.bin`. For raw trades or a [MoonTerminal report chart](../../../reference/moonbacktest.md#from-a-moonterminal-report), use the library target. The four-trade demo already builds `Source::Trades(&ticks)`.

To try a futures market with a second series, change the market's `flags: 8` to `flags: 10` (futures and in-place amendments). In [main.rs](src/main.rs) replace the line starting with `let (first_id, first)` with this block and run the demo without file arguments. The two illustrative mark prices use UTC milliseconds. The segment bounds use UTC microseconds.

```rust
let marks = [(ms, 100.0_f32), (ms + 320.0, 99.5)];
let sources = [source, Source::Prices(&marks)];
let segments = [
    Segment { tape_id: 101, market: 0, source: 0, role: 0, offset_minutes: 0,
              begin_us: settings.warmup_us, end_us: settings.end_us },
    Segment { tape_id: 102, market: 0, source: 1, role: 3, offset_minutes: 0,
              begin_us: settings.warmup_us, end_us: settings.end_us },
];
settings.segments = &segments;
let (first_id, first) = run(&mut session, History::Sources(&sources), &settings)?;
```

For your own data replace both arrays with recorded rows and adjust the interval. With trades alone, keep just the first source and segment. The sample client handles one strategy set per Start. It sends inline data or reuses history and reads 124-byte deals. To use [local file paths](../../../reference/moonbacktest.md#large-histories-on-disk) or [optional deal fields](../../../reference/moonbacktest.md#optional-deal-fields), extend the corresponding encoder or decoder first. [Five-minute history](../../../reference/moonbacktest.md#five-minute-history) and [batches](../../../reference/moonbacktest.md#compare-variants-in-one-run) require additional encoding and, for a batch, a different result decoder.

The library target can be added as a Cargo path dependency named `moonbacktest`. [Session](src/lib.rs) owns the native context and closes it before unloading the library. Create it on a worker thread, call `start`, then `poll` until completion. After `stop`, keep polling for the final outcome. The console polling loop belongs to the example.

[Settings](src/input.rs) accepts `Strategies::Text` or `Strategies::MoonProto`. The latter takes the bytes from `snapshot.backtest_strategies(&rows)` directly, including both length prefixes. Set `active_ids` explicitly for that input. The text input uses checked strategies when `active_ids` is empty. For a portfolio, include all markets and segments in one request.

[Report](src/output.rs) owns the decoded data, so it remains valid across subsequent calls. Follow an event's `cause` to another event's `id` in the same run. Use the [ABI reference](../../../reference/moonbacktest.md#read-a-completed-run) to interpret event kinds, units and execution timing.
