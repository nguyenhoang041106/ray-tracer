//! Unpacks data that is packed by the "deflate" method (RFC 1951), which PNG
//! files use.

/// The most bits that a code can have.
const LONGEST: usize = 15;

/// The order in which the lengths of the codes for lengths come.
const ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

/// The shortest copy for each code from 257 on, and how many bits follow that
/// make it longer.
const LENGTHS: [(usize, u32); 29] = [
    (3, 0),
    (4, 0),
    (5, 0),
    (6, 0),
    (7, 0),
    (8, 0),
    (9, 0),
    (10, 0),
    (11, 1),
    (13, 1),
    (15, 1),
    (17, 1),
    (19, 2),
    (23, 2),
    (27, 2),
    (31, 2),
    (35, 3),
    (43, 3),
    (51, 3),
    (59, 3),
    (67, 4),
    (83, 4),
    (99, 4),
    (115, 4),
    (131, 5),
    (163, 5),
    (195, 5),
    (227, 5),
    (258, 0),
];

/// Returns what was packed and the data that follows. It stops with an error
/// if there is more than `limit`.
pub fn inflate(data: &[u8], limit: usize) -> Result<(Vec<u8>, &[u8]), String> {
    let mut bits = Bits {
        data,
        held: 0,
        count: 0,
    };
    let mut out = Vec::new();
    loop {
        let is_last = bits.take(1)? == 1;
        match bits.take(2)? {
            0 => stored(&mut bits, &mut out, limit)?,
            1 => {
                let mut lengths = [8; 288];
                lengths[144..256].fill(9);
                lengths[256..280].fill(7);
                let copies = Codes::new(&[5; 30])?;
                packed(&mut bits, &mut out, limit, &Codes::new(&lengths)?, &copies)?;
            }
            2 => {
                let (bytes, copies) = read_codes(&mut bits)?;
                packed(&mut bits, &mut out, limit, &bytes, &copies)?;
            }
            _ => return Err(damaged()),
        }
        if is_last {
            // What is left of the last byte means nothing.
            return Ok((out, bits.data));
        }
    }
}

fn damaged() -> String {
    "its data is damaged".to_string()
}

/// Reads bits, the lowest of each byte first.
struct Bits<'a> {
    data: &'a [u8],
    /// Bits that were read but not taken yet: always less than 8.
    held: u32,
    count: u32,
}

impl Bits<'_> {
    fn take(&mut self, count: u32) -> Result<usize, String> {
        let mut value = 0;
        for i in 0..count {
            value |= self.bit()? << i;
        }
        Ok(value)
    }

    fn bit(&mut self) -> Result<usize, String> {
        if self.count == 0 {
            let (&byte, rest) = self.data.split_first().ok_or("it ends too early")?;
            (self.held, self.count, self.data) = (byte as u32, 8, rest);
        }
        let bit = self.held & 1;
        self.held >>= 1;
        self.count -= 1;
        Ok(bit as usize)
    }
}

/// Bytes that were not packed at all.
fn stored(bits: &mut Bits, out: &mut Vec<u8>, limit: usize) -> Result<(), String> {
    bits.count = 0;
    let (length, check) = (bits.take(16)?, bits.take(16)?);
    if length != !check & 0xffff || out.len() + length > limit {
        return Err(damaged());
    }
    let bytes = bits.data.split_at_checked(length);
    let (bytes, rest) = bytes.ok_or("it ends too early")?;
    out.extend(bytes);
    bits.data = rest;
    Ok(())
}

/// Single bytes, and copies of what came before.
fn packed(
    bits: &mut Bits,
    out: &mut Vec<u8>,
    limit: usize,
    bytes: &Codes,
    copies: &Codes,
) -> Result<(), String> {
    loop {
        let symbol = bytes.read(bits)?;
        match symbol {
            0..256 => out.push(symbol as u8),
            256 => return Ok(()),
            _ => {
                let &(least, more) = LENGTHS.get(symbol - 257).ok_or_else(damaged)?;
                let length = least + bits.take(more)?;
                let back = match copies.read(bits)? {
                    code @ 0..4 => code + 1,
                    code @ 4..30 => {
                        let more = code as u32 / 2 - 1;
                        ((2 + code % 2) << more) + 1 + bits.take(more)?
                    }
                    _ => return Err(damaged()),
                };
                let start = out.len().checked_sub(back).ok_or_else(damaged)?;
                // It may reach into itself, which repeats a pattern.
                for i in start..start + length {
                    out.push(out[i]);
                }
            }
        }
        if out.len() > limit {
            return Err(damaged());
        }
    }
}

/// The codes for the block that follows. Only their lengths are stored, and
/// these are packed too.
fn read_codes(bits: &mut Bits) -> Result<(Codes, Codes), String> {
    let bytes = bits.take(5)? + 257;
    let copies = bits.take(5)? + 1;
    let count = bits.take(4)? + 4;
    let mut lengths = [0; 19];
    for &symbol in &ORDER[..count] {
        lengths[symbol] = bits.take(3)?;
    }
    let codes = Codes::new(&lengths)?;

    let mut lengths = Vec::new();
    while lengths.len() < bytes + copies {
        let (length, times) = match codes.read(bits)? {
            16 => {
                let &before = lengths.last().ok_or_else(damaged)?;
                (before, 3 + bits.take(2)?)
            }
            17 => (0, 3 + bits.take(3)?),
            18 => (0, 11 + bits.take(7)?),
            length => (length, 1),
        };
        lengths.extend(std::iter::repeat_n(length, times));
    }
    if lengths.len() > bytes + copies {
        return Err(damaged());
    }
    Ok((
        Codes::new(&lengths[..bytes])?,
        Codes::new(&lengths[bytes..])?,
    ))
}

/// A set of codes that belong to the numbers from 0 on. Frequent ones have
/// short codes.
struct Codes {
    /// How many codes there are of each length.
    counts: [usize; LONGEST + 1],
    /// The numbers in the order of their codes.
    symbols: Vec<usize>,
}

impl Codes {
    /// Codes of the same length follow each other, and longer ones follow
    /// shorter ones, so the lengths are enough. 0 is for no code.
    fn new(lengths: &[usize]) -> Result<Codes, String> {
        let mut counts = [0; LONGEST + 1];
        for &length in lengths {
            counts[length] += 1;
        }
        counts[0] = 0;
        let mut free = 1;
        for count in &counts[1..] {
            free = (2_usize * free).checked_sub(*count).ok_or_else(damaged)?;
        }
        let mut symbols: Vec<usize> = (0..lengths.len()).filter(|&i| lengths[i] > 0).collect();
        symbols.sort_by_key(|&i| lengths[i]);
        Ok(Codes { counts, symbols })
    }

    fn read(&self, bits: &mut Bits) -> Result<usize, String> {
        // `code` is counted from the first code of its length, and `before`
        // is how many shorter ones there are.
        let (mut code, mut before) = (0, 0);
        for count in &self.counts[1..] {
            code = 2 * code + bits.bit()?;
            if code < *count {
                return Ok(self.symbols[before + code]);
            }
            code -= count;
            before += count;
        }
        Err(damaged())
    }
}
