use std::ffi::CStr;

fn main() {
    let gz = std::env::args().nth(1).unwrap();
    let gz = std::fs::read(gz).unwrap();

    assert_eq!(gz[0], 31, "ID");
    assert_eq!(gz[1], 139, "ID");
    assert_eq!(gz[2], 8, "compression method");

    let flg = gz[3];

    assert_eq!(flg, 8); // only FLG.FNAME

    let fname = CStr::from_bytes_until_nul(&gz[10..]).unwrap();
    dbg!(fname);

    let blocks = &gz[(10 + fname.count_bytes() + 1)..];
    let blocks = &blocks[..(blocks.len()-8)]; // crc32 and isize

    dbg!(blocks);

    let mut out = Vec::new();

    zwergli::inflate(blocks, &mut out);

    dbg!(out);
}
