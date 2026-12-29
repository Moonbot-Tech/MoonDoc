# MoonBacktest local library · ABI v1

MoonBacktest runs a set of Moonbot strategies against recorded markets, with one simulated account, shared trigger keys and a common clock. The result contains a portfolio summary, deals and timestamped events for a chart. A local run needs market data, strategy settings and account assumptions. It works offline once the library is installed.

**[Run the Rust example](../examples/integrations/moonbacktest-rust/)** to compare two MoonStrike thresholds on the same four trades or load your own strategy file and recording. For your own data, first [choose the input](#choose-the-input) and check which market series the strategy needs.

For a connected core, see [MoonProto’s remote backtest API](https://github.com/Moonbot-Tech/MoonProto/blob/main/docs/engine_api.md#backtests-on-the-core). To run without writing code, use [Calculate in Classic](../concepts/08-testing-debugging-and-analytics.md#classic-backtest), [MoonTerminal Backtest](../concepts/08-testing-debugging-and-analytics.md#moonterminal-backtest) or the [Station tools](station-mcp-guide.md#backtest). This page describes the library interface for your own program.

This page covers build `20261227222403` for both platforms. It includes [MiniSpread](#minispread), [isolated margin and liquidation](#isolated-margin-and-liquidation), [file paths for large histories](#large-histories-on-disk), [MoonShot replay](#replay-a-moonshot-entry) and [optional deal fields](#optional-deal-fields). Check the installed build before using these features. The ABI version remains 1.

## Choose the input

Start with the public trades for each market. A trade in the tape can fill a simulated order. A deal in a report describes what the bot bought and sold. Feeding the bot's own deals back as the market tape would change both signals and fills.

| What you have | What to send |
| --- | --- |
| A Moonbot `.bin` file | Send the file bytes unchanged as source kind 1, role 0. The library reads the recorded series from the file. |
| Local recordings too large for one request | Use [history mode 3](#large-histories-on-disk) to read prepared files in blocks. |
| A table of exchange trades | Pack the rows as kind 2, role 0. Add the available [auxiliary series](#which-extra-data-to-send) separately. You can skip the `.bin` conversion. |
| A saved trade chart requested by MoonTerminal | [Map the chart sections](#from-a-moonterminal-report) to trades and prices. |
| A closed deal whose file is on a connected core | Use `BacktestInput::Report(uid)` on that core to read the full recording there. A local DLL cannot resolve a report UID. |

**Check the recording's origin.** The Classic BackTest converter builds a `.bin` from exchange trades. For example, the Binance converter reads aggregate trades. It has no historical bid, ask or mark price series to save. A cut made with Scissors can include mark prices. When Classic opens a trade-only file it can draw a mark line from trade prices. Cutting that chart can save the reconstructed line as mark data. A visible line or a nonempty mark series alone does not establish its origin.

A saved Moonbot deal file can contain ticker prices, mark prices, best bid and ask snapshots, liquidations, open interest, MM orders and mini-candles. Availability varies by recording. See [which extra data to send](#which-extra-data-to-send) for what the model estimates, which checks it skips and when it rejects a run.

### From a MoonTerminal report

For a local run, ask the core that saved the deal for `client.reports().request_chart(report_uid, ReportChartSections::TRADES | ReportChartSections::PRICES)`. Read the [ReportChart](https://github.com/Moonbot-Tech/MoonProto/blob/main/src/state/report_chart.rs) from the ticket. The report row alone has no market tape.

| Chart data | Source kind | Segment role | Row in the local request |
| --- | ---: | ---: | --- |
| `trades` | 2 | 0 | `(row.unix_millis() as f64, row.price, row.qty)` |
| `prices.mark_price` | 3 | 3 | `(point.time.unix_millis() as f64, point.price)` |
| `prices.last_price` | 3 | 4 | `(point.time.unix_millis() as f64, point.price)` |

Keep the sign of `row.qty`. Calling `quantity()` gives its absolute value and turns every sell into a buy. Use offset zero for these UTC rows. Omit empty price series and their segments. If the trade section is missing or empty, obtain a tape before running. The ticker is `last_price`. The separate `last_avg_price` line cannot stand in for the ticker, bid or ask.

The chart response omits order book snapshots, liquidations, open interest and MM orders even if the core's file contains them. Funding and exchange deltas require separate data. The optional mini-candles lack open and close prices. Use the original file for automatic [indicator history](#five-minute-history) or supply real five-minute candles separately.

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

Initialize the context pointer to null. Pass its address on every call and serialize calls on that context. Start copies the request and schedules a calculation. For file sources it copies the paths and reads the files during calculation. Copy the `written` reply bytes before the next call. The library owns that memory. A zero length permits a null pointer. Close the context once, even after an error. Closing waits for the worker. Keep large Start calls and Close off the UI thread.

Status zero means the call succeeded. A nonzero status carries a UTF-8 error description when available. Errors can also arrive during Get. Typical codes are 400 for malformed input, 404 for an expired run, 409 for a duplicate ID, 413 for excessive size, 422 for invalid settings, 429 for a busy context and 500 for an internal error. Local buffers use signed 32-bit lengths and are subject to available memory. The 64 MiB Wide transport limit applies to the remote route.

## Framing

All records are packed little-endian. `uN` and `iN` are unsigned and signed N-bit integers. `f32` and `f64` are IEEE floating point. A **string** carries a u16 byte count followed by that many UTF-8 bytes. A **blob** carries a u32 byte count followed by raw bytes. Neither includes a terminator. Counts give the number of items.

Every request starts with `version u8 = 1`, `operation u8` and a private 16-byte run ID. Generate a fresh random nonzero ID per Start. Use that same ID for Get and Stop. The local entry point takes this request directly.

| Operation | Remaining request | Successful reply |
| --- | --- | --- |
| 1 · Start | History followed by conditions | Empty. The run has been accepted. |
| 2 · Get | Empty | State u8. 0 is followed by progress u16 in hundredths of a percent. 1 is followed by the result. 2 means cancelled. |
| 3 · Stop | Empty | Empty. Poll Get for the final state because completion can race with cancellation. |
| 4 · Warmup (optional local query) | Run flags, market flags and strategies | [History recommendation](#plan-the-warmup) immediately, without Get. |

One calculation can run at a time per context. Poll about once a second while running. Get returns the existing result without recalculating it.

### History

Choose one local input. Start with a mode u8.

- **0 · New data.** Send source count u16 (1–8192), then a kind u8 and a blob per source. Index sources from zero.
- **1 · Reuse.** Send the previous run's 16-byte ID. The new run uses the latest accepted history with fresh trading state and the new conditions. The previous result remains readable until another Start replaces it.
- **3 · Local files.** Send source count u16 (1–8192), then a kind u8 and an absolute path string per source. Index sources from zero. See [large histories](#large-histories-on-disk).

| Source kind | Contents of one blob or file |
| --- | --- |
| 1 | Contents of a Moonbot `.bin` recording |
| 2 | Consecutive 16-byte rows of UTC Unix milliseconds f64, price f32 and signed quantity f32. Positive means buy. |
| 3 | Consecutive 12-byte rows of UTC Unix milliseconds f64 and value f32 |

For trades, use the aggressor's side. A buy of 2 at 100 is `(time_ms, 100, +2)`. A sell is `(time_ms, 100, -2)`. For a buyer-maker flag, true means the buyer was resting and the seller was the aggressor, so the quantity is negative. Use positive prices and nonzero quantities in the market's quantity units. Preserve the original order of trades sharing a timestamp when sorting by time.

**Several days in one run.** For two consecutive UTC days on the same market, send each daily file as its own source in one Start. Use the same market number and role 0 for both [segments](#markets-and-tapes). Set the first segment's exclusive end and the second segment's start to the same midnight. A resting order can fill the following day. Include [warmup](#plan-the-warmup) before the first trading day and preserve coverage on every market, including any BTC reference. Test isolated clips around previous trades separately. Candles between clips cannot tell you whether a resting order filled.

### Large histories on disk

The request and reply can each contain up to 2,147,483,647 bytes. With mode 0, 143 million raw trades would need 2,288,000,000 bytes before any settings. With mode 3, only the paths, framing and conditions count toward the request size. The library reads the recording in blocks. The reply limit still applies.

Convert each exchange CSV to the packed rows above, without a header. Use one file per market and series or pass an existing Moonbot `.bin` unchanged. A ZIP or CSV file is not a valid source. Keep all files readable and unchanged until the final run using them finishes. Reuse can reopen the files. Supply paths you control locally. The core rejects mode 3 over MoonProto.

For example, to send trades, mark prices and funding for the first market, append this history block after the run ID. Then append the [conditions](#conditions-in-wire-order). In the tape block, use `(market, source, role)` triples `(0, 0, 0)`, `(0, 1, 3)`, `(0, 2, 5)`.

```python
from pathlib import Path
from struct import pack

def file_history(sources):
    block = bytearray(pack("<BH", 3, len(sources)))
    for kind, path in sources:
        name = str(Path(path).resolve()).encode("utf-8")
        block += pack("<BH", kind, len(name)) + name
    return block

history = file_history([(2, "ETH.trades"), (3, "ETH.mark"), (3, "ETH.funding")])
```

For 500 markets with these three series, one file per series per market uses 1,500 sources. Separate monthly files for a year would exceed the 8,192-source limit. Concatenate consecutive raw rows for each series in time order, preserving all trades at equal timestamps. Keep structured `.bin` recordings separate. On Linux check the open-file limit of the calling process. For 1,500 simultaneous streams, a soft limit of 1,024 is too low.

To screen markets independently, compare [variants](#compare-variants-in-one-run) per market with events off. Keep any BTC or other reference markets needed by the strategy. Test the selected set together on a separate period. For example, in a test with 500 simultaneous MoonStrike signals, `MaxActiveOrders=10` allowed ten entries. Group the resulting deals by market number and include open positions in the comparison.

## Conditions in wire order

| Block | Ordered fields |
| --- | --- |
| Clock | seed u64, warmup start i64, trading start i64, end i64, run flags u32, schedule offset in minutes east of UTC i32 |
| Account | initial balance f64, maker fee f64, taker fee f64. Fees are fractions of turnover. |
| Latency | Four pairs of min u32 and max u32 in microseconds, in order for market data, command to exchange, reply and private fill notification |
| Strategies | [Strategy payload](#strategy-payload), active count u16, that many strategy IDs u64. Mask 16 replaces this block with [variants](#compare-variants-in-one-run). |
| Markets | Market count u16 (1–8192), then [market records](#markets-and-tapes) |
| Tapes | Segment count u16, then [segment records](#markets-and-tapes) |
| Global settings | Option count u16, then that many pairs of name string and value string |
| Five-minute history, mask 32 only | [One candle count and its rows per market](#five-minute-history) |
| Optional scenario | Zero or more [external events](#external-events) until end of request |

Clock, segment and result timestamps are UTC Unix **microseconds**. Raw source rows use **milliseconds**. Warmup updates indicators before trading starts. Trading includes the start and excludes the end. A portfolio needs one request covering all participating markets.

Add the following run flags. For a typical text run use **8** with seed zero. The calculator samples delays and chooses the initial phase of the shared 250 ms cycle. Replaying a seed alone still allows a different phase.

| Mask | Effect |
| --- | --- |
| 1 | Omit detailed events. Keep the summary and deals. |
| 2 | Apply the first latency pair to trades as well. Otherwise trade latency follows the venue and market type. For trades already stamped at receipt, set this bit and use zero market delay. |
| 4 | Fixed phase for comparisons. The first shared cycle occurs 250 ms after warmup starts. Use the supplied seed literally. |
| 8 | Read strategy text with the built-in defaults. Without this bit use the binary profile. |
| 16 | Compare independent strategy variants on the same history. Changes both the strategy block and the result layout. |
| 32 | Supply closed five-minute candles before warmup. |
| 64 | Append [market indicators and LagTP](#optional-deal-fields) to each deal. |
| 128 | Append the [reason for the last exit fill](#optional-deal-fields) to each deal. |

### Strategy payload

**Text mode, bit 8.** Pass one blob containing the UTF-8 file contents or copied strategy text. The limit is 32 MiB. A UTF-8 BOM is accepted. A file path is never needed. Use complete `##Begin_Strategy` through `##End_Strategy` blocks in file order. A `##MultiSelection` header and folder markers may surround the blocks. See [strategy text conventions](AI_GUIDE.md) and the [parameter reference](params/README.md).

- Preserve `Active=-1` for checked strategies, `Active=0` for unchecked strategies, `FVersion` and `SignalType`. The current strategy text version is 12. Preserve the original version on older exports so time units and legacy fields can be interpreted correctly.
- Field names are case-sensitive. Boolean parameters use YES and NO. Numeric settings support decimal commas or points and k/M multipliers. Explicit zero overrides a default. The first trading market selects the spot or futures defaults.
- Unknown field names are skipped and listed in the summary notes. Check these notes before interpreting a result. A skipped filter can change which trades occur. An invalid numeric value in a known field or an unknown selected strategy type fails the calculation.
- A nonzero `FIntID` supplies the strategy ID. A missing or zero ID uses the block number starting at 1, including unchecked blocks. Keep IDs unique. For **active count 0**, run the checked strategies in file order. A nonempty list selects exactly those IDs in the supplied order, overriding the checkboxes. Include any referenced helper strategies in the payload even when they are outside the active list.

**Binary mode, bit 8 clear.** Send two blobs, the raw-deflate MoonProto strategy schema and the raw-deflate strategy snapshot for that schema. [MoonProto's `snapshot.backtest_strategies(&rows)`](https://github.com/Moonbot-Tech/MoonProto/blob/main/src/commands/backtest.rs) returns both length-prefixed blobs together. Append the explicit, nonempty active ID list in execution order. Supply the initial balance separately. For comparisons, capture `snapshot.backtest_balance(market)` once after balance synchronization.

### MiniSpread

Live MiniSpread first appeared in test build 7.77 A3. [What the trader is waiting for](../concepts/02-detect-pipeline-and-signals.md#minispread-one-move-and-a-return). Use `SignalType=MiniSpread` in a [text strategy](#strategy-payload). A binary profile needs a schema that includes MiniSpread. An earlier Moonbot build does not run this type. The detector processes trades as the strategy receives them and groups them by exchange time in 10 ms intervals. Feed the original timestamps and within-millisecond trade order. A candle high and low cannot tell you whether the price returned.

| Setting | What it controls |
| --- | --- |
| `MiniTimeFrame` | Time for the move and return, 20–200 ms in 10 ms steps. Default 40 ms. Values between steps round down. Trades must span at least two intervals. |
| `MiniPriceDelta` | Minimum move each way, as a percentage of the lower price. Default 0.6%. |
| `MiniMinVolume` | Combined traded value in USD over the window. Default 3000. Zero disables this check. |
| `MiniLevelTime` | Window for the high and low used by `BuyPriceInSpread` and `SellPriceInSpread`, from 20 ms to `MiniTimeFrame`. Default 20 ms. |
| `MiniTrendAdjust` | Shift both levels by this percentage of the difference between the short-window and full-window midpoints. Range −100 to 100, default 0. |

For a signal-only check, send a futures market with price step 0.01. Use run flags 14 (text, explicit trade delay, fixed phase), zero delays and the following strategy. The filters and minimum volume are disabled to isolate the detector.

```text
##Begin_Strategy
Active=-1
FVersion=12
StrategyName=Mini replay
SignalType=MiniSpread
Short=NO
AutoBuy=NO
IgnoreFilters=YES
MiniTimeFrame=100
MiniPriceDelta=2
MiniMinVolume=0
MiniLevelTime=100
MiniTrendAdjust=0
BuyPriceInSpread=20
SellPriceInSpread=80
buyPrice=0
##End_Strategy
```

Send trades at offsets 0, 50, 70, 80 and 90 ms with prices 100, 105, 98, 100 and 100. Use quantities +1, +1, −1, +1 and +1. At 70 ms the range is 98–105. The signal price is 99.40 for the long or 103.60 with `Short=YES`. With `AutoBuy=NO` expect a signal event and no deal. When trading is enabled, `FastStopLoss` can start checking as soon as the target is placed. Two successive checks can use the same last trade. Do not treat the time between simulated checks as a guaranteed live exit delay.

**Live order accounting.** For the shared MiniSpread limit and the difference between an original and a merged exit, see [the live rules](../concepts/02-detect-pipeline-and-signals.md#minispread-one-move-and-a-return).

### Markets and tapes

**Market record.** Send symbol string, venue string, market flags u8, then six f64 values in order for price step, quantity step, minimum quantity, minimum notional, contract size and leverage. Ordinary spot uses 1 for contract size and leverage. Market numbers start at zero.

| Market mask | Meaning |
| --- | --- |
| 1 | Background data only, for instance a reference BTC market |
| 2 | Futures |
| 4 | Inverse contract |
| 8 | Venue supports in-place amendments |
| 16 | BTC reference |
| 32 | [Isolated margin and liquidation](#isolated-margin-and-liquidation) on futures. Clear for cross |

**Segment record.** Send tape ID u64, market number u16, source index u16, role u8, recording offset in minutes east of UTC i32, begin i64 and end i64. The tape ID is a caller-assigned label returned in events. The source index selects the supplied bytes. Keep the offset zero for raw rows. A `.bin` has no time zone marker. Use the offset of the timestamps in the file, usually the recording machine's local offset for a saved chart. Files converted from exchange archives use UTC. A cut from an existing chart keeps its clock. The strategy schedule has its own offset.

### Which extra data to send

Check the filters, price adjustments and market sorting as well as the detector. After each run, check the [summary notes](#read-a-completed-run) for skipped filters, modeled prices and missing signals. Flag any gaps in the input even if the calculation succeeded.

The **source kind** selects the [row layout](#history). The **segment role** tells the calculator how to use the rows. Raw rows use UTC Unix milliseconds in chronological order, offset zero. Segment bounds use UTC Unix microseconds, beginning inclusive and end exclusive.

| Role | Kind | Input |
| --- | --- | --- |
| 0 | 1 or 2 | Moonbot `.bin` or public trades for each market, including background markets |
| 1, 2 | 3 | Best bid (1) and best ask (2) prices in separate series |
| 3 | 3 | Futures mark price |
| 4 | 3 | Ticker midpoint, `prices.last_price` in a report chart |
| 5 | 3 | One point per funding settlement, signed rate in percent |
| 6 | 3 | Open interest. Safe to omit. The current model reads it but no trading rule uses it. |
| 7 | 2 | Public liquidations, signed by the side of the liquidated position |
| 8 | 2 | MM order groups for Activity, unit price in USD and signed coin quantity |
| 9, 10 | 3 | Exchange-wide one-hour (9) and 24-hour (10) deltas in separate series, signed percentages |

For each market and role, send ordered, non-overlapping segments. Role 0 must cover warmup and trading. A gap between its segments returns 422. Silence inside declared coverage counts as no trades, so exclude outages from the test. The calculator ignores raw rows before `warmup_us`.

**Example.** For trades, mark and funding on one market use kinds `[2, 3, 3]` and `(market, source, role)` triples `(0, 0, 0)`, `(0, 1, 3)`, `(0, 2, 5)`. If a `.bin` already contains marks, use kinds `[1, 3]` and triples `(0, 0, 0)`, `(0, 1, 5)`. Supply funding and exchange deltas separately when needed.

Explicit series override the file for the whole market and role, even across gaps. Supplying either bid or ask replaces the file's paired snapshots, so send both together. Omit unavailable series. Zero prices are invalid. A zero rate or delta is a real observation.

#### Mark price and funding

**Mark price.** On each mark update the calculator computes `(midpoint − mark) / midpoint × 100` when the ticker midpoint is available. This deviation feeds `MarkPriceMin`, `MarkPriceMax`, market sorting and price adjustments such as `MShotAddMarkDelta` and `AddMarkDelta`. Until the first mark, the adjustment is zero and the mark filter cannot block entry. When checked without a mark, it adds an `incomplete data` note. Substituting trade prices can hide this warning and change entries.

The calculator values open positions at the last mark, using trades until the first mark. A long of one coin bought at 90 with a last trade at 89 and a mark of 96 shows +6 unrealized, or −1 without marks, before fees. If updates stop, the last mark still applies. A mark alone cannot fill an order.

**Funding.** Send a settlement at +0.01% as `(settlement_ms, 0.01)`. Each timestamp creates a settlement, so sending rate forecasts would create extra trading windows. **The calculator does not credit or debit funding payments.**

- `FundingBefore` uses the next scheduled time. With `FundingBefore=-60`, the filter blocks new entries during the minute before settlement. If trading ends at 07:59:50 UTC, include the 08:00 settlement and extend only the funding segment past 08:00. Ending that segment at 08:00 excludes the point and loses the pause.
- `FundingAfter` and rate sorting use the last settlement delivered to the strategy. Include the previous payment in warmup and cover that time with trades. Without it the previous payment time and rate are unknown.
- If neither time is available, the calculator skips the [funding window filter](params/01-filters-and-coins.md) and adds a note when it checks the filter.

**Sorting.** If `MShotSortBy` uses `MarkPrice` or `Funding` and the value is missing, MoonShot ranks the market using zero. A dynamic list requiring a missing value skips its restriction.

#### Quotes, ticker and depth

- **Bid and ask** affect strategy prices and immediate execution. At submission a quote older than 50 ms is stale. A trade outside the spread can invalidate it sooner. Without a fresh quote the execution model uses nearby trades or waits for a price. Resting limit orders still need matching trades.
- **Ticker** updates reference prices and smoothing for detectors such as MoonStrike. Without it the calculator models the midpoint from usable quotes or recent trades at the `TickerMS` cadence. It resumes modeling after three such intervals without a recorded update.
- **Depth** is estimated even with bid and ask. For `WallsDetection` and order book checks in `Volumes` the model uses volume traded at each price over the last 300 seconds. Include earlier trades for this window. A modeled wall cannot confirm the actual resting volume.

#### Liquidations and Activity

**Liquidations.** Send raw events separately from trades. A forced sell closing a long of two coins at 100 is `(time_ms, 100, +2)`. A liquidated short uses negative quantity. The calculator checks raw Binance liquidation prices against recent trades. It skips this check for events already in the file.

Each futures market selected by Liquidations needs role 7 or a `.bin` of format version 12 or later. Missing both returns 422. An empty section or an explicitly empty role 7 series means zero recorded events. Use an empty series only for a period known to have none.

**Activity.** Supply recorded groups on the market being tested. A group of five coins bought at USD 100 each gives the row `(time_ms, 100, +5)`. A sell uses negative quantity. The first recorded group stops reconstruction for that market, even if the series later goes silent.

Without groups the model reconstructs them from trades on Binance spot, Bybit, OKX and Hyperliquid. For linear Binance futures, reconstruction requires the matching Binance spot tape. Add it as a background market (mask 1). For example, `1000PEPEUSDT` can use `PEPEUSDT`. Without a supported source, Activity has no groups to trigger on. The summary identifies reconstruction or a missing source.

#### Other markets and earlier history

- **BTC.** Supply one BTC market with market mask 16 and its own trades. Add market mask 1 if it is only a reference. Keep these bits separate from the run flags. Without a BTC reference, BTC delta filters can be skipped and BTC adjustments use zero. An EMA formula using `BTC(...)` returns 422 without a marked market.
- **Exchange deltas.** For `Delta_Market_*` filters or modifiers such as `MStrikeAddMarketDelta`, send one series per needed horizon (9 or 10) on a single market. They apply to all markets. Use `-2.5` for −2.5%. Until a horizon has a value its range filter is skipped and its contribution to adjustments is zero. A BTC tape cannot supply these deltas.
- **`MAvg(...)`.** Supply comparison markets with mask 1 if used only for reference. The average covers supplied markets matching the first trading market's venue and spot or futures type. The summary reports the count. Omitting markets can change the average.
- **Indicators.** Supply [earlier candles](#five-minute-history) or enough warmup trades. With short history a volume or delta lower bound can be skipped while an upper bound still blocks entry. A missing `CustomEMA` value makes its condition group fail. Other groups can still pass.
- **`Arb(...)`.** V1 cannot supply cross-exchange prices to this formula, even with a second venue or a recorded arbitrage snapshot.
- **Manual, Alerts, Watcher and NewListing.** Supply [external events](#external-events). Without the corresponding actions, figures, watched fills or listings these signals never occur. The summary notes missing scenarios.

### Global options

A count of zero selects the model defaults. To match a specific profile, supply its effective settings. Names are case-insensitive and unique. Use a decimal point for numbers and `True` or `False` for booleans. Unknown global option names fail the request. The forward-compatible skip rule applies to fields inside strategy text.

| Group | Names |
| --- | --- |
| Entry and account | `UseManualBalance`, `UseCoinsBlackList`, `CoinsBlackList`, `USDPrice`, `MaxOrders`, `MaxMoonShotOrders`, `MaxSessionCap`, `GridsPaused`, `AllMarkets`, `DontBuyNewCoins` |
| Market | `MoonStrikePriceSmooth`, `DeltasByTrades`, `TickerMS`, `LogLevel`, [`MaintenanceMargin.N`](#isolated-margin-and-liquidation) |
| Loss stops | `AutoStopIfLoss`, `AutoStopLoss`, `StopTrades`, `AutoStopIfLossHours`, `AutoStopHoursVal`, `StopHours`, `StopHoursTrades`, `SellIfLoss` |
| Exit | `AutoSellPartial`, `CancelBuyOnSellFill`, `JoinSellKind`, `SellPercent`, `ScalpPercent`, `UseLevForTake`, `SellAutoMove`, `xAsk`, `IgnoreStratSellPrice`, `UseStopMarket`, `TrailingFloat`, `VolDropLevel` |

`CoinsBlackList` is comma-separated. `USDPrice` converts account units to USD. Omitted order limits impose no corresponding cap. `TickerMS` defaults to 2000 milliseconds. `JoinSellKind` accepts None, FixPrice and FixProfit. See the [settings reference](settings/README.md) for trading effects.

To match a live profile, copy its effective `DeltasByTrades` and `SellAutoMove` settings. The first can change a delta used to price an entry. The second can move the exit using the order book. A trade-only tape still requires a book estimate. Also check market type, price and quantity steps, fees and the other strategies competing for the same balance.

### Isolated margin and liquidation

**Cross is the default for futures.** Leave bit 32 of the market flags clear. Leverage reserves collateral, but there is no forced liquidation or cross-account equity model. Set bit 32 on a futures market to simulate isolated liquidation. For a linear futures venue with in-place amendments, use market flags `10` for cross or `42` for isolated. Pass the actual leverage in the last f64 of that market record. The separate **run** flag 32 controls candle history.

For accurate timing, supply the exchange's **mark price** for the entire position lifetime. Pass a [price series](#which-extra-data-to-send) as source kind 3 with segment role 3. A separate series overrides the mark track in a recorded file. Until the first mark, the model uses trades. After that it holds the last mark between updates. A brief move between samples can be missed. A trade can also cross the threshold while the mark stays safe. A mark track reconstructed from trades carries the same limitation. Role 7 describes other traders' liquidations.

**Maintenance margin.** Pass one [global option](#global-options) per isolated market. Use its zero-based market number, even when source numbers differ. For example, the Rust input for market 0 can include

```rust
options: &[("MaintenanceMargin.0", "50000:0.004:0;250000:0.005:50")],
```

Each row is `upper_notional:rate:deduction`. Separate rows with a semicolon. Give strictly increasing positive inclusive caps, a **fraction** for the rate (0.005 means 0.5%) and a nonnegative deduction in the same quote currency as the cap. The first deduction is zero. The last rate and deduction continue above the last cap. The example charges 0.4% through 50,000 USDT. At 60,000 USDT the requirement is `60000 × 0.005 − 50 = 250 USDT`. These are illustrative tiers. Use the contract's schedule for the tested period. One table applies to the whole run. For inverse contracts use face value in quote currency and convert the maintenance requirement into collateral at the mark price.

Omit the option to estimate the rate as `min(0.005, 0.5 / leverage)` with zero deduction. The summary notes estimated rates and use of trades in place of marks. A malformed table, an invalid market number or a table for a cross or spot market returns 422. Older libraries reject the new option. They may accept flag 32 without simulating liquidation.

**What closes.** Positions are pooled per market and side across strategies. Fills change the remaining collateral and the liquidation level, even before the simulated bot receives a notification. When remaining equity reaches maintenance margin, the model cancels resting orders for that side and closes its remaining quantity. The chart shows the triggering price. The deal settles at the bankruptcy price, which consumes the remaining initial margin. No trade at that settlement price is required. Earlier partial sales and paid fees are retained. A deal's exit price averages all of its exits.

For example, a long of three units at 100 with 50× leverage reserves 6. With a flat rate of 0.5%, liquidation starts at `98 / 0.995 ≈ 98.49`. A mark of 98.40 closes it with a loss of 6 before fees. If only the last trade falls to 98.40 while the mark remains at 99.70, the position survives.

This is a full-liquidation estimate. Extra collateral, funding debits, liquidation fees, venue-specific risk reductions and partial forced closes are outside the model. A present-day risk table cannot establish the exact rules that applied to a historical position.

### Plan the warmup

Operation 4 is available in the current library. On build `20261223014642`, choose the warmup manually and pass earlier trades or [five-minute candles](#five-minute-history).

**Optional local query.** Before downloading trades, a client can ask a library that supports operation 4 how much history to fetch. Use the usual header with a nonzero ID, followed by run flags u32, trading market flags u8 (mask 2 selects futures defaults for text) and the complete Strategies block from Start, including active IDs. Masks 8 and 16 work as in Start. Send no history or other settings. The query keeps the last run available for Get and Reuse. MoonProto does not forward this operation.

Read the 15-byte reply in order. The recommendation covers all selected strategies across all variants.

| Field | Meaning |
| --- | --- |
| u32 | Seconds of trades before trading starts. Allow at least ten minutes for short indicators and modeled depth. |
| u16 | Closed five-minute candles per market before those trades. Supply them with mask 32. |
| u32 | Alternative duration in seconds of trades alone if candles are unavailable. |
| u32 | Additional minimum trade count for a count-based BV/SV window. Check each traded market. |
| u8 | Mask 1 requests a BTC reference. Mask 2 means a window exceeds the 500-candle history and may remain incomplete. |

Keep the trading start fixed. Subtract the chosen duration from it to get `warmup_us` and cover the same period on every market. For example, a standalone `BTC(5m,1)` condition can require 18 earlier five-minute candles plus 600 seconds of trades, or 5700 seconds of trades alone. The minute series must be ready as a whole. Check the result notes for missing data even after following the recommendation.

### Five-minute history

Use run mask 32 when you have earlier candles for indicators and a shorter trade tape. For each market in market order, including background markets, send a count u16 from 0 to 500 followed by that many packed 28-byte rows. Use zero for a market without candles. Send this block again on Reuse.

| Field | Format |
| --- | --- |
| Candle open time | UTC Unix **milliseconds**, i64 |
| Open, high, low, close, quote volume | Five f32 values in this order |

Send closed, non-overlapping candles oldest first. Each must end at or before `warmup_us`. For a warmup starting at 12:03 UTC the latest eligible candle opens at 11:55. The 12:00 candle still has two minutes to run. For the 1h, 3h and 24h price range filters allow 12, 48 and 300 consecutive candles respectively. MoonBot includes candles whose age in whole hours is at most 3 or 24 for the latter two filters. The 288 candles that cover daily volume can still leave the 24h minimum range filter inactive at the start.

If the tape starts when trading begins, set `warmup_us = start_us`. For short windows that depend on individual trades, supply earlier trades and set `warmup_us < start_us`. Candles seed indicators without creating trades. With no explicit candles for a market the calculator can group older mini-candles from the initial `.bin`. It uses the high as the open and the low as the close for those groups.

### Compare variants in one run

Use run mask 16 to compare settings on one tape. Each variant has its own balance, positions, trigger keys and penalties. Strategies inside one variant share an account. To test two strategies that trade together, include both in the same variant.

1. In binary mode send the schema blob once. In text mode omit the schema.
2. Send the variant count u16 (1–4096). For each variant send a snapshot blob or strategy text blob, then its active count u16 and the active IDs u64. For text, zero selects the checked blocks in that variant.
3. Write markets, segments, options, any five-minute history and any scenario once. For two text variants with candles the combined run flags are `8 + 16 + 32 = 56`.

Get still returns state 1 and three blobs. The first blob starts with result count u32. For each variant in request order read status u32. Zero is followed by the three length-prefixed blobs of a [single run](#read-a-completed-run). A nonzero status is followed by one error string. The two remaining outer blobs are empty. Check for a whole-request error before decoding variants.

For a large comparison, add mask 1 to omit events. Rerun a selected variant with Reuse and events enabled to see its orders. For repeatable comparisons keep the same seed and mask 4 from the first run.

### External events

With no external events, end the request after global settings or the five-minute history if present. To supply user actions or external signals, append records in time order with no total count. Each has timestamp i64, market number u16, strategy ID u64, body length u16 and body bytes. The strategy type selects the body.

- **Manual.** Action u8 and nonzero entry ID u64. For new entry (1), append side u8 (0 long, 1 short), price f64 and order size f64. Zero price asks the strategy to calculate it. For a conditional entry (2), append side u8, trigger price f64, offset percent f64 and size f64. Use a new ID for each entry within the strategy.
- **Manual changes.** Actions 3–10 refer to an existing entry. Append a one-based leg u8, with zero for all. Move entry (3), move take profit (5) and move stop (6) take a price f64. Panic Sell (7) takes an on/off byte. Split (9) takes a count u8 from 2 through 20. Cancel entry (4), merge (8) and sell a SplitPiece (10) end after the leg.
- **Alerts.** Action u8 and nonzero figure ID u64 within the market. Delete (2) ends here. Create or update (1) takes a shape u8 and points, each a timestamp i64 and price f64. Horizontal (1) has one point. Line (2), Fibonacci (3) and rectangle (5) have two. Triangle (4) has three. Fibonacci also takes a middle level f64, with zero selecting 0.618.
- **Watcher.** Address as 20 raw bytes, a byte indicating other markets in the message, then fill count u16. Each fill has flags u8 (1 short, 2 opening, 4 taker), price f64, turnover f64 and signed position before the fill f64. Group records for one message at the same timestamp in strategy order.
- **NewListing.** Trading start i64 (zero if already trading) and available coins f64 for SellFromAsset. The record timestamp controls when the listing becomes visible to strategies.

### Replay a MoonShot entry

To compare exits after an actual purchase, append one [external event](#external-events) for the active MoonShot strategy. Choose the state at the event timestamp within `[start_us, end_us)`. The event runs before a trade with the same timestamp. Earlier data still warms up the indicators.

| State | Event body in wire order | Behavior |
| --- | --- | --- |
| Resting entry order | mode 1 u8, side u8, limit price f64, quantity f64 | The order is already on the book. MoonShot can move or cancel it, including through `AutoCancelBuy`. A fill is not guaranteed. |
| Completed entry | mode 2 u8, side u8, average price f64, quantity f64, optionally `lag_tp_ms` i64 | The model books a maker fill. The notification can set the purchase key and start the exit when `AutoSell` is enabled. |

Side must match `Short` (0 long, 1 futures short). Supply the balance before entry and the actual quantity in order units. Quantity must match the quantity step. A resting price must match the price step, but a fill average may fall between ticks. Sending both events creates two entries. The specified strategy uses only the supplied entries across all markets for the run. Other strategies still operate normally.

For mode 2, a positive `lag_tp_ms` requires `AutoSell`. It fixes the whole time from entry completion to first take-profit placement at the exchange, including `SellDelay`. Omit it when comparing different delays. Zero, a negative local timing measurement or an absent field keeps normal timing.

For example, the position contains three units at 100. Its first take profit should reach the exchange 35 ms after the fill. Use the same strategy ID in all variants and append this record once after the common settings and optional candles.

```python
from struct import pack

body = pack("<BBddq", 2, 0, 100.0, 3.0, 35)
event = pack("<qHQH", fill_time_us, market_no, strategy_id, len(body)) + body
```

To test whether a resting long order at 95 would fill, use the placement time and `pack("<BBdd", 1, 0, 95.0, 3.0)` instead. For an ordinary portfolio test, omit these events so each strategy must obtain its own entries.

## Read a completed run

After the Get state byte 1, read three blobs in order. Save the input's market and strategy mapping with the result. IDs for events, orders and deals are local to a run. No section has padding.

**Summary, in order**

| Types | Fields |
| --- | --- |
| u8, u64, i64, i64 | format version (1), seed, trading start, end |
| 3 × u64 | exchange trades processed, deal count, event count |
| 8 × f64 | initial balance, free balance, reserved, realized net, unrealized, fees, final equity, maximum drawdown in account currency |
| 3 × u32 | outstanding orders, open positions, commands in flight |
| string, u16, strings | model and source versions, number of notes, that many notes |

**Deals** are consecutive rows. Each starts with the following 124 bytes. [Optional fields](#optional-deal-fields) change the row size. Realized net already includes fees. An open position has no fabricated final sale. When no exit occurred, exit time and price are zero.

| Types | Fields |
| --- | --- |
| 5 × u64 | deal ID, strategy ID, tape ID, entry order ID, exit order ID |
| u16, u8, u8 | market number, side (0 long, 1 short), status (0 open, 1 closed) |
| 2 × i64 | entry time, exit time |
| 8 × f64 | entry price, exit price, quantity entered, quantity exited, fees, realized net, mark price, unrealized |

### Optional deal fields

The library appends the selected fields to the 124-byte base row **of each deal**, including in every successful batch variant. Read the snapshot first when both bits are set. The row size is 224 bytes with mask 64, 125 with mask 128 and 225 with both. Check `deal_blob_length == deal_count * row_size` even when chart events are disabled.

**Mask 64.** Read 23 consecutive f32 values in the following order, then one i64. The snapshot reflects data available to the strategy at entry. MoonShot refreshes it when entry completes. Missing BTC, exchange deltas or mark data can leave zeros. Check which series were supplied before interpreting zero as a flat market.

| Positions | Fields in order |
| --- | --- |
| 1–7 | BTC deltas 1h, 24h, 5m, 1m, exchange deltas 1h and 24h, BV/SV ratio |
| 8–15 | Hourly pump, hourly dump, symbol deltas 24h, 3h, 1h, 15m, 5m, 1m |
| 16–23 | PriceBug, minute volume delta, hourly volume, fast hourly volume, daily volume, one-minute arbitrage range, 5s delta, mark price deviation |
| Final i64 | LagTP in milliseconds from last entry fill to the first take-profit placement at the exchange. Zero means no measurement. |

**Mask 128.** Read a u8 describing the last exit fill. Use deal status and exited quantity to check whether anything remains. If the original take profit fills while a PriceDown move is in flight, the code is 19. If the replacement fills, it is 15.

| Code | Exit reason |
| --- | --- |
| 0 | No exit fill yet |
| 1–4 | Key, formula, filter, delisting |
| 5–7 | First, second or third stop loss |
| 8–11 | Trailing stop, BV/SV, VStop, exchange stop |
| 12–16 | SellShot, SellSpread, SellLevel, PriceDown, Pump |
| 17–19 | Filter-driven limit exit, trader command, original take profit |
| 20 | Forced isolated liquidation. Exit order ID is zero |

### Chart events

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
| 19 | Isolated liquidation. Price is the triggering mark or trade, quantity is the remaining size closed, side is the closing direction and order ID is zero. Cancellations caused by liquidation carry reason 20 |

Follow cause ID to the previous event ID. Zero indicates no link. A key can have a timestamp and a cause without a price. Its reason is 0 for a signal, 1 for a purchase or MoonShot refresh, 2 for profit and 3 for loss. Repeated refreshes may keep the original marker. For a liquidation, follow the deal ID even though the order ID is zero.

For an order line, draw changes at **placed, moved and cancelled**. A fill between move sent and moved can still execute at the old price. A fill and the bot's notification can also differ in time. A strategy that needs a purchase key can react only once the key is set. This distinction matters even when two executions have the same average price.

## What the result can tell you

Check the notes for missing inputs, skipped parameters and modeled quotes. A trade-only recording cannot reveal queue position or exact resting volume. The model can estimate book levels from earlier traded volume. It does not simulate venue refusals, bans or API quotas. See [isolated margin](#isolated-margin-and-liquidation) for leverage, forced exits and approximations. Spot inventory for selling existing coins short is unavailable in v1.

**Liquidity at execution.** When an order crosses the market, the model estimates how much can trade at each price. It can use up to 128 subsequent trades within half a second to estimate depth, stopping at a reversal. This lookahead affects the fill estimate and the balance that follows. It does not deliver future signals to strategies. Ending the recording during that half-second can change the estimate. When these trades are insufficient, the model can estimate slippage from recent price changes and volume on each side.

For example, a sale of 21 units can use 3 at 100, 6 at 99.80 and 12 at 99.60 for an average of about 99.71. A sell limit of 99.70 allows only the first 9 units in that example. The other 12 remain on the book. For a take profit placed during a rebound, the model can also use the volume and price movement since the last entry fill. Repeating an old bid or ask with a new timestamp makes a stale quote appear fresh and can distort this estimate.

**Futures exits.** On isolated futures, `StopAboveLiq` uses the estimated liquidation price after the bot receives the fill. Cross margin supplies no liquidation level. `PriceDownAllowedDrop` and the separate `DontSellBelowLiq` safeguard on leveraged isolated positions still apply.

**Market orders during a sharp move.** The trade tape and mark price cannot tell you which price limits the exchange enforced for an instrument when the order arrived. MoonBacktest assumes the entire remaining quantity fills once a price is available. In live trading, the exchange may have filled only part of the order or cancelled it entirely. Closing the rest with a limit order can change both the exit time and the average price.

Combo, Top Market, Telegram and UDP strategies are excluded. A signal on one symbol may depend on another market's key or funds. Compare a linked set in one run and inspect both the events and the ending positions before drawing conclusions.
