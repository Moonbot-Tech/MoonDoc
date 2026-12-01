# Compact mode (Extreme RAM savings)

Compact mode runs trading strategies on a VPS with limited RAM. Before switching modes, check the strategies whose markets you want to load and save their settings. The strategies can be stopped. At startup the core loads up to 400 markets from their whitelists. Check that any market with an open order or position is included. Outside the loaded list the core collects no market data and does not manage orders or positions.

**Do not use WatchDog in compact mode.** Run trading strategies on the core. Use MoonProto for data collection. Compact mode does not support trading from a connected terminal.

## Market data and filters

These figures describe the revised compact mode. The initial 7.73 N7 build kept 100 five-minute candles and omitted minute volume history.

For daily deltas and volumes the core keeps 300 completed five-minute candles (25 hours) plus the current candle. One-minute buy and sell volumes are available. The trade tape holds 2,000 trades per market. If more trades arrive within a minute than the tape retains, the reported one-minute volume can be too low. The short price-delta calculation uses the same average-price history as in normal mode. The overall market delta reflects only the loaded markets.

Mini candles, the additional spot trade feed, Activity and HeatMap are disabled. The core does not detect new listings.

## Enable the mode or add a ticker

In Moonbot for Windows, use **System Settings → Extreme RAM savings** and restart. For an installed Linux core, select the service as described in [Linux kernel commands](linux-kernel-commands.md) and enable the mode over SSH.

```sh
mb "$unit" --extreme-memory on
```

Use `off` to return to normal mode. Changing the mode restarts a running service. A stopped service picks up the saved setting at its next start.

On a core that supports live expansion, save the new ticker in a checked strategy's whitelist on the core, then request a compact market list expansion. The core keeps the existing markets and adds eligible missing markets up to the limit. A newly added ticker is treated as an established market for listing filters and does not raise a listing signal. A MoonShot strategy using the current price can use the ticker once the core receives its market data. Filters that need history depend on the data available for that ticker.

## MoonTerminal integration

Read the effective compact-mode flag from the core's ping after connecting or reconnecting. On Linux, the encrypted `SetExtremeMemoryMode` request (40) takes one byte, `1` for on or `0` for off. If the service restarts, wait for the next connection and ping before updating the displayed mode.

Live expansion is a separate capability. A compact-mode flag alone does not establish that the core and SDK support it. After the strategy edit has been applied on the core, send the encrypted `ExpandCompactMarkets` request (41) with no market names or payload. The core reads the whitelists of its checked strategies. On success, the correlated reply contains one little-endian `Int32` with the number added. Zero is a successful result. Refresh the market list to show the actual catalog. On failure, use the reply's error message. Retrying after a timeout or partial failure preserves markets already added.
