// The entries of `by_hash::SKIN_TILES`: data only, read by the code there (which says what
// an entry means).
&[
    // The light scattered under skin (five programs). Before it reads the light at a place beside the pixel, each looks into
    // a mask that has one bit for each tile of 16 x 16 pixels, set where there is skin. It finds the tile as the place (0 to 1)
    // times the number of tiles, and that number is a whole one, rounded up: a picture of 1,080 rows has 67.5 tiles and counts
    // 68, so the tile looked at runs ahead of the place, by half a tile at the bottom. Light is then taken from beside the skin,
    // or left out on it: steps of 16 pixels where clothes begin. Here it is the place times the picture's size / 16. Where the
    // size is a multiple of 16 that is the same number.
    //
    // The read of the two counts (+0x14 across, +0x18 down) makes room for 1/16, in a register nothing reads again before it is
    // written; the two conversions become products with the size as a float (+0x44 of the view's constants, held in s32 and s33,
    // or s64 and s65, from the program's start on). Nothing else reads the counts, and nothing but the search of the tile reads
    // what the conversions give.
    // (the two that draw)
    // e070816c3b889df0
    Code { len: 6848, fnv: 0x3cef_8a40_3016_1a36, every_host: true, from: 0x15c8, to: 0x15d0, words: &[0x7E52_02FF, 0x3D80_0000] }, // v_mov_b32 v41, 1/16
    Code { len: 6848, fnv: 0x3cef_8a40_3016_1a36, every_host: true, from: 0x1604, to: 0x1608, words: &[0x1056_5221] }, // v_mul_f32 v43, s33, v41
    Code { len: 6848, fnv: 0x3cef_8a40_3016_1a36, every_host: true, from: 0x166c, to: 0x1670, words: &[0x104C_5220] }, // v_mul_f32 v38, s32, v41
    // 3fda18401a281695
    Code { len: 6848, fnv: 0x3bbb_6549_5896_407a, every_host: true, from: 0x15c8, to: 0x15d0, words: &[0x7E52_02FF, 0x3D80_0000] }, // v_mov_b32 v41, 1/16
    Code { len: 6848, fnv: 0x3bbb_6549_5896_407a, every_host: true, from: 0x1604, to: 0x1608, words: &[0x1056_5221] }, // v_mul_f32 v43, s33, v41
    Code { len: 6848, fnv: 0x3bbb_6549_5896_407a, every_host: true, from: 0x166c, to: 0x1670, words: &[0x104C_5220] }, // v_mul_f32 v38, s32, v41
    // (the three that compute)
    // 71467c35bb721a24
    Code { len: 6848, fnv: 0x9dd2_9952_fc07_0b5d, every_host: true, from: 0x1448, to: 0x1450, words: &[0x7E58_02FF, 0x3D80_0000] }, // v_mov_b32 v44, 1/16
    Code { len: 6848, fnv: 0x9dd2_9952_fc07_0b5d, every_host: true, from: 0x14c0, to: 0x14c4, words: &[0x1056_5840] }, // v_mul_f32 v43, s64, v44
    Code { len: 6848, fnv: 0x9dd2_9952_fc07_0b5d, every_host: true, from: 0x14e4, to: 0x14e8, words: &[0x1058_5841] }, // v_mul_f32 v44, s65, v44
    // 0606143b82b98517
    Code { len: 6848, fnv: 0xe473_eb23_b40f_8710, every_host: true, from: 0x1448, to: 0x1450, words: &[0x7E58_02FF, 0x3D80_0000] }, // v_mov_b32 v44, 1/16
    Code { len: 6848, fnv: 0xe473_eb23_b40f_8710, every_host: true, from: 0x14c0, to: 0x14c4, words: &[0x1056_5840] }, // v_mul_f32 v43, s64, v44
    Code { len: 6848, fnv: 0xe473_eb23_b40f_8710, every_host: true, from: 0x14e4, to: 0x14e8, words: &[0x1058_5841] }, // v_mul_f32 v44, s65, v44
    // eb0509de8210a2ee
    Code { len: 6912, fnv: 0x9896_7a3b_3b7e_6eea, every_host: true, from: 0x1460, to: 0x1468, words: &[0x7E58_02FF, 0x3D80_0000] }, // v_mov_b32 v44, 1/16
    Code { len: 6912, fnv: 0x9896_7a3b_3b7e_6eea, every_host: true, from: 0x14d8, to: 0x14dc, words: &[0x1056_5840] }, // v_mul_f32 v43, s64, v44
    Code { len: 6912, fnv: 0x9896_7a3b_3b7e_6eea, every_host: true, from: 0x14fc, to: 0x1500, words: &[0x1058_5841] }, // v_mul_f32 v44, s65, v44
]
