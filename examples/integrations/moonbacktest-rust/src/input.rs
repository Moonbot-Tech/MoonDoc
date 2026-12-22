use crate::{Result, RunId};

pub enum History<'a> {
    Sources(&'a [Source<'a>]),
    Reuse(RunId),
}

pub enum Source<'a> {
    Bin(&'a [u8]),
    /// UTC Unix milliseconds, price, signed quantity (positive for buys).
    Trades(&'a [(f64, f32, f32)]),
    /// UTC Unix milliseconds, value.
    Prices(&'a [(f64, f32)]),
}

pub enum Strategies<'a> {
    /// UTF-8 file contents or copied strategy blocks.
    Text(&'a [u8]),
    /// Both length-prefixed blobs returned by snapshot.backtest_strategies().
    MoonProto(&'a [u8]),
}

pub struct Market<'a> {
    pub symbol: &'a str,
    pub venue: &'a str,
    /// 1 background, 2 futures, 4 inverse, 8 amend, 16 BTC, 32 isolated.
    pub flags: u8,
    pub price_step: f64,
    pub quantity_step: f64,
    pub min_quantity: f64,
    pub min_notional: f64,
    pub contract_size: f64,
    pub leverage: f64,
}

pub struct Segment {
    pub tape_id: u64,
    pub market: u16,
    pub source: u16,
    /// 0 for the primary recording or prints. See the reference for auxiliary series.
    pub role: u8,
    pub offset_minutes: i32,
    pub begin_us: i64,
    pub end_us: i64,
}

pub struct Settings<'a> {
    pub seed: u64,
    pub warmup_us: i64,
    pub start_us: i64,
    pub end_us: i64,
    pub summary_only: bool,
    pub manual_print_delay: bool,
    pub fixed_phase: bool,
    pub timezone_minutes: i32,
    pub balance: f64,
    pub maker_fee: f64,
    pub taker_fee: f64,
    /// Min and max for market data, commands, replies and private notifications.
    pub delays_us: [(u32, u32); 4],
    pub strategies: Strategies<'a>,
    /// For text, an empty list uses the checked strategies in file order.
    pub active_ids: &'a [u64],
    pub markets: &'a [Market<'a>],
    pub segments: &'a [Segment],
    pub options: &'a [(&'a str, &'a str)],
    pub scenario: &'a [u8],
}

fn count(out: &mut Vec<u8>, n: usize) -> Result<()> {
    out.extend(u16::try_from(n)?.to_le_bytes());
    Ok(())
}

fn string(out: &mut Vec<u8>, s: &str) -> Result<()> {
    count(out, s.len())?;
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

fn length(out: &mut Vec<u8>, n: usize) -> Result<()> {
    out.extend(i32::try_from(n)?.to_le_bytes());
    Ok(())
}

impl History<'_> {
    pub(crate) fn write(self, out: &mut Vec<u8>) -> Result<()> {
        match self {
            History::Reuse(id) => {
                out.push(1);
                out.extend(id.0);
            }
            History::Sources(sources) => {
                out.push(0);
                count(out, sources.len())?;
                for source in sources {
                    match source {
                        Source::Bin(bytes) => {
                            out.push(1);
                            length(out, bytes.len())?;
                            out.extend_from_slice(bytes);
                        }
                        Source::Trades(rows) => {
                            out.push(2);
                            length(out, rows.len() * 16)?;
                            for (time, price, qty) in *rows {
                                out.extend(time.to_le_bytes());
                                out.extend(price.to_le_bytes());
                                out.extend(qty.to_le_bytes());
                            }
                        }
                        Source::Prices(rows) => {
                            out.push(3);
                            length(out, rows.len() * 12)?;
                            for (time, value) in *rows {
                                out.extend(time.to_le_bytes());
                                out.extend(value.to_le_bytes());
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl Settings<'_> {
    pub(crate) fn write(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend(self.seed.to_le_bytes());
        for timestamp in [self.warmup_us, self.start_us, self.end_us] {
            out.extend(timestamp.to_le_bytes());
        }
        let flags = u32::from(self.summary_only)
            | u32::from(self.manual_print_delay) << 1
            | u32::from(self.fixed_phase) << 2
            | u32::from(matches!(self.strategies, Strategies::Text(_))) << 3;
        out.extend(flags.to_le_bytes());
        out.extend(self.timezone_minutes.to_le_bytes());
        for value in [self.balance, self.maker_fee, self.taker_fee] {
            out.extend(value.to_le_bytes());
        }
        for (min, max) in self.delays_us {
            out.extend(min.to_le_bytes());
            out.extend(max.to_le_bytes());
        }
        match self.strategies {
            Strategies::Text(bytes) => {
                length(out, bytes.len())?;
                out.extend_from_slice(bytes);
            }
            Strategies::MoonProto(profile) => out.extend_from_slice(profile),
        }
        count(out, self.active_ids.len())?;
        for id in self.active_ids {
            out.extend(id.to_le_bytes());
        }
        count(out, self.markets.len())?;
        for m in self.markets {
            string(out, m.symbol)?;
            string(out, m.venue)?;
            out.push(m.flags);
            for n in [
                m.price_step,
                m.quantity_step,
                m.min_quantity,
                m.min_notional,
                m.contract_size,
                m.leverage,
            ] {
                out.extend(n.to_le_bytes());
            }
        }
        count(out, self.segments.len())?;
        for s in self.segments {
            out.extend(s.tape_id.to_le_bytes());
            out.extend(s.market.to_le_bytes());
            out.extend(s.source.to_le_bytes());
            out.push(s.role);
            out.extend(s.offset_minutes.to_le_bytes());
            out.extend(s.begin_us.to_le_bytes());
            out.extend(s.end_us.to_le_bytes());
        }
        count(out, self.options.len())?;
        for &(name, value) in self.options {
            string(out, name)?;
            string(out, value)?;
        }
        out.extend_from_slice(self.scenario);
        Ok(())
    }
}
