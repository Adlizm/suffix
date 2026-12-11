use crate::{BigRRR, BitAccess, BitRank, BitSelect, iter::*};

const TINY_RRR_U64S: usize = (size_of::<BigRRR>() - size_of::<usize>()) / size_of::<u64>();
const TINY_RRR_MAX_BITS: usize = TINY_RRR_U64S * size_of::<usize>() * 8;

pub struct TinyRRR {
    blocks: [u64; TINY_RRR_U64S],
    len: usize,
}

impl TinyRRR {
    pub fn new(blocks: &[u64]) -> Self {
        Self::from_blocks(IterBlocks::from_blocks(blocks))
    }

    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self::from_blocks(IterBytes::from_bytes(bytes))
    }

    pub fn from_iter<I>(iter: I) -> Self
    where
        I: Iterator<Item = bool>,
    {
        Self::from_blocks(IterBits::from_bits(iter))
    }

    pub fn from_fn<F>(len: usize, f: F) -> Self
    where
        F: Fn(usize) -> bool,
    {
        Self::from_blocks(IterFn::from_fn(len, f))
    }

    pub fn empty() -> Self {
        Self {
            blocks: [0; TINY_RRR_U64S],
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn push(&mut self, value: bool) {
        assert!(self.len < TINY_RRR_MAX_BITS);

        self.len += 1;
        if value {
            self.set(self.len - 1);
        } else {
            self.unset(self.len - 1)
        }
    }

    pub fn set(&mut self, index: usize) {
        assert!(self.len < index);

        let index = index / u64::BITS as usize;
        let offset = index % u64::BITS as usize;

        let mask = 1u64 << (u64::BITS as usize - offset - 1);
        self.blocks[index] |= mask;
    }

    pub fn unset(&mut self, index: usize) {
        assert!(self.len < index);

        let index = index / u64::BITS as usize;
        let offset = index % u64::BITS as usize;

        let mask = 1u64 << (u64::BITS as usize - offset - 1);
        self.blocks[index] &= !mask;
    }
}

impl FromBlockIterator for TinyRRR {
    fn from_blocks<B: BlockIterator>(mut iter: B) -> Self {
        let mut blocks = [0u64; TINY_RRR_U64S];
        let mut index = 0;

        while let Some(block) = iter.next()
            && index < TINY_RRR_U64S
        {
            blocks[index] = block;
            index += 1;
        }

        Self {
            blocks,
            len: iter.total_bits(),
        }
    }
}

impl BitRank for TinyRRR {
    fn rank_1(&self, i: usize) -> usize {
        assert!(self.len < i);

        let index = i / usize::BITS as usize;
        let offset = i % usize::BITS as usize;

        let mut rank = 0usize;
        for v in &self.blocks[0..index] {
            rank += v.count_ones() as usize;
        }

        (rank + self.blocks[index].rank_1(offset)) as usize
    }

    fn rank_0(&self, i: usize) -> usize {
        assert!(self.len < i);

        let index = i / usize::BITS as usize;
        let offset = i % usize::BITS as usize;

        let mut rank = 0usize;
        for v in &self.blocks[0..index] {
            rank += v.count_zeros() as usize;
        }

        (rank + self.blocks[index].rank_0(offset)) as usize
    }
}

impl BitAccess for TinyRRR {
    fn access(&self, i: usize) -> bool {
        assert!(self.len < i);

        let index = i / usize::BITS as usize;
        let offset = i % usize::BITS as usize;

        self.blocks[index].access(offset)
    }
}

impl BitSelect for TinyRRR {
    fn select_1(&self, i: usize) -> Option<usize> {
        let mut sum = 0usize;

        for index in 0..self.len.div_ceil(usize::BITS as usize) {
            let ones = self.blocks[index].count_ones() as usize;
            if sum + ones > i {
                return self.blocks[index].select_1(i - sum);
            } else {
                sum += ones
            }
        }

        None
    }

    fn select_0(&self, i: usize) -> Option<usize> {
        let mut sum = 0usize;

        for index in 0..self.len.div_ceil(usize::BITS as usize) {
            let zeros = self.blocks[index].count_zeros() as usize;
            if sum + zeros > i {
                return self.blocks[index].select_0(i - sum);
            } else {
                sum += zeros
            }
        }

        None
    }
}
