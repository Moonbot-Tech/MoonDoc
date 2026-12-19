# Compact mode (Extreme RAM savings)

Compact mode runs trading strategies on a VPS with limited RAM. Before switching modes, check the strategies whose markets you want to load and save their settings. The strategies can be stopped. At startup the core loads up to 400 markets from their whitelists. Check that any market with an open order or position is included. Outside the loaded list the core collects no market data and does not manage orders or positions.

On startup the core also keeps the conversion markets it needs and, where available, BTC and the exchange fee coin. This is why an empty whitelist can still leave markets in the catalog. Removing a coin from every whitelist keeps its data and order management until the core restarts.

**Run WatchDog on a full core.** It needs a view of the entire account. Before placing a manual order in MoonTerminal, check that the selected core has loaded the market. A different core may be supplying the chart.

## Market data and filters

When MoonTerminal shows a 72h delta for a Compact core, check how much history the core actually holds.

For daily deltas and volumes the core keeps 300 completed five-minute candles (25 hours) plus the current candle. One-minute buy and sell volumes are available. The trade tape holds 2,000 trades per market. If more trades arrive within a minute than the tape retains, the reported one-minute volume can be too low. The short price-delta calculation uses the same average-price history as in normal mode. The overall market delta reflects only the loaded markets.

Mini candles, the additional spot trade feed, Activity and HeatMap are disabled. The core does not detect new listings.

## Enable the mode or add a ticker

In Moonbot Classic for Windows, use **System Settings → Extreme RAM savings** and restart. MoonTerminal v0.72.0 hides the Compact switch for a [Windows service on this computer](windows-service.md). For an installed Linux core, select the service as described in [Linux kernel commands](linux-kernel-commands.md) and enable the mode over SSH.

```sh
mb "$unit" --extreme-memory on
```

Use `off` to return to normal mode. Changing the mode restarts a running service. A stopped service picks up the saved setting at its next start.

Save the ticker in a checked strategy’s whitelist on the core. In Moonbot choose **Expand Compact markets from whitelists**. On Linux use `mb "$unit" --expand-compact-markets`. The command rereads the lists without restarting. The reply reports the number of markets `added`. Zero can mean the catalog is full. Live expansion counts all loaded markets, including service pairs, toward the 400 limit. It does not trigger a listing signal. Allow time for history-based filters to collect data.

## MoonTerminal integration

With shared market data, MoonTerminal prefers a full core. If only Compact cores are ready in the group, they can supply different markets. Each overlapping market still gets a single tape. After 30 seconds of silence from a single provider for the entire group, the terminal can switch to a live core of the same kind. Silence alone cannot move a full catalog onto a Compact core.

MoonTerminal requests expansion when the core confirms a new coin in the whitelists of checked strategies. Check the result in that core’s catalog. To unload an old market, save the changed lists and restart the core process. Strategies pause during the restart. Restarting monitoring inside the process leaves the catalog in place.

Read the effective compact-mode flag from the core's ping after connecting or reconnecting. On Linux, the encrypted `SetExtremeMemoryMode` request (40) takes one byte, `1` for on or `0` for off. If the service restarts, wait for the next connection and ping before updating the displayed mode.

Live expansion is a separate capability. A compact-mode flag alone does not establish that the core and SDK support it. After the strategy edit has been applied on the core, send the encrypted `ExpandCompactMarkets` request (41) with no market names or payload. The core reads the whitelists of its checked strategies. On success, the correlated reply contains one little-endian `Int32` with the number added. Zero is a successful result. Refresh the market list to show the actual catalog. On failure, use the reply's error message. Retrying after a timeout or partial failure preserves markets already added.
