pub trait BlockIterator: Iterator<Item = u64> {
    fn total_bits(self) -> usize;
}

pub trait FromBlockIterator {
    fn from_blocks<B: BlockIterator>(blocks: B) -> Self;
}

/// Iterator of blocks (u64)
#[derive(Clone)]
pub struct IterBlocks<'a> {
    iter: std::slice::Iter<'a, u64>,
    len: usize,
}

impl<'a> IterBlocks<'a> {
    pub fn from_blocks(blocks: &'a [u64]) -> Self {
        Self {
            iter: blocks.iter(),
            len: blocks.len() * 64,
        }
    }
}

impl<'a> Iterator for IterBlocks<'a> {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().cloned()
    }
}

impl<'a> BlockIterator for IterBlocks<'a> {
    fn total_bits(self) -> usize {
        self.len
    }
}

/// Iterator of bytes
#[derive(Clone)]
pub struct IterBytes<'a> {
    iter: std::slice::Iter<'a, u8>,
    len: usize,
}

impl<'a> IterBytes<'a> {
    pub fn from_bytes(bytes: &'a [u8]) -> Self {
        Self {
            iter: bytes.iter(),
            len: bytes.len(),
        }
    }
}

impl<'a> Iterator for IterBytes<'a> {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let mut block = if let Some(&byte) = self.iter.next() {
            byte as u64
        } else {
            return None;
        };

        let mut remain = 56;
        while let Some(byte) = self.iter.next() {
            block = (block << 8) | *byte as u64;
            remain -= 8;

            if remain == 0 {
                return Some(block);
            }
        }

        block = block << remain;

        Some(block)
    }
}

impl<'a> BlockIterator for IterBytes<'a> {
    fn total_bits(self) -> usize {
        self.len
    }
}

/// Iterator of bits
#[derive(Clone)]
pub struct IterBits<I> {
    iter: I,
    bits: usize,
}

impl<I> IterBits<I> {
    pub fn from_bits(iter: I) -> Self
    where
        I: Iterator<Item = bool>,
    {
        Self { iter, bits: 0 }
    }
}

impl<I> Iterator for IterBits<I>
where
    I: Iterator<Item = bool>,
{
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let Some(bit) = self.iter.next() else {
            return None;
        };

        let mut remaing = u64::BITS - 1;
        let mut block = bit as u64;

        self.bits += 1;
        while let Some(bit) = self.iter.next() {
            block = (block << 1) | (bit as u64);

            remaing -= 1;
            self.bits += 1;
            if remaing == 0 {
                return Some(block);
            }
        }

        Some(block << remaing)
    }
}

impl<I> BlockIterator for IterBits<I>
where
    I: Iterator<Item = bool>,
{
    fn total_bits(self) -> usize {
        self.bits
    }
}

/// Iterator that map each index into a bit
#[derive(Clone)]
pub struct IterFn<F> {
    f: F,
    len: usize,
    index: usize,
}

impl<F> IterFn<F> {
    pub fn from_fn(len: usize, f: F) -> Self
    where
        F: Fn(usize) -> bool,
    {
        Self { f, len, index: 0 }
    }
}

impl<F> Iterator for IterFn<F>
where
    F: Fn(usize) -> bool,
{
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index == self.len {
            return None;
        }

        let range = self.index..(self.index + 64).min(self.len);
        let bits = range.len();

        let mut block = 0u64;
        for i in range {
            let bit = (self.f)(i) as u64;
            block = (block << 1) | bit;
        }

        self.index += bits;
        block = block << (64 - bits);
        Some(block)
    }
}

impl<F> BlockIterator for IterFn<F>
where
    F: Fn(usize) -> bool,
{
    fn total_bits(self) -> usize {
        self.len
    }
}
