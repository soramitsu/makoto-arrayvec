//! Emit the exact Rust arrayvec results for fixed-capacity public-key byte collections.
use arrayvec::ArrayVec;
use std::io::{self, Write};

fn word(out: &mut impl Write, n: usize) -> io::Result<()> {
    out.write_all(&u16::try_from(n).unwrap().to_le_bytes())
}

fn scenario<const N: usize>(out: &mut impl Write) -> io::Result<()> {
    let mut bytes = ArrayVec::<u8, N>::new();
    let source: Vec<_> = (0..1500).map(|i| (i % 251) as u8).collect();
    let mut steps = vec![
        (2, 0, 0),
        (1, 0, 0),
        (1, 0, N),
        (0, 11, 0),
        (1, 0, 1),
        (3, N + 1, 0),
        (2, 0, 0),
        (3, 0, 0),
        (1, 1500, 0),
        (1, 1500, 1),
        (1, 1501, 0),
        (1, 0, 1501),
        (1, 1499, 1),
        (2, 0, 0),
    ];
    for row in 0..32 {
        steps.push((1, row * 41, 48));
    }
    let mut state = 915_410u32;
    for _ in 0..240 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let op = (state & 3) as u8;
        let first = match op {
            0 => (state >> 8 & 255) as usize,
            1 => (state >> 8) as usize % 1502,
            _ => (state >> 8) as usize % (N + 2),
        };
        steps.push((op, first, (state >> 16) as usize % 108));
    }
    word(out, N)?;
    word(out, steps.len())?;
    for (op, first, count) in steps {
        out.write_all(&[op])?;
        word(out, first)?;
        word(out, count)?;
        let (ok, value) = match op {
            0 => (bytes.try_push(first as u8).is_ok(), 0),
            1 => (
                source
                    .get(first..first + count)
                    .is_some_and(|s| bytes.try_extend_from_slice(s).is_ok()),
                0,
            ),
            2 => match bytes.pop() {
                Some(v) => (true, v),
                None => (false, 0),
            },
            3 => {
                bytes.truncate(first);
                (true, 0)
            }
            _ => unreachable!(),
        };
        out.write_all(&[u8::from(ok), value])?;
        word(out, bytes.len())?;
        out.write_all(&bytes)?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    out.write_all(&[7])?;
    scenario::<0>(&mut out)?;
    scenario::<1>(&mut out)?;
    scenario::<3>(&mut out)?;
    scenario::<47>(&mut out)?;
    scenario::<48>(&mut out)?;
    scenario::<96>(&mut out)?;
    scenario::<1488>(&mut out)?;
    out.flush()
}
