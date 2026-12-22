use crate::Result;

#[derive(Debug)]
pub enum State {
    Running(u16),
    Complete(Box<Report>),
    Cancelled,
}

#[derive(Debug)]
pub struct Report {
    pub summary: Summary,
    pub model: String,
    pub notes: Vec<String>,
    pub deals: Vec<Deal>,
    pub events: Vec<Event>,
}

// Each field list is also the decode order. No alignment or native struct layout assumptions.
macro_rules! record {
    ($name:ident { $($field:ident: $ty:ty),* $(,)? }) => {
        #[derive(Debug)]
        pub struct $name { $(pub $field: $ty),* }

        impl $name {
            fn read(r: &mut Reader<'_>) -> Result<Self> {
                Ok(Self { $($field: <$ty>::from_le_bytes(r.array()?)),* })
            }
        }
    };
}

record!(Summary {
    version: u8,
    seed: u64,
    start_us: i64,
    end_us: i64,
    prints: u64,
    deals: u64,
    events: u64,
    initial: f64,
    free: f64,
    reserved: f64,
    realized_net: f64,
    unrealized: f64,
    fees: f64,
    equity: f64,
    drawdown: f64,
    orders: u32,
    positions: u32,
    in_flight: u32,
});

record!(Deal {
    id: u64,
    strategy: u64,
    tape: u64,
    entry_order: u64,
    exit_order: u64,
    market: u16,
    side: u8,
    status: u8,
    entry_us: i64,
    exit_us: i64,
    entry_price: f64,
    exit_price: f64,
    entered: f64,
    exited: f64,
    fees: f64,
    realized_net: f64,
    mark: f64,
    unrealized: f64,
});

record!(Event {
    time_us: i64,
    id: u64,
    cause: u64,
    strategy: u64,
    tape: u64,
    order: u64,
    deal: u64,
    market: u16,
    kind: u8,
    side: u8,
    reason: u16,
    key: u16,
    price: f64,
    quantity: f64,
    remaining: f64,
});

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (data, rest) = self.0.split_at_checked(n).ok_or("Truncated reply")?;
        self.0 = rest;
        Ok(data)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.take(N)?.try_into()?)
    }

    fn section(&mut self) -> Result<Reader<'a>> {
        let n = u32::from_le_bytes(self.array()?) as usize;
        Ok(Reader(self.take(n)?))
    }

    fn string(&mut self) -> Result<String> {
        let n = u16::from_le_bytes(self.array()?) as usize;
        Ok(str::from_utf8(self.take(n)?)?.to_owned())
    }

    fn rows<T>(
        &mut self,
        count: u64,
        size: usize,
        read: fn(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        if count.checked_mul(size as u64) != Some(self.0.len() as u64) {
            return Err("Row count disagrees with section size".into());
        }
        let rows = (0..count).map(|_| read(self)).collect::<Result<_>>()?;
        self.finish()?;
        Ok(rows)
    }

    fn finish(&self) -> Result<()> {
        if !self.0.is_empty() {
            return Err("Unexpected trailing bytes".into());
        }
        Ok(())
    }
}

pub(crate) fn decode(bytes: &[u8]) -> Result<State> {
    let mut r = Reader(bytes);
    let state = match r.array::<1>()?[0] {
        0 => State::Running(u16::from_le_bytes(r.array()?)),
        1 => {
            let mut header = r.section()?;
            let summary = Summary::read(&mut header)?;
            if summary.version != 1 {
                return Err("Unsupported summary version".into());
            }
            let model = header.string()?;
            let n = u16::from_le_bytes(header.array()?);
            let notes = (0..n).map(|_| header.string()).collect::<Result<_>>()?;
            header.finish()?;
            let deals = r.section()?.rows(summary.deals, 124, Deal::read)?;
            let events = r.section()?.rows(summary.events, 88, Event::read)?;
            State::Complete(Box::new(Report {
                summary,
                model,
                notes,
                deals,
                events,
            }))
        }
        2 => State::Cancelled,
        _ => return Err("Unknown run state".into()),
    };
    r.finish()?;
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_and_truncated_replies() {
        assert!(matches!(decode(&[0, 0x88, 0x13]), Ok(State::Running(5000))));
        assert!(matches!(decode(&[2]), Ok(State::Cancelled)));
        for bad in [&[][..], &[0, 0], &[1, 255, 255, 255, 255], &[2, 0], &[3]] {
            assert!(decode(bad).is_err());
        }
    }
}
