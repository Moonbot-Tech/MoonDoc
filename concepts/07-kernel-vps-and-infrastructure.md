# 07. Moon Kernel, a trading VPS, the control bot and working with exchanges

> **Official Moonbot documentation:** [Moon Kernel](https://moonbot.pro/documentation/menu-button/moon-kernel?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) | [Recommendations for Terminal Setup for Autotrading on Servers](https://moonbot.pro/documentation/strategy-usage/recommendations-for-terminal-setup-for-autotrading?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) | [Moonbot for Linux](https://moonbot.pro/moonbot-pro/download/linux?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) | [Hang Control](https://moonbot.pro/documentation/settings-advanced-tab/hang-control?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) | [Connecting to the Hyperliquid exchange](https://moonbot.pro/documentation/settings-login-tab/connecting-to-the-hyperliquid-exchange?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts)  
> **Related sections:** [01. Coin selection and filters](01-market-selection-and-filters.md) | [06. Orders, take-profits and stops](06-orders-exits-and-stops-cascade.md) | [08. Testing and debugging](08-testing-debugging-and-analytics.md) | [Reference: exchange error codes and log entries](../reference/exchange-errors-and-logs.md) | [Reference: the MoonCMD protocol](../reference/mooncmd-udp-protocol.md)

**Windows** · [Run the core as a Windows service](../reference/windows-service.md)

**Linux:** [Download and installation](../reference/linux-installation.md) · [SSH commands for monitoring and managing the kernel](../reference/linux-kernel-commands.md).

---

## 1. Why a trading bot needs a server and what is computed on it

Scalping a spike is a race for a second: the limit order must get into the order book before the available liquidity is consumed, and the stop must fire before the price has gone further. A home computer loses this race not on CPU but on distance: the signal to the exchange's matching engine and back travels through the provider, and every order carries this delay twice. Add the home network and electricity — with an open leveraged position, a connection loss means a trade left unattended.

For round-the-clock trading, the **kernel** can run on a VPS near the exchange while the **client** at home displays charts and sends commands. You can also run both on one computer. Closing the client leaves the kernel running, but a power or network failure on that computer then affects both.

```mermaid
flowchart LR
    EX["Exchange"] <-->|"orders, order books, trades"| K["Moon Kernel on a VPS<br/>detects · orders · stops · sessions"]
    K <-->|"MoonProto (UDP, encrypted)"| C["Client at home<br/>Moonbot (Terminal) or MoonTerminal<br/>charts · manual control"]
```

### The ping that matters

In a client connected to the kernel, latency is shown as two numbers — for example `Kernel: 133 / 25 ms`. The first is the path from you to the kernel, the second is the order's path from the kernel to the exchange. Trading is determined by the **second** number: it decides how fast orders are placed and stops fire. The first is the delay of your manual actions (a click in the order book, a cancel, a strategy edit) and of the picture; the kernel's automation does not depend on it. So a server is chosen by proximity to the exchange's data centers, and the ping is checked not once at setup but periodically — routes and network load change. For fast strategies the site advises a plan with a guaranteed CPU rather than "best effort": in the moment of a market storm an oversold host gives its resources to others exactly when the bot has to process an avalanche of trades.

### Kernel and client: who does what

The kernel holds the connection to the exchange, receives trades and order books, evaluates filters and detects signals for **running strategies** — regardless of `AutoBuy` — places and re-places orders, manages positions by take-profit, stop and trailing, stores sessions and triggers. The client draws charts and order books, takes your clicks and strategy edits and passes them to the kernel. The client's access to the kernel is protected by a key. In desktop Moonbot, open **Menu → Moon Kernel**. On the trading machine press **New Key** first if there is no key yet. This reloads the last applied settings. Then select **Kernel (VPS)**, set the port, press **Apply** and **Copy Key**. On the client select **Terminal** and paste the key. See [connect by key](../reference/linux-installation.md#connect-by-key). MoonProto encrypts commands and private data over UDP. The market list and candles are public reference data sent in the clear.

What follows from this for the trader:

- **Close the client.** A core running on a separate server keeps trading and monitoring stops even if the laptop goes to sleep. A [local Windows service](../reference/windows-service.md) needs its host to stay awake. If a trade opened and closed while your Moonbot client was disconnected, look in the core’s report. In Full Proxy the client can catch up on funding and liquidation records when their respective save options are on.
- **Replacing the connection key.** [Change key…](../reference/linux-kernel-commands.md#change-the-connection-key) in MoonTerminal replaces the MoonProto key for the selected exchange. The exchange API key stays the same. Update the other terminals and the Station with the new key. Trading continues during the change.
- **Checked and running.** You can uncheck a running strategy before applying the new selection. Look at the set the core reports as running. In [MoonTerminal](https://moonterminal.pro/?utm_source=github&utm_medium=social&utm_campaign=organic&utm_content=moondoc_concepts) a dash in the core’s count means that the list has not arrived. Turning off `AutoBuy` leaves signal detection on.
- **Restarting the core.** On startup the MoonProto server enables monitoring, detection and automatic startup of checked strategies. Stop leaves the selection intact. Uncheck a strategy and save that selection on the core if you want it to stay off. [Startup settings](../reference/settings/01-startup-and-protection.md#autostartconfig-remember-state).
- **Which instance updates?** MoonTerminal v0.72.0 flags a core as behind only when that core has prepared a release newer than its running version. If the [Windows service](../reference/windows-service.md#updates-and-troubleshooting) runs 7.76 and the Linux core runs 7.75, both can be current. Check each version after reconnecting.
- **Telegram Mini App.** The owner can open settings by tapping a strategy name. After Save, wait for the core to confirm. If someone changed the strategy in the meantime, reload it before editing. **Start all** starts the checked strategies. Unchecked ones stay off.
- **The Pencil in the pair draws on the kernel**, and what is drawn is seen by all the kernel's strategies — more on this in [chapter 08](08-testing-debugging-and-analytics.md).
- **Conditional entry from a Moonbot client.** Use a strategy with `BuyStop` or `BuyLimit` to enter on a price crossing.
- **MoonTerminal's own levels are not the Pencil.** **Auto figures** are lines MoonTerminal draws on that chart only. They are not orders and are not sent to the core, so a strategy does not see them. **Pin as figure** copies a line into that chart's local figures at full opacity. The copy starts with no alert and is not shared, and the automatic line remains. A two-line pattern copies as two figures.

### Two cores in one window

In [MoonTerminal v0.74.0](https://github.com/Moonbot-Tech/MoonTerminal/releases/tag/v0.74.0), adding a second active core to a group in **MANUAL** can bring up **Second core connected**. The wizard waits until the new core is ready. **Switch to AUTO** lists the cores on the left and gives them a shared layout. **Stay in MANUAL** keeps a separate layout per core. Switch back in the header. **Neither choice starts or stops trading.**

Click the preset name in the header to open **Window preset**. A new profile starts with **Classic** in MANUAL and **Autopilot** in AUTO. When upgrading from a version without window presets, look under **Mine → My workspace** for your previous layout.

**Check the exit before your first manual order.** On a fresh profile’s first core, the untouched manual settings select S1 at 1% and enable a −2% stop. On a long filled at 100, that means a target of 101 and a stop threshold of 98. A stop can fill at a different price. Existing profiles keep their settings. If you trade through a manual strategy, check its own exit settings too.

### Which market a key trades

In [MoonTerminal v0.75.1](https://github.com/Moonbot-Tech/MoonTerminal/releases/tag/v0.75.1), check the core and coin under the pointer before pressing **New Long** or **New Short**.

- In a chart’s order book, the key places a limit at the pointer price. In **Exchange books**, a price row uses its own column’s core and market. Outside a price row on that panel, no order is sent.
- On a chart outside its book, the key sends an aggressive limit. For a long, take the higher of the ask and last trade and multiply by 1.003 on futures or 1.02 on spot. For a short, divide the lower of the bid and last trade by the same factor. Without the required quote the key sends nothing. The order can still fill only partially.
- The chart must belong to the window’s group. Without an eligible chart, the window’s own market is used if it has one. On a multi-coin tab, follow the prompt **Point at a chart: this tab shows several coins.** A refused placement does not turn into a second attempt at another price.

### Load more chart history

On a busy market the core can run out of room for older trades. In MoonTerminal v0.72.0, check **Load charts from the server** in the core’s Interface settings. With it enabled, the terminal requests additional history automatically. Until the core sends its settings the manual option stays hidden.

With automatic loading off, open the chart’s coin menu, for example by right-clicking an entry or exit order line. Choose **Load history from server**. The progress message confirms the request. The next notification reports the trades and minutes loaded, or explains why the request failed. If the core has yet to send its own archive or is already loading four charts, wait a few seconds. If the core lacks permission, check its **Load Charts** module.

The extra trades extend the chart in MoonTerminal. They cannot make a strategy act on a move it missed.

### MoonTerminal auto figures

In **MoonTerminal v0.69.2**, a fresh **Main** chart starts with **Levels 1h** and **24h high and low**. The latter uses closed five-minute bars over the rolling last 24 hours; it is not the UTC calendar day. Saved rows keep their settings. A saved UTC-day row still shows **Day high** and **Day low**.

Use **Show auto figures** to turn the configured set on or off without deleting its rows. The eye at the bottom left of a chart temporarily overrides visibility for that coin until you change market. If a saved chart layout has no eye, add **Auto figures button** in **Chart labels**. **AddToChart** and **Comparisons** start with their figures off; their prepared set also includes **Trend lines 1h** and **Squeeze**. The **Trade window** does not draw auto figures. More presets are available through **Add**. A row needs enough price history for its calculation; an incomplete history can leave it undrawn.

By default, hold **Ctrl** (**Command** on macOS) to interact with a line, open its details or use its menu. Without the key, right-drag zooms the chart. Turn off **Lines react to the mouse only with Ctrl** if you want to interact with lines directly.

In MoonTerminal v0.74.0, open **Screener → Levels** to find coins close to a level. The tab ranks coins from locally cached candles about once a minute while open. The **picks coins in Levels** checkbox is separate from drawing that row on the chart. By default the search starts with the 50 most volatile coins that pass the volume filter. Set **Most volatile** to 0 to remove that limit.

**Why did the list change when I edited the other tab?** Initially **Coins** requires 24-hour volume of one million in the quote currency and **Levels** requires $5 million. The first change on either tab, even unlocking **Vol.**, applies that tab’s threshold to both. The units still differ. A threshold of 5 million on a BTC-quoted market means 5 million BTC on **Coins** and $5 million on **Levels**. Check **Min. 24h volume** before changing the levels themselves.

### Full Proxy: does the client go to the exchange itself

The client has a **Full Proxy** checkbox, and the site recommends ticking it. With it, the client does not address the exchange at all: everything that concerns the exchange is done by the kernel, and the client receives a ready picture — so the client's API keys do not need an IP white list, and it can be opened from anywhere. Without the checkbox the kernel still manages all orders, but the client loads charts, leverage and market deltas from the exchange itself — this offloads the channel to the server at the cost of its own connections to the exchange from the home IP.

### When the provider cuts UDP: V0 / V1 / V2 masking

The stream between the kernel and the client goes over UDP, and some providers choke such traffic after the first packets: the client connects, loses the kernel within seconds and connects again. The sign is that the received-packet counter `R` on the `Info` tab grew on the first attempt and no longer changes. For such channels the `Moon Proto` window has the `V1` / `V2` masking modes (the site recommends `V2` right away). The mode must be the same on both sides, and it must be changed **first on the kernel** — together with a new port number — **then on the client**. The kernel recognizes such blocking itself and offers to enable masking in the Problems window (section 2).

### Ports: each channel has its own

The kernel's UDP port (`Port` in the `Moon Proto` window) must be open in the server's firewall and, if the provider requires it, in its security panel; the opening can be checked with the `Test Port` button. This port must not coincide with any other UDP port of the bot itself: the `Listen UDP port` for receiving signals (`Settings → Advanced → System`), the MoonCMD UDP command port, the Moon Streamer server port and the control bot port. When they coincide, the kernel does not come up, and the client knocks endlessly on a closed door — the Problems window names the setting that has taken the port.

---

## 2. The server under load: what gets in the bot's way and how it shows

In a calm sideways market the server is almost idle. But when Bitcoin breaks into a sell-off, the flow of trades and order book updates grows simultaneously across all hundreds of pairs, and any extraneous load — an antivirus, a Windows update, a "memory optimizer", an oversold host — takes the CPU away in the very second when the bot has to move a stop. That is why a trading VPS is not set up like a workstation.

### What the product recommends for the server

The **Windows service** starts at boot without an interactive sign-in. Headless cores use VDS mode automatically. In the desktop application you can enable **VDS optimized mode** under **Menu → System settings** and restart Moonbot to reduce chart history and rendering work. The desktop setup guide also recommends a fixed 4096 MB page file. Plan server maintenance around your open orders and check the core after every reboot.

### The Problems window: the first place to look

The terminal itself watches the machine, the network and the exchange and puts what it finds into the **Problems** window (an icon in the status bar). It finds a running "memory cleaner" (such a program periodically pages the bot's memory out to disk — by users' logs each page-out freezes the bot for 0.5–1.4 seconds), Defender and Windows maintenance running on a VDS, auto-updates not switched off, an oversold host that denies the virtual machine the CPU for seconds, a shortage of memory, a provider's UDP blocking between kernel and client, an occupied kernel port, an exchange address that does not resolve, the exchange refusing connections or subscriptions from this IP, an unsigned permission on Hyperliquid, the exchange putting the account into "close-only" mode, a regional block. Each entry contains a verdict and an action. If the bot behaves strangely, open this window first, not the log.

### Time, delays and autostops

The bot accounts for the difference between its clock and the exchange's clock itself, so a small desync does not break signed requests. But keep time synchronization on the server enabled: by the clock the bot measures the lag of the data stream (the `MaxLatency` filter, [chapter 01](01-market-selection-and-filters.md)) and the delay of signals, and by it it writes the log.

On the `Autostart` tab there are two protections the site advises enabling on a server: **autostop on API errors** (the recommended threshold is three to four errors, restart no earlier than 20 minutes later) and **autostop on ping** (a threshold from 100 ms upward depending on the server). The API overload protection works separately: when the bot approaches the exchange's request or order limits, new orders are not placed for a while — in the log this is `New Order won't proceed due to API or CPU overload`. It should not be disabled: with the protection off, support is not provided.

For fast strategies — `MoonShot` with a short corridor, `MoonStrike`, `Drops` with a small price drop — the site recommends a non-zero **`HFT`** (the `Buy conditions` tab): this is the order-placement request validity window in milliseconds. If the command reached the exchange late — for example, the server's ping jumped — the exchange can reject the stale request, and you will not enter "a different market". This window does not cancel an order already accepted by the exchange. The example from the site: on servers with a 10–20 ms ping they set `HFT = 100`, and raise it to 200–300 on rejections. A rejection by `HFT` is a routine event, the bot reports it in Telegram, and the `-1021` error in the log with `HFT` enabled does not count as an API error.

<a id="moon-streamer--for-manual-trading-not-for-the-server"></a>

### Moon Streamer

Moon Streamer (`Menu → Moon Streamer`, a module activated for Moon Credits) is accelerated chart transmission from a server in Tokyo to the home computer for when, because of exchange lags, trades disappear from the local chart. It is needed for **manual** trading on a local machine. Avoid the shared streamer on a VPS running automated strategies.

In MoonTerminal, open the core’s **General → Moon Streamer** settings. When reception is active, that core takes its trades from the streamer. **No stream** means the trades have stopped. Turn reception off to return to the exchange feed. The option to serve trades to other bots is independent.

After a move, **The stream server address is still the old one** means a receiver may still be looking for trades on the previous host. Check the address on the moved core and on each core receiving its stream. Verify that trades resume. A successful exchange login alone cannot confirm this.

On the sender, **Serve trades to other bots** shows the stream's UDP port. With a saved server login, **Open port** can update an active ufw firewall on that server. Check the provider firewall and any other firewall separately.

### Linux: two different routes

The site publishes **Moonbot for Linux** — a self-contained container with the Windows version of the terminal under Wine. It needs a graphical desktop environment; Debian 12 is recommended (Ubuntu 20.04–24.04 and RHEL 9-based systems are also verified). This is a way to run the **ordinary windowed terminal** on a Linux machine. An important limitation from the same page: new versions of the bot do not work under Wine, it must not be updated there, and after an accidental update — roll back with the `./MoonBot -R` command.

The second route is the **native windowless kernel for Linux**: a systemd service controlled through MoonProto from Moonbot for Windows or MoonTerminal. The verified system is Ubuntu 24.04 x86-64; no graphical desktop is needed on the server. Schedule [Linux package maintenance](../reference/linux-kernel-commands.md#update-linux) for a time when you can take down entries across the VPS.

Moonbot **Menu → VPS setup** and the **MoonTerminal** wizard install the full Linux release. MoonTerminal can also create a core with demo settings and help connect an existing core by key. Its wizard offers to disable password SSH after checking key access and prepares swap on a small server when needed. If the server depends on DHCP, [check which address protection the wizard applied](../reference/linux-installation.md#what-if-the-server-loses-dhcp). See [Download and install the Linux kernel](../reference/linux-installation.md) for the steps, prerequisites and handover checks.

---

## 3. The control bot (WatchDog): what it does and what it does not promise

Even a good VPS can go down together with its data center, lose the network or go into a reboot at the provider. If at that moment there is a leveraged position on the account and entry limit orders in the order book, a stopped bot will not pull up the stop and will not cancel the orders before a sell-off. For this Moonbot has **stuck position control** (`Settings → Advanced → Hang Control`): a separate Moonbot instance — the **control bot** — on another server, preferably at another hoster, with the API keys of your working accounts in its table. One control bot serves many accounts: on spot — all accounts of the exchange, on futures — one control bot per market; the keys in the table must be from **different** accounts (two keys of one account are marked `duplicate`); the site advises no more than 20–30 keys per control bot — on a mass order cancellation the API load is counted per server IP.

Each entry in the table has three independent switches — three different troubles of the working bot:

| Monitoring option | What counts as trouble | What the control bot does | What is needed for it |
| :--- | :--- | :--- | :--- |
| **O** — orders | The bot is alive, but an entry order is stuck: it has stood longer than `Time` seconds or the price has come closer to it than `Price` % | Cancels such an order — on a live bot too | The `Time, s` and `Price, %` columns in the table |
| **P** — positions | A position on the account not covered by closing orders | Reports in Telegram and, with the `AutoSell` checkbox, sells via its own `SafeGuard` manual strategy | The `P` checkbox, optionally `AutoSell`; exceptions — the `Dont control these balances` list |
| **IP** — heartbeat | The working bot has stopped showing signs of life | Cancels this bot's entry orders | On the working bot — "Control orders of this bot" and the control bot's IP in `Control VDS IP`; on the control bot's server the UDP port from its window is open |

### Position monitoring: closing an uncovered position

Having found a position without a closing order, the control bot does not take it over for take-profit and stop tracking — it **closes it with a limit order slightly worse than the current price** (about 0.1%), after the position has been confirmed over a series of checks, is not covered by closing orders and is not smaller than the minimum lot. The `SafeGuard` strategy is created by itself on the first such sale; it can be configured, and if deleted, it appears again. "Abandoned" for it is **any** position without a closing order: bought by hand on the exchange's website, opened by another bot, your manual trade without a take-profit. Hence the rule for an account under a control bot: keep every position with a closing order or put the coin into the exceptions (by default these include `BTC`, `ETH`, `BNB` and stablecoins). Position control works even with the `Start` button off.

What position monitoring does not guarantee: the `SafeGuard` limit order fills like any other — on a thin market it may not get taken; the reaction comes after a series of checks, not in the same second; in emulation mode the control bot does not close the position but writes about it to the log and Telegram. On Binance Futures the position mode (`Hedge` / `One-Way`) of the control bot and the working bots must match — the closing order goes out with the control bot's own mode, and on a mismatch the exchange will reject it.

### Heartbeat monitoring: only marked entry orders

A working bot with the "Control orders of this bot" checkbox constantly sends the control bot an "alive" signal and marks its entry orders. If there is no signal for ten seconds, the control bot considers the bot down and cancels **its entry orders**: those it has already seen via the account's order subscription — at once; the rest — after reconciling the full list with the exchange, with a hold that grows with the number of accounts down at the same time. It does not touch take-profits and other exit orders — they must close the open positions; nor does it touch manual orders from the exchange's website. A regular shutdown or restart of the working bot raises no alarm: it warns the control bot of its departure itself. The `IPStat` column in the table shows how many bot instances on this account are sending the heartbeat; `Offline` with a live bot means that the control bot's IP is not set on the working bot or the checkbox is not enabled, or the UDP port is closed.

**Hyperliquid upgrade order.** Update the control bot to 7.75 or later before upgrading the trading bots. The newer working bot marks manual entries, including manual hooks, differently. An older control bot can miss those orders when it checks the exchange after a lost heartbeat, even if it still cancels the automatic entries.

### Conditions without which the control bot does not work

- The control bot's IP is in the white list of the working account's API key; on OKX and Bitget both keys are created with the same passphrase.
- The control bot and the working bot are on the same exchange and platform; on Hyperliquid — on the same trading venue (dex) and **with its own separate API Wallet** for the control bot.
- One account — one entry with the `P` checkbox: two control bots on one position will close it simultaneously.
- In a kernel + client pair the control bot watches the **kernel**, not the client.
- The **"Ignore the order replacing errors"** checkbox (`Settings → Advanced`) — on the working bots and on the control bot. Its meaning: if a request to the exchange broke off and the order's fate is unknown, the bot does not search for it for long but counts the attempt as failed and moves on, leaving the lost order to the control bot. Without it, the working bot and the control bot may close one position together. On Binance Futures and Hyperliquid the same checkbox enables order re-placement in a single request.
- The global emulation mode on the control bot is off.
- The main and backup servers are at different hosters: an availability zone failure or an account block at a provider must not switch off both.

---

## 4. Exchanges: request limits and built-in protections

Each exchange has its own protection against order spam, and it counts limits per account and per IP. Hence the basic infrastructure rule: **one trading bot — one IP**. Several bots, control bots and terminals from one address share one limit of connections and subscriptions; when it is exhausted, the exchange refuses the connection, and some functions are left without data — the Problems window shows such a refusal as a separate entry.

### Binance Futures: Quantitative Rules

The exchange restricts accounts that place many orders without fills (response `-4400`), and its response does not show whether the coin or the whole account is restricted. Moonbot has its own pre-protection **`Quantitative Rules`** (`Settings → Advanced`): the bot counts how many orders it has placed on each coin over the last minutes, and the more coins stand with orders at the same time, the lower the allowed ceiling per coin. On exceeding it, the coin goes into quarantine for 11 minutes: no new orders are placed on it, and an already standing `Buy` may be cancelled by the filter re-check (for `MoonShot` always, for the others with `CheckAfterBuy`). This is a terminal heuristic, not an exchange rule: it knows only its own bot's orders — on an account with several bots their orders are not added up — and gives no immunity from account restrictions. Before a listing, disable unneeded coins in advance, at least 11 minutes before. Binance Futures receives order re-placement in a single request only with the "Ignore the order replacing errors" checkbox enabled.

<a id="portfolio-margin"></a>

### Binance USD-M Portfolio Margin

The **7.77 A6 test build** can trade an account already set up for Portfolio Margin. The core checks the mode for each key at login. Look for `Auth: Binance Portfolio Margin (USD-M)`. If the mode request fails, the bot uses its saved answer for the key. Confirm the mode in the transfer window before trading.

Portfolio Margin shares collateral across USDT and USDC. Isolated margin and the Multi-Assets switch are unavailable. **Available** is the margin available to open positions. **Total** in [Assets](#assets-total) is the portfolio’s actual equity before collateral discounts. For example, the same portfolio can show 650 available and 1,000 total. Neither figure is a separate balance for each currency.

Orders use the portfolio API even if the WebSocket order option is on. If the log says `Binance PM: cannot fetch openAlgoOrders`, a stop can still be on the exchange. Check the exchange before placing another.

**BNB for fees** must reach the USD-M wallet. Auto-buy uses USDT in Cross Margin and then transfers the BNB. If the transfer fails, auto-buy pauses until restart. Check Cross Margin first so a restart does not buy the BNB again.

### Bybit, OKX, Gate, Bitget

On **Bybit** an order re-placement — buy and sell — is done in a single request (`Amend`) instead of the "cancel + new placement" pair: half as many operations in the limit and no instant when the order is absent from the order book. On **OKX** the market stop is not supported — the stop always goes as a limit `Panic Sell`; on a "price out of the allowed range" rejection the bot takes the boundary from the exchange's response and places the order inside the corridor, pulling the price toward the last trade with each attempt. On **Gate** the exchange cuts the order limit for accounts with a large share of cancelled orders; on such a response the bot itself sets a global pause of ten minutes, and the strategy parameter `IgnoreGatePenalty = YES` allows a specific strategy not to observe it; on Gate Futures a limit order that has deviated too far from the mark price is rejected (`PRICE_TOO_DEVIATED`); the bot pulls the price into the corridor itself, but a deep `Panic Sell` there is more reliable as a market one with `UseMarketOrder = YES`. The market stop is supported on Binance, Bybit, Gate and Bitget; on OKX, HTX and Hyperliquid the stop goes as a limit cascade ([chapter 06](06-orders-exits-and-stops-cascade.md)).

### Hyperliquid: signing, keys and quota

Hyperliquid is an exchange on its own blockchain: every placement, re-placement and cancellation of an order is a signed transaction. It is signed by the `secp256k1.dll` library from the bot's folder; without this file trading on Hyperliquid is impossible — do not lose it when copying the folder. Before the first trade, the owner wallet once confirms the builder fee permission on a page the bot opens itself; this cannot be done with an agent key.

**API Wallet.** The bot works through an agent key (`API Wallet`) to the main wallet. By the exchange's rules an account has one unnamed and up to three named keys (plus two named ones per sub-account); a new unnamed key **replaces** the previous unnamed one, a key with the same name replaces its namesake, and a key's validity is limited (no more than 180 days). So creating a key "for the second bot" without a new name disables the key of the running one. Moonbot's rule is stricter: **one bot process — one API Wallet**, including the control bot. Two processes on one key throw off each other's transaction counters, and the exchange starts rejecting requests.

**Request quota.** Hyperliquid’s [address limit](https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/rate-limits-and-user-limits) starts with 10,000 requests and grows with trading volume. Moving MoonShots for hours without fills can use up that allowance. Cancels have a larger allowance, so a take-profit cancellation can succeed and the replacement fail. **Check that the position still has an exit.**

If the projected balance falls below the reserve of 200 requests plus 10 per active order, Moonbot stops strategies and requests cancellation of buy orders. Look for `HL requests limit` in the log.

**A one-minute pause is different.** On Windows core 7.76 and the 7.77 A2 test builds, a rate-limit refusal such as HTTP 429 can trigger `HL: entry pause after rate limit`. For one minute, order protection blocks new strategy entries and can prevent a MoonShot or MoonHook from moving. Another refusal within that minute does not restart the timer. The pause itself does not stop strategies or block exits.

If you see `buy order not replaced: Hyperliquid overload`, check the old order before placing anything else. Without a confirmed cancellation, it may still fill.

**IP and venues.** The exchange limits the number of unique addresses whose events can be followed from one IP (ten, by the exchange's documentation); this limit includes bots, control bots and every address from `WatchAddress` of `Watcher` strategies. When the limit is exhausted, the exchange may reject a new subscription — the Problems window shows this as an entry about subscribers on one IP; look at which address and channel were rejected: if it is the subscription to your own account's events, the bot loses those events. Keep one Hyperliquid bot per server. Besides the main market, Moonbot trades on `HIP-3` standard venues and on `HIP-4` prediction markets; the venue is switched with the `HL: …` button in the top panel, the venue list comes from the exchange. The control bot and the working bot must be on the same venue.

<a id="aster"></a>

### Aster: wallet, agent and the builder fee

Aster spot and futures are available from test build **7.77 A4**. In **API Key**, enter the main wallet address (`0x…`). In **API Secret**, enter the API wallet’s private key. The API wallet is the agent. **Never enter the main wallet’s private key.** Use a separate agent for each running bot, including separate spot and futures processes.

The main wallet approves the builder fee separately for spot and futures. An agent cannot grant this approval. If you see `Aster: builder fee is not approved`, trading will not start. After a restart the bot cannot manage open trades until approval succeeds. Check existing orders and positions directly on the exchange.

On spot, the buy fee is deducted in the purchased coin. The amount offered for sale can therefore be smaller than the amount bought. Spot shorts use coins you already hold. Aster futures supplies the `TradFi` tag for stocks, ETFs and commodities from its own market list.

**Aster Futures in 7.77 A6.** With **Auto Leverage** on, two refusals have different consequences.

| Entry rejected | What the bot does |
| --- | --- |
| `-2027` — position limit at the current leverage | Above 5×, the bot can lower leverage to the next step among 20×, 10×, 8× and 5× and retry the entry. |
| `-5018` — open interest limit | The bot does not retry this order. It briefly pauses entries on the coin. With no active take-profit there, a background check can lower leverage by one step per rejection, down to 2×. |

Lower leverage requires more collateral for the same position size. The next signal still has to pass filters and a balance check. See [exchange messages](../reference/exchange-errors-and-logs.md) and [AsterS and AsterF in formulas](05-ema-geometry-and-formulas.md#arb-exchange).

---

### Switching markets in MoonTerminal

Select the currency beside the connected core’s name when it offers a choice. Before leaving USDT for USDC on Binance USD-M, the core checks the USDT markets for open orders, conditional orders and positions. Active orders managed by the bot also block the change. Each currency loads its own strategy set.

<a id="assets-total"></a>

**What the Assets total counts.** In v0.75.1, the Assets footer counts each reported Binance USD-M wallet once per account. On a Single-Asset account, two cores reporting the same 100 USDT and one reporting 40 USDC contribute a total of 140, not 240. In Multi-Assets or [Portfolio Margin](#portfolio-margin), USDT and USDC cores can report the same shared USD balance. That balance counts once. Individual core rows still show the trading balance for that core.

An older core that does not report the wallet scope can make two separate balances look like one. Check the account on the exchange if a currency appears missing.

<a id="assets-sell-starts-core"></a>

**Selling from Assets can restart a stopped core.** A spot sale or a limit close on a futures position can start trading on the entire core before it attempts the sale. Checked strategies on other coins may place orders even if the sale fails. Starting clears a latched panic or automatic pause. It does not cancel a protective stop on an open position.

In **v0.75.1**, the sale can go ahead without a warning about restarting. Later source builds add a confirmation when the terminal cannot verify that trading is running. Check the core and enabled strategies before confirming.

On Hyperliquid futures, selecting a deployer changes the market for every terminal connected to the core. Orders or a position on the current deployer block the switch. Deployers with the same settlement currency share a report history. After reconnecting, check the market and currency beside the core’s name.

<a id="cancel-all-buys"></a>

**Cancel All Buys in Full summary.** In **v0.75.1** this hotkey can act on the last core selected for manual trading. Select the intended core explicitly first. In later source builds, Full summary refuses the command until you select a core. **Cancel buys in all bots** is a separate command that reaches connected cores. Neither command closes a filled position.

## 5. Summary cheat sheet

| Task | Rule |
| :--- | :--- |
| **Server** | Choose a host near the exchange with adequate CPU under load. For unattended Windows startup use the [Windows service](../reference/windows-service.md). Check exchange login and running strategies after a reboot. |
| **Kernel and client** | The kernel trades and runs the active strategies, the client displays; `Full Proxy` on the client; the same key and port, the kernel port does not coincide with the bot's other UDP ports; `V2` masking on both sides when blocked |
| **Linux** | Windowed terminal — the Wine container (pinned version, do not update); server trading — the [native kernel](../reference/linux-installation.md) with a Moonbot or MoonTerminal client |
| **Control bot** | A separate server at another hoster. Classic 7.77 A3 checks PRO for position monitoring on the control bot. The `O` / `P` / `IP` monitoring options are configured separately; `SafeGuard` sells any position without a closing order near the market; the position mode matches the working bots; "Ignore the order replacing errors" on all; emulation off |
| **Binance Futures** | `Quantitative Rules` is a terminal heuristic, not immunity; narrow the coin list in advance before a listing |
| **Binance Portfolio Margin** (7.77 A6 test) | One margin pool for USDT and USDC. Use available margin for entries and actual equity for the account total. [Details](#portfolio-margin) |
| **Hyperliquid** | `secp256k1.dll` in the folder; one API Wallet per process, own key names; watch the request quota — the bot will stop the strategies itself; one bot per IP |
| **Aster** (test builds from 7.77 A4) | Main wallet in **API Key**, agent private key in **API Secret**; one agent per process; sign the builder fee or the bot will not trade. On A6, `−5018` can lower leverage one step at a time down to 2× when Auto Leverage is on and the coin has no take |
