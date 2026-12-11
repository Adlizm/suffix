use super::bitarray::raw::{read_bits, write_bits};

const BLOCKS_PER_SUPER_BLOCK: usize = 64;

const BIT_OFFSET: [u16; 64] = [
    0, 6, 13, 21, 29, 38, 47, 56, 65, 75, 85, 95, 105, 115, 125, 135, 145, 156, 167, 178, 189, 200,
    211, 222, 233, 244, 255, 266, 277, 288, 299, 310, 321, 333, 345, 357, 369, 381, 393, 405, 417,
    429, 441, 453, 465, 477, 489, 501, 513, 525, 537, 549, 561, 573, 585, 597, 609, 621, 633, 645,
    657, 669, 681, 693,
];

struct SuperBlock64 {
    acc: u64,
    bit_diffs: [u64; 11],
}

pub struct PrefixSumBuilder {
    superblocks: Vec<SuperBlock64>,
    len: usize,

    acc: u64,
}

impl PrefixSumBuilder {
    pub fn push(&mut self, block: u64) {
        let index = self.len;

        let super_block = index / BLOCKS_PER_SUPER_BLOCK;
        let super_block_index = index % BLOCKS_PER_SUPER_BLOCK;

        self.acc += block.count_ones() as u64;

        if super_block_index == 0 {
            self.superblocks.push(SuperBlock64 {
                acc: self.acc,
                bit_diffs: [0; 11],
            });
        } else {
            let super_block = &mut self.superblocks[super_block];

            let index = BIT_OFFSET[super_block_index - 1] as usize;
            let size_bits = BIT_OFFSET[super_block_index] as usize - index;

            let value = (self.acc - super_block.acc) << (64 - size_bits);

            write_bits(&mut super_block.bit_diffs, index, size_bits, value);
        }

        self.len += 1;
    }

    pub fn build(self) -> PrefixSum {
        PrefixSum {
            superblocks: self.superblocks.into_boxed_slice(),
            len: self.len,
        }
    }
}

pub struct PrefixSum {
    superblocks: Box<[SuperBlock64]>,
    len: usize,
}

impl PrefixSum {
    pub fn builder() -> PrefixSumBuilder {
        PrefixSumBuilder {
            superblocks: vec![],
            len: 0,
            acc: 0,
        }
    }

    pub fn get(&self, index: usize) -> u64 {
        assert!(index <= self.len);
        if index == 0 {
            return 0;
        }

        let index = index - 1;

        let super_block = index / BLOCKS_PER_SUPER_BLOCK as usize;
        let super_block = &self.superblocks[super_block];
        let super_block_index = index % BLOCKS_PER_SUPER_BLOCK as usize;

        let preffix_sum = super_block.acc;
        let index_sum = if super_block_index == 0 {
            0
        } else {
            let index = BIT_OFFSET[super_block_index] as usize;
            let size = BIT_OFFSET[super_block_index + 1] as usize - index;

            read_bits(&super_block.bit_diffs, index, size)
        };

        preffix_sum + index_sum
    }
}
