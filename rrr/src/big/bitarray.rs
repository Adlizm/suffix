pub struct BitArray {
    bytes: Box<[u64]>,
    len: usize,
}

#[allow(unused)]
impl BitArray {
    pub fn builder() -> BitArrayBuilder {
        BitArrayBuilder::new()
    }

    pub fn from_bytes(bytes: &[u64]) -> Self {
        Self {
            bytes: bytes.to_vec().into_boxed_slice(),
            len: bytes.len() * 8,
        }
    }

    pub fn with_length(len: usize, value: bool) -> Self {
        let mut data = Vec::with_capacity(len.div_ceil(64));

        let value = if value { u64::MAX } else { 0 };
        data.fill(value);

        Self {
            bytes: data.into_boxed_slice(),
            len,
        }
    }

    pub fn data(&self) -> &[u64] {
        &self.bytes
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn get(&self, index: usize) -> bool {
        raw::read_bits(&self.bytes, index, 1) == 1
    }

    pub fn set(&mut self, index: usize, bit: bool) {
        raw::write_bits(&mut self.bytes, index, 1, bit as u64)
    }

    pub fn read_many(&self, start: usize, len: usize) -> u64 {
        raw::read_bits(&self.bytes, start, len)
    }

    pub fn write_many(&mut self, start: usize, len: usize, bits: u64) {
        raw::write_bits(&mut self.bytes, start, len, bits);
    }
}

pub struct BitArrayBuilder {
    bytes: Vec<u64>,
    len: usize,
}

impl BitArrayBuilder {
    pub(crate) fn new() -> Self {
        Self {
            bytes: Vec::new(),
            len: 0,
        }
    }

    pub fn push(&mut self, len: usize, bits: u64) {
        if self.len + len > self.bytes.len() * 64 {
            self.bytes.resize((self.len + len).div_ceil(64), 0);
        }

        raw::write_bits(&mut self.bytes, self.len, len, bits);
    }

    pub fn build(mut self) -> super::BitArray {
        self.bytes.truncate(self.len.div_ceil(8));

        let len = self.len;
        let bytes = self.bytes.into_boxed_slice();

        super::BitArray { bytes, len }
    }
}

pub mod raw {
    pub fn read_bits(src: &[u64], start: usize, len: usize) -> u64 {
        assert!(len <= 64);
        assert!(start + len <= src.len() * 64);

        let mut pos = start;
        let mut remaining = len;
        let mut value = 0u64;

        while remaining > 0 {
            let offset = pos % 64;
            let available = 64 - offset;
            let take = remaining.min(available);

            let shift = available - take;
            let mask = u64::MAX >> (64 - take) as u64;

            let chunk = (src[pos / 64] >> shift) & mask;

            value = (value << take) | chunk as u64;

            pos += take;
            remaining -= take;
        }

        value
    }

    pub fn write_bits(dst: &mut [u64], start: usize, len: usize, bits: u64) {
        assert!(len <= 64);
        assert!(start + len <= dst.len() * 64);

        let mut pos = start;
        let mut remaining = len;

        while remaining > 0 {
            let offset = pos % 64;
            let available = 64 - offset;
            let take = remaining.min(available);

            let shift = remaining - take;
            let mask = u64::MAX >> (64 - take) as u64;
            let chunk = ((bits >> shift) as u64) & mask;

            let dst_shift = available - take;
            let dst_mask = mask << dst_shift;

            let byte = &mut dst[pos / 64];
            *byte = (*byte & !dst_mask) | (chunk << dst_shift);

            pos += take;
            remaining -= take;
        }
    }
}
