# MoonBacktest local library · ABI v1

MoonBacktest runs a set of Moonbot strategies against recorded markets, with one simulated account, shared trigger keys and a common clock. The result contains a portfolio summary, deals and timestamped events for a chart. A local run needs market data, strategy settings and account assumptions. It works offline once the library is installed.

**[Run the Rust example](../examples/integrations/moonbacktest-rust/)** to compare two MoonStrike thresholds on the same four prints or load your own strategy file and recording.

For a calculation on a connected core, see [MoonProto's remote backtest API](https://github.com/Moonbot-Tech/MoonProto/blob/main/docs/engine_api.md#backtests-on-the-core). For the real-time player in Classic, see [testing and debugging](../concepts/08-testing-debugging-and-analytics.md).

## Obtain the library

| Target | File |
| --- | --- |
| Windows x86-64 | `MoonBacktest.dll` |
| Linux x86-64 with glibc | `libMoonBacktest.so` |

Fetch [current.txt](https://api.moon-bot.com/files/backtest/v1/current.txt) over HTTPS with an application User-Agent and `Cache-Control: no-cache`. The four ASCII lines use LF. Line one is `MoonBacktest 1 <build>` with a 14-digit UTC build number. Each of the next two lines contains a file name, decimal size in bytes and hexadecimal SHA-256 digest, separated by spaces. The last line is a hexadecimal Ed25519 signature.

Verify the signature over the original first three lines including the third LF. The public key in hex is `1cb8f367913cdb1a682ef827583f66639db758785801f02eab5efd3c1d49308c`. Accept only the expected platform file name. Download `https://api.moon-bot.com/files/backtest/v1/<build>/<file>`, verify length and digest, then load by absolute path. Keep the last verified build if an update fails. Finish and close existing sessions on their original library.

## Calls and ownership

Both exports use the C calling convention. The return type and parameters below are in declaration order.

| Export | Return | Parameters |
| --- | --- | --- |
| `MoonBacktestLocalV1` | signed 32-bit status | `void **context, const void *request, int32_t length, const void **reply, int32_t *written` |
| `MoonBacktestCloseV1` | void | `void *context` |

Initialize the context pointer to null. Pass its address on every call and serialize calls on that context. Start copies the input and schedules a calculation. Copy the `written` reply bytes before the next call. The library owns that memory. A zero length permits a null pointer. Close the context once, even after an error. Closing waits for the worker. Keep large Start calls and Close off the UI thread.

Status zero means the call succeeded. A nonzero status carries a UTF-8 error description when available. Errors can also arrive during Get. Typical codes are 400 for malformed input, 404 for an expired run, 409 for a duplicate ID, 413 for excessive size, 422 for invalid settings, 429 for a busy context and 500 for an internal error. Local buffers use signed 32-bit lengths and are subject to available memory. The 64 MiB Wide transport limit applies to the remote route.

## Framing

All records are packed little-endian. `uN` and `iN` are unsigned and signed N-bit integers. `f32` and `f64` are IEEE floating point. A **string** carries a u16 byte count followed by that many UTF-8 bytes. A **blob** carries a u32 byte count followed by raw bytes. Neither includes a terminator. Counts give the number of items.

Every request starts with `version u8 = 1`, `operation u8` and a private 16-byte run ID. Generate a fresh random nonzero ID per Start. Use that same ID for Get and Stop. The local entry point takes this request directly.

| Operation | Remaining request | Successful reply |
| --- | --- | --- |
| 1 · Start | History followed by conditions | Empty. The run has been accepted. |
| 2 · Get | Empty | State u8. 0 is followed by progress u16 in hundredths of a percent. 1 is followed by the result. 2 means cancelled. |
| 3 · Stop | Empty | Empty. Poll Get for the final state because completion can race with cancellation. |

One calculation can run at a time per context. Poll about once a second while running. Get returns the existing result without recalculating it.

### History

Choose one of two local inputs. Start with a mode u8.

- **0 · New data.** Send source count u16 (1–8192), then a kind u8 and a blob per source. Index sources from zero.
- **1 · Reuse.** Send the previous run's 16-byte ID. The new run uses the latest accepted history with fresh trading state and the new conditions. The previous result remains readable until another Start replaces it.

| Source kind | Blob |
| --- | --- |
| 1 | Contents of a Moonbot `.bin` recording |
| 2 | Consecutive 16-byte rows of UTC Unix milliseconds f64, price f32 and signed quantity f32. Positive means buy. |
| 3 | Consecutive 12-byte rows of UTC Unix milliseconds f64 and value f32 |

Keep the original order of prints with equal times. A recording can contain additional series. Raw prints alone cannot reconstruct the historical order book.

## Conditions in wire order

| Block | Ordered fields |
| --- | --- |
| Clock | seed u64, warmup start i64, trading start i64, end i64, run flags u32, schedule offset in minutes east of UTC i32 |
| Account | initial balance f64, maker fee f64, taker fee f64. Fees are fractions of turnover. |
| Latency | Four pairs of min u32 and max u32 in microseconds, in order for market data, command to exchange, reply and private fill notification |
| Strategies | [Strategy payload](#strategy-payload), active count u16, that many strategy IDs u64 |
| Markets | Market count u16 (1–8192), then [market records](#markets-and-tapes) |
| Tapes | Segment count u16, then [segment records](#markets-and-tapes) |
| Global settings | Option count u16, then that many pairs of name string and value string |
| Optional scenario | Zero or more [external events](#external-events) until end of request |

Clock, segment and result timestamps are UTC Unix **microseconds**. Raw source rows use **milliseconds**. Warmup updates indicators before trading starts. Trading includes the start and excludes the end. A portfolio needs one request covering all participating markets.

Add the following run flags. For a typical text run use **8** with seed zero. The calculator samples delays and chooses the initial phase of the shared 250 ms cycle. Replaying a seed alone still allows a different phase.

| Mask | Effect |
| --- | --- |
| 1 | Omit detailed events. Keep the summary and deals. |
| 2 | Apply the first latency pair to prints as well. Otherwise print latency follows the venue and market type. For prints already stamped at receipt, set this bit and use zero market delay. |
| 4 | Fixed phase for comparisons. The first shared cycle occurs 250 ms after warmup starts. Use the supplied seed literally. |
| 8 | Read strategy text with the built-in defaults. Without this bit use the binary profile. |

### Strategy payload

**Text mode, bit 8.** Pass one blob containing the UTF-8 file contents or copied strategy text. The limit is 32 MiB. A UTF-8 BOM is accepted. A file path is never needed. Use complete `##Begin_Strategy` through `##End_Strategy` blocks in file order. A `##MultiSelection` header and folder markers may surround the blocks. See [strategy text conventions](AI_GUIDE.md) and the [parameter reference](params/README.md).

- Preserve `Active=-1` for checked strategies, `Active=0` for unchecked strategies, `FVersion` and `SignalType`. The current strategy text version is 12. Preserve the original version on older exports so time units and legacy fields can be interpreted correctly.
- Field names are case-sensitive. Boolean parameters use YES and NO. Numeric settings support decimal commas or points and k/M multipliers. Explicit zero overrides a default. The first trading market selects the spot or futures defaults.
- Unknown field names are skipped and listed in the summary notes. Check these notes before interpreting a result. A skipped filter can change which trades occur. An invalid numeric value in a known field or an unknown selected strategy type fails the calculation.
- A nonzero `FIntID` supplies the strategy ID. A missing or zero ID uses the block number starting at 1, including unchecked blocks. Keep IDs unique. For **active count 0**, run the checked strategies in file order. A nonempty list selects exactly those IDs in the supplied order, overriding the checkboxes. Include any referenced helper strategies in the payload even when they are outside the active list.

**Binary mode, bit 8 clear.** Send two blobs, the raw-deflate MoonProto strategy schema and the raw-deflate strategy snapshot for that schema. [MoonProto's `snapshot.backtest_strategies(&rows)`](https://github.com/Moonbot-Tech/MoonProto/blob/main/src/commands/backtest.rs) returns both length-prefixed blobs together. Append the explicit, nonempty active ID list in execution order. Supply the initial balance separately. For comparisons, capture `snapshot.backtest_balance(market)` once after balance synchronization.

### Markets and tapes

**Market record.** Send symbol string, venue string, market flags u8, then six f64 values in order for price step, quantity step, minimum quantity, minimum notional, contract size and leverage. Ordinary spot uses 1 for contract size and leverage. Market numbers start at zero.

| Market mask | Meaning |
| --- | --- |
| 1 | Background data only, for instance a reference BTC market |
| 2 | Futures |
| 4 | Inverse contract |
| 8 | Venue supports in-place amendments |
| 16 | BTC reference |
| 32 | Isolated margin |

**Segment record.** Send tape ID u64, market number u16, source index u16, role u8, recording offset in minutes east of UTC i32, begin i64 and end i64. The tape ID is a caller-assigned label returned in events. The source index selects the supplied bytes. Keep the offset zero for raw rows. A `.bin` has no time zone marker. Use the recording machine's local offset for a saved chart or a cut from Classic. Files converted from exchange archives use UTC.

| Role | Input |
| --- | --- |
| 0 | Primary prints, either a `.bin` or source kind 2 |
| 1, 2, 3, 4 | Bid, ask, mark, ticker respectively, kind 3 |
| 5, 6 | Funding, open interest respectively, kind 3 |
| 7, 8 | Liquidations, MM orders respectively, kind 2 |
| 9, 10 | Exchange delta and 24-hour exchange delta respectively, kind 3 |

Supply ordered, non-overlapping segments per market and role. Their intervals include the beginning and exclude the end. Cover the warmup and trading interval with the primary series for every market. A quiet interval inside declared coverage is treated as time without prints. Do not declare a data outage as coverage.

### Global options

A count of zero selects the model defaults. To match a specific profile, supply its effective settings. Names are case-insensitive and unique. Use a decimal point for numbers and `True` or `False` for booleans. Unknown global option names fail the request. The forward-compatible skip rule applies to fields inside strategy text.

| Group | Names |
| --- | --- |
| Entry and account | `UseManualBalance`, `UseCoinsBlackList`, `CoinsBlackList`, `USDPrice`, `MaxOrders`, `MaxMoonShotOrders`, `MaxSessionCap`, `GridsPaused`, `AllMarkets`, `DontBuyNewCoins` |
| Market | `MoonStrikePriceSmooth`, `DeltasByTrades`, `TickerMS`, `LogLevel` |
| Loss stops | `AutoStopIfLoss`, `AutoStopLoss`, `StopTrades`, `AutoStopIfLossHours`, `AutoStopHoursVal`, `StopHours`, `StopHoursTrades`, `SellIfLoss` |
| Exit | `AutoSellPartial`, `CancelBuyOnSellFill`, `JoinSellKind`, `SellPercent`, `ScalpPercent`, `UseLevForTake`, `SellAutoMove`, `xAsk`, `IgnoreStratSellPrice`, `UseStopMarket`, `TrailingFloat`, `VolDropLevel` |

`CoinsBlackList` is comma-separated. `USDPrice` converts account units to USD. Omitted order limits impose no corresponding cap. `TickerMS` defaults to 2000 milliseconds. `JoinSellKind` accepts None, FixPrice and FixProfit. See the [settings reference](settings/README.md) for trading effects.

### External events

For ordinary recorded trading, end the request after the options. To supply user actions or external signals, append records in time order with no total count. Each has timestamp i64, market number u16, strategy ID u64, body length u16 and body bytes. The strategy type selects the body.

- **Manual.** Action u8 and nonzero entry ID u64. For new entry (1), append side u8 (0 long, 1 short), price f64 and order size f64. Zero price asks the strategy to calculate it. For a conditional entry (2), append side u8, trigger price f64, offset percent f64 and size f64. Use a new ID for each entry within the strategy.
- **Manual changes.** Actions 3–10 refer to an existing entry. Append a one-based leg u8, with zero for all. Move entry (3), move take profit (5) and move stop (6) take a price f64. Panic Sell (7) takes an on/off byte. Split (9) takes a count u8 from 2 through 20. Cancel entry (4), merge (8) and sell a SplitPiece (10) end after the leg.
- **Alerts.** Action u8 and nonzero figure ID u64 within the market. Delete (2) ends here. Create or update (1) takes a shape u8 and points, each a timestamp i64 and price f64. Horizontal (1) has one point. Line (2), Fibonacci (3) and rectangle (5) have two. Triangle (4) has three. Fibonacci also takes a middle level f64, with zero selecting 0.618.
- **Watcher.** Address as 20 raw bytes, a byte indicating other markets in the message, then fill count u16. Each fill has flags u8 (1 short, 2 opening, 4 taker), price f64, turnover f64 and signed position before the fill f64. Group records for one message at the same timestamp in strategy order.
- **NewListing.** Trading start i64 (zero if already trading) and available coins f64 for SellFromAsset. The record timestamp controls when the listing becomes visible to strategies.

## Read a completed run

After the Get state byte 1, read three blobs in order. Save the input's market and strategy mapping with the result. IDs for events, orders and deals are local to a run. No section has padding.

**Summary, in order**

| Types | Fields |
| --- | --- |
| u8, u64, i64, i64 | format version (1), seed, trading start, end |
| 3 × u64 | exchange prints processed, deal count, event count |
| 8 × f64 | initial balance, free balance, reserved, realized net, unrealized, fees, final equity, maximum drawdown in account currency |
| 3 × u32 | outstanding orders, open positions, commands in flight |
| string, u16, strings | model and source versions, number of notes, that many notes |

**Deals** are consecutive 124-byte rows. Realized net already includes fees. An open position has no fabricated final sale. When no exit occurred, exit time and price are zero.

| Types | Fields |
| --- | --- |
| 5 × u64 | deal ID, strategy ID, tape ID, entry order ID, exit order ID |
| u16, u8, u8 | market number, side (0 long, 1 short), status (0 open, 1 closed) |
| 2 × i64 | entry time, exit time |
| 8 × f64 | entry price, exit price, quantity entered, quantity exited, fees, realized net, mark price, unrealized |

**Events** are consecutive 88-byte rows.

| Types | Fields |
| --- | --- |
| i64 | event time |
| 6 × u64 | event ID, cause ID, strategy ID, tape ID, order ID, deal ID |
| u16, u8, u8, u16, u16 | market number, kind, order side (0 buy, 1 sell), reason, trigger key |
| 3 × f64 | price, quantity, remaining quantity |

| Kind | Event |
| --- | --- |
| 1–4 | Signal, key set, key cleared, skipped |
| 5–10 | Place sent, placed, move sent, moved, cancel sent, cancelled |
| 11–13 | Fill, command reply, private notification |
| 14–18 | Stop, merge or split, repeat, penalty, finished |

Follow cause ID to the previous event ID. Zero indicates no link. A key can have a timestamp and a cause without a price. Its reason is 0 for a signal, 1 for a purchase or MoonShot refresh, 2 for profit and 3 for loss. Repeated refreshes may keep the original marker. Order side is meaningful only with an order.

For an order line, draw changes at **placed, moved and cancelled**. A fill between move sent and moved can still execute at the old price. A fill and the bot's notification can also differ in time. A strategy that needs a purchase key can react only once the key is set. This distinction matters even when two executions have the same average price.

## What the result can tell you

Check the notes for missing inputs, skipped parameters and modeled quotes. A print-only recording cannot reveal queue position or exact resting volume. The model can estimate book levels from earlier traded volume. It does not simulate venue refusals, bans or API quotas. Leverage affects margin reservation. Forced liquidation, changing cross-margin equity and a venue-provided liquidation threshold are outside the model. Spot inventory for selling existing coins short is unavailable in v1.

Combo, Top Market, Telegram and UDP strategies are excluded. Manual, Alerts, Watcher and NewListing need the corresponding external events. Liquidations needs liquidation data. A signal on one symbol may depend on another market's key or funds. Compare a linked set in one run and inspect both the events and the ending positions before drawing conclusions.
