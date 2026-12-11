use std::collections::HashMap;

pub struct PTables {
    blocks: Box<[u32]>,
    acc_count: Box<[u32; 17]>,
}

impl PTables {
    pub fn block_from(&self, ones: usize, pointer: u64) -> u64 {
        assert!(ones <= 64);

        let half_block = |ones: usize, index: u64| -> u32 {
            let index = self.acc_count.get(ones - 2).copied().unwrap_or_default() as u64 + index;
            self.blocks[index as usize]
        };

        let block = |ones: usize, pointer: u64| -> u64 {
            let upper_ones = (pointer & ((1 << ones.bit_width()) - 1)) as usize;
            let down_ones = ones - upper_ones;

            let pointer = pointer >> ones.bit_width();

            let (upper, down) = match upper_ones {
                0 => match down_ones {
                    32 => (0, u32::MAX),
                    1..=16 => (0, half_block(down_ones, pointer)),
                    _ => (0, !half_block(32 - down_ones, pointer)),
                },
                32 => (u32::MAX, 0u32),
                1..=16 => {
                    let regiters_with_ones =
                        self.acc_count[upper_ones] - self.acc_count[upper_ones - 1];
                    let upper_index = pointer / regiters_with_ones as u64;
                    let down_index = pointer % regiters_with_ones as u64;

                    if down_ones <= 16 {
                        (
                            half_block(upper_ones, upper_index),
                            half_block(down_ones, down_index),
                        )
                    } else {
                        (
                            half_block(upper_ones, upper_index),
                            !half_block(32 - down_ones, down_index),
                        )
                    }
                }
                _ => {
                    let regiters_with_ones =
                        self.acc_count[32 - upper_ones] - self.acc_count[32 - upper_ones - 1];
                    let upper_index = pointer / regiters_with_ones as u64;
                    let down_index = pointer % regiters_with_ones as u64;

                    (
                        !half_block(32 - upper_ones, upper_index),
                        half_block(down_ones, down_index),
                    )
                }
            };

            ((upper as u64) << 32) | down as u64
        };

        match ones {
            0 => 0,
            64 => u64::MAX,
            1..=32 => block(ones, pointer),
            ones => !block(64 - ones, pointer),
        }
    }

    pub fn builder() -> PTablesBuilder {
        PTablesBuilder {
            indexs: HashMap::new(),
            count: Default::default(),
        }
    }
}

pub struct PTablesBuilder {
    indexs: HashMap<u32, u32>,
    count: [u32; 17],
}

#[allow(unused)]
impl PTablesBuilder {
    pub fn register_block(&mut self, mut block: u64) {
        match block.count_ones() {
            0 | 64 => return,
            1..=32 => {}
            _ => {
                block = !block;
            }
        }

        let (upper, down) = ((block >> 32) as u32, block as u32);

        self.register_u32(upper);
        self.register_u32(down);
    }

    pub(crate) fn register_u32(&mut self, mut half_block: u32) {
        match half_block.count_ones() {
            0 | 32 => return,
            1..=16 => {}
            _ => {
                half_block = !half_block;
            }
        }

        self.indexs.entry(half_block).or_insert_with(|| {
            let ones = half_block.count_ones();
            let index = self.count[ones as usize];

            self.count[ones as usize] += 1;
            index
        });
    }

    /// Return the pointer for the block in the table.
    ///
    /// # Safety
    /// Block is must be registred previus
    pub(crate) fn unchecked_block_pointer(&self, block: u64) -> u64 {
        unsafe { self.try_block_pointer(block).unwrap_unchecked() }
    }

    /// Return the pointer for the block in the table.
    ///
    /// # Panic
    /// Panics if block is not registred previus
    pub(crate) fn block_pointer(&self, block: u64) -> u64 {
        self.try_block_pointer(block).unwrap()
    }

    /// Return the pointer for the block in the table, if block is not registred previus.
    ///
    /// This pointer is not safe to retriver the block (after build), unless that no more `self.register_block(..)` is called
    pub(crate) fn try_block_pointer(&self, mut block: u64) -> Option<u64> {
        match block.count_ones() {
            0 | 64 => return Some(0),
            1..=32 => {}
            _ => block = !block,
        }

        let (upper, down) = ((block >> 32) as u32, block as u32);
        let upper_ones = upper.count_ones() as u64;

        match upper_ones {
            0 => match down.count_ones() {
                32 => Some(upper_ones),
                1..=16 => {
                    let down_index = *self.indexs.get(&down)? as u64;
                    Some(upper_ones | (down_index << block.count_ones().bit_width()))
                }
                _ => {
                    let down_index = *self.indexs.get(&!down)? as u64;
                    Some(upper_ones | (down_index << block.count_ones().bit_width()))
                }
            },
            32 => Some(upper_ones),
            1..=16 => {
                // in this case upper_ones <= 16 and down_ones cannot be inffer and must be checked

                let upper_index = *self.indexs.get(&upper)? as u64;
                let down_index = if down.count_ones() > 16 {
                    *self.indexs.get(&!down)? as u64
                } else {
                    *self.indexs.get(&down)? as u64
                };

                let regiters_with_ones = self.count[upper_ones as usize] as u64;

                let pointer = upper_ones
                    | (regiters_with_ones * upper_index + down_index)
                        << block.count_ones().bit_width();

                Some(pointer)
            }
            _ => {
                // in this case upper_ones > 16 and down_ones can inffer that is < 16

                let upper_index = *self.indexs.get(&!upper)? as u64;
                let down_index = *self.indexs.get(&down)? as u64;

                let regiters_with_ones = self.count[32 - upper_ones as usize] as u64;

                let pointer = upper_ones
                    | (regiters_with_ones * upper_index + down_index)
                        << block.count_ones().bit_width();

                Some(pointer)
            }
        }
    }

    pub fn build(self) -> PTables {
        let Self { indexs, mut count } = self;

        debug_assert!(count[0] == 0);

        for i in 1..count.len() {
            count[i] += count[i - 1];
        }

        let mut blocks = Vec::<u32>::with_capacity(indexs.len());
        // Safety after the next loop the vec is already inialized
        unsafe {
            blocks.set_len(indexs.len());
        }

        for (block, index) in indexs {
            let ones = block.count_ones(); // 1..=16
            let index = index + count.get(ones as usize - 1).cloned().unwrap_or_default();

            unsafe {
                *blocks.get_unchecked_mut(index as usize) = block;
            };
        }

        PTables {
            blocks: blocks.into_boxed_slice(),
            acc_count: Box::new(count),
        }
    }
}
