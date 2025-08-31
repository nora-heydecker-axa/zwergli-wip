struct Bitstream<'a> {
    data: &'a [u8],
    pos_bit: usize,
}

impl Bitstream<'_> {
    fn read_bits_normal(&mut self, mut len: usize) -> u64 {
        assert!((len as u32) < u64::BITS);

        let mut result = 0;

        while len > 0 {
            let to_read_from_current_byte = std::cmp::min(len % 8, 8 - self.pos_bit);
            result <<= to_read_from_current_byte;
            result |=
                ((self.data[0] >> self.pos_bit) & ((1 << to_read_from_current_byte) - 1)) as u64;
            len -= to_read_from_current_byte;
            self.pos_bit += to_read_from_current_byte;

            if self.pos_bit == 8 {
                self.data = &self.data[1..];
                self.pos_bit = 0;
            }
        }

        result
    }
}

struct HuffmanTree {
    nodes: Vec<(usize, usize)>,
}

impl HuffmanTree {
    fn from_lengths(lengths: &[u8]) -> Self {
        let mut codes = Vec::new();

        let mut bl_count = [0; 300];
        for l in lengths {
            bl_count[*l as usize] += 1;
        }

        let mut next_code = [0, 300];
        let mut code = 0;
        for bits in 1..100 {
            code = (code + bl_count[bits - 1]) << 1;
            next_code[bits] = code;
        }

        for n in 0..300 {
            codes.push(next_code[n]);
            next_code[n] += 1;
        }

        todo!()
    }
}

// https://datatracker.ietf.org/doc/html/rfc1951
pub fn inflate(mut data: &[u8], out: &mut Vec<u8>) {
    let mut data = Bitstream { data, pos_bit: 0 };

    let bfinal = data.read_bits_normal(1);

    assert_eq!(bfinal, 1, "more than one block");

    let btype = data.read_bits_normal(2);

    assert_eq!(btype, 1, "not a static huffman tree construction");
}

#[cfg(test)]
mod tests {
    #[test]
    fn bitstream() {
        let bytes = [0b110_010_01_u8, 0b010_111_01];
        let mut stream = super::Bitstream {
            data: &bytes,
            pos_bit: 0,
        };
        assert_eq!(stream.read_bits_normal(2), 0b01);
        assert_eq!(stream.read_bits_normal(3), 0b010);
        assert_eq!(stream.read_bits_normal(5), 0b11001);
        assert_eq!(stream.read_bits_normal(3), 0b111);
        assert_eq!(stream.read_bits_normal(3), 0b010);
    }
}
