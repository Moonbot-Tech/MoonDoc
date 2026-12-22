use moonbacktest::{
    History, Market, Report, Result, RunId, Segment, Session, Settings, Source, State, Strategies,
};
use std::{env, fs, path::Path, thread, time::Duration};

fn run(
    session: &mut Session,
    history: History<'_>,
    settings: &Settings<'_>,
) -> Result<(RunId, Box<Report>)> {
    let id = session.start(history, settings)?;
    loop {
        match session.poll(id)? {
            State::Running(progress) => {
                eprintln!("Running {:.2}%", f64::from(progress) / 100.0);
                thread::sleep(Duration::from_millis(250));
            }
            State::Cancelled => return Err("Backtest cancelled".into()),
            State::Complete(report) => return Ok((id, report)),
        }
    }
}

fn price(value: f64) -> String {
    format!("{value:.10}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}

fn show(report: &Report) {
    let s = &report.summary;
    println!(
        "prints={} deals={} events={} net={:.4} unrealized={:.4} fees={:.4} equity={:.4}",
        s.prints, s.deals, s.events, s.realized_net, s.unrealized, s.fees, s.equity
    );
    for deal in report.deals.iter().take(5) {
        let exit = if deal.exit_us == 0 {
            "no exit".into()
        } else {
            price(deal.exit_price)
        };
        let status = if deal.status == 0 { "open" } else { "closed" };
        println!(
            "  deal {} strategy {}: {} -> {exit} ({status}), net {:.4}",
            deal.id,
            deal.strategy,
            price(deal.entry_price),
            deal.realized_net
        );
    }
    for event in report.events.iter().filter(|e| e.kind == 2).take(5) {
        println!(
            "  +{} us: key {} set by strategy {}, event {} caused by {}",
            event.time_us - s.start_us,
            event.key,
            event.strategy,
            event.id,
            event.cause
        );
    }
    for note in &report.notes {
        println!("  note: {note}");
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [library, rest @ ..] = args.as_slice() else {
        return Err("Pass the path to MoonBacktest.dll or libMoonBacktest.so".into());
    };
    // SAFETY: use the verified library described in the README.
    let mut session = unsafe { Session::open(Path::new(library))? };
    let start = 1_700_000_000_000_000_i64;
    let mut market = Market {
        symbol: "ETHUSDT",
        venue: "Bybit",
        flags: 8,
        price_step: 0.01,
        quantity_step: 0.001,
        min_quantity: 0.001,
        min_notional: 1.0,
        contract_size: 1.0,
        leverage: 1.0,
    };
    let mut segment = Segment {
        tape_id: 101,
        market: 0,
        source: 0,
        role: 0,
        offset_minutes: 0,
        begin_us: start,
        end_us: start + 5_000_000,
    };

    let file;
    let text;
    let ms = (start / 1000) as f64;
    let ticks = [
        (ms, 100.0, 1.0),
        (ms + 300.0, 90.0, -1.0),
        (ms + 320.0, 89.0, -1.0),
        (ms + 350.0, 100.0, 1.0),
    ];
    let source = match rest {
        [] => {
            text = include_str!("../strike.txt").to_owned();
            Source::Trades(&ticks)
        }
        [strategies, bin, venue, symbol, from, to, offset] => {
            text = fs::read_to_string(strategies)?;
            file = fs::read(bin)?;
            market.venue = venue;
            market.symbol = symbol;
            segment.begin_us = from.parse()?;
            segment.end_us = to.parse()?;
            segment.offset_minutes = offset.parse()?;
            eprintln!(
                "Using example spot settings: 1000 initial balance, 0.01 price step, zero fees."
            );
            Source::Bin(&file)
        }
        _ => return Err("Expected STRATEGIES BIN VENUE SYMBOL FROM_US TO_US OFFSET_MIN".into()),
    };

    let demo = rest.is_empty();
    let mut settings = Settings {
        seed: if demo { 42 } else { 0 },
        warmup_us: segment.begin_us,
        start_us: segment.begin_us,
        end_us: segment.end_us,
        summary_only: false,
        manual_print_delay: demo,
        fixed_phase: demo,
        timezone_minutes: segment.offset_minutes,
        balance: 1000.0,
        maker_fee: 0.0,
        taker_fee: 0.0,
        delays_us: [
            (0, 0),
            if demo { (4000, 4000) } else { (5000, 40000) },
            (1000, 2000),
            (3000, 5000),
        ],
        strategies: Strategies::Text(text.as_bytes()),
        active_ids: &[],
        markets: &[market],
        segments: &[segment],
        options: &[],
        scenario: &[],
    };

    if demo {
        println!("MoonStrike depth 5%");
    }
    let (first_id, first) = run(&mut session, History::Sources(&[source]), &settings)?;
    println!("{}", first.model);
    show(&first);

    if demo {
        let deeper = text.replace("MStrikeDepth=5", "MStrikeDepth=12");
        settings.strategies = Strategies::Text(deeper.as_bytes());
        println!("MoonStrike depth 12% (same prints)");
        let (_, second) = run(&mut session, History::Reuse(first_id), &settings)?;
        show(&second);
        let keys: Vec<_> = first
            .events
            .iter()
            .filter(|e| e.kind == 2)
            .map(|e| e.key)
            .collect();
        if first.deals.len() != 1 || keys != [5, 8] || !second.deals.is_empty() {
            return Err("Unexpected result for the four-print comparison".into());
        }
    }
    Ok(())
}
