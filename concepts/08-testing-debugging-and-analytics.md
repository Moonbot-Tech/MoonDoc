# 08. Testing and debugging strategies: "Filters on charts", the Pencil, the Emulator, BackTest and reports

> **Official Moonbot documentation:** [Emulation Mode](https://moonbot.pro/documentation/menu-button/emulation-mode?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) | [BackTest](https://moonbot.pro/documentation/menu-button/backtest?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) | ["Filters on charts" Button (funnel icon)](https://moonbot.pro/documentation/main-terminal-window-with-advanced-settings/funnel-button?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) | ["Pencil" Button](https://moonbot.pro/documentation/main-terminal-window-with-advanced-settings/pencil-button?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) | [Main Reports Area with Settings](https://moonbot.pro/documentation/reports-window/main-reports-area-with-settings?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) | [Log Analyzer](https://moonbot.pro/documentation/menu-button/log-analyzer?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts)  
> **Related sections:** [01. Coin selection and filters](01-market-selection-and-filters.md) | [02. Detects and signals](02-detect-pipeline-and-signals.md) | [04. Triggers and sessions](04-triggers-and-master-slave.md) | [06. Orders, take-profits and stops](06-orders-exits-and-stops-cascade.md) | [07. Kernel and VPS](07-kernel-vps-and-infrastructure.md) | [Reference: log entries and exchange codes](../reference/exchange-errors-and-logs.md) | [Archetype 04. Scout and sniper](../examples/strategies/04-master-slave-scout-and-ladders.md)

---

## 1. What is checked with what

A new strategy almost never works the first time: the sign of an offset is mixed up, the volume ceiling stands at zero, the formula waits for data that is not there yet. Finding this out on a real account is expensive, and waiting for a suitable spike on the live market takes long. In Moonbot each stage of checking has its own tool, and each answers its own question:

| Question | Tool | What it proves | What it will not show |
| :--- | :--- | :--- | :--- |
| Why is the strategy silent on this coin? | **"Filters on charts"** (the funnel icon) | Which filter or pause holds the strategy right now | Refusals at the signal stage and the reason why the impulse did not reach the detect threshold |
| How will the strategy handle a spike of the needed shape? | **The Pencil** (the Pen tool) | The geometry of the entry and exits: where the order will stand, where the take-profit, stop, trailing, trigger will fire | Behavior on a real trade feed with a real order book |
| How does the strategy live on the live market? | **Emulation mode** | Filters, detects, strategy links, sessions and formulas on the real trade stream | The queue in the order book, partial fills, slippage, network delays |
| What would my strategies have done during this spike? | [BackTest](#classic-backtest) on `.bin` recordings | **Play** replays the market at ×1. **Calculate** returns a chart and report on a simulated account. | Your place in the real order queue |
| What would this strategy have done on the minutes around my own trades? | [MoonTerminal Backtest](#moonterminal-backtest) | **Count** runs the current settings and **V1** on the ticked tapes. No order is sent. | The exchange queue, a historical order book, liquidation, and anything outside those tapes |
| Where does the strategy earn and where does it give back? | **Reports**, Log Analyzer, the MoonTerminal tuner | The result by coin, time, filter values at entry; execution quality | The trades the strategy skipped |
| Is the strategy to blame at all? | The **Problems** window | What hinders the terminal: memory, network, exchange, keys, agreements | Errors in the strategy logic itself |

```mermaid
flowchart LR
    F["Filters on charts<br/>why it is silent"] --> P["Pencil<br/>geometry of levels"]
    P --> E["Emulator<br/>live market without orders"]
    E --> B["BackTest<br/>past impulses"]
    B --> R["Real account<br/>with the minimum order"]
```

The last step cannot be replaced by anything: only a real order shows the queue, slippage and delays that neither the emulator nor the backtest has. The site recommends exactly this order — after the emulator, trade with the minimum order.

---

## 2. "Filters on charts": why the strategy is silent

The **"Filters on charts"** button (the funnel icon above the chart) turns on the output of reasons in the upper left corner of the coin's chart: next to the name of each running strategy — the check on which the coin was cut off, for example `3h delta (14.20%) doesnt match strategy range (0.00% .. 10.00%)`. A right click on the icon opens a menu:

- **Show Filters** — the failure reasons themselves. One line per strategy — the first in the check order; after removing the reason you may see the next one. Details on `EMA` conditions are visible only on a full-screen chart; in a small window the formula is marked with the general "EMA filter not passed" entry.
- **Show Session** and **Hide zero sessions** — the accumulated result of the strategies' sessions on the coin (only for strategies with `IgnoreSession = NO`), without zero lines.
- **Show MoonShot price corridor** — the green corridor in which `MoonShot` keeps its order; you can see how the strategy returns the order to the center as the price moves.
- **Scroll Filters ALT+Wheel** — scrolling the list when there are many strategies.

"Filters on charts" is responsible only for filters and pauses. If there is no line and still no order, there are two causes: the detect condition itself was not met (the impulse did not reach the thresholds), or the refusal happened at the signal stage — the re-check before placing, balance, minimum lot, a conflict with an open position. These refusals are written to the `logs/LOG_YYYY-MM-DD.log` log: the signal line carries the reason (`Max active orders is …`, `Free balance (…) is not enough`, `Newly added coin!!`), and the re-check before placing writes `FilterCheck Before Buy: market no longer meets the conditions`. The order of all checks is in the [reference](../reference/filter-execution-order.md), the life of filters inside a trade — in [chapter 01](01-market-selection-and-filters.md#6-how-filters-live-through-a-trade).

---

## 3. The Pencil: draw a spike and see how the strategy handles it

A strategy for a five-second spike or a cascading sell-off on a calm market can wait for its move for days. The Pencil lets you not wait: draw the price trajectory with the mouse and see how the strategy takes the detect, where it places the order, how it manages the take-profit and where the stop fires.

### How to draw

The **Pencil** button above the chart opens the drawing tools. Drawing a price path requires separate access. In Classic 7.77 A3, MoonBonus enables the **Emulator** checkbox for the **Pen** tool. Select it to use **"Draw as price line"** mode. Hold `Ctrl` and draw a line with the left button **to the right of the current price**, with a gap from the last trades. When the chart reaches the start of the line, trades run along it — the drawn trades — and the strategies handle them as real: detect, buy order, fill on crossing, take-profit, stop, trailing, triggers. For a sharp spike it is enough to put a point or a short line below the price — the chart will drop to it.

It is more convenient to draw on a coin with a dense feed (the site advises `BTC`): the drawn line lies more evenly. Before drawing, stretch the chart with the mouse wheel and turn off auto-scrolling so that there is room on the right. Right-click on a figure — delete it, `Ctrl+Z` — undo the last one.

### The drawn price is real for all strategies

The drawn trades get into the coin's feed, and **all** running strategies react to them, not only the one you are checking. The **Emulator** checkbox of the Pen does not check the terminal's mode: if the terminal is in real mode, a live strategy will answer the drawing with a real order at the exchange's real price. So the order is this:

1. First **Menu → Emulation mode** (or a separate terminal for experiments), then drawing. The emulation mode of a single strategy (the "Emulator" checkbox on the `Main` tab) protects only that strategy.
2. In a client + kernel pair (`FullProxy`) the drawing goes to the kernel and merges into the coin's common trade stream for all the kernel's strategies — the global emulation mode is needed **on the kernel**, and before drawing it is worth making sure it has been applied. The kernel does not accept points farther than about a minute from the current moment — draw in short fragments close to "now".
3. After the experiment, **reload the charts** (Menu → Reload charts or the Reload Chart hotkey): the coin's deltas and averages keep carrying the drawn price until the history is reloaded, and the filters on this coin calculate from distorted data. If there is no Load Charts module, the site recommends drawing on a separate terminal.

### Trace: order trajectories on the chart

In the same Pencil menu the **Trace** tool draws the traces of buy and sell orders and stop lines over time — you can see how the strategy re-placed the take-profit and where the stop stood at each moment. The **Opacity** slider sets the transparency, **Trace Clear** clears the traces on the coin opened in full screen. This is faster than reconstructing the re-placements from the log.

---

## 4. Emulation mode: a live market without orders to the exchange

The emulator takes in the real stream of trades, order books, liquidations and deltas, but fills orders inside the terminal: not a single request goes to the exchange, the balance does not change, API limits are not spent. It is both a manual scalping simulator on real quotes and a proving ground for auto strategies: filters, detects, triggers, sessions and `CustomEMA` formulas are checked on the live market without capital.

### Two levels of enabling

| Level | Where | What it switches to emulation |
| :--- | :--- | :--- |
| **The whole terminal** | **Menu → Emulation mode**; after confirmation a red `== EMULATION ==` label lights up to the right of the "Menu" button | All strategies and manual clicks. Switching it off returns real mode at once, without a warning |
| **One strategy** | The **"Emulator"** checkbox on the `Main` tab (in the strategy file `EmulatorMode=YES`) | Only this strategy; the others and manual trading keep working with real money |

Emulator trades are visible everywhere, but marked: in the log and Telegram — `(Emulator)`, on an order on the chart — `(E)`, in the reports — the **"Emulator"** checkbox, which switches the table to virtual trades (they are not shown together with the real ones).

### What the emulator models and what it does not

There is one fill rule: a limit order is considered filled when a market trade has **passed through** its level — and then **the whole size fills at once**. Touching the order price without trading through it does not count as a fill, although on the exchange you might have been filled if you stood first in the queue. An order that already crosses the market when placed fills at the market's best price. The fee is accounted for. Not modeled are the queue in the order book, partial fills, the influence of your size on the order book and network delays — so emulator results look better than real ones, and trades of a large size on a thin order book lie the most. Control the liquidity for your working size with volume filters and `BuyOrderReduce` ([chapter 01](01-market-selection-and-filters.md)).

**A virtual entry can be larger than you requested.** Classic can raise a small order to 1.5 times the market's minimum lot value before rounding. This can happen even when you have funds available and the order already meets the exchange minimum. See the [6 USDT example on Binance futures](../reference/station-mcp-guide.md#orders).

Balance and leverage can limit each order, but open virtual positions do **not** reserve margin. Check the combined size of a grid or linked strategies in the reports to see whether your account could support all those positions at once.

Two things cannot be checked in the emulator: joining take-profits by `JoinSellKey` (virtual orders are not merged — a link with a common key works only on real orders, [chapter 04](04-triggers-and-master-slave.md)) and the `DontSellBelowLiq` / `StopAboveLiq` liquidation protections (they can hold back a virtual exit — switch them off for the duration of tests).

### The Autotrading module and the emulator

Part of a strategy's conditions — the `CustomEMA` and `SellByCustomEMA` formulas, triggers, strategy sessions, `MShotRepeat*` repeat shots, the `Spread`, `EMA`, `Activity` detects — work with the **Autotrading** module **or in the terminal's global emulation mode**. The "Emulator" checkbox of an individual strategy does not replace the module. Hence the trap: a "master → slave" link works perfectly in the emulator, while on a real account without the module the conditions are silently skipped — the slave enters without the master, the shield does not block. Check a strategy in the same access configuration in which you are going to trade. A free account can place real orders. Check the order limits on the connected core.

### A scout in the emulator and how it touches live trading

An emulator strategy is often kept as a "scout": it watches the market, catches the first signs of activity and lights the key of a live strategy ([chapter 04](04-triggers-and-master-slave.md), [archetype 04](../examples/strategies/04-master-slave-scout-and-ladders.md)). Its virtual trades are not as harmless as they seem:

- a closed virtual trade **is added to the coin's market session** just like a real one and moves the `SessionProfitMin / Max` of the live strategies on this coin; it also updates the scout's own session;
- a losing virtual trade switches on the `TradePenaltyTime` (after one) and `PenaltyTime` (after three in a row) pauses in all strategies where they are set, and lights `TriggerKeyProfit` / `TriggerKeyLoss`;
- all active orders, including virtual ones, count toward the terminal's common limit — the `Max Orders` field (by default `30`; the **"Unlimited orders"** checkbox allows setting more): a scout on two hundred coins may leave no room for the live sniper;
- the global **"Ignore Emulator Trades"** checkbox (autostop settings) excludes virtual trades **only** from the terminal's common result-based autostops — it protects neither the market session, nor the strategy session, nor the pauses.

The rule: on spot give the scout **`AutoSell = NO`** and `ActiveTrigger = NO` — a virtual buy without a sale completes its task at once, without a take-profit, closing and side effects. On futures `AutoSell` is hidden and forced to `YES`: the scout holds the virtual position until it closes and all that time does not re-arm on this coin — give it closing conditions (`SellPrice`, `StopLoss`) and leave its session thresholds off. A `MoonShot` scout can separately be allowed a repeat shot while the position is still open (`MShotRepeatAfterBuy` with its conditions and repeat window) — this is a repeat entry, not an exit.

---

<a id="classic-backtest"></a>

## 5. BackTest: running a strategy over recorded trades

Open **Menu → BackTest**. Starting with the **7.77 A2 test build of 64-bit Moonbot Classic**, you can use the same recording in two ways.

| What you want to do | Choose | What happens |
| --- | --- | --- |
| Watch the bot react as the spike unfolds | **Play** | The recording runs at ×1 in your current session. This turns on the global emulator. |
| Compare strategy results without waiting for the recording to finish | **Calculate** | [MoonBacktest](../reference/moonbacktest.md) runs locally on a separate virtual account and opens the finished chart. It leaves the global emulator setting unchanged. |

**Why can the fills differ?** Suppose you have a resting buy for 10 coins. A sale of 3 coins goes through below your limit. The player’s emulator fills all 10. In Calculate, at most 3 can fill from that trade, and other eligible orders may take part of that quantity.

### Calculate from a recording

1. Connect Classic to the exchange and tick the strategies in **Strategies**. Apply any parameter changes. While the strategy window is open, the checkboxes there determine which strategies run.
2. Select `.bin` files for coins listed on that exchange. **File time: auto** treats recognized exchange archives from the converter as UTC and chart cuts as local time. For a chart cut on another computer, choose the time zone used to save it. From A3, **BTC data only** keeps a Ctrl-selected BTC recording as background for indicators and does not trade BTC. The coin you want to trade has to be selected in the same set. With that option checked, the calculation requires both recordings.
3. Choose **Calculate**. The strategies share one simulated account and a set of trigger keys. On Binance USD-M in Multi-Assets Mode, the opening balance uses the total wallet in USD. With 10 in the wallet and 8 available, the test starts at 10. No order goes to the exchange.
4. Open **BT report** on the result chart. In A2 it can show earlier runs. From A3 it opens filtered to this run. Clear the filter to compare runs. **Manage data → Clear BT** deletes **all** backtest deals after confirmation.

From A3, a compatible library also supplies coin and BTC deltas, volumes and `LagTP`. Classic can retry without these [optional fields](../reference/moonbacktest.md#optional-deal-fields) if the library is too old. When the status asks for a library update, zeros in these columns are missing data.

**Check the input before interpreting a zero.** A formula that reads BTC needs a BTC recording for the same period. A minute EMA can need about 90 minutes of earlier trades for warmup. A strategy that reads liquidations also needs that market’s liquidation history. Check the calculation notes for missing data.

**Before resuming trading**, check **Ignore Emulator Trades** in the loss autostop settings. With it off, newly added backtest rows can count among the last trades even if the recording is old. Enable it to exclude both backtest and ordinary emulator trades. To keep counting ordinary emulator trades, save any results you need before using **Clear BT**.

Use recordings that cover the same time. In A2 an order can remain open across a gap between files. From A3, Classic rejects gaps between recordings for one coin. Run those files separately. For several coins, Classic uses their common time range. Without an overlap you get `No common recording time`.

**Access.** In the 64-bit Classic 7.77 test builds, **Calculate** can use existing recordings without the BackTest module. **Play**, **Download Examples** and the exchange archive tools require PRO and the BackTest module. Classic 7.75 has the player only.

### Where the recordings come from

- **From the `logs` folder.** The terminal saves the tick chart of **every closed trade** (detects without a trade are not recorded separately) and deletes these files together with the old logs — by default after `7` days (Settings → Advanced). To keep a recording from disappearing, mark the trade in the reports with the **"Important"** checkbox: the file is copied to `Logs\Important` and `BackTest\Important`. Do not keep reference recordings in `logs`.
- **Exchange archives** from the lower zone of the window: exchange, Spot / Futures, day (`Daily`) or month (`Monthly`), coin, date. Available are Binance Spot from August 2017, Binance Futures from January 2020, Gate Spot from January 2018, Gate Futures from November 2019; for Bybit the `.csv.gz` archive is downloaded from the exchange's website by yourself and opened with the **Use Bybit gz** button. The `Not Found` label means a wrong coin or a date with no trading.
- **"Download Examples"** — a selection of volatile episodes from the Moonbot server into the `BackTest` folder.

### Play a short segment at real speed

Playing a day of data takes a day. To study one spike, open the file with the **Eye** button, select **Scissors** and use `Ctrl` + left click to mark a segment. Confirm to save a new `.bin` file in `BackTest`. Show trades when cutting. Mini-candles alone give the player no trades to replay. Include only as much quiet time before the spike as you want to wait.

### What in a backtest is historical and what is live

**Play** uses a live market to host the recording. If the original coin is unavailable, the player can use another market. The trade prices are scaled to that market's current level, the dollar volume of each trade is preserved, the mark price is played back if it was recorded. Switching emulation off stops the run. Several selected files play simultaneously, each on its own chart.

The player still uses live inputs such as funding and other markets’ prices. The book drawn on the chart is synthetic. A strategy can read the host market’s order book, so a wall on the replay chart does not tell you what the strategy saw. The recording cannot reproduce the historical book, liquidation feed or external signals from Telegram, UDP or Watcher. Reload the chart history after replay.

Repeating **Play** can change the result. A timer may check the market just before a spike on one run and just after it on another.

<a id="moonterminal-backtest"></a>

### Test a strategy on recorded trades

In [MoonTerminal v0.75.1](https://github.com/Moonbot-Tech/MoonTerminal/releases/tag/v0.75.1), open **Analytics → Strategy Tuning → Backtest**. Choose which trades to replay.

- **Around your own trades.** While running, MoonTerminal records market trades for about ten minutes on either side of your trades. These tapes omit other parts of the day. They can show additional entries inside the recorded minutes, but cannot tell you how often the strategy would have entered outside them.
- **Over a period.** Choose **Download…** and select an exchange, coins and UTC dates. Check the estimated size. Under **Keep**, choose **everything** for continuous coverage, or **only pieces by conditions** for a smaller sample. The latter option is available from v0.75.1.

**Count** runs one strategy on the checked tapes with its current settings and with **V1**. It sends no orders and leaves the strategy on the core unchanged. If the library is missing, click **Install**. You can stop a calculation and keep completed results.

A tape contains trades, not the historical order queue. The calculator estimates bid and ask from trades. Check the notes for missing BTC data, a short warmup or a signal source the tape does not contain. The [Station tools](../reference/station-mcp-guide.md#backtest) can run several strategies on one simulated account. A custom program can supply additional series through [MoonBacktest](../reference/moonbacktest.md).

**Choosing pieces changes the question.** If your shot can enter on a 0.8% move but you keep only spikes of at least 1.5%, the sample can omit valid entries. Across a gap the price may have changed a delta, hit a stop or filled a target. Missing time is unknown, not a stretch of quiet trading.

**Unfold the sets…** shows stored collections and how much space deletion would free. **Pick out…** extracts pieces from an existing set. A looser filter cannot recover trades already discarded. Start again from the complete set or download the period again. **Clean** removes tapes no longer needed by a trade or collection.

---

## 6. Reports and statistics: what to count as the result

### The Reports window

The **Reports** window holds all the terminal's trades with filters by status (active, closed, with deleted), period (the time and date menus "From" / "To", counting by open or close date), coin and strategy (the **Filter** field; **Filter2** accepts `+` and `−` to keep only profitable or losing ones), direction `Long` / `Short`. The **"Emulator"** checkbox switches the table to virtual trades. A trade's line shows the source (`Manual` / `Automatic` / `Signal`), the strategy and the close reason — `Sell Price`, `PanicSell`, `StopLoss`, `TrailingStop`, `Auto Price Down`, `Sell Level`, `Manual`; a click on the coin opens its chart, the **To strategy BL** / **To global BL** buttons send the coin to the strategy's or the terminal's black list. The comment field keeps the filter values at the moment of entry — volumes, deltas, formula results — and it is from these that statistics are built later.

**Why did trades disappear under Enabled only?** MoonTerminal uses the strategies checked on the core today. Uncheck a strategy now and its past trades leave the table, totals and export. Manual trades stay. A liquidation follows the strategy it belongs to. Until a core’s strategy list arrives, its trades stay visible with a warning. Opening the report for one specific strategy clears this filter.

**Hiding trades and deleting a strategy.** Delete hides report rows. Use **Deleted only** and **Restore** to bring them back. In Analytics, choose whether to hide just the trades or also delete the strategy. In v0.70.4 stop the strategy first if you want to delete it. Hiding a row leaves the position and orders on the exchange.

**In a MoonTerminal build from tag `v0.71.0`**, Analytics can stop the strategy being deleted if this leaves the others unchanged. Stop the last running strategy manually. If other checkboxes disagree with the reported running set or changes are pending, reconcile the selection first. Deletion and hiding are separate steps. If the core rejects hiding because its report database changed, the strategy may already be gone. Refresh the report and select the rows again.

The `LagTP` column is the delay between the buy fill and the placing of the take-profit: a positive number is calculated from the exchange's timestamps, a negative one from the terminal's clock when the exchange did not send a timestamp. It also includes the deliberate `SellDelay` pause. **Manage Data** cleans the database of old trades; the "Delete Only Emulator" checkbox removes the virtual ones without touching the real ones.

**`Profit` and `ProfitAbs`.** In this Reports window, `Profit` is the settled result divided by the stored spent amount, and `ProfitAbs` divides that ratio by leverage. MoonTerminal **v0.65.13** uses `ProfitAbs` for the return on the traded amount. It divides by leverage only on a core whose spent amount is the margin that core posted. Where the spent amount is already the full traded amount, MoonTerminal's `ProfitAbs` matches its `Profit`, and this window's `ProfitAbs` equals that figure divided by leverage. A zero or missing leverage leaves the MoonTerminal cell empty.

**Profit factor** is the sum of winning results divided by the absolute sum of losing results. A group adds those two sums and divides once. Averaging the PF cells of the rows gives a different number. Wins and no losses show 99. A row that only lost shows 0.00. With nothing closed the cell is empty.

In MoonTerminal v0.75.1, look for **PF** after **Win rate** on the Analytics strategy list. The total row leaves PF blank. Adding the row ratios would give a misleading result.

In **Profit Monitor**, v0.75.1 shows **Win rate** and **PF** together when there is room. In later source builds, open **Monitor settings → Table** to enable each column separately. Widen the window if an enabled column is still hidden.

**Opened, Closed and the volume columns in MoonTerminal.** Published **v0.68.3** prints **Opened** and **Closed** with seconds (`YYYY-MM-DD HH:MM:SS`), in the zone that column already uses. A column narrower than that text, including one saved by an older build, shows the minute in the cell and keeps the seconds in the hover. Widen the column, or double-click its divider, and the cell shows the seconds. CSV, Excel and copying the row always include the seconds. A missing time stays blank. **H. Vol**, **HVolFast** and **D. Vol** are shortened in the cell: `12345` reads `12.3 k`, and `188790000` reads `188.8 m`. The hover, sorting, CSV, Excel and copying the row keep the stored number. Use that number when you copy a volume into a filter. **Settings → General → Number shortening** changes only the unit's spelling, **Like MoonBot** (`12.3 k`, the default) or **Compact** (`12.3K`), and applies after you save.

**Why is the exit arrow at a price I never saw trade?** If half your order sold at 100 and half at 104, the report shows 102 even if nobody traded there. MoonTerminal can draw separate arrows for the fills. It reconstructs the last piece so the weighted average matches the report.

In v0.71.3, if any piece falls more than one price tick outside its own completed one-minute candle, the chart falls back to a single arrow at the report average. A missing or unfinished candle cannot rule out a fill. The average arrow fades if it lies outside the completed closing candle. Hover over the arrow to inspect the exit before treating its height as an execution price.

<a id="report-check-did-not-finish"></a>**When the MoonTerminal report check does not finish.** In MoonTerminal v0.69.2, Report and Analytics can show **The replica integrity check did not complete.** History already in the file stays readable, and new trades are not written. That notice does not mean the file was found damaged. **Start a fresh replica**, then **Set aside and start**, copies `reports.sqlite` and its `-wal` and `-shm` files into the recovery folder and moves them there. Nothing is deleted. The notice that follows names the folder. Report and Analytics stay empty until the connected cores send their history again; a long history takes a while. Trades a core no longer keeps remain only in the saved copy. Leave about as much free disk as the current file. While the copy runs, history is unavailable, and recording starts when the copy finishes. If another program holds the file, or the disk is short, the files stay in place and history stays readable. The notice reads **The reports replica could not be set aside.** and the button is offered again. Closing that program and restarting MoonTerminal can let the same check finish on the current file. The button is how to record again without that restart, and it starts a new file. If the recovery copy cannot be withdrawn, the button is not offered again and the notice reads **Safe automatic reports recovery did not complete.** The next start of MoonTerminal finishes that move. Under **Settings → Storage → Data by core**, deleting a core's report data does not wait on a writer that is not recording: the reports line says recording is off this session and points at the notice. A notice that the replica is damaged is a different case and does not offer this button. A station process has no Report window for the button. Recording stays off for that session, and the next start runs the check again.

**The Total at the bottom of the window.** The numbers in the bottom line are calculated over all rows of the current selection, not only the displayed ones: `Avg.Order` is the average order size (the sum of sizes divided by the number of rows), the percentage next to it is the profit relative to the sum of sizes, and `Total %` is the profit in units of one average order, **not the growth of the balance**. An example without leverage and funding: `61` rows, sizes totaling `2070 $`, profit `14.27 $` → the average order `33.93 $`, next to it `+0.69%`, `Total +42.1%`. The `Avg. order with Leverage` switch changes whether the size is taken with leverage; funding rows count toward the number of rows and the profit but not toward the sum of sizes; for open trades the current valuation counts toward the profit. When comparing strategy variants, align the selection: filters, period, closed and open, real and emulator, leverage mode.

Sessions are a separate cut of the result: a coin's market session adds up everything that closed on the coin (including the emulator), a strategy's session — only its own trades. How they switch on pauses and change the order size is in [chapter 04](04-triggers-and-master-slave.md).

### Log Analyzer: execution quality from the log

**Menu → Log Analyzer** parses **one selected** `logs/LOG_YYYY-MM-DD.log` log file and outputs: the number of signals, the number of orders — emulator and real separately, and for the real ones the details: how many orders filled during a re-placement, the `Avg Orders simultaneously` indicator (in the current version this is the sum of task lifetimes, not the average number of standing orders — do not use it to assess load), the average order lifetime, the average number of upward and downward re-placements and their total number. This answers the question "am I losing profit on slow take-profit placement and idle re-placements" — ask it on the VPS, not on the home PC. The filled orders of the coin opened in full screen are printed to the log by the **Orders History** command.

### The strategy tuner in MoonTerminal

In MoonTerminal the **"Analytics" → "Strategy Tuning"** window lays the trade database out along four axes: **by filter** (the distribution of profitable and losing trades by the indicator's value at entry and a recalculation of the result when a range is cut off), **by coin**, **by time** (hours and days of the week — the basis for `WorkingTime` / `WorkingWeekTime`) and **entry / exit** — a replay of the recorded feed around each trade with different exit and stop parameters. Two limitations to keep in mind:

1. The tuner’s entry/exit card works **only on trades that happened**: it will honestly say what a deeper entry or a different take-profit would have given, but it will not show the trades the strategy skipped. A variant with a closer entry is therefore understated — the spikes the real order did not reach did not get into the report. The entry is modeled only for `MoonShot`; for the other types the exit and stops are iterated. To run the strategy over the recorded minutes around those trades, use [Backtest](#moonterminal-backtest).
2. The "by filter" cut checks the number saved in the report directly, while the live filter can be composite: `Delta_3h` and `Delta_24h` also take the hourly delta into account, `MarkPrice` reads the sign relative to the trade direction, `BinancePriceBug` holds a pause after a burst. Re-check the found boundary against the meaning of the filter from [chapter 01](01-market-selection-and-filters.md).

The entry and exit controls below apply to MoonTerminal.

**Filters can enable more than the edited bound.** Muted bounds are factory defaults, not disabled filters. Saving a supported filter bound in an ignored section enables that section and clears `IgnoreFilters` when necessary; the `DropsPriceDelta` detect threshold does not do this. Clearing a section's ignore flag activates all its saved bounds. Clearing `IgnoreFilters` also activates every other section whose own ignore is off. Read the save confirmation: it names bounds that will become active even though this edit does not change their values. With several strategies selected, each keeps its own values.

The forecast includes only constraints represented in its grid. Time, price, ping and other limits can affect live trading without appearing in that forecast. `NextDetectPenalty` can become active when `IgnoreFilters` is cleared even though it is absent from the confirmation. If you replace a Delta2 or Delta3 window and edit only one bound, the other side retains its stored number. Check both sides before applying. Unsupported fields, such as leverage and mark-price bounds on spot, are omitted from the save; explicitly enabling a section remains an independent change.

**Compare a variant with the same model.** The entry/exit card shows **Fact**, **Current (model)** and **V1**. Fact is the recorded outcome; Current replays the existing settings with the same model used for V1. A difference from Fact can be modeling error, not an improvement. **Can apply** requires V1 to beat Current on both the search sample and the held-out sample. A changed variant that only ties is **Do not apply**. If the current replay is unavailable, the card cannot establish that advantage. **Nothing better** means the search left the variant unchanged and you have not edited it.

**Why does the tuner show fewer trades?** Your history contains only the MoonShots that filled. Moving closer could catch spikes missing from this sample entirely. With the restriction against moving the corridor closer enabled, a trade made at 3% can drop out of Fact itself if the strategy now stands at 1%. Check the Fact tooltip before comparing results.

**Save** and **Make a copy** use the variant's values. New trades in the same selection do not by themselves disable those buttons. Changing the selection, period, filter or workspace requires the newly selected trades to load and replay first. If a confirmation says warnings may be incomplete, refresh the card before judging the variant.

**On request**, on the entry/exit axis, keeps the card fixed while trading continues. It evaluates the selected strategies when you select them; **Refresh** includes newer trades and tape. A search waits for that refresh before starting. A strategy with no trades is not evidence of a profitable or unprofitable variant. Turn **On request** off to restore live recalculation.

### Strategy version history

MoonTerminal keeps a **Versions** list on a strategy: the parameter sets it has observed, newest first. The time on a version is an observation time, not the moment you pressed Apply, and it does not prove the core was already running those parameters when an earlier trade opened. Profit shown for a version counts closed trades whose open time falls inside that window. **Forget forever** erases the history on this machine; restore of that stretch is impossible here. **Restore into current** writes nothing until you press Apply.

To find out when a field was saved on the core and which client changed it, use [strategy_edit_history](../reference/station-mcp-guide.md#saved-edits). The core can record edits even while the Station is offline. An observed version alone cannot date them.

The terminal exchanges its archive with the Station automatically. A new terminal can receive versions it never observed, and the Station can recover history it missed while offline. Synchronization runs after startup and periodically, so the archive need not be complete immediately. An unreachable Station delays this exchange without changing live strategies. The stored time is the earliest observation held by either side.

The station keeps the archive when it serves more than reports: MCP is configured, or its Telegram bot has a token and either Mini App or the Control section of the bot menu is on. A station that only replicates reports keeps no strategy archive, and the terminal does not ask it for one. Live edits still reach the core without this exchange; the exchange only fills what one side missed. The same parameters are one version, including when only the field order differed. A later exchange drops such a duplicate and keeps the earlier time. **Forget forever** on this machine stays forgotten here; the station and other terminals keep their own copies. A version observed after the deletion can still arrive. If you had a version open and a sync moves its time, the terminal closes that view. Open it again from the updated list.

### Protection against fitting to history

There is one rule: a filter boundary must have market meaning, not a pretty figure. "Entries on low-volume coins are losing because in an empty order book my order gets smeared by slippage" is a restriction that will survive the next month. "Cut out a narrow strip of delta where two stops happened to land last week" is self-deception. Draw conclusions on a sample collected across different market phases, and check the edit on data that did not take part in the selection. A smooth curve in the emulator and the backtest does not prove profitability: the next step is the same set of strategies on a real account with the minimum order.

---

## 7. The Problems window: when the strategy is not to blame

Some of the causes of "the strategy does not trade" lie outside the strategy: the exchange does not accept orders until an agreement is signed; the API key has died; the VPS pages the bot's memory out to disk; the provider's filter tears the stream to the kernel. The terminal runs its own diagnostics of such states and shows them in the **Problems** window — it opens by clicking the warning in the status bar at the bottom of the main window. Each entry is a verdict in plain language plus technical details; only states confirmed by a series of observations are shown.

What the window can recognize:

| Group | States |
| :--- | :--- |
| **Machine** | A "memory cleaner" process; the bots are cramped in the machine's memory; the bot's memory goes through the disk; the hypervisor denies the virtual machine CPU time; Microsoft Defender, Windows maintenance or auto-updates are running on the VDS (and not disabled); the previous session ended abnormally; a video driver failure; interface timer delays |
| **Network** | `MoonProto` losses and reconnections above normal; the provider's DPI or UDP filter tears the stream to the kernel; the kernel port is occupied (usually the same port is entered in another UDP setting); the channel to the exchange is broken — a series of TLS errors and timeouts; the exchange address does not resolve (DNS); the exchange refuses WebSocket connections — the connection limit per IP; Binance has blocked the IP until the specified time for exceeding request limits; Hyperliquid does not subscribe to order events — more than ten users from one IP |
| **Exchange and account** | The exchange rejects the API keys; the exchange blocks the region or IP (`HTTP 451`); an agreement has not been accepted — TradFi, pre-market, risk disclosure for a coin (accepted only on the exchange's website); the pair is forbidden for the account ("symbol is not permitted"); Gate has forbidden the market by a risk check; Binance restricts the account to position-reducing orders (`-4087` on USD-M, `-4089` on COIN-M), or applies symbol risk controls on USD-M (`-4105` / `-4106` / `-4107` / `-4401`); Bitget has restricted the account's operations; on Hyperliquid the builder fee permission has not been granted — without it the bot does not trade; access to the referral link denied |

If the strategy is silent across the whole market or orders are rejected with the same error, look here first, then at "Filters on charts". The decoding of specific exchange codes and log lines is in the [reference](../reference/exchange-errors-and-logs.md).

---

## 8. Why the strategy does not buy: a check at the terminal level

The strategy's filters are the last cause of silence worth suspecting. Go down the list from top to bottom: each item is a cause, where it is visible and what to do.

| Cause | Where it is visible | What to do |
| :--- | :--- | :--- |
| The coin is not in the terminal's **Coins table** or in the strategy's lists (`CoinsWhiteList`, `CoinsBlackList`, the global black list, dynamic lists) | "Filters on charts": `doesnt match strategy white list` / `Dynamic white list`; the Coins table | Check the lists and masks (`*UP` also cuts `JUP`); for a dynamic list — both `DynWL_Count` and the filters it is built from |
| The strategy is not ticked or not running; the first line in the file is not `Active=0` / `Active=-1` | The strategy list; on import — `Strategy file format error (Active field)` | Tick and run; import the strategy with `Active=0` |
| The core does not offer the strategy type, or refuses to run it | The type is missing from the editor, or the strategy stays inactive after Start | Check [strategy access](02-detect-pipeline-and-signals.md#10-strategy-access-and-the-autotrading-module), the running set and the core log |
| The Autotrading module is inactive during live trading | The core can skip a formula, trigger or session check. A slave can enter without its master | Check the module on the trading core. Global Emulation mode can mask this difference |
| The terminal's global prohibitions: **"Dont buy newly added coins"** (by default 60 minutes), **"Dont buy delisted coins"** (Settings → Main); `IgnoreFilters` does not lift them | The log; "Filters on charts" for listing strategies | For trading listings, zero the slider and set the pair's age in the strategy (`DontTradeListing` / `OnlyNewListing`) |
| Pauses: `GlobalDetectPenalty` after any detect on the coin, `NextDetectPenalty`, `TradePenaltyTime` / `PenaltyTime` after losses (including emulator ones), the strategy's pause after `BinancePriceBug` and `MaxLatency`, `MaxTradesAge`, session thresholds | "Filters on charts" (pauses and sessions — Show Session); the log | Wait, or shorten the pause in the strategy that does not need to be held back; for a scout on spot — `AutoSell = NO` |
| The coin did not pass the filters — volume, deltas, `BTC` / market context, price step, tags, funding, `MarkPrice`; a zero in `MaxVolume`, `MaxHourlyVolume`, `Delta_*_Max`, `PriceStepMax` is read as a ceiling of `0` | "Filters on charts": the first failed check | Check the boundaries against the Coins table; replace zeros with wide boundaries or disable the group with `Ignore*` |
| After a restart the filters and formulas have no history yet (`MinHourlyVolFast`, deltas, `EMA` / `Avg`) | "Filters on charts": zero values; for formulas — no data | Wait for the history to accumulate; this is not a failure |
| The filters passed, the detect condition is not met or a refusal at the signal stage (the re-check, balance, minimum lot, an opposite position, `MaxPosition`) | "Filters on charts" is empty; the log: the signal line with the reason, `FilterCheck Before Buy: …` | Read the log; with `DontCheckBeforeBuy = NO` remember the second check |
| The order was placed and cancelled: `CheckAfterBuy` (for `MoonShot` always) when the coin left the filters; `AutoCancelBuy` on the timer | The log: `FilterCheck: market no longer meets the conditions`, auto-cancel; the reports | Widen the `DeltaSwitch` hysteresis, reconsider `AutoCancelBuy` |
| The terminal's common active order limit is exhausted (`Max Orders`, by default `30`, counting virtual ones) or the Free limit (`30`) | The log: `Max active orders is …`; the number of standing orders | Raise `Max Orders` (the "Unlimited orders" checkbox is needed) or narrow the scout's coin list; check the Free conditions |
| Coin quarantine by `Quantitative Rules` (Binance Futures, 11 minutes) or the Gate order limit | The log: `...will be blackListed for 10 minutes`; the [reference](../reference/exchange-errors-and-logs.md) | Narrow the list of coins with orders in advance before a listing |
| No balance or margin, the position limit at the current leverage exceeded, the order outside the exchange's price corridor | The log: `insufficient balance`, `Exceeded the maximum allowable position`, `-4016` / `-4024`; the Problems window for "close-only" | Reduce the leverage or size; `UseMarketOrder` for stops; see [chapter 06](06-orders-exits-and-stops-cascade.md) |
| The exchange does not accept orders on the account: the agreement is not signed, the key is rejected, the region is blocked, the pair is forbidden for the account | The **Problems** window; the log | Meet the requirement on the exchange's website; check the keys and IP |
| In a kernel + client pair the strategy is ticked not where the detect is calculated | The client only displays; the detect of all ticked strategies runs on the kernel | Check the strategy list on the kernel ([chapter 07](07-kernel-vps-and-infrastructure.md)) |

If the list has been gone through and there is no answer, one reliable means remains: draw the needed spike with the Pencil in emulation mode and see at which step the strategy stopped.
