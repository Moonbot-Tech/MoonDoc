# Run Moonbot as a Windows service

A **Windows core** is the part of Moonbot that connects to the exchange, runs strategies and manages orders. Windows starts it at boot, even before anyone signs in. You can close MoonTerminal or disconnect Remote Desktop and leave the core trading. **The computer must stay awake and online.** If the core runs on your laptop, putting the laptop to sleep also puts its trading logic to sleep.

Suppose you place a manual hook in MoonTerminal and quit the terminal. The core keeps moving the entry with the market. If you stop the **service**, the core requests cancellation of that hook's resting entry. An ordinary manual limit order can stay on the exchange. [Check orders before stopping](#before-you-stop-the-service).

## Choose the right download

- The [Windows core package](https://api.moon-bot.com/files/win-core/MoonBot.zip) contains the windowless `MoonBot.exe` and the signed service installer `CoreSetup.exe`. Opening `MoonBot.exe` directly runs a console instance. The core has its own [release channel](https://upd.moon-bot.com/win-core/BOTversion.txt). For example, `ADCNewVer=776` means **7.76**.
- [MoonTerminal v0.72.0](https://github.com/Moonbot-Tech/MoonTerminal/releases/tag/v0.72.0) installs the Windows service and gives you the charts and controls. The wizard downloads the package for you. In v0.71.3 you can connect to an existing core by key, but the installation card is missing.
- **Download Moonbot Classic for Windows** starts the desktop application. If it already trades on this account, check whether you just want to [connect to the existing core](linux-installation.md#connect-by-key).

## Install with MoonTerminal

Open MoonTerminal (v0.72.0 or later) on the Windows computer that will run the core. For a Windows VPS, open it in a desktop session on that VPS.

1. Open **Settings → Cores → Connect a core…**. The wizard also opens on first use. Select **Core on this computer**. If prompted, tick **I accept the Moonbot user agreement**. If **Install** is disabled, scroll below the cards to check the agreement.
2. Leave **Demo mode** checked to try the service with the demo account and emulator. To use your exchange account, clear the checkbox. Check existing orders and positions first. Installing a service does not stop another bot. See [which package the wizard installs](linux-installation.md#which-package-the-wizard-installs).
3. Click **Install**. MoonTerminal downloads the core package and checks the signature of **CoreSetup.exe** from **Nova Moonbot Technologies**. Through v0.75.1 that package is the published release. Approve the Windows administrator prompt if it appears. A new service starts in its own folder.
4. For your own account, select the exchange under **Exchange and keys**, enter its API credentials and click **Connect the exchange**. If the exchange restricts the key by IP, allow the public address this computer uses to reach it. A fresh installation starts in the emulator. Check the mode again if you resumed an earlier setup. The wizard obtains the MoonProto connection key from the core. This key connects the terminal to the core and is separate from the exchange API credentials.
5. Wait for exchange login **and** the terminal connection. Check the exchange, account, emulator or real trading mode, and which strategies are running. A Windows status of **Running** alone tells you only that the service started.

If **Second core connected** appears in MoonTerminal v0.74.0, the [AUTO and MANUAL options](../concepts/07-kernel-vps-and-infrastructure.md#two-cores-in-one-window) change the window layout. Check each core’s trading state separately.

**Already have a connection key?** Choose **Connect a running core → Paste the key**. For a local service, the address is `127.0.0.1` and you need no public port. For a remote service, use its reachable address and check the UDP port in both the server and provider firewalls. A key pointing to `127.0.0.1` always leads back to the computer running the client.

## Find and control the service

The wizard chooses a free UDP port from **5101–5199**. For port **5101**, look for **MoonBotCore-5101** in `services.msc`. Its folder is `%ProgramFiles%\MoonBotCore-5101`. Match the port before changing anything if you run several cores. To list them in PowerShell, run

```powershell
Get-Service -Name 'MoonBotCore-*' | Select-Object Name, Status, StartType
```

| What you do | What happens |
| --- | --- |
| Quit MoonTerminal, disable a connection or remove its row | The service keeps running. Removing the row can leave a trading core you no longer see. |
| Use **Stop…** on the **On this computer** card or stop the service in Windows | The core shuts down. Opening MoonTerminal again leaves a stopped Windows service stopped. Use **Start** to resume. |
| Restart Windows with automatic startup enabled | Windows starts the service again, even if you stopped it before the reboot. Check the running strategies after reconnecting. |
| Move the local core to a Linux server | After the new core starts, MoonTerminal asks Windows to change the old service to **Manual** startup. If you decline or this fails, check its startup type in `services.msc` before rebooting. A stopped service set to **Automatic** can start again and trade the same account as the new core. |
| Confirm **Delete core…** for the local installation | The service stops and its folder is removed, including settings, exchange keys and local trade history. Reports already stored by MoonTerminal remain. |

Closing the last window can leave MoonTerminal in the system tray. **Quit** on the tray icon exits the terminal and leaves the core running.

The local **Start**, **Stop…** and **Delete core…** controls require administrator approval. If you interrupted setup, try again from the same Windows account.

**Already running a service on this computer?** In v0.75.1 the wizard can continue setup on an unlisted running service when its emulator setting matches **Demo mode**. Check the port it shows. If the settings differ, it installs a separate service on a free port.

Later source builds ask before reusing a matching service. **Continue setup** keeps the existing service. **Add stable core** or **Add test core** installs another on a different port. The original service keeps running. If both use the same account, both can trade it.

## Before you stop the service

Check resting entries, open positions and exit orders on the exchange. **Stopping the core does not flatten the account.**

- [Cancel entry orders when exiting the bot](settings/01-startup-and-protection.md#autostartconfig2-cancel-buys-on-exit) is off by default. An ordinary manual limit order can fill while the core is down. The stopped core cannot place its take-profit. Strategies can cancel their own entries on shutdown. For a manual hook the core requests cancellation separately and can restore the hook on restart.
- With that option on, a normal shutdown requests cancellation of entries, including manual ones. Pending entries and manual hooks are not restored. A fill can race a cancellation. Verify what actually filled and what is still open.
- An exit already on the exchange can still fill. A stop or trailing rule evaluated by the core cannot respond to price changes while the service is down.

## Updates and troubleshooting

Use **Core status → Updates** for the connected core. A restart alone runs the existing build. Windows services, desktop Moonbot and Linux cores have separate release channels. For example, seeing 7.76 on a Windows service does not mean a Linux core running 7.75 has an update waiting. MoonTerminal v0.72.0 flags a core as behind only when the core has downloaded a newer release of its own.

Reconnect after the update and check the running version, exchange login and orders. In the service folder, `logs\updater.log` records preparation, installation and any rollback. `INSTALL_OK` confirms that the new process started.

| Symptom | What to check |
| --- | --- |
| Setup stopped at the Windows prompt | Code `1223` means the prompt was cancelled. Code `5` means access was denied. Retry when an administrator can approve the installation. |
| The folder already exists (`183`) | Match its port to the service in Windows. Check for a working installation and saved data before touching the folder. |
| Another program has the port | The service keeps its original port. Check what is using it before you retry. A new installation needs a free port and an unused service folder in the wizard’s range. |
| The service runs but the terminal cannot connect | Check the service port, connection key and the current day's `logs\LOG_YYYY-MM-DD.log` in the service folder. If another program took the port, resolve the conflict before starting the core again. |
| The exchange rejected the login | Check the selected exchange, API permissions and allowed IPs. Use **Fix the keys** or retry login in the wizard. The service is already installed. |

## Installer details for integrations

The wizard runs the signed installer with absolute paths and the SHA-256 of the full ZIP it just downloaded. For integrations, the command format is

```text
CoreSetup.exe --install <port> "<full path to MoonBot.zip>" <SHA256> ["<full path to demo-settings.zip>"]
```

The installer registers `MoonBot.exe --service` with Windows and starts it. The port in this command identifies the service. **The command by itself does not complete exchange or MoonProto setup.** The wizard uses the installing Windows account to contact the service through its local pipe. It selects the exchange for a new account or keeps the demo exchange, configures MoonProto on the same port and saves the connection key for that exchange. Keep connection keys and settings archives private.
