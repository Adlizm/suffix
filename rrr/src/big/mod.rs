mod bitarray;
use bitarray::BitArray;

mod prefix_sum;
use prefix_sum::PrefixSum;

mod ptables;
use ptables::PTables;

use crate::{BitAccess, BitRank, BitSelect, iter::*};

pub struct BigRRR {
    fi: PrefixSum, // w(i) = f(i+1) − f(i)
    qi: PrefixSum, // s(i) = q(i+1) − q(i)
    pi: BitArray,  // p(i) and table(w(i), p(i))

    bits: usize,

    tables: ptables::PTables,
}

impl BigRRR {
    pub fn new(blocks: &[u64]) -> Self {
        Self::from(IterBlocks::from_blocks(blocks))
    }

    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self::from(IterBytes::from_bytes(bytes))
    }

    pub fn from_iter<I>(iter: I) -> Self
    where
        I: Clone + Iterator<Item = bool>,
    {
        Self::from(IterBits::from_bits(iter))
    }

    pub fn from_fn<F>(len: usize, f: F) -> Self
    where
        F: Clone + Fn(usize) -> bool,
    {
        Self::from(IterFn::from_fn(len, f))
    }

    pub fn len(&self) -> usize {
        self.bits
    }
}

impl<B> From<B> for BigRRR
where
    B: BlockIterator + Clone,
{
    fn from(mut blocks: B) -> Self {
        // Register blocks in table
        let mut tables = PTables::builder();
        for block in blocks.clone() {
            tables.register_block(block);
        }

        // Use table to created the pi and qi
        let mut fi = PrefixSum::builder();
        let mut qi = PrefixSum::builder();
        let mut pi = BitArray::builder();
        while let Some(block) = blocks.next() {
            let wx = block.count_ones() as u64;

            let px = tables.block_pointer(block);
            let sx = px.bit_width();

            fi.push(wx as u64);
            qi.push(sx as u64);
            pi.push(sx as usize, px);
        }

        Self {
            fi: fi.build(),
            qi: qi.build(),
            pi: pi.build(),

            tables: tables.build(),
            bits: blocks.total_bits(),
        }
    }
}

impl BitRank for BigRRR {
    fn rank_1(&self, i: usize) -> usize {
        let x = i / 64 as usize;
        let xu = x * 64 as usize;

        let fx = self.fi.get(x);
        let wx = self.fi.get(x + 1) - fx;

        let qx = self.qi.get(x);
        let sx = self.qi.get(x + 1) - qx;

        let px_pointer = self.pi.read_many(qx as usize, sx as usize);
        let px_block = self.tables.block_from(wx as usize, px_pointer);

        fx as usize + px_block.rank_1(i - xu)
    }

    fn rank_0(&self, i: usize) -> usize {
        i.min(self.len()) - self.rank_1(i)
    }
}

impl BitAccess for BigRRR {
    fn access(&self, i: usize) -> bool {
        assert!(i < self.len());

        self.rank_1(i + 1) - self.rank_1(i) == 1
    }
}

impl BitSelect for BigRRR {
    fn select_1(&self, i: usize) -> Option<usize> {
        assert!(i != 0);
        let n = self.len();

        if self.rank_1(n - 1) < i {
            return None;
        };

        let mut left = 0;
        let mut right = n - 1;
        while right > 1 + left {
            let mid = (right + left) / 2;
            if self.rank_1(mid) >= i {
                right = mid;
            } else {
                left = mid;
            }
        }
        Some(right)
    }

    fn select_0(&self, i: usize) -> Option<usize> {
        assert!(i != 0);
        let n = self.len();

        if self.rank_0(n - 1) < i {
            return None;
        };

        let mut left = 0;
        let mut right = n - 1;
        while right > 1 + left {
            let mid = (right + left) / 2;
            if self.rank_0(mid) >= i {
                right = mid;
            } else {
                left = mid;
            }
        }
        Some(right)
    }
}
