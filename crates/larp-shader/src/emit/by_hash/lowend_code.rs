// The entries of `by_hash::LOWEND_CODE`, from AURA 1.1.5 (nogueiraaaabb/aura b6a6f64,
// GPL-3.0-or-later): how the title's programs are changed where no ray finds anything
// (`LARP_SOFT_RT_MISS`). Data only, as `code.rs`. AURA applies them on every card; here
// they hold in low-end mode alone, since a card that traces has the light these make up for.
{
// The bound on the haze, in the padding after CS_ApplyCombinedDeferred's code: see its entries.
const FOG_HELD: &[u32] = &[
    0xD554_0006, 0x0412_0702, // v_max3_f32 v6, v2, v3, v4: the surface (its brightest channel)
    0xD554_0007, 0x043A_1B0C, // v_max3_f32 v7, v12, v13, v14: the haze before it
    0x0E10_30FF, 0x3C4C_CCCD, // v_mul_legacy_f32 v8, 1/80, v24: the distance, in 80 m
    0xD54B_0008, 0x03FE_1108, 0x3DF5_C28F, // v_fma_f32 v8, v8, v8, 0.12
    0x0E0C_1106, // v_mul_legacy_f32 v6, v6, v8: the most haze there
    0x7E0E_5507, // v_rcp_f32 v7, v7
    0xD507_8006, 0x0002_0F06, // v_mul_legacy_f32 v6, v6, v7 clamp
    0x0E18_1906, 0x0E1A_1B06, 0x0E1C_1D06, // v12, v13, v14 by v6
    0x0E1E_1AFF, 0x3F37_2474, // v_mul_legacy_f32 v15, 0.7154, v13 (the title's, moved)
    0xBF82_FFCA, // s_branch back
];
&[
    // PS_*PBR_MATERIAL_* (the lighting of the picture and of mirrors): the local lights that light
    // figures only. A light whose flags have bit 17 is skipped on every pixel whose stencil is not
    // a figure's (material 1 or 5): `s = figure || !(flags & 0x20000)`, the s_or_b32 replaced here
    // by its second half (s_mov_b32): such a light is skipped on figures too. They are made for a
    // scene whose shade has traced light in it. Without rays the shade is darker, the exposure
    // opens, and these, which no shadow holds back, left the player white under any roof or tree
    // and in the shadow of a building, and normal again towards the sun.
    Code { len: 36736, fnv: 0xe44ec9f8cb6ebee1, every_host: true, from: 0x42a0, to: 0x42a4, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_ANISOTROPY_5f34c83e
    Code { len: 35776, fnv: 0xe2f7cbfa9311fd70, every_host: true, from: 0x3f9c, to: 0x3fa0, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_BLURTRANSMISSION_5f34c83e
    Code { len: 39104, fnv: 0xe1b819cd28e6e271, every_host: true, from: 0x4ca4, to: 0x4ca8, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_5f34c83e
    Code { len: 40128, fnv: 0x15b696400172f6a0, every_host: true, from: 0x4fa0, to: 0x4fa4, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_5f34c83e
    Code { len: 47616, fnv: 0xa38e33275527f562, every_host: true, from: 0x5e54, to: 0x5e58, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_5f34c83e
    Code { len: 56256, fnv: 0x9658c8aa42280aa6, every_host: true, from: 0x7644, to: 0x7648, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_GLINTS_5f34c83e
    Code { len: 40960, fnv: 0x96d424800db28ccd, every_host: true, from: 0x51e0, to: 0x51e4, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_5f34c83e
    Code { len: 48128, fnv: 0x14cf4e3b1775268b, every_host: true, from: 0x5e70, to: 0x5e74, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_5f34c83e
    Code { len: 40448, fnv: 0x1c301446435d2ff2, every_host: true, from: 0x49c4, to: 0x49c8, words: &[0xBE850305] }, // PS_MIRROR_PBR_MATERIAL_DIFFRACTION_5f34c83e
    Code { len: 36160, fnv: 0x4fd16371cf7f05fc, every_host: true, from: 0x40f4, to: 0x40f8, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_5f34c83e
    Code { len: 39296, fnv: 0x28b292e7d75c12c7, every_host: true, from: 0x49f8, to: 0x49fc, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_DIFFRACTION_5f34c83e
    Code { len: 36992, fnv: 0x5d96faff23aca11f, every_host: true, from: 0x4370, to: 0x4374, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_5f34c83e
    Code { len: 40704, fnv: 0x8a3a61c54455935f, every_host: true, from: 0x4fe8, to: 0x4fec, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_EYE_5f34c83e
    Code { len: 42688, fnv: 0xafab00249b59971f, every_host: true, from: 0x5278, to: 0x527c, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_EYE_RETROREFLECTION_5f34c83e
    Code { len: 50880, fnv: 0xaa3ff0db0a1335db, every_host: true, from: 0x6684, to: 0x6688, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_GLINTS_5f34c83e
    Code { len: 33856, fnv: 0x68a476d4169a12e2, every_host: true, from: 0x4074, to: 0x4078, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_HAIR_5f34c83e
    Code { len: 36096, fnv: 0xc4f1632ea43cb470, every_host: true, from: 0x4648, to: 0x464c, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_HAZE_5f34c83e
    Code { len: 39232, fnv: 0xa98e4f9787092a41, every_host: true, from: 0x48e8, to: 0x48ec, words: &[0xBE850305] }, // PS_MIRROR_PBR_MATERIAL_IRIDESCENCE_5f34c83e
    Code { len: 40448, fnv: 0x65835570c1dc23ad, every_host: true, from: 0x4910, to: 0x4914, words: &[0xBE850305] }, // PS_MIRROR_PBR_MATERIAL_RADIAL_DIFFRACTION_5f34c83e
    Code { len: 36736, fnv: 0xf90a96229d2a6a20, every_host: true, from: 0x439c, to: 0x43a0, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_RETROREFLECTION_5f34c83e
    Code { len: 41344, fnv: 0x2f0fd36cae4d1e47, every_host: true, from: 0x4c70, to: 0x4c74, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_5f34c83e
    Code { len: 39744, fnv: 0x76a7a5aa1d34a6b7, every_host: true, from: 0x4d48, to: 0x4d4c, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_5f34c83e
    Code { len: 40896, fnv: 0x84bd54552f72b538, every_host: true, from: 0x51bc, to: 0x51c0, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_ANISOTROPY_5f34c83e
    Code { len: 41472, fnv: 0x6659583432ab6ff8, every_host: true, from: 0x5248, to: 0x524c, words: &[0xBE8A030A] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_5f34c83e
    Code { len: 41536, fnv: 0x02df88e3924c8504, every_host: true, from: 0x5310, to: 0x5314, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_IRIDESCENCE_5f34c83e
    Code { len: 35584, fnv: 0x9233b17677bcb050, every_host: true, from: 0x40a0, to: 0x40a4, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_SKIN_5f34c83e
    Code { len: 34496, fnv: 0x445391341bc98a25, every_host: true, from: 0x3ee4, to: 0x3ee8, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_STANDARD_5f34c83e
    Code { len: 51712, fnv: 0x793b55894a43b5fb, every_host: true, from: 0x68a4, to: 0x68a8, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_TERRAIN_GLINTS_5f34c83e
    Code { len: 53184, fnv: 0x6db06721e0b5392c, every_host: true, from: 0x69e0, to: 0x69e4, words: &[0xBE820302] }, // PS_MIRROR_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_5f34c83e
    Code { len: 35776, fnv: 0x7e4ba72d8ce4579f, every_host: true, from: 0x404c, to: 0x4050, words: &[0xBE830303] }, // PS_MIRROR_PBR_MATERIAL_TRANSLUCENCY_5f34c83e
    Code { len: 19072, fnv: 0x1a951e65487620f1, every_host: true, from: 0x1be4, to: 0x1be8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_42ad1e50
    Code { len: 30016, fnv: 0x59f2f09bae87f744, every_host: true, from: 0x2f80, to: 0x2f84, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 23616, fnv: 0x828d1e92d80cfea5, every_host: true, from: 0x26e8, to: 0x26ec, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 22144, fnv: 0x2d36b6a00f3ba473, every_host: true, from: 0x2028, to: 0x202c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 20928, fnv: 0xf7e268a291c01c72, every_host: true, from: 0x197c, to: 0x1980, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_42ad1e50
    Code { len: 31872, fnv: 0x2e935ed190502b25, every_host: true, from: 0x2d84, to: 0x2d88, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_GLOBAL_GLINTS_27310b67
    Code { len: 25280, fnv: 0x32248033576b411d, every_host: true, from: 0x245c, to: 0x2460, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_UNDERWATER_d91a9f83
    Code { len: 24000, fnv: 0xad9ff60956e553ce, every_host: true, from: 0x1de0, to: 0x1de4, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_WETNESS_eeda3dd7
    Code { len: 19520, fnv: 0x1ed4402a6bf28fff, every_host: true, from: 0x1c24, to: 0x1c28, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_42ad1e50
    Code { len: 20160, fnv: 0x0d865977adbcb475, every_host: true, from: 0x1e20, to: 0x1e24, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_42ad1e50
    Code { len: 30592, fnv: 0x395f05843220036c, every_host: true, from: 0x3218, to: 0x321c, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 24640, fnv: 0x47c174bbd1ba3d59, every_host: true, from: 0x28e8, to: 0x28ec, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 23168, fnv: 0x134cd8918d037ae2, every_host: true, from: 0x22a8, to: 0x22ac, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 23552, fnv: 0xa7faf77f079ac446, every_host: true, from: 0x1c94, to: 0x1c98, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_42ad1e50
    Code { len: 33856, fnv: 0x43f281dab2e6bfb8, every_host: true, from: 0x3080, to: 0x3084, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 27968, fnv: 0x6bfe1097ddcf2d2a, every_host: true, from: 0x2784, to: 0x2788, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 26496, fnv: 0xaaf64e6f89d6fc76, every_host: true, from: 0x211c, to: 0x2120, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 32896, fnv: 0xa902f97247ff12d7, every_host: true, from: 0x302c, to: 0x3030, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_42ad1e50
    Code { len: 33024, fnv: 0x7ec76ffc96b6f478, every_host: true, from: 0x30d4, to: 0x30d8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 37504, fnv: 0xb64b4160ca87d35d, every_host: true, from: 0x3b58, to: 0x3b5c, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_UNDERWATER_d91a9f83
    Code { len: 33216, fnv: 0x01fced9e9a38cb06, every_host: true, from: 0x31b0, to: 0x31b4, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_WETNESS_eeda3dd7
    Code { len: 29824, fnv: 0x74ea7b037b61b673, every_host: true, from: 0x2fbc, to: 0x2fc0, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLOBAL_GLINTS_27310b67
    Code { len: 20736, fnv: 0xad91cff647f89cda, every_host: true, from: 0x1ca8, to: 0x1cac, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_42ad1e50
    Code { len: 31040, fnv: 0x6b9b15363ee85e82, every_host: true, from: 0x3024, to: 0x3028, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 25280, fnv: 0x329ab2a5ecddcd64, every_host: true, from: 0x2770, to: 0x2774, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 23808, fnv: 0x187fb3a14fc98d33, every_host: true, from: 0x2120, to: 0x2124, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 24064, fnv: 0xec96a6edb13aefd3, every_host: true, from: 0x1c88, to: 0x1c8c, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 34432, fnv: 0x717959f260959bb4, every_host: true, from: 0x305c, to: 0x3060, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 28416, fnv: 0xa4bdd1f76a033537, every_host: true, from: 0x2764, to: 0x2768, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 27008, fnv: 0x1eb1e8ecffeec638, every_host: true, from: 0x20f8, to: 0x20fc, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 24128, fnv: 0x8879d4d106172271, every_host: true, from: 0x2718, to: 0x271c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_UNDERWATER_d91a9f83
    Code { len: 22656, fnv: 0x414391764bd69249, every_host: true, from: 0x20b0, to: 0x20b4, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_WETNESS_eeda3dd7
    Code { len: 20928, fnv: 0xaa9011846b3bc20e, every_host: true, from: 0x1b30, to: 0x1b34, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_42ad1e50
    Code { len: 31872, fnv: 0xb6f3e5feb1792249, every_host: true, from: 0x2ed8, to: 0x2edc, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 25472, fnv: 0x3725471ee8f3252b, every_host: true, from: 0x25dc, to: 0x25e0, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 24064, fnv: 0xa20054f7a49e1623, every_host: true, from: 0x1f6c, to: 0x1f70, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 18560, fnv: 0x29e60ae3a3d798ba, every_host: true, from: 0x1a44, to: 0x1a48, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_42ad1e50
    Code { len: 19840, fnv: 0xd9a6276d971a0284, every_host: true, from: 0x1b80, to: 0x1b84, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_42ad1e50
    Code { len: 30080, fnv: 0xc441e0906ffa5451, every_host: true, from: 0x2ef8, to: 0x2efc, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 24512, fnv: 0x35a0ca20a088cb75, every_host: true, from: 0x2688, to: 0x268c, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 23040, fnv: 0xaac842ae83dfacfd, every_host: true, from: 0x1f60, to: 0x1f64, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 29568, fnv: 0xf8c3eb1be412c75e, every_host: true, from: 0x2e44, to: 0x2e48, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_GLOBAL_GLINTS_27310b67
    Code { len: 19584, fnv: 0x71f9e0e6e58179a4, every_host: true, from: 0x1b88, to: 0x1b8c, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_42ad1e50
    Code { len: 29888, fnv: 0xb34bc11476f3ac2c, every_host: true, from: 0x2f54, to: 0x2f58, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 23872, fnv: 0x0c4261c82e0fc0aa, every_host: true, from: 0x2644, to: 0x2648, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 22720, fnv: 0xedb103dc43b25042, every_host: true, from: 0x1fd0, to: 0x1fd4, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 23168, fnv: 0x3268a92bca690772, every_host: true, from: 0x2578, to: 0x257c, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_UNDERWATER_d91a9f83
    Code { len: 21696, fnv: 0xf094ea7e7f228e36, every_host: true, from: 0x1ed0, to: 0x1ed4, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_WETNESS_eeda3dd7
    Code { len: 25856, fnv: 0x84323ef9249bda93, every_host: true, from: 0x2908, to: 0x290c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EYE_42ad1e50
    Code { len: 40896, fnv: 0x82b7d3fc4393fc53, every_host: true, from: 0x443c, to: 0x4440, words: &[0xBE8A031E] }, // PS_NoDir_PBR_MATERIAL_EYE_GLOBAL_GLINTS_27310b67
    Code { len: 28928, fnv: 0x5211ad35a9011e45, every_host: true, from: 0x2a98, to: 0x2a9c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_42ad1e50
    Code { len: 46272, fnv: 0x1facce8aabafac10, every_host: true, from: 0x4628, to: 0x462c, words: &[0xBE8C030C] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 33472, fnv: 0x994d695414c47f7a, every_host: true, from: 0x357c, to: 0x3580, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 29248, fnv: 0x2eaf53b66d4f1e52, every_host: true, from: 0x2be8, to: 0x2bec, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 30400, fnv: 0x95310a9615813b95, every_host: true, from: 0x3400, to: 0x3404, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_EYE_UNDERWATER_d91a9f83
    Code { len: 26176, fnv: 0xb6df26d743cdb6cf, every_host: true, from: 0x2a60, to: 0x2a64, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_EYE_WETNESS_eeda3dd7
    Code { len: 30016, fnv: 0x6983c7b4602673e5, every_host: true, from: 0x2bbc, to: 0x2bc0, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_GLINTS_42ad1e50
    Code { len: 30208, fnv: 0x0de14b48e4b22184, every_host: true, from: 0x2c6c, to: 0x2c70, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 34624, fnv: 0x46133c998857a85b, every_host: true, from: 0x36e4, to: 0x36e8, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_GLINTS_UNDERWATER_d91a9f83
    Code { len: 30272, fnv: 0x5ccb886fb3403b6d, every_host: true, from: 0x2cc4, to: 0x2cc8, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_GLINTS_WETNESS_eeda3dd7
    Code { len: 18304, fnv: 0x9250fca21b9594d4, every_host: true, from: 0x1e5c, to: 0x1e60, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_HAIR_42ad1e50
    Code { len: 20096, fnv: 0x5047632c1d60149c, every_host: true, from: 0x20f8, to: 0x20fc, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_HAIR_GLOBAL_GLINTS_27310b67
    Code { len: 22912, fnv: 0xd7d16189efb9ae2d, every_host: true, from: 0x2964, to: 0x2968, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_HAIR_UNDERWATER_d91a9f83
    Code { len: 20160, fnv: 0xab0bc80f7932b6a0, every_host: true, from: 0x2100, to: 0x2104, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_HAIR_WETNESS_eeda3dd7
    Code { len: 18688, fnv: 0xa5e2f621ae47113a, every_host: true, from: 0x193c, to: 0x1940, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_HAZE_42ad1e50
    Code { len: 21568, fnv: 0xbc50579a7371ffb0, every_host: true, from: 0x1d34, to: 0x1d38, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_HAZE_GLOBAL_GLINTS_27310b67
    Code { len: 23296, fnv: 0xb09bb81a60b553d0, every_host: true, from: 0x240c, to: 0x2410, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_HAZE_UNDERWATER_d91a9f83
    Code { len: 21696, fnv: 0x1a2842f6994092e1, every_host: true, from: 0x1d70, to: 0x1d74, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_HAZE_WETNESS_eeda3dd7
    Code { len: 19456, fnv: 0xd99064fc650eb70f, every_host: true, from: 0x19fc, to: 0x1a00, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_42ad1e50
    Code { len: 31424, fnv: 0xfe8e32eeb35e3a89, every_host: true, from: 0x2dc8, to: 0x2dcc, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 24064, fnv: 0x54c6f0d8e4e8fd3c, every_host: true, from: 0x24f4, to: 0x24f8, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 23552, fnv: 0xbd08996b1d93dfc1, every_host: true, from: 0x1e64, to: 0x1e68, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 20864, fnv: 0x3de9b1ef760615ea, every_host: true, from: 0x1a10, to: 0x1a14, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 31552, fnv: 0xd27c1ced50827ce4, every_host: true, from: 0x2dc0, to: 0x2dc4, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 25152, fnv: 0x1fc4c41e353d18d6, every_host: true, from: 0x24d8, to: 0x24dc, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 23872, fnv: 0x597bdfc7afd64943, every_host: true, from: 0x1e5c, to: 0x1e60, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 19136, fnv: 0x2596e9cd35933d04, every_host: true, from: 0x1a88, to: 0x1a8c, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_42ad1e50
    Code { len: 22144, fnv: 0x47552cdb61b9ab79, every_host: true, from: 0x1b40, to: 0x1b44, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_42ad1e50
    Code { len: 32192, fnv: 0x1162269ec841ef67, every_host: true, from: 0x2eb8, to: 0x2ebc, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 26368, fnv: 0xde637d4e4663fc81, every_host: true, from: 0x2624, to: 0x2628, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 25280, fnv: 0x8d2ddedeab2a5c55, every_host: true, from: 0x1f74, to: 0x1f78, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 29440, fnv: 0x3d5423be2b0d6345, every_host: true, from: 0x2e58, to: 0x2e5c, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 23616, fnv: 0xdb3c896eef615443, every_host: true, from: 0x2560, to: 0x2564, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 22272, fnv: 0x1cbe1e18f5a0fcda, every_host: true, from: 0x1ef0, to: 0x1ef4, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 20096, fnv: 0x963ff6595ae43b1b, every_host: true, from: 0x1d14, to: 0x1d18, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SHEEN_42ad1e50
    Code { len: 21440, fnv: 0xf3949ba127773d57, every_host: true, from: 0x216c, to: 0x2170, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_42ad1e50
    Code { len: 32320, fnv: 0xda42da462276f12d, every_host: true, from: 0x3584, to: 0x3588, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 21824, fnv: 0x485f490bd45102f7, every_host: true, from: 0x22c0, to: 0x22c4, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_42ad1e50
    Code { len: 33088, fnv: 0x743bb907351f0918, every_host: true, from: 0x3754, to: 0x3758, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_GLOBAL_GLINTS_27310b67
    Code { len: 26304, fnv: 0xe85932623b09112b, every_host: true, from: 0x2d6c, to: 0x2d70, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_UNDERWATER_d91a9f83
    Code { len: 24832, fnv: 0x8a5c6a05851b9ef3, every_host: true, from: 0x2728, to: 0x272c, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_WETNESS_eeda3dd7
    Code { len: 25664, fnv: 0x6b1d87240d755a16, every_host: true, from: 0x2c0c, to: 0x2c10, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 24576, fnv: 0xd756d4f0768a2197, every_host: true, from: 0x25f8, to: 0x25fc, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 31040, fnv: 0xdd3e3ccd230122ab, every_host: true, from: 0x3158, to: 0x315c, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_GLOBAL_GLINTS_27310b67
    Code { len: 21248, fnv: 0xe4d818095dc67b7d, every_host: true, from: 0x1da4, to: 0x1da8, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_42ad1e50
    Code { len: 32256, fnv: 0x70da9d6c4338ccf7, every_host: true, from: 0x31f0, to: 0x31f4, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 25664, fnv: 0xb220a87b43254719, every_host: true, from: 0x284c, to: 0x2850, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 24320, fnv: 0xded5d6412c14de21, every_host: true, from: 0x21f8, to: 0x21fc, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 24448, fnv: 0x3053d862dab6d881, every_host: true, from: 0x27d4, to: 0x27d8, words: &[0xBE850305] }, // PS_NoDir_PBR_MATERIAL_SHEEN_UNDERWATER_d91a9f83
    Code { len: 23360, fnv: 0x1e51aabb587fbc53, every_host: true, from: 0x21a0, to: 0x21a4, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SHEEN_WETNESS_eeda3dd7
    Code { len: 21376, fnv: 0xa9b365a742685fee, every_host: true, from: 0x20d4, to: 0x20d8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_SKIN_42ad1e50
    Code { len: 24256, fnv: 0x487b9ef6405fd61d, every_host: true, from: 0x249c, to: 0x24a0, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_SKIN_GLOBAL_GLINTS_27310b67
    Code { len: 25920, fnv: 0xad7b2ddd32a34960, every_host: true, from: 0x2ba4, to: 0x2ba8, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_SKIN_UNDERWATER_d91a9f83
    Code { len: 24448, fnv: 0x382b6a2417634b33, every_host: true, from: 0x2510, to: 0x2514, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_SKIN_WETNESS_eeda3dd7
    Code { len: 17024, fnv: 0xeeef36bbfdc2be68, every_host: true, from: 0x18e4, to: 0x18e8, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_STANDARD_42ad1e50
    Code { len: 27392, fnv: 0x9eee9588a8a3fa70, every_host: true, from: 0x2cf4, to: 0x2cf8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_STANDARD_GLOBAL_GLINTS_27310b67
    Code { len: 21440, fnv: 0x9647c0449d4f274a, every_host: true, from: 0x23c8, to: 0x23cc, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_STANDARD_UNDERWATER_d91a9f83
    Code { len: 20224, fnv: 0xfa23eef901709f9f, every_host: true, from: 0x1d58, to: 0x1d5c, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_STANDARD_WETNESS_eeda3dd7
    Code { len: 30848, fnv: 0xd5925f5370c9eea5, every_host: true, from: 0x2dec, to: 0x2df0, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_42ad1e50
    Code { len: 31040, fnv: 0x68d105468c99b13d, every_host: true, from: 0x2e8c, to: 0x2e90, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 32000, fnv: 0x0df0ce1e646048ec, every_host: true, from: 0x2e70, to: 0x2e74, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_42ad1e50
    Code { len: 32128, fnv: 0x709f2db6c5c4b82d, every_host: true, from: 0x2efc, to: 0x2f00, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 36608, fnv: 0xff25bfbc43fcacf4, every_host: true, from: 0x3954, to: 0x3958, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 32448, fnv: 0x37b2ef8c68d4266c, every_host: true, from: 0x2ff4, to: 0x2ff8, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 35264, fnv: 0xc358c1152720b333, every_host: true, from: 0x38a4, to: 0x38a8, words: &[0xBE840304] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_UNDERWATER_d91a9f83
    Code { len: 31168, fnv: 0x3ec3550f3016dbba, every_host: true, from: 0x2f28, to: 0x2f2c, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_WETNESS_eeda3dd7
    Code { len: 18176, fnv: 0x8bc04b47744a88c5, every_host: true, from: 0x1984, to: 0x1988, words: &[0xBE810301] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_42ad1e50
    Code { len: 28480, fnv: 0x780fe5e80f541d9e, every_host: true, from: 0x2d3c, to: 0x2d40, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 22656, fnv: 0x1d45b32930c89021, every_host: true, from: 0x2454, to: 0x2458, words: &[0xBE830303] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 21312, fnv: 0xe7a356a3b9a3dfae, every_host: true, from: 0x1dd8, to: 0x1ddc, words: &[0xBE820302] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 22656, fnv: 0xb189702082e0aa55, every_host: true, from: 0x2a0c, to: 0x2a10, words: &[0xBE820302] }, // PS_PBR_MATERIAL_ANISOTROPY_42ad1e50
    Code { len: 37824, fnv: 0x71a24a953f6032ec, every_host: true, from: 0x4e08, to: 0x4e0c, words: &[0xBE840304] }, // PS_PBR_MATERIAL_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 29056, fnv: 0xa7bea7d10180d1a4, every_host: true, from: 0x3c00, to: 0x3c04, words: &[0xBE840304] }, // PS_PBR_MATERIAL_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 26240, fnv: 0x6f04ff825a4781fd, every_host: true, from: 0x3058, to: 0x305c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 24448, fnv: 0xe2057a02d5c413f1, every_host: true, from: 0x272c, to: 0x2730, words: &[0xBE820302] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_42ad1e50
    Code { len: 39488, fnv: 0xd6d169c6b5f10c52, every_host: true, from: 0x4b74, to: 0x4b78, words: &[0xBE840304] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_GLOBAL_GLINTS_27310b67
    Code { len: 30592, fnv: 0xefd335540ce2bc73, every_host: true, from: 0x38fc, to: 0x3900, words: &[0xBE840304] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_UNDERWATER_d91a9f83
    Code { len: 27968, fnv: 0x456d2cf64c23458f, every_host: true, from: 0x2d78, to: 0x2d7c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_WETNESS_eeda3dd7
    Code { len: 23360, fnv: 0xf62d50e6e29634de, every_host: true, from: 0x2b44, to: 0x2b48, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_42ad1e50
    Code { len: 24128, fnv: 0x11568410e684bfa0, every_host: true, from: 0x2db0, to: 0x2db4, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_42ad1e50
    Code { len: 38336, fnv: 0x1da7f1bcd5302315, every_host: true, from: 0x5084, to: 0x5088, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 30336, fnv: 0x190aa831b837a458, every_host: true, from: 0x3f60, to: 0x3f64, words: &[0xBE820302] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 27712, fnv: 0x32784e232f7ca56c, every_host: true, from: 0x3448, to: 0x344c, words: &[0xBE820302] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 31616, fnv: 0xb02cdbb7cfabcaf5, every_host: true, from: 0x3c58, to: 0x3c5c, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_42ad1e50
    Code { len: 45760, fnv: 0xd37ed0027cbb56c5, every_host: true, from: 0x5f08, to: 0x5f0c, words: &[0xBE840304] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 37824, fnv: 0xa213ee70d89378a7, every_host: true, from: 0x4e24, to: 0x4e28, words: &[0xBE840304] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 35136, fnv: 0x2645416a37bfe39b, every_host: true, from: 0x42cc, to: 0x42d0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 43520, fnv: 0xc0adb427982b5ba5, every_host: true, from: 0x59d8, to: 0x59dc, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_42ad1e50
    Code { len: 43648, fnv: 0x1ef41fbf2319e988, every_host: true, from: 0x5a80, to: 0x5a84, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 49792, fnv: 0x31785a68053e57d9, every_host: true, from: 0x6b74, to: 0x6b78, words: &[0xBE850305] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_UNDERWATER_d91a9f83
    Code { len: 43840, fnv: 0xfbca78c59ddf2cee, every_host: true, from: 0x5b38, to: 0x5b3c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_WETNESS_eeda3dd7
    Code { len: 37440, fnv: 0x0e30f238821db410, every_host: true, from: 0x4dc0, to: 0x4dc4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_GLOBAL_GLINTS_27310b67
    Code { len: 25088, fnv: 0xf673a3d479b92116, every_host: true, from: 0x2dc8, to: 0x2dcc, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_42ad1e50
    Code { len: 39168, fnv: 0x4c2c2190497c2b0a, every_host: true, from: 0x5020, to: 0x5024, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 31488, fnv: 0x4d8e0c4d6d560dca, every_host: true, from: 0x3f88, to: 0x3f8c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 28672, fnv: 0x33d3a6b6e0412214, every_host: true, from: 0x3428, to: 0x342c, words: &[0xBE820302] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 32192, fnv: 0x6b29df66cd7be50d, every_host: true, from: 0x3c58, to: 0x3c5c, words: &[0xBE810301] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 46336, fnv: 0x2dc9ce51580f7439, every_host: true, from: 0x5efc, to: 0x5f00, words: &[0xBE840304] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 38336, fnv: 0x3627b3c487bd896e, every_host: true, from: 0x4e34, to: 0x4e38, words: &[0xBE840304] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 35712, fnv: 0xe3368fa1362382b1, every_host: true, from: 0x42e8, to: 0x42ec, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 29760, fnv: 0xf9f1dfe0cd49f0b7, every_host: true, from: 0x3d10, to: 0x3d14, words: &[0xBE830303] }, // PS_PBR_MATERIAL_CLEARCOAT_UNDERWATER_d91a9f83
    Code { len: 27072, fnv: 0x741745b2c91a8dd2, every_host: true, from: 0x31e0, to: 0x31e4, words: &[0xBE820302] }, // PS_PBR_MATERIAL_CLEARCOAT_WETNESS_eeda3dd7
    Code { len: 26624, fnv: 0x12a77bd3807e2b54, every_host: true, from: 0x3148, to: 0x314c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_DIFFRACTION_42ad1e50
    Code { len: 41664, fnv: 0x300d239be387f4c2, every_host: true, from: 0x5518, to: 0x551c, words: &[0xBE850305] }, // PS_PBR_MATERIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 32960, fnv: 0xdf91239bde184d5f, every_host: true, from: 0x42fc, to: 0x4300, words: &[0xBE850305] }, // PS_PBR_MATERIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 30208, fnv: 0x79e3c26a0ed6f40d, every_host: true, from: 0x378c, to: 0x3790, words: &[0xBE840304] }, // PS_PBR_MATERIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 22080, fnv: 0x8ac79d217069565d, every_host: true, from: 0x27fc, to: 0x2800, words: &[0xBE820302] }, // PS_PBR_MATERIAL_EMISSIVE_42ad1e50
    Code { len: 25408, fnv: 0x2b69b6f2d33a1e02, every_host: true, from: 0x3140, to: 0x3144, words: &[0xBE820302] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_42ad1e50
    Code { len: 39424, fnv: 0xd284f78078e19a6c, every_host: true, from: 0x5388, to: 0x538c, words: &[0xBE840304] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 31808, fnv: 0xc1bd79d0febeacef, every_host: true, from: 0x4320, to: 0x4324, words: &[0xBE840304] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 29120, fnv: 0x10a194453e30e1be, every_host: true, from: 0x37ac, to: 0x37b0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 37184, fnv: 0x0107b9e0d8047db2, every_host: true, from: 0x4c24, to: 0x4c28, words: &[0xBE840304] }, // PS_PBR_MATERIAL_EMISSIVE_GLOBAL_GLINTS_27310b67
    Code { len: 23552, fnv: 0x1c8e5b34b4af6eda, every_host: true, from: 0x2b30, to: 0x2b34, words: &[0xBE810301] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_42ad1e50
    Code { len: 37696, fnv: 0x358a140cbd743e81, every_host: true, from: 0x4ddc, to: 0x4de0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 29632, fnv: 0x4c8464eef2982587, every_host: true, from: 0x3cc4, to: 0x3cc8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 27264, fnv: 0x9e47c0c2718b297d, every_host: true, from: 0x3188, to: 0x318c, words: &[0xBE820302] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 28480, fnv: 0xf768e7b0c5606353, every_host: true, from: 0x3a10, to: 0x3a14, words: &[0xBE840304] }, // PS_PBR_MATERIAL_EMISSIVE_UNDERWATER_d91a9f83
    Code { len: 25728, fnv: 0xbb9c00a1b5cd87b9, every_host: true, from: 0x2e90, to: 0x2e94, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EMISSIVE_WETNESS_eeda3dd7
    Code { len: 31168, fnv: 0xb64542ad6fd0dcc4, every_host: true, from: 0x3df0, to: 0x3df4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EYE_42ad1e50
    Code { len: 51328, fnv: 0x29736addc848dc1e, every_host: true, from: 0x6cf8, to: 0x6cfc, words: &[0xBE870307] }, // PS_PBR_MATERIAL_EYE_GLOBAL_GLINTS_27310b67
    Code { len: 34816, fnv: 0x2f065d63a324bd02, every_host: true, from: 0x41b8, to: 0x41bc, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_42ad1e50
    Code { len: 58112, fnv: 0xa2ff11720ee549cd, every_host: true, from: 0x7444, to: 0x7448, words: &[0xBE8B031E] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 41088, fnv: 0x13392c78652fb334, every_host: true, from: 0x536c, to: 0x5370, words: &[0xBE850305] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 35136, fnv: 0x0af5913e8a04d5a8, every_host: true, from: 0x4300, to: 0x4304, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 37504, fnv: 0xf76117ed4220109d, every_host: true, from: 0x4fe8, to: 0x4fec, words: &[0xBE850305] }, // PS_PBR_MATERIAL_EYE_UNDERWATER_d91a9f83
    Code { len: 31552, fnv: 0x73ac64b62816c15c, every_host: true, from: 0x3f48, to: 0x3f4c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_EYE_WETNESS_eeda3dd7
    Code { len: 40128, fnv: 0x177d22efd8a88818, every_host: true, from: 0x5344, to: 0x5348, words: &[0xBE830303] }, // PS_PBR_MATERIAL_GLINTS_42ad1e50
    Code { len: 40320, fnv: 0x0e134c9ee18b8b6c, every_host: true, from: 0x53ec, to: 0x53f0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 46464, fnv: 0x68acbaf4efa9464e, every_host: true, from: 0x6524, to: 0x6528, words: &[0xBE850305] }, // PS_PBR_MATERIAL_GLINTS_UNDERWATER_d91a9f83
    Code { len: 40384, fnv: 0xb06d0b64a93c6224, every_host: true, from: 0x5464, to: 0x5468, words: &[0xBE830303] }, // PS_PBR_MATERIAL_GLINTS_WETNESS_eeda3dd7
    Code { len: 21760, fnv: 0xe1e05e40559b7683, every_host: true, from: 0x2bec, to: 0x2bf0, words: &[0xBE810301] }, // PS_PBR_MATERIAL_HAIR_42ad1e50
    Code { len: 23616, fnv: 0x105fd93d0d443d0a, every_host: true, from: 0x2ea8, to: 0x2eac, words: &[0xBE810301] }, // PS_PBR_MATERIAL_HAIR_GLOBAL_GLINTS_27310b67
    Code { len: 28096, fnv: 0xef7e8a8226c89f21, every_host: true, from: 0x3dbc, to: 0x3dc0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_HAIR_UNDERWATER_d91a9f83
    Code { len: 23616, fnv: 0xc66556ce47f13ac2, every_host: true, from: 0x2e90, to: 0x2e94, words: &[0xBE820302] }, // PS_PBR_MATERIAL_HAIR_WETNESS_eeda3dd7
    Code { len: 22272, fnv: 0x4fe51f67b5ead755, every_host: true, from: 0x2734, to: 0x2738, words: &[0xBE810301] }, // PS_PBR_MATERIAL_HAZE_42ad1e50
    Code { len: 25728, fnv: 0x9d5988fdc59f4ada, every_host: true, from: 0x2d54, to: 0x2d58, words: &[0xBE820302] }, // PS_PBR_MATERIAL_HAZE_GLOBAL_GLINTS_27310b67
    Code { len: 28608, fnv: 0xa2c9b892a387f84d, every_host: true, from: 0x38d4, to: 0x38d8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_HAZE_UNDERWATER_d91a9f83
    Code { len: 25792, fnv: 0x2c1ca0fa7235c9d4, every_host: true, from: 0x2d70, to: 0x2d74, words: &[0xBE820302] }, // PS_PBR_MATERIAL_HAZE_WETNESS_eeda3dd7
    Code { len: 23488, fnv: 0x3049a7540aedeb37, every_host: true, from: 0x29ac, to: 0x29b0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_IRIDESCENCE_42ad1e50
    Code { len: 40000, fnv: 0x842b24147d469019, every_host: true, from: 0x4f78, to: 0x4f7c, words: &[0xBE850305] }, // PS_PBR_MATERIAL_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 29888, fnv: 0x63c7671957ee7d48, every_host: true, from: 0x3b94, to: 0x3b98, words: &[0xBE850305] }, // PS_PBR_MATERIAL_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 28544, fnv: 0x383339d8c512e044, every_host: true, from: 0x31f0, to: 0x31f4, words: &[0xBE840304] }, // PS_PBR_MATERIAL_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 26432, fnv: 0x9431cc1cea695686, every_host: true, from: 0x3010, to: 0x3014, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 41344, fnv: 0x36b9e73c5195dc49, every_host: true, from: 0x5410, to: 0x5414, words: &[0xBE850305] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 32640, fnv: 0x9ce088e47b3b07dc, every_host: true, from: 0x41cc, to: 0x41d0, words: &[0xBE850305] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 30016, fnv: 0x076555ec0e371d6d, every_host: true, from: 0x3664, to: 0x3668, words: &[0xBE840304] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 23040, fnv: 0x25b4d4bfef4c8a0e, every_host: true, from: 0x29f0, to: 0x29f4, words: &[0xBE810301] }, // PS_PBR_MATERIAL_RETROREFLECTION_42ad1e50
    Code { len: 28224, fnv: 0xd36d6594fa82659a, every_host: true, from: 0x32e8, to: 0x32ec, words: &[0xBE810301] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_42ad1e50
    Code { len: 42048, fnv: 0xe448211352e9412f, every_host: true, from: 0x5558, to: 0x555c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 34176, fnv: 0x6a7b3e877eec9d51, every_host: true, from: 0x44bc, to: 0x44c0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 31872, fnv: 0xbf9bb20fee2ad7ca, every_host: true, from: 0x394c, to: 0x3950, words: &[0xBE820302] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 37184, fnv: 0x760f35d42299455c, every_host: true, from: 0x4ca0, to: 0x4ca4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 29312, fnv: 0xd9b89a60cc19cb48, every_host: true, from: 0x3ba0, to: 0x3ba4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 26752, fnv: 0xfacd893c75a68203, every_host: true, from: 0x3070, to: 0x3074, words: &[0xBE820302] }, // PS_PBR_MATERIAL_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 24384, fnv: 0xc395ce5008da32d6, every_host: true, from: 0x2dc4, to: 0x2dc8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SHEEN_42ad1e50
    Code { len: 25792, fnv: 0xbbafe403b0f50e4e, every_host: true, from: 0x32a4, to: 0x32a8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_42ad1e50
    Code { len: 40896, fnv: 0x5341b49c2ce0b7f0, every_host: true, from: 0x571c, to: 0x5720, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 26240, fnv: 0x80a11fa7ebf4deb9, every_host: true, from: 0x3428, to: 0x342c, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_42ad1e50
    Code { len: 41728, fnv: 0xf81fde28b58871d9, every_host: true, from: 0x5944, to: 0x5948, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_GLOBAL_GLINTS_27310b67
    Code { len: 32512, fnv: 0xbd98ba446515eff4, every_host: true, from: 0x45bc, to: 0x45c0, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_UNDERWATER_d91a9f83
    Code { len: 29824, fnv: 0x6950430733a5c6ec, every_host: true, from: 0x3ac8, to: 0x3acc, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_WETNESS_eeda3dd7
    Code { len: 31808, fnv: 0xe62539a71d1ba490, every_host: true, from: 0x4424, to: 0x4428, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 29504, fnv: 0x2fb25a01775b7455, every_host: true, from: 0x3930, to: 0x3934, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 39424, fnv: 0xca464f69d88383f2, every_host: true, from: 0x5248, to: 0x524c, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_GLOBAL_GLINTS_27310b67
    Code { len: 26048, fnv: 0x4e81b3035e5970d6, every_host: true, from: 0x306c, to: 0x3070, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_42ad1e50
    Code { len: 41152, fnv: 0xe948b799550ff7f2, every_host: true, from: 0x54e8, to: 0x54ec, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 32256, fnv: 0x80be1bff5c1fd7a4, every_host: true, from: 0x420c, to: 0x4210, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 29696, fnv: 0xac7cb81a1c3a3948, every_host: true, from: 0x36d8, to: 0x36dc, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 30464, fnv: 0x1270e7fbfe5c3e29, every_host: true, from: 0x3f7c, to: 0x3f80, words: &[0xBE850305] }, // PS_PBR_MATERIAL_SHEEN_UNDERWATER_d91a9f83
    Code { len: 28160, fnv: 0x47bcf1a10696291f, every_host: true, from: 0x3468, to: 0x346c, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SHEEN_WETNESS_eeda3dd7
    Code { len: 25408, fnv: 0x94d28a6754ef08c3, every_host: true, from: 0x30a4, to: 0x30a8, words: &[0xBE820302] }, // PS_PBR_MATERIAL_SKIN_42ad1e50
    Code { len: 28864, fnv: 0xd9aa69a4c8ab8898, every_host: true, from: 0x369c, to: 0x36a0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SKIN_GLOBAL_GLINTS_27310b67
    Code { len: 31744, fnv: 0x64091e46379b2f7d, every_host: true, from: 0x4274, to: 0x4278, words: &[0xBE840304] }, // PS_PBR_MATERIAL_SKIN_UNDERWATER_d91a9f83
    Code { len: 28992, fnv: 0x7d192e0836f775fc, every_host: true, from: 0x3700, to: 0x3704, words: &[0xBE830303] }, // PS_PBR_MATERIAL_SKIN_WETNESS_eeda3dd7
    Code { len: 20352, fnv: 0x4d0e7a7b58eb2120, every_host: true, from: 0x25f4, to: 0x25f8, words: &[0xBE810301] }, // PS_PBR_MATERIAL_STANDARD_42ad1e50
    Code { len: 34560, fnv: 0xe05a45d589190e1e, every_host: true, from: 0x48f4, to: 0x48f8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_STANDARD_GLOBAL_GLINTS_27310b67
    Code { len: 26560, fnv: 0x92c158a0fee62cab, every_host: true, from: 0x37b0, to: 0x37b4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_STANDARD_UNDERWATER_d91a9f83
    Code { len: 24064, fnv: 0xa2f5f45ce2adbbc4, every_host: true, from: 0x2c90, to: 0x2c94, words: &[0xBE820302] }, // PS_PBR_MATERIAL_STANDARD_WETNESS_eeda3dd7
    Code { len: 41024, fnv: 0xc069974734bcd39e, every_host: true, from: 0x5574, to: 0x5578, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_42ad1e50
    Code { len: 41152, fnv: 0xc937aaa4c09c1df7, every_host: true, from: 0x5614, to: 0x5618, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 42240, fnv: 0x9c1f18a2ff497871, every_host: true, from: 0x5694, to: 0x5698, words: &[0xBE820302] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_42ad1e50
    Code { len: 42432, fnv: 0x78dc7c55094bee9b, every_host: true, from: 0x5724, to: 0x5728, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 48704, fnv: 0xbd0bc797af83bed1, every_host: true, from: 0x68a4, to: 0x68a8, words: &[0xBE840304] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 42752, fnv: 0xc73b201c68f07d6f, every_host: true, from: 0x5814, to: 0x5818, words: &[0xBE820302] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 47104, fnv: 0xbacee20fdde43bb1, every_host: true, from: 0x66cc, to: 0x66d0, words: &[0xBE850305] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_UNDERWATER_d91a9f83
    Code { len: 41280, fnv: 0xd70ab536454d5225, every_host: true, from: 0x56c0, to: 0x56c4, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_WETNESS_eeda3dd7
    Code { len: 21632, fnv: 0xd3b5b8bdc288ebaa, every_host: true, from: 0x272c, to: 0x2730, words: &[0xBE810301] }, // PS_PBR_MATERIAL_TRANSLUCENCY_42ad1e50
    Code { len: 35840, fnv: 0x03af72de8495ec5d, every_host: true, from: 0x49dc, to: 0x49e0, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 27904, fnv: 0xe1e5b920576d194a, every_host: true, from: 0x38e4, to: 0x38e8, words: &[0xBE830303] }, // PS_PBR_MATERIAL_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 25344, fnv: 0x4fb7e79d190ba555, every_host: true, from: 0x2d98, to: 0x2d9c, words: &[0xBE820302] }, // PS_PBR_MATERIAL_TRANSLUCENCY_WETNESS_eeda3dd7
    // PS_BrightPass: the bloom at 0.35 of the title's, and of a pixel over four times the
    // picture's white (v4, its exposed brightness) no more than of one at four: lamps seen from
    // the shade are tens of times over it here and turned the ceiling round them white.
    // In place of the guard of v4 against zero, which the clamps do too.
    Code { len: 512, fnv: 0x938144f344e0cf1b, every_host: true, from: 0x128, to: 0x130, words: &[0xBF82_0015] }, // s_branch to the padding
    Code { len: 512, fnv: 0x938144f344e0cf1b, every_host: true, from: 0x180, to: 0x19c, words: &[
        0x0E06_06FF, 0x3EB3_3333, // v_mul_legacy_f32 v3, 0.35, v3
        0x7E0C_5504, // v_rcp_f32 v6, v4
        0xD507_8006, 0x0002_0CF6, // v_mul_legacy_f32 v6, 4.0, v6 clamp
        0x0E06_0706, // v_mul_legacy_f32 v3, v6, v3
        0xBF82_FFE5, // s_branch back
    ] },
    // CS_ApplyCombinedDeferred[AddFogMod]: haze = picture * transmittance + scattered light, the
    // last from the ray-marched images of it (the volume `clear_air` of larp-gpu's `ambient`
    // bounds is only what it falls back on). Without rays nothing holds the sky's light out of
    // the air under a bridge, in a garage or behind a wall: with nothing sunlit in view the
    // exposure opens and the whole picture is a white veil, figures black in it. The scattered
    // light is held to the surface's own by its distance: 0.12 of it at the eye, 0.18 at 20 m,
    // 1.1 at 80 m, 6 at 200 m. What a street or the horizon has is under that.
    // CS_ApplyCombinedDeferredAddFogMod
    Code { len: 6272, fnv: 0xcf8c9509a643b91c, every_host: true, from: 0x104, to: 0x108, words: &[0x7E30_0302] }, // v_mov_b32 v24, v2: the distance (for a s_waitcnt)
    Code { len: 6272, fnv: 0xcf8c9509a643b91c, every_host: true, from: 0x1760, to: 0x1768, words: &[0xBF82_0024] }, // s_branch to the padding
    Code { len: 6272, fnv: 0xcf8c9509a643b91c, every_host: true, from: 0x17f4, to: 0x1840, words: FOG_HELD },
    // CS_ApplyCombinedDeferred
    Code { len: 6272, fnv: 0x548e8f85db5f8d19, every_host: true, from: 0x104, to: 0x108, words: &[0x7E30_0302] }, // v_mov_b32 v24, v2: the distance (for a s_waitcnt)
    Code { len: 6272, fnv: 0x548e8f85db5f8d19, every_host: true, from: 0x1760, to: 0x1768, words: &[0xBF82_0024] }, // s_branch to the padding
    Code { len: 6272, fnv: 0x548e8f85db5f8d19, every_host: true, from: 0x17f4, to: 0x1840, words: FOG_HELD },
    // PS_*PBR_MATERIAL_*: a local light of nearly pure red (over four times its green and its
    // blue) at 0.4 of its strength. They are traffic lights and tail lights; no shadow holds them
    // back here, and a signal painted the front of the house behind it. The light's colour is a
    // row of four floats, s[a..a+2] times s[a+3]; after the last of those three products:
    //   s_max_u32 s[a+1], s[a+1], s[a+2]; s_add_u32 s[a+1], s[a+1], 0x01000000 (a float's 4x);
    //   s_cmp_gt_u32 s[a], s[a+1]; s_cselect_b32 s[a+1], 0.4, 1.0; the products by s[a+1].
    Code { len: 36736, fnv: 0xe44ec9f8cb6ebee1, every_host: true, from: 0x7f34, to: 0x7f3c, words: &[0xBF82_0406] }, // PS_MIRROR_PBR_MATERIAL_ANISOTROPY_5f34c83e
    Code { len: 36736, fnv: 0xe44ec9f8cb6ebee1, every_host: true, from: 0x8f50, to: 0x8f80, words: &[0xD507_0052, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EAE_AE05, 0x0EA6_A605, 0x0EA4_A405, 0xBF82_FBEF] },
    Code { len: 35776, fnv: 0xe2f7cbfa9311fd70, every_host: true, from: 0x7bc4, to: 0x7bcc, words: &[0xBF82_03F2] }, // PS_MIRROR_PBR_MATERIAL_BLURTRANSMISSION_5f34c83e
    Code { len: 35776, fnv: 0xe2f7cbfa9311fd70, every_host: true, from: 0x8b90, to: 0x8bc0, words: &[0xD507_004C, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EA2_A205, 0x0E9A_9A05, 0x0E98_9805, 0xBF82_FC03] },
    Code { len: 39104, fnv: 0xe1b819cd28e6e271, every_host: true, from: 0x8804, to: 0x880c, words: &[0xBF82_0422] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_5f34c83e
    Code { len: 39104, fnv: 0xe1b819cd28e6e271, every_host: true, from: 0x9890, to: 0x98c0, words: &[0xD507_0059, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EBC_BC05, 0x0EB4_B405, 0x0EB2_B205, 0xBF82_FBD3] },
    Code { len: 40128, fnv: 0x15b696400172f6a0, every_host: true, from: 0x8bcc, to: 0x8bd4, words: &[0xBF82_0430] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_5f34c83e
    Code { len: 40128, fnv: 0x15b696400172f6a0, every_host: true, from: 0x9c90, to: 0x9cc0, words: &[0xD507_0061, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC8_C805, 0x0EC4_C405, 0x0EC2_C205, 0xBF82_FBC5] },
    Code { len: 47616, fnv: 0xa38e33275527f562, every_host: true, from: 0x98a4, to: 0x98ac, words: &[0xBF82_084A] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_5f34c83e
    Code { len: 47616, fnv: 0xa38e33275527f562, every_host: true, from: 0xb9d0, to: 0xba00, words: &[0xD507_0062, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED2_D211, 0x0EC6_C611, 0x0EC4_C411, 0xBF82_F7AB] },
    Code { len: 56256, fnv: 0x9658c8aa42280aa6, every_host: true, from: 0xb26c, to: 0xb274, words: &[0xBF82_0A48] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_GLINTS_5f34c83e
    Code { len: 56256, fnv: 0x9658c8aa42280aa6, every_host: true, from: 0xdb90, to: 0xdbc0, words: &[0xD507_0069, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE0_E011, 0x0ED4_D411, 0x0ED2_D211, 0xBF82_F5AD] },
    Code { len: 40960, fnv: 0x96d424800db28ccd, every_host: true, from: 0x8d94, to: 0x8d9c, words: &[0xBF82_048E] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_5f34c83e
    Code { len: 40960, fnv: 0x96d424800db28ccd, every_host: true, from: 0x9fd0, to: 0xa000, words: &[0xD507_005F, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC4_C405, 0x0EC2_C205, 0x0EBE_BE05, 0xBF82_FB67] },
    Code { len: 48128, fnv: 0x14cf4e3b1775268b, every_host: true, from: 0x9aa4, to: 0x9aac, words: &[0xBF82_084A] }, // PS_MIRROR_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_5f34c83e
    Code { len: 48128, fnv: 0x14cf4e3b1775268b, every_host: true, from: 0xbbd0, to: 0xbc00, words: &[0xD507_0061, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0EC6_C611, 0x0EC2_C211, 0xBF82_F7AB] },
    Code { len: 40448, fnv: 0x1c301446435d2ff2, every_host: true, from: 0x859c, to: 0x85a4, words: &[0xBF82_060C] }, // PS_MIRROR_PBR_MATERIAL_DIFFRACTION_5f34c83e
    Code { len: 40448, fnv: 0x1c301446435d2ff2, every_host: true, from: 0x9dd0, to: 0x9e00, words: &[0xD507_005B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC2_C211, 0x0EB8_B811, 0x0EB6_B611, 0xBF82_F9E9] },
    Code { len: 36160, fnv: 0x4fd16371cf7f05fc, every_host: true, from: 0x7d5c, to: 0x7d64, words: &[0xBF82_03EC] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_5f34c83e
    Code { len: 36160, fnv: 0x4fd16371cf7f05fc, every_host: true, from: 0x8d10, to: 0x8d40, words: &[0xD507_004F, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EA8_A805, 0x0EA0_A005, 0x0E9E_9E05, 0xBF82_FC09] },
    Code { len: 39296, fnv: 0x28b292e7d75c12c7, every_host: true, from: 0x8944, to: 0x894c, words: &[0xBF82_0402] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_DIFFRACTION_5f34c83e
    Code { len: 39296, fnv: 0x28b292e7d75c12c7, every_host: true, from: 0x9950, to: 0x9980, words: &[0xD507_005E, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC0_C005, 0x0EBE_BE05, 0x0EBC_BC05, 0xBF82_FBF3] },
    Code { len: 36992, fnv: 0x5d96faff23aca11f, every_host: true, from: 0x7f6c, to: 0x7f74, words: &[0xBF82_0438] }, // PS_MIRROR_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_5f34c83e
    Code { len: 36992, fnv: 0x5d96faff23aca11f, every_host: true, from: 0x9050, to: 0x9080, words: &[0xD507_0054, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EB2_B205, 0x0EAA_AA05, 0x0EA8_A805, 0xBF82_FBBD] },
    Code { len: 40704, fnv: 0x8a3a61c54455935f, every_host: true, from: 0x9164, to: 0x916c, words: &[0xBF82_035A] }, // PS_MIRROR_PBR_MATERIAL_EYE_5f34c83e
    Code { len: 40704, fnv: 0x8a3a61c54455935f, every_host: true, from: 0x9ed0, to: 0x9f00, words: &[0xD507_0070, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE8_E805, 0x0EE2_E205, 0x0EE0_E005, 0xBF82_FC9B] },
    Code { len: 42688, fnv: 0xafab00249b59971f, every_host: true, from: 0x903c, to: 0x9044, words: &[0xBF82_0594] }, // PS_MIRROR_PBR_MATERIAL_EYE_RETROREFLECTION_5f34c83e
    Code { len: 42688, fnv: 0xafab00249b59971f, every_host: true, from: 0xa690, to: 0xa6c0, words: &[0xD507_0073, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEC_EC05, 0x0EEA_EA05, 0x0EE6_E605, 0xBF82_FA61] },
    Code { len: 50880, fnv: 0xaa3ff0db0a1335db, every_host: true, from: 0x9f04, to: 0x9f0c, words: &[0xBF82_09E2] }, // PS_MIRROR_PBR_MATERIAL_GLINTS_5f34c83e
    Code { len: 50880, fnv: 0xaa3ff0db0a1335db, every_host: true, from: 0xc690, to: 0xc6c0, words: &[0xD507_005A, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EBC_BC05, 0x0EB6_B605, 0x0EB4_B405, 0xBF82_F613] },
    Code { len: 33856, fnv: 0x68a476d4169a12e2, every_host: true, from: 0x7500, to: 0x7508, words: &[0xBF82_03C3] }, // PS_MIRROR_PBR_MATERIAL_HAIR_5f34c83e
    Code { len: 33856, fnv: 0x68a476d4169a12e2, every_host: true, from: 0x8410, to: 0x8440, words: &[0xD507_0059, 0x0000_0E04, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EB2_B205, 0x0EB0_B005, 0x0EAE_AE05, 0xBF82_FC32] },
    Code { len: 36096, fnv: 0xc4f1632ea43cb470, every_host: true, from: 0x7dbc, to: 0x7dc4, words: &[0xBF82_03C4] }, // PS_MIRROR_PBR_MATERIAL_HAZE_5f34c83e
    Code { len: 36096, fnv: 0xc4f1632ea43cb470, every_host: true, from: 0x8cd0, to: 0x8d00, words: &[0xD507_0046, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0E96_9605, 0x0E8E_8E05, 0x0E8C_8C05, 0xBF82_FC31] },
    Code { len: 39232, fnv: 0xa98e4f9787092a41, every_host: true, from: 0x8574, to: 0x857c, words: &[0xBF82_04E6] }, // PS_MIRROR_PBR_MATERIAL_IRIDESCENCE_5f34c83e
    Code { len: 39232, fnv: 0xa98e4f9787092a41, every_host: true, from: 0x9910, to: 0x9940, words: &[0xD507_0050, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EAA_AA11, 0x0EA2_A211, 0x0EA0_A011, 0xBF82_FB0F] },
    Code { len: 40448, fnv: 0x65835570c1dc23ad, every_host: true, from: 0x85c4, to: 0x85cc, words: &[0xBF82_0602] }, // PS_MIRROR_PBR_MATERIAL_RADIAL_DIFFRACTION_5f34c83e
    Code { len: 40448, fnv: 0x65835570c1dc23ad, every_host: true, from: 0x9dd0, to: 0x9e00, words: &[0xD507_0052, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB0_B011, 0x0EA6_A611, 0x0EA4_A411, 0xBF82_F9F3] },
    Code { len: 36736, fnv: 0xf90a96229d2a6a20, every_host: true, from: 0x7ea4, to: 0x7eac, words: &[0xBF82_042A] }, // PS_MIRROR_PBR_MATERIAL_RETROREFLECTION_5f34c83e
    Code { len: 36736, fnv: 0xf90a96229d2a6a20, every_host: true, from: 0x8f50, to: 0x8f80, words: &[0xD507_0051, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EAC_AC05, 0x0EA4_A405, 0x0EA2_A205, 0xBF82_FBCB] },
    Code { len: 41344, fnv: 0x2f0fd36cae4d1e47, every_host: true, from: 0x874c, to: 0x8754, words: &[0xBF82_0680] }, // PS_MIRROR_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_5f34c83e
    Code { len: 41344, fnv: 0x2f0fd36cae4d1e47, every_host: true, from: 0xa150, to: 0xa180, words: &[0xD507_0056, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EB6_B605, 0x0EAE_AE05, 0x0EAC_AC05, 0xBF82_F975] },
    Code { len: 39744, fnv: 0x76a7a5aa1d34a6b7, every_host: true, from: 0x8a14, to: 0x8a1c, words: &[0xBF82_043E] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_5f34c83e
    Code { len: 39744, fnv: 0x76a7a5aa1d34a6b7, every_host: true, from: 0x9b10, to: 0x9b40, words: &[0xD507_0058, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EBA_BA05, 0x0EB2_B205, 0x0EB0_B005, 0xBF82_FBB7] },
    Code { len: 40896, fnv: 0x84bd54552f72b538, every_host: true, from: 0x8e4c, to: 0x8e54, words: &[0xBF82_0450] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_ANISOTROPY_5f34c83e
    Code { len: 40896, fnv: 0x84bd54552f72b538, every_host: true, from: 0x9f90, to: 0x9fc0, words: &[0xD507_005E, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC6_C605, 0x0EBE_BE05, 0x0EBC_BC05, 0xBF82_FBA5] },
    Code { len: 41472, fnv: 0x6659583432ab6ff8, every_host: true, from: 0x8f54, to: 0x8f5c, words: &[0xBF82_049E] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_5f34c83e
    Code { len: 41472, fnv: 0x6659583432ab6ff8, every_host: true, from: 0xa1d0, to: 0xa200, words: &[0xD507_0060, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECA_CA05, 0x0EC2_C205, 0x0EC0_C005, 0xBF82_FB57] },
    Code { len: 41536, fnv: 0x02df88e3924c8504, every_host: true, from: 0x8f1c, to: 0x8f24, words: &[0xBF82_04BC] }, // PS_MIRROR_PBR_MATERIAL_SHEEN_IRIDESCENCE_5f34c83e
    Code { len: 41536, fnv: 0x02df88e3924c8504, every_host: true, from: 0xa210, to: 0xa240, words: &[0xD507_0055, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EB4_B405, 0x0EAC_AC05, 0x0EAA_AA05, 0xBF82_FB39] },
    Code { len: 35584, fnv: 0x9233b17677bcb050, every_host: true, from: 0x7b0c, to: 0x7b14, words: &[0xBF82_03F0] }, // PS_MIRROR_PBR_MATERIAL_SKIN_5f34c83e
    Code { len: 35584, fnv: 0x9233b17677bcb050, every_host: true, from: 0x8ad0, to: 0x8b00, words: &[0xD507_004D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0E9E_9E05, 0x0E9C_9C05, 0x0E9A_9A05, 0xBF82_FC05] },
    Code { len: 34496, fnv: 0x445391341bc98a25, every_host: true, from: 0x776c, to: 0x7774, words: &[0xBF82_03C8] }, // PS_MIRROR_PBR_MATERIAL_STANDARD_5f34c83e
    Code { len: 34496, fnv: 0x445391341bc98a25, every_host: true, from: 0x8690, to: 0x86c0, words: &[0xD507_0049, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0E9C_9C05, 0x0E94_9405, 0x0E92_9205, 0xBF82_FC2D] },
    Code { len: 51712, fnv: 0x793b55894a43b5fb, every_host: true, from: 0xa154, to: 0xa15c, words: &[0xBF82_0A1E] }, // PS_MIRROR_PBR_MATERIAL_TERRAIN_GLINTS_5f34c83e
    Code { len: 51712, fnv: 0x793b55894a43b5fb, every_host: true, from: 0xc9d0, to: 0xca00, words: &[0xD507_005C, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC0_C005, 0x0EBA_BA05, 0x0EB8_B805, 0xBF82_F5D7] },
    Code { len: 53184, fnv: 0x6db06721e0b5392c, every_host: true, from: 0xa66c, to: 0xa674, words: &[0xBF82_0A48] }, // PS_MIRROR_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_5f34c83e
    Code { len: 53184, fnv: 0x6db06721e0b5392c, every_host: true, from: 0xcf90, to: 0xcfc0, words: &[0xD507_005D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC8_C805, 0x0EBC_BC05, 0x0EBA_BA05, 0xBF82_F5AD] },
    Code { len: 35776, fnv: 0x7e4ba72d8ce4579f, every_host: true, from: 0x7be4, to: 0x7bec, words: &[0xBF82_03EA] }, // PS_MIRROR_PBR_MATERIAL_TRANSLUCENCY_5f34c83e
    Code { len: 35776, fnv: 0x7e4ba72d8ce4579f, every_host: true, from: 0x8b90, to: 0x8bc0, words: &[0xD507_004D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EA4_A405, 0x0E9C_9C05, 0x0E9A_9A05, 0xBF82_FC0B] },
    Code { len: 19072, fnv: 0x1a951e65487620f1, every_host: true, from: 0x3bc8, to: 0x3bd0, words: &[0xBF82_03A1] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_42ad1e50
    Code { len: 19072, fnv: 0x1a951e65487620f1, every_host: true, from: 0x4a50, to: 0x4a80, words: &[0xD507_0072, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EE2_E211, 0x0EE4_E411, 0xBF82_FC54] },
    Code { len: 30016, fnv: 0x59f2f09bae87f744, every_host: true, from: 0x538c, to: 0x5394, words: &[0xBF82_0860] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 30016, fnv: 0x59f2f09bae87f744, every_host: true, from: 0x7510, to: 0x7540, words: &[0xD507_0075, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE8_E811, 0x0EEA_EA11, 0xBF82_F795] },
    Code { len: 23616, fnv: 0x828d1e92d80cfea5, every_host: true, from: 0x4704, to: 0x470c, words: &[0xBF82_0542] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 23616, fnv: 0x828d1e92d80cfea5, every_host: true, from: 0x5c10, to: 0x5c40, words: &[0xD507_0078, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEA_EA05, 0x0EEE_EE05, 0x0EF0_F005, 0xBF82_FAB3] },
    Code { len: 22144, fnv: 0x2d36b6a00f3ba473, every_host: true, from: 0x4464, to: 0x446c, words: &[0xBF82_047A] }, // PS_NoDir_PBR_MATERIAL_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 22144, fnv: 0x2d36b6a00f3ba473, every_host: true, from: 0x5650, to: 0x5680, words: &[0xD507_0085, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EFE_FE05, 0x0F09_0805, 0x0F0B_0A05, 0xBF82_FB7B] },
    Code { len: 20928, fnv: 0xf7e268a291c01c72, every_host: true, from: 0x39a8, to: 0x39b0, words: &[0xBF82_05F9] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_42ad1e50
    Code { len: 20928, fnv: 0xf7e268a291c01c72, every_host: true, from: 0x5190, to: 0x51c0, words: &[0xD507_0069, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED2_D211, 0xBF82_F9FC] },
    Code { len: 31872, fnv: 0x2e935ed190502b25, every_host: true, from: 0x517c, to: 0x5184, words: &[0xBF82_0AB4] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_GLOBAL_GLINTS_27310b67
    Code { len: 31872, fnv: 0x2e935ed190502b25, every_host: true, from: 0x7c50, to: 0x7c80, words: &[0xD507_007A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0EF6_F611, 0x0EF4_F411, 0xBF82_F541] },
    Code { len: 25280, fnv: 0x32248033576b411d, every_host: true, from: 0x4404, to: 0x440c, words: &[0xBF82_07A2] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_UNDERWATER_d91a9f83
    Code { len: 25280, fnv: 0x32248033576b411d, every_host: true, from: 0x6290, to: 0x62c0, words: &[0xD507_006B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECC_CC05, 0x0ED4_D405, 0x0ED6_D605, 0xBF82_F853] },
    Code { len: 24000, fnv: 0xad9ff60956e553ce, every_host: true, from: 0x4254, to: 0x425c, words: &[0xBF82_06CE] }, // PS_NoDir_PBR_MATERIAL_BLURTRANSMISSION_WETNESS_eeda3dd7
    Code { len: 24000, fnv: 0xad9ff60956e553ce, every_host: true, from: 0x5d90, to: 0x5dc0, words: &[0xD507_007B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEA_EA05, 0x0EF4_F405, 0x0EF6_F605, 0xBF82_F927] },
    Code { len: 19520, fnv: 0x1ed4402a6bf28fff, every_host: true, from: 0x3b98, to: 0x3ba0, words: &[0xBF82_041D] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_42ad1e50
    Code { len: 19520, fnv: 0x1ed4402a6bf28fff, every_host: true, from: 0x4c10, to: 0x4c40, words: &[0xD507_006E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0EDA_DA11, 0x0EDC_DC11, 0xBF82_FBD8] },
    Code { len: 20160, fnv: 0x0d865977adbcb475, every_host: true, from: 0x3dc0, to: 0x3dc8, words: &[0xBF82_0433] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_42ad1e50
    Code { len: 20160, fnv: 0x0d865977adbcb475, every_host: true, from: 0x4e90, to: 0x4ec0, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EFC_FC11, 0x0EFE_FE11, 0xBF82_FBC2] },
    Code { len: 30592, fnv: 0x395f05843220036c, every_host: true, from: 0x5678, to: 0x5680, words: &[0xBF82_0835] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 30592, fnv: 0x395f05843220036c, every_host: true, from: 0x7750, to: 0x7780, words: &[0xD507_009C, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F33_3205, 0x0F37_3605, 0x0F39_3805, 0xBF82_F7C0] },
    Code { len: 24640, fnv: 0x47c174bbd1ba3d59, every_host: true, from: 0x4898, to: 0x48a0, words: &[0xBF82_05DD] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 24640, fnv: 0x47c174bbd1ba3d59, every_host: true, from: 0x6010, to: 0x6040, words: &[0xD507_0084, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0F03_0225, 0x0F07_0625, 0x0F09_0825, 0xBF82_FA18] },
    Code { len: 23168, fnv: 0x134cd8918d037ae2, every_host: true, from: 0x4674, to: 0x467c, words: &[0xBF82_04F6] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 23168, fnv: 0x134cd8918d037ae2, every_host: true, from: 0x5a50, to: 0x5a80, words: &[0xD507_0093, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F15_1405, 0x0F25_2405, 0x0F27_2605, 0xBF82_FAFF] },
    Code { len: 23552, fnv: 0xa7faf77f079ac446, every_host: true, from: 0x3a60, to: 0x3a68, words: &[0xBF82_085B] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_42ad1e50
    Code { len: 23552, fnv: 0xa7faf77f079ac446, every_host: true, from: 0x5bd0, to: 0x5c00, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE6_E611, 0x0EEA_EA11, 0x0ED6_D611, 0xBF82_F79A] },
    Code { len: 33856, fnv: 0x43f281dab2e6bfb8, every_host: true, from: 0x5238, to: 0x5240, words: &[0xBF82_0C75] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 33856, fnv: 0x43f281dab2e6bfb8, every_host: true, from: 0x8410, to: 0x8440, words: &[0xD507_0091, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F09_0811, 0x0F21_2011, 0x0F23_2211, 0xBF82_F380] },
    Code { len: 27968, fnv: 0x6bfe1097ddcf2d2a, every_host: true, from: 0x44d8, to: 0x44e0, words: &[0xBF82_0A0D] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 27968, fnv: 0x6bfe1097ddcf2d2a, every_host: true, from: 0x6d10, to: 0x6d40, words: &[0xD507_007C, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EDC_DC29, 0x0EF6_F629, 0x0EF8_F829, 0xBF82_F5E8] },
    Code { len: 26496, fnv: 0xaaf64e6f89d6fc76, every_host: true, from: 0x42a0, to: 0x42a8, words: &[0xBF82_092B] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 26496, fnv: 0xaaf64e6f89d6fc76, every_host: true, from: 0x6750, to: 0x6780, words: &[0xD507_0082, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0F01_0011, 0x0F05_0411, 0xBF82_F6CA] },
    Code { len: 32896, fnv: 0xa902f97247ff12d7, every_host: true, from: 0x5438, to: 0x5440, words: &[0xBF82_0B05] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_42ad1e50
    Code { len: 32896, fnv: 0xa902f97247ff12d7, every_host: true, from: 0x8050, to: 0x8080, words: &[0xD507_006B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ED2_D205, 0x0ED4_D405, 0x0ED6_D605, 0xBF82_F4F0] },
    Code { len: 33024, fnv: 0x7ec76ffc96b6f478, every_host: true, from: 0x54e0, to: 0x54e8, words: &[0xBF82_0AFB] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 33024, fnv: 0x7ec76ffc96b6f478, every_host: true, from: 0x80d0, to: 0x8100, words: &[0xD507_006B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ED2_D205, 0x0ED4_D405, 0x0ED6_D605, 0xBF82_F4FA] },
    Code { len: 37504, fnv: 0xb64b4160ca87d35d, every_host: true, from: 0x5f48, to: 0x5f50, words: &[0xBF82_0CC1] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_UNDERWATER_d91a9f83
    Code { len: 37504, fnv: 0xb64b4160ca87d35d, every_host: true, from: 0x9250, to: 0x9280, words: &[0xD507_0084, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EDE_DE25, 0x0EFA_FA25, 0x0F09_0825, 0xBF82_F334] },
    Code { len: 33216, fnv: 0x01fced9e9a38cb06, every_host: true, from: 0x5560, to: 0x5568, words: &[0xBF82_0B0B] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLINTS_WETNESS_eeda3dd7
    Code { len: 33216, fnv: 0x01fced9e9a38cb06, every_host: true, from: 0x8190, to: 0x81c0, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDE_DE11, 0x0EE0_E011, 0x0EE2_E211, 0xBF82_F4EA] },
    Code { len: 29824, fnv: 0x74ea7b037b61b673, every_host: true, from: 0x53c8, to: 0x53d0, words: &[0xBF82_0821] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_GLOBAL_GLINTS_27310b67
    Code { len: 29824, fnv: 0x74ea7b037b61b673, every_host: true, from: 0x7450, to: 0x7480, words: &[0xD507_0081, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEE_EE05, 0x0EF0_F005, 0x0F03_0205, 0xBF82_F7D4] },
    Code { len: 20736, fnv: 0xad91cff647f89cda, every_host: true, from: 0x3c38, to: 0x3c40, words: &[0xBF82_0525] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_42ad1e50
    Code { len: 20736, fnv: 0xad91cff647f89cda, every_host: true, from: 0x50d0, to: 0x5100, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE2_E211, 0x0EE6_E611, 0x0EE8_E811, 0xBF82_FAD0] },
    Code { len: 31040, fnv: 0x6b9b15363ee85e82, every_host: true, from: 0x5438, to: 0x5440, words: &[0xBF82_0935] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 31040, fnv: 0x6b9b15363ee85e82, every_host: true, from: 0x7910, to: 0x7940, words: &[0xD507_0085, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EF8_F805, 0x0EFA_FA05, 0x0F0B_0A05, 0xBF82_F6C0] },
    Code { len: 25280, fnv: 0x329ab2a5ecddcd64, every_host: true, from: 0x474c, to: 0x4754, words: &[0xBF82_06D0] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 25280, fnv: 0x329ab2a5ecddcd64, every_host: true, from: 0x6290, to: 0x62c0, words: &[0xD507_0077, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE8_E805, 0x0EEC_EC05, 0x0EEE_EE05, 0xBF82_F925] },
    Code { len: 23808, fnv: 0x187fb3a14fc98d33, every_host: true, from: 0x451c, to: 0x4524, words: &[0xBF82_05EC] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 23808, fnv: 0x187fb3a14fc98d33, every_host: true, from: 0x5cd0, to: 0x5d00, words: &[0xD507_0087, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F09_0805, 0x0F0D_0C05, 0x0F0F_0E05, 0xBF82_FA09] },
    Code { len: 24064, fnv: 0xec96a6edb13aefd3, every_host: true, from: 0x3c78, to: 0x3c80, words: &[0xBF82_0855] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 24064, fnv: 0xec96a6edb13aefd3, every_host: true, from: 0x5dd0, to: 0x5e00, words: &[0xD507_0077, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDA_DA11, 0x0EDE_DE11, 0x0EEE_EE11, 0xBF82_F7A0] },
    Code { len: 34432, fnv: 0x717959f260959bb4, every_host: true, from: 0x5488, to: 0x5490, words: &[0xBF82_0C71] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 34432, fnv: 0x717959f260959bb4, every_host: true, from: 0x8650, to: 0x8680, words: &[0xD507_0082, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F03_0211, 0x0F05_0411, 0xBF82_F384] },
    Code { len: 28416, fnv: 0xa4bdd1f76a033537, every_host: true, from: 0x46d8, to: 0x46e0, words: &[0xBF82_09FD] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 28416, fnv: 0xa4bdd1f76a033537, every_host: true, from: 0x6ed0, to: 0x6f00, words: &[0xD507_0072, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EDA_DA29, 0x0EDC_DC29, 0x0EE4_E429, 0xBF82_F5F8] },
    Code { len: 27008, fnv: 0x1eb1e8ecffeec638, every_host: true, from: 0x44a0, to: 0x44a8, words: &[0xBF82_092B] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 27008, fnv: 0x1eb1e8ecffeec638, every_host: true, from: 0x6950, to: 0x6980, words: &[0xD507_0080, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED4_D411, 0x0EFE_FE11, 0x0F01_0011, 0xBF82_F6CA] },
    Code { len: 24128, fnv: 0x8879d4d106172271, every_host: true, from: 0x46c4, to: 0x46cc, words: &[0xBF82_05D2] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_UNDERWATER_d91a9f83
    Code { len: 24128, fnv: 0x8879d4d106172271, every_host: true, from: 0x5e10, to: 0x5e40, words: &[0xD507_0074, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE2_E205, 0x0EE6_E605, 0x0EE8_E805, 0xBF82_FA23] },
    Code { len: 22656, fnv: 0x414391764bd69249, every_host: true, from: 0x44bc, to: 0x44c4, words: &[0xBF82_04E4] }, // PS_NoDir_PBR_MATERIAL_CLEARCOAT_WETNESS_eeda3dd7
    Code { len: 22656, fnv: 0x414391764bd69249, every_host: true, from: 0x5850, to: 0x5880, words: &[0xD507_0082, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EF2_F205, 0x0F03_0205, 0x0F05_0405, 0xBF82_FB11] },
    Code { len: 20928, fnv: 0xaa9011846b3bc20e, every_host: true, from: 0x3af0, to: 0x3af8, words: &[0xBF82_05A7] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_42ad1e50
    Code { len: 20928, fnv: 0xaa9011846b3bc20e, every_host: true, from: 0x5190, to: 0x51c0, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED6_D611, 0x0ED8_D811, 0xBF82_FA4E] },
    Code { len: 31872, fnv: 0xb6f3e5feb1792249, every_host: true, from: 0x52cc, to: 0x52d4, words: &[0xBF82_0A60] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 31872, fnv: 0xb6f3e5feb1792249, every_host: true, from: 0x7c50, to: 0x7c80, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDA_DA11, 0x0EDC_DC11, 0x0EFE_FE11, 0xBF82_F595] },
    Code { len: 25472, fnv: 0x3725471ee8f3252b, every_host: true, from: 0x45d4, to: 0x45dc, words: &[0xBF82_075E] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 25472, fnv: 0x3725471ee8f3252b, every_host: true, from: 0x6350, to: 0x6380, words: &[0xD507_0075, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE4_E405, 0x0EE8_E805, 0x0EEA_EA05, 0xBF82_F897] },
    Code { len: 24064, fnv: 0xa20054f7a49e1623, every_host: true, from: 0x4380, to: 0x4388, words: &[0xBF82_0693] }, // PS_NoDir_PBR_MATERIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 24064, fnv: 0xa20054f7a49e1623, every_host: true, from: 0x5dd0, to: 0x5e00, words: &[0xD507_0084, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0F07_0611, 0x0F09_0811, 0xBF82_F962] },
    Code { len: 18560, fnv: 0x29e60ae3a3d798ba, every_host: true, from: 0x3a20, to: 0x3a28, words: &[0xBF82_038B] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_42ad1e50
    Code { len: 18560, fnv: 0x29e60ae3a3d798ba, every_host: true, from: 0x4850, to: 0x4880, words: &[0xD507_0064, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EBC_BC11, 0x0EC6_C611, 0x0EC8_C811, 0xBF82_FC6A] },
    Code { len: 19840, fnv: 0xd9a6276d971a0284, every_host: true, from: 0x3768, to: 0x3770, words: &[0xBF82_0579] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_42ad1e50
    Code { len: 19840, fnv: 0xd9a6276d971a0284, every_host: true, from: 0x4d50, to: 0x4d80, words: &[0xD507_0067, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC4_C411, 0x0ECC_CC11, 0x0ECE_CE11, 0xBF82_FA7C] },
    Code { len: 30080, fnv: 0xc441e0906ffa5451, every_host: true, from: 0x4f08, to: 0x4f10, words: &[0xBF82_0991] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 30080, fnv: 0xc441e0906ffa5451, every_host: true, from: 0x7550, to: 0x7580, words: &[0xD507_007C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EDC_DC11, 0x0EF8_F811, 0xBF82_F664] },
    Code { len: 24512, fnv: 0x35a0ca20a088cb75, every_host: true, from: 0x42b4, to: 0x42bc, words: &[0xBF82_0736] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 24512, fnv: 0x35a0ca20a088cb75, every_host: true, from: 0x5f90, to: 0x5fc0, words: &[0xD507_006F, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ED4_D405, 0x0ED6_D605, 0x0EDE_DE05, 0xBF82_F8BF] },
    Code { len: 23040, fnv: 0xaac842ae83dfacfd, every_host: true, from: 0x3fe8, to: 0x3ff0, words: &[0xBF82_0679] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 23040, fnv: 0xaac842ae83dfacfd, every_host: true, from: 0x59d0, to: 0x5a00, words: &[0xD507_007D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EF6_F611, 0x0EFA_FA11, 0xBF82_F97C] },
    Code { len: 29568, fnv: 0xf8c3eb1be412c75e, every_host: true, from: 0x5244, to: 0x524c, words: &[0xBF82_0842] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_GLOBAL_GLINTS_27310b67
    Code { len: 29568, fnv: 0xf8c3eb1be412c75e, every_host: true, from: 0x7350, to: 0x7380, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EEA_EA11, 0x0EE8_E811, 0xBF82_F7B3] },
    Code { len: 19584, fnv: 0x71f9e0e6e58179a4, every_host: true, from: 0x3a68, to: 0x3a70, words: &[0xBF82_0479] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_42ad1e50
    Code { len: 19584, fnv: 0x71f9e0e6e58179a4, every_host: true, from: 0x4c50, to: 0x4c80, words: &[0xD507_006A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ECC_CC11, 0x0ED4_D411, 0xBF82_FB7C] },
    Code { len: 29888, fnv: 0xb34bc11476f3ac2c, every_host: true, from: 0x5230, to: 0x5238, words: &[0xBF82_0897] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 29888, fnv: 0xb34bc11476f3ac2c, every_host: true, from: 0x7490, to: 0x74c0, words: &[0xD507_0080, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EF2_F211, 0x0F01_0011, 0xBF82_F75E] },
    Code { len: 23872, fnv: 0x0c4261c82e0fc0aa, every_host: true, from: 0x44b8, to: 0x44c0, words: &[0xBF82_0615] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 23872, fnv: 0x0c4261c82e0fc0aa, every_host: true, from: 0x5d10, to: 0x5d40, words: &[0xD507_0069, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0ECE_CE25, 0x0ED0_D025, 0x0ED2_D225, 0xBF82_F9E0] },
    Code { len: 22720, fnv: 0xedb103dc43b25042, every_host: true, from: 0x4358, to: 0x4360, words: &[0xBF82_054D] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 22720, fnv: 0xedb103dc43b25042, every_host: true, from: 0x5890, to: 0x58c0, words: &[0xD507_0079, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EF0_F011, 0x0EF2_F211, 0xBF82_FAA8] },
    Code { len: 23168, fnv: 0x3268a92bca690772, every_host: true, from: 0x457c, to: 0x4584, words: &[0xBF82_0534] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_UNDERWATER_d91a9f83
    Code { len: 23168, fnv: 0x3268a92bca690772, every_host: true, from: 0x5a50, to: 0x5a80, words: &[0xD507_006A, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECE_CE05, 0x0ED2_D205, 0x0ED4_D405, 0xBF82_FAC1] },
    Code { len: 21696, fnv: 0xf094ea7e7f228e36, every_host: true, from: 0x4304, to: 0x430c, words: &[0xBF82_0462] }, // PS_NoDir_PBR_MATERIAL_EMISSIVE_WETNESS_eeda3dd7
    Code { len: 21696, fnv: 0xf094ea7e7f228e36, every_host: true, from: 0x5490, to: 0x54c0, words: &[0xD507_0077, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE2_E205, 0x0EEC_EC05, 0x0EEE_EE05, 0xBF82_FB93] },
    Code { len: 25856, fnv: 0x84323ef9249bda93, every_host: true, from: 0x4c3c, to: 0x4c44, words: &[0xBF82_0624] }, // PS_NoDir_PBR_MATERIAL_EYE_42ad1e50
    Code { len: 25856, fnv: 0x84323ef9249bda93, every_host: true, from: 0x64d0, to: 0x6500, words: &[0xD507_0098, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F2D_2C05, 0x0F2F_2E05, 0x0F31_3005, 0xBF82_F9D1] },
    Code { len: 40896, fnv: 0x82b7d3fc4393fc53, every_host: true, from: 0x6d34, to: 0x6d3c, words: &[0xBF82_0C96] }, // PS_NoDir_PBR_MATERIAL_EYE_GLOBAL_GLINTS_27310b67
    Code { len: 40896, fnv: 0x82b7d3fc4393fc53, every_host: true, from: 0x9f90, to: 0x9fc0, words: &[0xD507_00BB, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F81_8011, 0x0F7F_7E11, 0x0F77_7611, 0xBF82_F35F] },
    Code { len: 28928, fnv: 0x5211ad35a9011e45, every_host: true, from: 0x50bc, to: 0x50c4, words: &[0xBF82_0804] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_42ad1e50
    Code { len: 28928, fnv: 0x5211ad35a9011e45, every_host: true, from: 0x70d0, to: 0x7100, words: &[0xD507_009D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F37_3605, 0x0F39_3805, 0x0F3B_3A05, 0xBF82_F7F1] },
    Code { len: 46272, fnv: 0x1facce8aabafac10, every_host: true, from: 0x72d0, to: 0x72d8, words: &[0xBF82_106F] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 46272, fnv: 0x1facce8aabafac10, every_host: true, from: 0xb490, to: 0xb4c0, words: &[0xD507_00C7, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F6D_6C11, 0x0F87_8611, 0x0F8F_8E11, 0xBF82_EF86] },
    Code { len: 33472, fnv: 0x994d695414c47f7a, every_host: true, from: 0x5bac, to: 0x5bb4, words: &[0xBF82_09B8] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 33472, fnv: 0x994d695414c47f7a, every_host: true, from: 0x8290, to: 0x82c0, words: &[0xD507_00AE, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0F51_5029, 0x0F5B_5A29, 0x0F5D_5C29, 0xBF82_F63D] },
    Code { len: 29248, fnv: 0x2eaf53b66d4f1e52, every_host: true, from: 0x520c, to: 0x5214, words: &[0xBF82_0800] }, // PS_NoDir_PBR_MATERIAL_EYE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 29248, fnv: 0x2eaf53b66d4f1e52, every_host: true, from: 0x7210, to: 0x7240, words: &[0xD507_009D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F37_3605, 0x0F39_3805, 0x0F3B_3A05, 0xBF82_F7F5] },
    Code { len: 30400, fnv: 0x95310a9615813b95, every_host: true, from: 0x5734, to: 0x573c, words: &[0xBF82_07D6] }, // PS_NoDir_PBR_MATERIAL_EYE_UNDERWATER_d91a9f83
    Code { len: 30400, fnv: 0x95310a9615813b95, every_host: true, from: 0x7690, to: 0x76c0, words: &[0xD507_00A4, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0F3D_3C29, 0x0F41_4029, 0x0F49_4829, 0xBF82_F81F] },
    Code { len: 26176, fnv: 0xb6df26d743cdb6cf, every_host: true, from: 0x4d94, to: 0x4d9c, words: &[0xBF82_061E] }, // PS_NoDir_PBR_MATERIAL_EYE_WETNESS_eeda3dd7
    Code { len: 26176, fnv: 0xb6df26d743cdb6cf, every_host: true, from: 0x6610, to: 0x6640, words: &[0xD507_0098, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F2D_2C05, 0x0F2F_2E05, 0x0F31_3005, 0xBF82_F9D7] },
    Code { len: 30016, fnv: 0x6983c7b4602673e5, every_host: true, from: 0x4be8, to: 0x4bf0, words: &[0xBF82_0A49] }, // PS_NoDir_PBR_MATERIAL_GLINTS_42ad1e50
    Code { len: 30016, fnv: 0x6983c7b4602673e5, every_host: true, from: 0x7510, to: 0x7540, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EDA_DA11, 0x0EE2_E211, 0xBF82_F5AC] },
    Code { len: 30208, fnv: 0x0de14b48e4b22184, every_host: true, from: 0x4c98, to: 0x4ca0, words: &[0xBF82_0A4D] }, // PS_NoDir_PBR_MATERIAL_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 30208, fnv: 0x0de14b48e4b22184, every_host: true, from: 0x75d0, to: 0x7600, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EDA_DA11, 0x0EE2_E211, 0xBF82_F5A8] },
    Code { len: 34624, fnv: 0x46133c998857a85b, every_host: true, from: 0x5718, to: 0x5720, words: &[0xBF82_0BFD] }, // PS_NoDir_PBR_MATERIAL_GLINTS_UNDERWATER_d91a9f83
    Code { len: 34624, fnv: 0x46133c998857a85b, every_host: true, from: 0x8710, to: 0x8740, words: &[0xD507_0078, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EE4_E425, 0x0EEE_EE25, 0x0EF0_F025, 0xBF82_F3F8] },
    Code { len: 30272, fnv: 0x5ccb886fb3403b6d, every_host: true, from: 0x4cc8, to: 0x4cd0, words: &[0xBF82_0A51] }, // PS_NoDir_PBR_MATERIAL_GLINTS_WETNESS_eeda3dd7
    Code { len: 30272, fnv: 0x5ccb886fb3403b6d, every_host: true, from: 0x7610, to: 0x7640, words: &[0xD507_005C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0EB8_B811, 0xBF82_F5A4] },
    Code { len: 18304, fnv: 0x9250fca21b9594d4, every_host: true, from: 0x3b00, to: 0x3b08, words: &[0xBF82_0313] }, // PS_NoDir_PBR_MATERIAL_HAIR_42ad1e50
    Code { len: 18304, fnv: 0x9250fca21b9594d4, every_host: true, from: 0x4750, to: 0x4780, words: &[0xD507_0078, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EEE_EE11, 0x0ED4_D411, 0xBF82_FCE2] },
    Code { len: 20096, fnv: 0x5047632c1d60149c, every_host: true, from: 0x40a0, to: 0x40a8, words: &[0xBF82_036B] }, // PS_NoDir_PBR_MATERIAL_HAIR_GLOBAL_GLINTS_27310b67
    Code { len: 20096, fnv: 0x5047632c1d60149c, every_host: true, from: 0x4e50, to: 0x4e80, words: &[0xD507_0078, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EE8_E811, 0x0ED0_D011, 0xBF82_FC8A] },
    Code { len: 22912, fnv: 0xd7d16189efb9ae2d, every_host: true, from: 0x4628, to: 0x4630, words: &[0xBF82_04C9] }, // PS_NoDir_PBR_MATERIAL_HAIR_UNDERWATER_d91a9f83
    Code { len: 22912, fnv: 0xd7d16189efb9ae2d, every_host: true, from: 0x5950, to: 0x5980, words: &[0xD507_007D, 0x0000_4E24, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EFA_FA25, 0x0EF8_F825, 0x0EF6_F625, 0xBF82_FB2C] },
    Code { len: 20160, fnv: 0xab0bc80f7932b6a0, every_host: true, from: 0x40e0, to: 0x40e8, words: &[0xBF82_036B] }, // PS_NoDir_PBR_MATERIAL_HAIR_WETNESS_eeda3dd7
    Code { len: 20160, fnv: 0xab0bc80f7932b6a0, every_host: true, from: 0x4e90, to: 0x4ec0, words: &[0xD507_0080, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F05_0411, 0x0F07_0611, 0xBF82_FC8A] },
    Code { len: 18688, fnv: 0xa5e2f621ae47113a, every_host: true, from: 0x3550, to: 0x3558, words: &[0xBF82_04DF] }, // PS_NoDir_PBR_MATERIAL_HAZE_42ad1e50
    Code { len: 18688, fnv: 0xa5e2f621ae47113a, every_host: true, from: 0x48d0, to: 0x4900, words: &[0xD507_0059, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EAE_AE11, 0x0EB0_B011, 0x0EB2_B211, 0xBF82_FB16] },
    Code { len: 21568, fnv: 0xbc50579a7371ffb0, every_host: true, from: 0x3d88, to: 0x3d90, words: &[0xBF82_05A1] }, // PS_NoDir_PBR_MATERIAL_HAZE_GLOBAL_GLINTS_27310b67
    Code { len: 21568, fnv: 0xbc50579a7371ffb0, every_host: true, from: 0x5410, to: 0x5440, words: &[0xD507_006A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ED2_D211, 0x0ED4_D411, 0xBF82_FA54] },
    Code { len: 23296, fnv: 0xb09bb81a60b553d0, every_host: true, from: 0x4040, to: 0x4048, words: &[0xBF82_06A3] }, // PS_NoDir_PBR_MATERIAL_HAZE_UNDERWATER_d91a9f83
    Code { len: 23296, fnv: 0xb09bb81a60b553d0, every_host: true, from: 0x5ad0, to: 0x5b00, words: &[0xD507_0063, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EC0_C025, 0x0EC4_C425, 0x0EC6_C625, 0xBF82_F952] },
    Code { len: 21696, fnv: 0x1a2842f6994092e1, every_host: true, from: 0x3de0, to: 0x3de8, words: &[0xBF82_05AB] }, // PS_NoDir_PBR_MATERIAL_HAZE_WETNESS_eeda3dd7
    Code { len: 21696, fnv: 0x1a2842f6994092e1, every_host: true, from: 0x5490, to: 0x54c0, words: &[0xD507_0064, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC4_C411, 0x0EC6_C611, 0x0EC8_C811, 0xBF82_FA4A] },
    Code { len: 19456, fnv: 0xd99064fc650eb70f, every_host: true, from: 0x39d8, to: 0x39e0, words: &[0xBF82_047D] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_42ad1e50
    Code { len: 19456, fnv: 0xd99064fc650eb70f, every_host: true, from: 0x4bd0, to: 0x4c00, words: &[0xD507_0066, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC0_C011, 0x0ECA_CA11, 0x0ECC_CC11, 0xBF82_FB78] },
    Code { len: 31424, fnv: 0xfe8e32eeb35e3a89, every_host: true, from: 0x51bc, to: 0x51c4, words: &[0xBF82_0A34] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 31424, fnv: 0xfe8e32eeb35e3a89, every_host: true, from: 0x7a90, to: 0x7ac0, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EEE_EE11, 0x0EEC_EC11, 0xBF82_F5C1] },
    Code { len: 24064, fnv: 0x54c6f0d8e4e8fd3c, every_host: true, from: 0x4504, to: 0x450c, words: &[0xBF82_0632] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 24064, fnv: 0x54c6f0d8e4e8fd3c, every_host: true, from: 0x5dd0, to: 0x5e00, words: &[0xD507_006A, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ECE_CE2D, 0x0ED2_D22D, 0x0ED4_D42D, 0xBF82_F9C3] },
    Code { len: 23552, fnv: 0xbd08996b1d93dfc1, every_host: true, from: 0x4290, to: 0x4298, words: &[0xBF82_064F] }, // PS_NoDir_PBR_MATERIAL_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 23552, fnv: 0xbd08996b1d93dfc1, every_host: true, from: 0x5bd0, to: 0x5c00, words: &[0xD507_0078, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE4_E411, 0x0EEE_EE11, 0x0EF0_F011, 0xBF82_F9A6] },
    Code { len: 20864, fnv: 0x3de9b1ef760615ea, every_host: true, from: 0x3a38, to: 0x3a40, words: &[0xBF82_05C5] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 20864, fnv: 0x3de9b1ef760615ea, every_host: true, from: 0x5150, to: 0x5180, words: &[0xD507_0069, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED2_D211, 0xBF82_FA30] },
    Code { len: 31552, fnv: 0xd27c1ced50827ce4, every_host: true, from: 0x51a4, to: 0x51ac, words: &[0xBF82_0A5A] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 31552, fnv: 0xd27c1ced50827ce4, every_host: true, from: 0x7b10, to: 0x7b40, words: &[0xD507_0066, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ECA_CA11, 0x0ECC_CC11, 0xBF82_F59B] },
    Code { len: 25152, fnv: 0x1fc4c41e353d18d6, every_host: true, from: 0x44a4, to: 0x44ac, words: &[0xBF82_075A] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 25152, fnv: 0x1fc4c41e353d18d6, every_host: true, from: 0x6210, to: 0x6240, words: &[0xD507_006B, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ECC_CC2D, 0x0ED4_D42D, 0x0ED6_D62D, 0xBF82_F89B] },
    Code { len: 23872, fnv: 0x597bdfc7afd64943, every_host: true, from: 0x42f0, to: 0x42f8, words: &[0xBF82_0687] }, // PS_NoDir_PBR_MATERIAL_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 23872, fnv: 0x597bdfc7afd64943, every_host: true, from: 0x5d10, to: 0x5d40, words: &[0xD507_007B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEA_EA11, 0x0EF4_F411, 0x0EF6_F611, 0xBF82_F96E] },
    Code { len: 19136, fnv: 0x2596e9cd35933d04, every_host: true, from: 0x3940, to: 0x3948, words: &[0xBF82_0453] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_42ad1e50
    Code { len: 19136, fnv: 0x2596e9cd35933d04, every_host: true, from: 0x4a90, to: 0x4ac0, words: &[0xD507_0067, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC2_C211, 0x0EC6_C611, 0x0ECE_CE11, 0xBF82_FBA2] },
    Code { len: 22144, fnv: 0x47552cdb61b9ab79, every_host: true, from: 0x3a90, to: 0x3a98, words: &[0xBF82_06EF] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_42ad1e50
    Code { len: 22144, fnv: 0x47552cdb61b9ab79, every_host: true, from: 0x5650, to: 0x5680, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED8_D811, 0xBF82_F906] },
    Code { len: 32192, fnv: 0x1162269ec841ef67, every_host: true, from: 0x51a0, to: 0x51a8, words: &[0xBF82_0AFB] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 32192, fnv: 0x1162269ec841ef67, every_host: true, from: 0x7d90, to: 0x7dc0, words: &[0xD507_006E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECE_CE11, 0x0ED6_D611, 0x0EDC_DC11, 0xBF82_F4FA] },
    Code { len: 26368, fnv: 0xde637d4e4663fc81, every_host: true, from: 0x44b8, to: 0x44c0, words: &[0xBF82_0885] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 26368, fnv: 0xde637d4e4663fc81, every_host: true, from: 0x66d0, to: 0x6700, words: &[0xD507_006B, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0ED2_D225, 0x0ED4_D425, 0x0ED6_D625, 0xBF82_F770] },
    Code { len: 25280, fnv: 0x8d2ddedeab2a5c55, every_host: true, from: 0x435c, to: 0x4364, words: &[0xBF82_07CC] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 25280, fnv: 0x8d2ddedeab2a5c55, every_host: true, from: 0x6290, to: 0x62c0, words: &[0xD507_0073, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0EE6_E611, 0x0EE2_E211, 0xBF82_F829] },
    Code { len: 29440, fnv: 0x3d5423be2b0d6345, every_host: true, from: 0x5130, to: 0x5138, words: &[0xBF82_0867] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 29440, fnv: 0x3d5423be2b0d6345, every_host: true, from: 0x72d0, to: 0x7300, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0EE2_E211, 0x0EE8_E811, 0xBF82_F78E] },
    Code { len: 23616, fnv: 0xdb3c896eef615443, every_host: true, from: 0x4440, to: 0x4448, words: &[0xBF82_05F3] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 23616, fnv: 0xdb3c896eef615443, every_host: true, from: 0x5c10, to: 0x5c40, words: &[0xD507_0066, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EC8_C825, 0x0ECA_CA25, 0x0ECC_CC25, 0xBF82_FA02] },
    Code { len: 22272, fnv: 0x1cbe1e18f5a0fcda, every_host: true, from: 0x4240, to: 0x4248, words: &[0xBF82_0523] }, // PS_NoDir_PBR_MATERIAL_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 22272, fnv: 0x1cbe1e18f5a0fcda, every_host: true, from: 0x56d0, to: 0x5700, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE6_E611, 0x0EEA_EA11, 0x0EEC_EC11, 0xBF82_FAD2] },
    Code { len: 20096, fnv: 0x963ff6595ae43b1b, every_host: true, from: 0x3d58, to: 0x3d60, words: &[0xBF82_043D] }, // PS_NoDir_PBR_MATERIAL_SHEEN_42ad1e50
    Code { len: 20096, fnv: 0x963ff6595ae43b1b, every_host: true, from: 0x4e50, to: 0x4e80, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FBB8] },
    Code { len: 21440, fnv: 0xf3949ba127773d57, every_host: true, from: 0x41f4, to: 0x41fc, words: &[0xBF82_0466] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_42ad1e50
    Code { len: 21440, fnv: 0xf3949ba127773d57, every_host: true, from: 0x5390, to: 0x53c0, words: &[0xD507_0073, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE6_E611, 0x0EE4_E411, 0xBF82_FB8F] },
    Code { len: 32320, fnv: 0xda42da462276f12d, every_host: true, from: 0x59bc, to: 0x59c4, words: &[0xBF82_0914] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 32320, fnv: 0xda42da462276f12d, every_host: true, from: 0x7e10, to: 0x7e40, words: &[0xD507_0091, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F27_2611, 0x0F25_2411, 0x0F23_2211, 0xBF82_F6E1] },
    Code { len: 21824, fnv: 0x485f490bd45102f7, every_host: true, from: 0x4338, to: 0x4340, words: &[0xBF82_0475] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_42ad1e50
    Code { len: 21824, fnv: 0x485f490bd45102f7, every_host: true, from: 0x5510, to: 0x5540, words: &[0xD507_0083, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EFA_FA11, 0x0F05_0411, 0x0F07_0611, 0xBF82_FB80] },
    Code { len: 33088, fnv: 0x743bb907351f0918, every_host: true, from: 0x5c44, to: 0x5c4c, words: &[0xBF82_0932] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_GLOBAL_GLINTS_27310b67
    Code { len: 33088, fnv: 0x743bb907351f0918, every_host: true, from: 0x8110, to: 0x8140, words: &[0xD507_0097, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F35_3411, 0x0F33_3211, 0x0F2F_2E11, 0xBF82_F6C3] },
    Code { len: 26304, fnv: 0xe85932623b09112b, every_host: true, from: 0x4e2c, to: 0x4e34, words: &[0xBF82_0618] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_UNDERWATER_d91a9f83
    Code { len: 26304, fnv: 0xe85932623b09112b, every_host: true, from: 0x6690, to: 0x66c0, words: &[0xD507_0089, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0F0D_0C2D, 0x0F11_102D, 0x0F13_122D, 0xBF82_F9DD] },
    Code { len: 24832, fnv: 0x8a5c6a05851b9ef3, every_host: true, from: 0x4bb0, to: 0x4bb8, words: &[0xBF82_0547] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_WETNESS_eeda3dd7
    Code { len: 24832, fnv: 0x8a5c6a05851b9ef3, every_host: true, from: 0x60d0, to: 0x6100, words: &[0xD507_0096, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F21_2011, 0x0F2B_2A11, 0x0F2D_2C11, 0xBF82_FAAE] },
    Code { len: 25664, fnv: 0x6b1d87240d755a16, every_host: true, from: 0x4be4, to: 0x4bec, words: &[0xBF82_060A] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 25664, fnv: 0x6b1d87240d755a16, every_host: true, from: 0x6410, to: 0x6440, words: &[0xD507_0082, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0EFE_FE2D, 0x0F03_022D, 0x0F05_042D, 0xBF82_F9EB] },
    Code { len: 24576, fnv: 0xd756d4f0768a2197, every_host: true, from: 0x4ac4, to: 0x4acc, words: &[0xBF82_0542] }, // PS_NoDir_PBR_MATERIAL_SHEEN_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 24576, fnv: 0xd756d4f0768a2197, every_host: true, from: 0x5fd0, to: 0x6000, words: &[0xD507_0085, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EFE_FE11, 0x0F0B_0A11, 0x0F01_0011, 0xBF82_FAB3] },
    Code { len: 31040, fnv: 0xdd3e3ccd230122ab, every_host: true, from: 0x553c, to: 0x5544, words: &[0xBF82_08F4] }, // PS_NoDir_PBR_MATERIAL_SHEEN_GLOBAL_GLINTS_27310b67
    Code { len: 31040, fnv: 0xdd3e3ccd230122ab, every_host: true, from: 0x7910, to: 0x7940, words: &[0xD507_0079, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED6_D611, 0x0EF2_F211, 0xBF82_F701] },
    Code { len: 21248, fnv: 0xe4d818095dc67b7d, every_host: true, from: 0x3db8, to: 0x3dc0, words: &[0xBF82_0545] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_42ad1e50
    Code { len: 21248, fnv: 0xe4d818095dc67b7d, every_host: true, from: 0x52d0, to: 0x5300, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECE_CE11, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FAB0] },
    Code { len: 32256, fnv: 0x70da9d6c4338ccf7, every_host: true, from: 0x55d4, to: 0x55dc, words: &[0xBF82_09FE] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 32256, fnv: 0x70da9d6c4338ccf7, every_host: true, from: 0x7dd0, to: 0x7e00, words: &[0xD507_007C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED4_D411, 0x0EF8_F811, 0xBF82_F5F7] },
    Code { len: 25664, fnv: 0xb220a87b43254719, every_host: true, from: 0x4804, to: 0x480c, words: &[0xBF82_0702] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 25664, fnv: 0xb220a87b43254719, every_host: true, from: 0x6410, to: 0x6440, words: &[0xD507_006E, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ED2_D22D, 0x0EDA_DA2D, 0x0EDC_DC2D, 0xBF82_F8F3] },
    Code { len: 24320, fnv: 0xded5d6412c14de21, every_host: true, from: 0x4650, to: 0x4658, words: &[0xBF82_061F] }, // PS_NoDir_PBR_MATERIAL_SHEEN_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 24320, fnv: 0xded5d6412c14de21, every_host: true, from: 0x5ed0, to: 0x5f00, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EFC_FC11, 0x0EFE_FE11, 0xBF82_F9D6] },
    Code { len: 24448, fnv: 0x3053d862dab6d881, every_host: true, from: 0x478c, to: 0x4794, words: &[0xBF82_05F0] }, // PS_NoDir_PBR_MATERIAL_SHEEN_UNDERWATER_d91a9f83
    Code { len: 24448, fnv: 0x3053d862dab6d881, every_host: true, from: 0x5f50, to: 0x5f80, words: &[0xD507_006F, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ED4_D42D, 0x0EDC_DC2D, 0x0EDE_DE2D, 0xBF82_FA05] },
    Code { len: 23360, fnv: 0x1e51aabb587fbc53, every_host: true, from: 0x4644, to: 0x464c, words: &[0xBF82_0532] }, // PS_NoDir_PBR_MATERIAL_SHEEN_WETNESS_eeda3dd7
    Code { len: 23360, fnv: 0x1e51aabb587fbc53, every_host: true, from: 0x5b10, to: 0x5b40, words: &[0xD507_0074, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE8_E811, 0x0EDE_DE11, 0xBF82_FAC3] },
    Code { len: 21376, fnv: 0xa9b365a742685fee, every_host: true, from: 0x4378, to: 0x4380, words: &[0xBF82_03F5] }, // PS_NoDir_PBR_MATERIAL_SKIN_42ad1e50
    Code { len: 21376, fnv: 0xa9b365a742685fee, every_host: true, from: 0x5350, to: 0x5380, words: &[0xD507_0077, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EEC_EC11, 0x0EEE_EE11, 0xBF82_FC00] },
    Code { len: 24256, fnv: 0x487b9ef6405fd61d, every_host: true, from: 0x4b40, to: 0x4b48, words: &[0xBF82_04D3] }, // PS_NoDir_PBR_MATERIAL_SKIN_GLOBAL_GLINTS_27310b67
    Code { len: 24256, fnv: 0x487b9ef6405fd61d, every_host: true, from: 0x5e90, to: 0x5ec0, words: &[0xD507_0086, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F0B_0A11, 0x0F0D_0C11, 0xBF82_FB22] },
    Code { len: 25920, fnv: 0xad7b2ddd32a34960, every_host: true, from: 0x4e78, to: 0x4e80, words: &[0xBF82_05A5] }, // PS_NoDir_PBR_MATERIAL_SKIN_UNDERWATER_d91a9f83
    Code { len: 25920, fnv: 0xad7b2ddd32a34960, every_host: true, from: 0x6510, to: 0x6540, words: &[0xD507_0077, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EEA_EA29, 0x0EEC_EC29, 0x0EEE_EE29, 0xBF82_FA50] },
    Code { len: 24448, fnv: 0x382b6a2417634b33, every_host: true, from: 0x4c0c, to: 0x4c14, words: &[0xBF82_04D0] }, // PS_NoDir_PBR_MATERIAL_SKIN_WETNESS_eeda3dd7
    Code { len: 24448, fnv: 0x382b6a2417634b33, every_host: true, from: 0x5f50, to: 0x5f80, words: &[0xD507_0087, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F09_0805, 0x0F0D_0C05, 0x0F0F_0E05, 0xBF82_FB25] },
    Code { len: 17024, fnv: 0xeeef36bbfdc2be68, every_host: true, from: 0x34f8, to: 0x3500, words: &[0xBF82_0355] }, // PS_NoDir_PBR_MATERIAL_STANDARD_42ad1e50
    Code { len: 17024, fnv: 0xeeef36bbfdc2be68, every_host: true, from: 0x4250, to: 0x4280, words: &[0xD507_005A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EA8_A811, 0x0EAC_AC11, 0x0EB4_B411, 0xBF82_FCA0] },
    Code { len: 27392, fnv: 0x9eee9588a8a3fa70, every_host: true, from: 0x4d28, to: 0x4d30, words: &[0xBF82_0769] }, // PS_NoDir_PBR_MATERIAL_STANDARD_GLOBAL_GLINTS_27310b67
    Code { len: 27392, fnv: 0x9eee9588a8a3fa70, every_host: true, from: 0x6ad0, to: 0x6b00, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EE6_E611, 0x0EE8_E811, 0xBF82_F88C] },
    Code { len: 21440, fnv: 0x9647c0449d4f274a, every_host: true, from: 0x3fa0, to: 0x3fa8, words: &[0xBF82_04FB] }, // PS_NoDir_PBR_MATERIAL_STANDARD_UNDERWATER_d91a9f83
    Code { len: 21440, fnv: 0x9647c0449d4f274a, every_host: true, from: 0x5390, to: 0x53c0, words: &[0xD507_005D, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EB0_B025, 0x0EB2_B225, 0x0EBA_BA25, 0xBF82_FAFA] },
    Code { len: 20224, fnv: 0xfa23eef901709f9f, every_host: true, from: 0x3e10, to: 0x3e18, words: &[0xBF82_042F] }, // PS_NoDir_PBR_MATERIAL_STANDARD_WETNESS_eeda3dd7
    Code { len: 20224, fnv: 0xfa23eef901709f9f, every_host: true, from: 0x4ed0, to: 0x4f00, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FBC6] },
    Code { len: 30848, fnv: 0xd5925f5370c9eea5, every_host: true, from: 0x4e24, to: 0x4e2c, words: &[0xBF82_0A8A] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_42ad1e50
    Code { len: 30848, fnv: 0xd5925f5370c9eea5, every_host: true, from: 0x7850, to: 0x7880, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EDA_DA11, 0x0ED8_D811, 0xBF82_F56B] },
    Code { len: 31040, fnv: 0x68d105468c99b13d, every_host: true, from: 0x4ec4, to: 0x4ecc, words: &[0xBF82_0A92] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 31040, fnv: 0x68d105468c99b13d, every_host: true, from: 0x7910, to: 0x7940, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EDA_DA11, 0x0ED8_D811, 0xBF82_F563] },
    Code { len: 32000, fnv: 0x0df0ce1e646048ec, every_host: true, from: 0x51d4, to: 0x51dc, words: &[0xBF82_0ABE] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_42ad1e50
    Code { len: 32000, fnv: 0x0df0ce1e646048ec, every_host: true, from: 0x7cd0, to: 0x7d00, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0ED6_D611, 0xBF82_F537] },
    Code { len: 32128, fnv: 0x709f2db6c5c4b82d, every_host: true, from: 0x525c, to: 0x5264, words: &[0xBF82_0ABC] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 32128, fnv: 0x709f2db6c5c4b82d, every_host: true, from: 0x7d50, to: 0x7d80, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0ED6_D611, 0xBF82_F539] },
    Code { len: 36608, fnv: 0xff25bfbc43fcacf4, every_host: true, from: 0x5cc4, to: 0x5ccc, words: &[0xBF82_0C82] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 36608, fnv: 0xff25bfbc43fcacf4, every_host: true, from: 0x8ed0, to: 0x8f00, words: &[0xD507_0074, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EFC_FC25, 0x0EFA_FA25, 0x0EE8_E825, 0xBF82_F373] },
    Code { len: 32448, fnv: 0x37b2ef8c68d4266c, every_host: true, from: 0x5374, to: 0x537c, words: &[0xBF82_0AC6] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 32448, fnv: 0x37b2ef8c68d4266c, every_host: true, from: 0x7e90, to: 0x7ec0, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF4_F411, 0x0EF2_F211, 0x0EEC_EC11, 0xBF82_F52F] },
    Code { len: 35264, fnv: 0xc358c1152720b333, every_host: true, from: 0x58a4, to: 0x58ac, words: &[0xBF82_0C3A] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_UNDERWATER_d91a9f83
    Code { len: 35264, fnv: 0xc358c1152720b333, every_host: true, from: 0x8990, to: 0x89c0, words: &[0xD507_005C, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EB4_B425, 0x0EB6_B625, 0x0EB8_B825, 0xBF82_F3BB] },
    Code { len: 31168, fnv: 0x3ec3550f3016dbba, every_host: true, from: 0x4f2c, to: 0x4f34, words: &[0xBF82_0A98] }, // PS_NoDir_PBR_MATERIAL_TERRAIN_GLINTS_WETNESS_eeda3dd7
    Code { len: 31168, fnv: 0x3ec3550f3016dbba, every_host: true, from: 0x7990, to: 0x79c0, words: &[0xD507_005D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB8_B811, 0x0EBC_BC11, 0x0EBA_BA11, 0xBF82_F55D] },
    Code { len: 18176, fnv: 0x8bc04b47744a88c5, every_host: true, from: 0x3898, to: 0x38a0, words: &[0xBF82_038D] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_42ad1e50
    Code { len: 18176, fnv: 0x8bc04b47744a88c5, every_host: true, from: 0x46d0, to: 0x4700, words: &[0xD507_005F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB8_B811, 0x0EBC_BC11, 0x0EBE_BE11, 0xBF82_FC68] },
    Code { len: 28480, fnv: 0x780fe5e80f541d9e, every_host: true, from: 0x50a8, to: 0x50b0, words: &[0xBF82_0799] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 28480, fnv: 0x780fe5e80f541d9e, every_host: true, from: 0x6f10, to: 0x6f40, words: &[0xD507_006F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EC6_C611, 0x0EDE_DE11, 0xBF82_F85C] },
    Code { len: 22656, fnv: 0x1d45b32930c89021, every_host: true, from: 0x4370, to: 0x4378, words: &[0xBF82_0537] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 22656, fnv: 0x1d45b32930c89021, every_host: true, from: 0x5850, to: 0x5880, words: &[0xD507_0068, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EC4_C429, 0x0ECE_CE29, 0x0ED0_D029, 0xBF82_FABE] },
    Code { len: 21312, fnv: 0xe7a356a3b9a3dfae, every_host: true, from: 0x4180, to: 0x4188, words: &[0xBF82_0463] }, // PS_NoDir_PBR_MATERIAL_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 21312, fnv: 0xe7a356a3b9a3dfae, every_host: true, from: 0x5310, to: 0x5340, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE0_E011, 0x0EE2_E211, 0xBF82_FB92] },
    Code { len: 22656, fnv: 0xb189702082e0aa55, every_host: true, from: 0x49f0, to: 0x49f8, words: &[0xBF82_0397] }, // PS_PBR_MATERIAL_ANISOTROPY_42ad1e50
    Code { len: 22656, fnv: 0xb189702082e0aa55, every_host: true, from: 0x5850, to: 0x5880, words: &[0xD507_0072, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EE2_E211, 0x0EE4_E411, 0xBF82_FC5E] },
    Code { len: 37824, fnv: 0x71a24a953f6032ec, every_host: true, from: 0x720c, to: 0x7214, words: &[0xBF82_0860] }, // PS_PBR_MATERIAL_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 37824, fnv: 0x71a24a953f6032ec, every_host: true, from: 0x9390, to: 0x93c0, words: &[0xD507_0075, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE8_E811, 0x0EEA_EA11, 0xBF82_F795] },
    Code { len: 29056, fnv: 0xa7bea7d10180d1a4, every_host: true, from: 0x5c1c, to: 0x5c24, words: &[0xBF82_054C] }, // PS_PBR_MATERIAL_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 29056, fnv: 0xa7bea7d10180d1a4, every_host: true, from: 0x7150, to: 0x7180, words: &[0xD507_0078, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEA_EA05, 0x0EEE_EE05, 0x0EF0_F005, 0xBF82_FAA9] },
    Code { len: 26240, fnv: 0x6f04ff825a4781fd, every_host: true, from: 0x5494, to: 0x549c, words: &[0xBF82_046E] }, // PS_PBR_MATERIAL_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 26240, fnv: 0x6f04ff825a4781fd, every_host: true, from: 0x6650, to: 0x6680, words: &[0xD507_0085, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EFE_FE05, 0x0F09_0805, 0x0F0B_0A05, 0xBF82_FB87] },
    Code { len: 24448, fnv: 0xe2057a02d5c413f1, every_host: true, from: 0x4758, to: 0x4760, words: &[0xBF82_05FD] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_42ad1e50
    Code { len: 24448, fnv: 0xe2057a02d5c413f1, every_host: true, from: 0x5f50, to: 0x5f80, words: &[0xD507_0069, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED2_D211, 0xBF82_F9F8] },
    Code { len: 39488, fnv: 0xd6d169c6b5f10c52, every_host: true, from: 0x6f6c, to: 0x6f74, words: &[0xBF82_0AA8] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_GLOBAL_GLINTS_27310b67
    Code { len: 39488, fnv: 0xd6d169c6b5f10c52, every_host: true, from: 0x9a10, to: 0x9a40, words: &[0xD507_007A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0EF6_F611, 0x0EF4_F411, 0xBF82_F54D] },
    Code { len: 30592, fnv: 0xefd335540ce2bc73, every_host: true, from: 0x58a4, to: 0x58ac, words: &[0xBF82_07AA] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_UNDERWATER_d91a9f83
    Code { len: 30592, fnv: 0xefd335540ce2bc73, every_host: true, from: 0x7750, to: 0x7780, words: &[0xD507_006B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECC_CC05, 0x0ED4_D405, 0x0ED6_D605, 0xBF82_F84B] },
    Code { len: 27968, fnv: 0x456d2cf64c23458f, every_host: true, from: 0x51e4, to: 0x51ec, words: &[0xBF82_06CA] }, // PS_PBR_MATERIAL_BLURTRANSMISSION_WETNESS_eeda3dd7
    Code { len: 27968, fnv: 0x456d2cf64c23458f, every_host: true, from: 0x6d10, to: 0x6d40, words: &[0xD507_007B, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EEA_EA05, 0x0EF4_F405, 0x0EF6_F605, 0xBF82_F92B] },
    Code { len: 23360, fnv: 0xf62d50e6e29634de, every_host: true, from: 0x4ab8, to: 0x4ac0, words: &[0xBF82_0415] }, // PS_PBR_MATERIAL_CLEARCOAT_42ad1e50
    Code { len: 23360, fnv: 0xf62d50e6e29634de, every_host: true, from: 0x5b10, to: 0x5b40, words: &[0xD507_006E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0EDA_DA11, 0x0EDC_DC11, 0xBF82_FBE0] },
    Code { len: 24128, fnv: 0x11568410e684bfa0, every_host: true, from: 0x4d48, to: 0x4d50, words: &[0xBF82_0431] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_42ad1e50
    Code { len: 24128, fnv: 0x11568410e684bfa0, every_host: true, from: 0x5e10, to: 0x5e40, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EFC_FC11, 0x0EFE_FE11, 0xBF82_FBC4] },
    Code { len: 38336, fnv: 0x1da7f1bcd5302315, every_host: true, from: 0x74c8, to: 0x74d0, words: &[0xBF82_0831] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 38336, fnv: 0x1da7f1bcd5302315, every_host: true, from: 0x9590, to: 0x95c0, words: &[0xD507_009C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F33_3211, 0x0F37_3611, 0x0F39_3811, 0xBF82_F7C4] },
    Code { len: 30336, fnv: 0x190aa831b837a458, every_host: true, from: 0x5f10, to: 0x5f18, words: &[0xBF82_05CF] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 30336, fnv: 0x190aa831b837a458, every_host: true, from: 0x7650, to: 0x7680, words: &[0xD507_0084, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0F03_0225, 0x0F07_0625, 0x0F09_0825, 0xBF82_FA26] },
    Code { len: 27712, fnv: 0x32784e232f7ca56c, every_host: true, from: 0x5814, to: 0x581c, words: &[0xBF82_04FE] }, // PS_PBR_MATERIAL_CLEARCOAT_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 27712, fnv: 0x32784e232f7ca56c, every_host: true, from: 0x6c10, to: 0x6c40, words: &[0xD507_0093, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F15_1405, 0x0F25_2405, 0x0F27_2605, 0xBF82_FAF7] },
    Code { len: 31616, fnv: 0xb02cdbb7cfabcaf5, every_host: true, from: 0x5a30, to: 0x5a38, words: &[0xBF82_0847] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_42ad1e50
    Code { len: 31616, fnv: 0xb02cdbb7cfabcaf5, every_host: true, from: 0x7b50, to: 0x7b80, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE6_E611, 0x0EEA_EA11, 0x0ED6_D611, 0xBF82_F7AE] },
    Code { len: 45760, fnv: 0xd37ed0027cbb56c5, every_host: true, from: 0x80c0, to: 0x80c8, words: &[0xBF82_0C73] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 45760, fnv: 0xd37ed0027cbb56c5, every_host: true, from: 0xb290, to: 0xb2c0, words: &[0xD507_0091, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F09_0811, 0x0F21_2011, 0x0F23_2211, 0xBF82_F382] },
    Code { len: 37824, fnv: 0xa213ee70d89378a7, every_host: true, from: 0x6b78, to: 0x6b80, words: &[0xBF82_0A05] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 37824, fnv: 0xa213ee70d89378a7, every_host: true, from: 0x9390, to: 0x93c0, words: &[0xD507_007C, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EDC_DC29, 0x0EF6_F629, 0x0EF8_F829, 0xBF82_F5F0] },
    Code { len: 35136, fnv: 0x2645416a37bfe39b, every_host: true, from: 0x6450, to: 0x6458, words: &[0xBF82_092F] }, // PS_PBR_MATERIAL_CLEARCOAT_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 35136, fnv: 0x2645416a37bfe39b, every_host: true, from: 0x8910, to: 0x8940, words: &[0xD507_0082, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0F01_0011, 0x0F05_0411, 0xBF82_F6C6] },
    Code { len: 43520, fnv: 0xc0adb427982b5ba5, every_host: true, from: 0x7dc0, to: 0x7dc8, words: &[0xBF82_0B03] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_42ad1e50
    Code { len: 43520, fnv: 0xc0adb427982b5ba5, every_host: true, from: 0xa9d0, to: 0xaa00, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED2_D211, 0x0ED4_D411, 0x0ED6_D611, 0xBF82_F4F2] },
    Code { len: 43648, fnv: 0x1ef41fbf2319e988, every_host: true, from: 0x7e68, to: 0x7e70, words: &[0xBF82_0AF9] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 43648, fnv: 0x1ef41fbf2319e988, every_host: true, from: 0xaa50, to: 0xaa80, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED2_D211, 0x0ED4_D411, 0x0ED6_D611, 0xBF82_F4FC] },
    Code { len: 49792, fnv: 0x31785a68053e57d9, every_host: true, from: 0x8f58, to: 0x8f60, words: &[0xBF82_0CBD] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_UNDERWATER_d91a9f83
    Code { len: 49792, fnv: 0x31785a68053e57d9, every_host: true, from: 0xc250, to: 0xc280, words: &[0xD507_0084, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EDE_DE25, 0x0EFA_FA25, 0x0F09_0825, 0xBF82_F338] },
    Code { len: 43840, fnv: 0xfbca78c59ddf2cee, every_host: true, from: 0x7ee8, to: 0x7ef0, words: &[0xBF82_0B09] }, // PS_PBR_MATERIAL_CLEARCOAT_GLINTS_WETNESS_eeda3dd7
    Code { len: 43840, fnv: 0xfbca78c59ddf2cee, every_host: true, from: 0xab10, to: 0xab40, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDE_DE11, 0x0EE0_E011, 0x0EE2_E211, 0xBF82_F4EC] },
    Code { len: 37440, fnv: 0x0e30f238821db410, every_host: true, from: 0x71a8, to: 0x71b0, words: &[0xBF82_0819] }, // PS_PBR_MATERIAL_CLEARCOAT_GLOBAL_GLINTS_27310b67
    Code { len: 37440, fnv: 0x0e30f238821db410, every_host: true, from: 0x9210, to: 0x9240, words: &[0xD507_0081, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EF0_F011, 0x0F03_0211, 0xBF82_F7DC] },
    Code { len: 25088, fnv: 0xf673a3d479b92116, every_host: true, from: 0x4d50, to: 0x4d58, words: &[0xBF82_051F] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_42ad1e50
    Code { len: 25088, fnv: 0xf673a3d479b92116, every_host: true, from: 0x61d0, to: 0x6200, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE2_E211, 0x0EE6_E611, 0x0EE8_E811, 0xBF82_FAD6] },
    Code { len: 39168, fnv: 0x4c2c2190497c2b0a, every_host: true, from: 0x7410, to: 0x7418, words: &[0xBF82_092F] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 39168, fnv: 0x4c2c2190497c2b0a, every_host: true, from: 0x98d0, to: 0x9900, words: &[0xD507_0085, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF8_F811, 0x0EFA_FA11, 0x0F0B_0A11, 0xBF82_F6C6] },
    Code { len: 31488, fnv: 0x4d8e0c4d6d560dca, every_host: true, from: 0x5f64, to: 0x5f6c, words: &[0xBF82_06DA] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 31488, fnv: 0x4d8e0c4d6d560dca, every_host: true, from: 0x7ad0, to: 0x7b00, words: &[0xD507_0077, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE8_E805, 0x0EEC_EC05, 0x0EEE_EE05, 0xBF82_F91B] },
    Code { len: 28672, fnv: 0x33d3a6b6e0412214, every_host: true, from: 0x5824, to: 0x582c, words: &[0xBF82_05EA] }, // PS_PBR_MATERIAL_CLEARCOAT_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 28672, fnv: 0x33d3a6b6e0412214, every_host: true, from: 0x6fd0, to: 0x7000, words: &[0xD507_0087, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F09_0805, 0x0F0D_0C05, 0x0F0F_0E05, 0xBF82_FA0B] },
    Code { len: 32192, fnv: 0x6b29df66cd7be50d, every_host: true, from: 0x5c48, to: 0x5c50, words: &[0xBF82_0851] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 32192, fnv: 0x6b29df66cd7be50d, every_host: true, from: 0x7d90, to: 0x7dc0, words: &[0xD507_0077, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDA_DA11, 0x0EDE_DE11, 0x0EEE_EE11, 0xBF82_F7A4] },
    Code { len: 46336, fnv: 0x2dc9ce51580f7439, every_host: true, from: 0x8328, to: 0x8330, words: &[0xBF82_0C69] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 46336, fnv: 0x2dc9ce51580f7439, every_host: true, from: 0xb4d0, to: 0xb500, words: &[0xD507_0082, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F03_0211, 0x0F05_0411, 0xBF82_F38C] },
    Code { len: 38336, fnv: 0x3627b3c487bd896e, every_host: true, from: 0x6da8, to: 0x6db0, words: &[0xBF82_09F9] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 38336, fnv: 0x3627b3c487bd896e, every_host: true, from: 0x9590, to: 0x95c0, words: &[0xD507_0072, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EDA_DA29, 0x0EDC_DC29, 0x0EE4_E429, 0xBF82_F5FC] },
    Code { len: 35712, fnv: 0xe3368fa1362382b1, every_host: true, from: 0x6690, to: 0x6698, words: &[0xBF82_092F] }, // PS_PBR_MATERIAL_CLEARCOAT_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 35712, fnv: 0xe3368fa1362382b1, every_host: true, from: 0x8b50, to: 0x8b80, words: &[0xD507_0080, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED4_D411, 0x0EFE_FE11, 0x0F01_0011, 0xBF82_F6C6] },
    Code { len: 29760, fnv: 0xf9f1dfe0cd49f0b7, every_host: true, from: 0x5cbc, to: 0x5cc4, words: &[0xBF82_05D4] }, // PS_PBR_MATERIAL_CLEARCOAT_UNDERWATER_d91a9f83
    Code { len: 29760, fnv: 0xf9f1dfe0cd49f0b7, every_host: true, from: 0x7410, to: 0x7440, words: &[0xD507_0074, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE2_E205, 0x0EE6_E605, 0x0EE8_E805, 0xBF82_FA21] },
    Code { len: 27072, fnv: 0x741745b2c91a8dd2, every_host: true, from: 0x55ec, to: 0x55f4, words: &[0xBF82_04E8] }, // PS_PBR_MATERIAL_CLEARCOAT_WETNESS_eeda3dd7
    Code { len: 27072, fnv: 0x741745b2c91a8dd2, every_host: true, from: 0x6990, to: 0x69c0, words: &[0xD507_0082, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EF2_F205, 0x0F03_0205, 0x0F05_0405, 0xBF82_FB0D] },
    Code { len: 26624, fnv: 0x12a77bd3807e2b54, every_host: true, from: 0x5110, to: 0x5118, words: &[0xBF82_05AF] }, // PS_PBR_MATERIAL_DIFFRACTION_42ad1e50
    Code { len: 26624, fnv: 0x12a77bd3807e2b54, every_host: true, from: 0x67d0, to: 0x6800, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECA_CA11, 0x0ED4_D411, 0x0ED6_D611, 0xBF82_FA46] },
    Code { len: 41664, fnv: 0x300d239be387f4c2, every_host: true, from: 0x790c, to: 0x7914, words: &[0xBF82_0A60] }, // PS_PBR_MATERIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 41664, fnv: 0x300d239be387f4c2, every_host: true, from: 0xa290, to: 0xa2c0, words: &[0xD507_007E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EDA_DA11, 0x0EFC_FC11, 0xBF82_F595] },
    Code { len: 32960, fnv: 0xdf91239bde184d5f, every_host: true, from: 0x62f4, to: 0x62fc, words: &[0xBF82_0766] }, // PS_PBR_MATERIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 32960, fnv: 0xdf91239bde184d5f, every_host: true, from: 0x8090, to: 0x80c0, words: &[0xD507_0075, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0EE4_E42D, 0x0EE8_E82D, 0x0EEA_EA2D, 0xBF82_F88F] },
    Code { len: 30208, fnv: 0x79e3c26a0ed6f40d, every_host: true, from: 0x5b98, to: 0x5ba0, words: &[0xBF82_068D] }, // PS_PBR_MATERIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 30208, fnv: 0x79e3c26a0ed6f40d, every_host: true, from: 0x75d0, to: 0x7600, words: &[0xD507_0083, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0F05_0411, 0x0F07_0611, 0xBF82_F968] },
    Code { len: 22080, fnv: 0x8ac79d217069565d, every_host: true, from: 0x47d8, to: 0x47e0, words: &[0xBF82_038D] }, // PS_PBR_MATERIAL_EMISSIVE_42ad1e50
    Code { len: 22080, fnv: 0x8ac79d217069565d, every_host: true, from: 0x5610, to: 0x5640, words: &[0xD507_0064, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EBC_BC11, 0x0EC6_C611, 0x0EC8_C811, 0xBF82_FC68] },
    Code { len: 25408, fnv: 0x2b69b6f2d33a1e02, every_host: true, from: 0x4d28, to: 0x4d30, words: &[0xBF82_0579] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_42ad1e50
    Code { len: 25408, fnv: 0x2b69b6f2d33a1e02, every_host: true, from: 0x6310, to: 0x6340, words: &[0xD507_0067, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC4_C411, 0x0ECC_CC11, 0x0ECE_CE11, 0xBF82_FA7C] },
    Code { len: 39424, fnv: 0xd284f78078e19a6c, every_host: true, from: 0x7398, to: 0x73a0, words: &[0xBF82_098D] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 39424, fnv: 0xd284f78078e19a6c, every_host: true, from: 0x99d0, to: 0x9a00, words: &[0xD507_007C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED8_D811, 0x0EDC_DC11, 0x0EF8_F811, 0xBF82_F668] },
    Code { len: 31808, fnv: 0xc1bd79d0febeacef, every_host: true, from: 0x5f4c, to: 0x5f54, words: &[0xBF82_0730] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 31808, fnv: 0xc1bd79d0febeacef, every_host: true, from: 0x7c10, to: 0x7c40, words: &[0xD507_006F, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ED4_D405, 0x0ED6_D605, 0x0EDE_DE05, 0xBF82_F8C5] },
    Code { len: 29120, fnv: 0x10a194453e30e1be, every_host: true, from: 0x5814, to: 0x581c, words: &[0xBF82_065E] }, // PS_PBR_MATERIAL_EMISSIVE_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 29120, fnv: 0x10a194453e30e1be, every_host: true, from: 0x7190, to: 0x71c0, words: &[0xD507_0071, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EC2_C205, 0x0EDE_DE05, 0x0EE2_E205, 0xBF82_F997] },
    Code { len: 37184, fnv: 0x0107b9e0d8047db2, every_host: true, from: 0x7024, to: 0x702c, words: &[0xBF82_083A] }, // PS_PBR_MATERIAL_EMISSIVE_GLOBAL_GLINTS_27310b67
    Code { len: 37184, fnv: 0x0107b9e0d8047db2, every_host: true, from: 0x9110, to: 0x9140, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EEA_EA11, 0x0EE8_E811, 0xBF82_F7BB] },
    Code { len: 23552, fnv: 0x1c8e5b34b4af6eda, every_host: true, from: 0x4a10, to: 0x4a18, words: &[0xBF82_046F] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_42ad1e50
    Code { len: 23552, fnv: 0x1c8e5b34b4af6eda, every_host: true, from: 0x5bd0, to: 0x5c00, words: &[0xD507_006A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ECC_CC11, 0x0ED4_D411, 0xBF82_FB86] },
    Code { len: 37696, fnv: 0x358a140cbd743e81, every_host: true, from: 0x70c0, to: 0x70c8, words: &[0xBF82_0893] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 37696, fnv: 0x358a140cbd743e81, every_host: true, from: 0x9310, to: 0x9340, words: &[0xD507_0080, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEE_EE11, 0x0EF2_F211, 0x0F01_0011, 0xBF82_F762] },
    Code { len: 29632, fnv: 0x4c8464eef2982587, every_host: true, from: 0x5b38, to: 0x5b40, words: &[0xBF82_0615] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 29632, fnv: 0x4c8464eef2982587, every_host: true, from: 0x7390, to: 0x73c0, words: &[0xD507_0069, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0ECE_CE25, 0x0ED0_D025, 0x0ED2_D225, 0xBF82_F9E0] },
    Code { len: 27264, fnv: 0x9e47c0c2718b297d, every_host: true, from: 0x5510, to: 0x5518, words: &[0xBF82_054F] }, // PS_PBR_MATERIAL_EMISSIVE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 27264, fnv: 0x9e47c0c2718b297d, every_host: true, from: 0x6a50, to: 0x6a80, words: &[0xD507_0079, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EF0_F011, 0x0EF2_F211, 0xBF82_FAA6] },
    Code { len: 28480, fnv: 0xf768e7b0c5606353, every_host: true, from: 0x5a14, to: 0x5a1c, words: &[0xBF82_053E] }, // PS_PBR_MATERIAL_EMISSIVE_UNDERWATER_d91a9f83
    Code { len: 28480, fnv: 0xf768e7b0c5606353, every_host: true, from: 0x6f10, to: 0x6f40, words: &[0xD507_006A, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0ECE_CE05, 0x0ED2_D205, 0x0ED4_D405, 0xBF82_FAB7] },
    Code { len: 25728, fnv: 0xbb9c00a1b5cd87b9, every_host: true, from: 0x52c4, to: 0x52cc, words: &[0xBF82_0462] }, // PS_PBR_MATERIAL_EMISSIVE_WETNESS_eeda3dd7
    Code { len: 25728, fnv: 0xbb9c00a1b5cd87b9, every_host: true, from: 0x6450, to: 0x6480, words: &[0xD507_0077, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0EE2_E205, 0x0EEC_EC05, 0x0EEE_EE05, 0xBF82_FB93] },
    Code { len: 31168, fnv: 0xb64542ad6fd0dcc4, every_host: true, from: 0x6124, to: 0x612c, words: &[0xBF82_061A] }, // PS_PBR_MATERIAL_EYE_42ad1e50
    Code { len: 31168, fnv: 0xb64542ad6fd0dcc4, every_host: true, from: 0x7990, to: 0x79c0, words: &[0xD507_0098, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F2D_2C05, 0x0F2F_2E05, 0x0F31_3005, 0xBF82_F9DB] },
    Code { len: 51328, fnv: 0x29736addc848dc1e, every_host: true, from: 0x95e4, to: 0x95ec, words: &[0xBF82_0C9A] }, // PS_PBR_MATERIAL_EYE_GLOBAL_GLINTS_27310b67
    Code { len: 51328, fnv: 0x29736addc848dc1e, every_host: true, from: 0xc850, to: 0xc880, words: &[0xD507_00BB, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F81_8011, 0x0F7F_7E11, 0x0F77_7611, 0xBF82_F35B] },
    Code { len: 34816, fnv: 0x2f065d63a324bd02, every_host: true, from: 0x67dc, to: 0x67e4, words: &[0xBF82_07FC] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_42ad1e50
    Code { len: 34816, fnv: 0x2f065d63a324bd02, every_host: true, from: 0x87d0, to: 0x8800, words: &[0xD507_009D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F37_3605, 0x0F39_3805, 0x0F3B_3A05, 0xBF82_F7F9] },
    Code { len: 58112, fnv: 0xa2ff11720ee549cd, every_host: true, from: 0xa0f0, to: 0xa0f8, words: &[0xBF82_1077] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 58112, fnv: 0xa2ff11720ee549cd, every_host: true, from: 0xe2d0, to: 0xe300, words: &[0xD507_00C7, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F6D_6C11, 0x0F87_8611, 0x0F8F_8E11, 0xBF82_EF7E] },
    Code { len: 41088, fnv: 0x13392c78652fb334, every_host: true, from: 0x799c, to: 0x79a4, words: &[0xBF82_09AC] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 41088, fnv: 0x13392c78652fb334, every_host: true, from: 0xa050, to: 0xa080, words: &[0xD507_00AE, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0F51_5029, 0x0F5B_5A29, 0x0F5D_5C29, 0xBF82_F649] },
    Code { len: 35136, fnv: 0x0af5913e8a04d5a8, every_host: true, from: 0x6924, to: 0x692c, words: &[0xBF82_07FA] }, // PS_PBR_MATERIAL_EYE_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 35136, fnv: 0x0af5913e8a04d5a8, every_host: true, from: 0x8910, to: 0x8940, words: &[0xD507_009D, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F37_3605, 0x0F39_3805, 0x0F3B_3A05, 0xBF82_F7FB] },
    Code { len: 37504, fnv: 0xf76117ed4220109d, every_host: true, from: 0x731c, to: 0x7324, words: &[0xBF82_07CC] }, // PS_PBR_MATERIAL_EYE_UNDERWATER_d91a9f83
    Code { len: 37504, fnv: 0xf76117ed4220109d, every_host: true, from: 0x9250, to: 0x9280, words: &[0xD507_00A4, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0F3D_3C29, 0x0F41_4029, 0x0F49_4829, 0xBF82_F829] },
    Code { len: 31552, fnv: 0x73ac64b62816c15c, every_host: true, from: 0x627c, to: 0x6284, words: &[0xBF82_0624] }, // PS_PBR_MATERIAL_EYE_WETNESS_eeda3dd7
    Code { len: 31552, fnv: 0x73ac64b62816c15c, every_host: true, from: 0x7b10, to: 0x7b40, words: &[0xD507_0098, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F2D_2C05, 0x0F2F_2E05, 0x0F31_3005, 0xBF82_F9D1] },
    Code { len: 40128, fnv: 0x177d22efd8a88818, every_host: true, from: 0x7380, to: 0x7388, words: &[0xBF82_0A43] }, // PS_PBR_MATERIAL_GLINTS_42ad1e50
    Code { len: 40128, fnv: 0x177d22efd8a88818, every_host: true, from: 0x9c90, to: 0x9cc0, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EDA_DA11, 0x0EE2_E211, 0xBF82_F5B2] },
    Code { len: 40320, fnv: 0x0e134c9ee18b8b6c, every_host: true, from: 0x7428, to: 0x7430, words: &[0xBF82_0A49] }, // PS_PBR_MATERIAL_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 40320, fnv: 0x0e134c9ee18b8b6c, every_host: true, from: 0x9d50, to: 0x9d80, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EDA_DA11, 0x0EE2_E211, 0xBF82_F5AC] },
    Code { len: 46464, fnv: 0x68acbaf4efa9464e, every_host: true, from: 0x8560, to: 0x8568, words: &[0xBF82_0BFB] }, // PS_PBR_MATERIAL_GLINTS_UNDERWATER_d91a9f83
    Code { len: 46464, fnv: 0x68acbaf4efa9464e, every_host: true, from: 0xb550, to: 0xb580, words: &[0xD507_0078, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EE4_E425, 0x0EEE_EE25, 0x0EF0_F025, 0xBF82_F3FA] },
    Code { len: 40384, fnv: 0xb06d0b64a93c6224, every_host: true, from: 0x7460, to: 0x7468, words: &[0xBF82_0A4B] }, // PS_PBR_MATERIAL_GLINTS_WETNESS_eeda3dd7
    Code { len: 40384, fnv: 0xb06d0b64a93c6224, every_host: true, from: 0x9d90, to: 0x9dc0, words: &[0xD507_005C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0EB8_B811, 0xBF82_F5AA] },
    Code { len: 21760, fnv: 0xe1e05e40559b7683, every_host: true, from: 0x4890, to: 0x4898, words: &[0xBF82_030F] }, // PS_PBR_MATERIAL_HAIR_42ad1e50
    Code { len: 21760, fnv: 0xe1e05e40559b7683, every_host: true, from: 0x54d0, to: 0x5500, words: &[0xD507_0078, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EEE_EE11, 0x0ED4_D411, 0xBF82_FCE6] },
    Code { len: 23616, fnv: 0x105fd93d0d443d0a, every_host: true, from: 0x4e50, to: 0x4e58, words: &[0xBF82_036F] }, // PS_PBR_MATERIAL_HAIR_GLOBAL_GLINTS_27310b67
    Code { len: 23616, fnv: 0x105fd93d0d443d0a, every_host: true, from: 0x5c10, to: 0x5c40, words: &[0xD507_0078, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EE8_E811, 0x0ED0_D011, 0xBF82_FC86] },
    Code { len: 28096, fnv: 0xef7e8a8226c89f21, every_host: true, from: 0x5a80, to: 0x5a88, words: &[0xBF82_04C3] }, // PS_PBR_MATERIAL_HAIR_UNDERWATER_d91a9f83
    Code { len: 28096, fnv: 0xef7e8a8226c89f21, every_host: true, from: 0x6d90, to: 0x6dc0, words: &[0xD507_007D, 0x0000_4E24, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EFA_FA25, 0x0EF8_F825, 0x0EF6_F625, 0xBF82_FB32] },
    Code { len: 23616, fnv: 0xc66556ce47f13ac2, every_host: true, from: 0x4e70, to: 0x4e78, words: &[0xBF82_0367] }, // PS_PBR_MATERIAL_HAIR_WETNESS_eeda3dd7
    Code { len: 23616, fnv: 0xc66556ce47f13ac2, every_host: true, from: 0x5c10, to: 0x5c40, words: &[0xD507_0080, 0x0000_2610, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F05_0411, 0x0F07_0611, 0xBF82_FC8E] },
    Code { len: 22272, fnv: 0x4fe51f67b5ead755, every_host: true, from: 0x4348, to: 0x4350, words: &[0xBF82_04E1] }, // PS_PBR_MATERIAL_HAZE_42ad1e50
    Code { len: 22272, fnv: 0x4fe51f67b5ead755, every_host: true, from: 0x56d0, to: 0x5700, words: &[0xD507_0059, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EAE_AE11, 0x0EB0_B011, 0x0EB2_B211, 0xBF82_FB14] },
    Code { len: 25728, fnv: 0x9d5988fdc59f4ada, every_host: true, from: 0x4db0, to: 0x4db8, words: &[0xBF82_05A7] }, // PS_PBR_MATERIAL_HAZE_GLOBAL_GLINTS_27310b67
    Code { len: 25728, fnv: 0x9d5988fdc59f4ada, every_host: true, from: 0x6450, to: 0x6480, words: &[0xD507_006A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC8_C811, 0x0ED2_D211, 0x0ED4_D411, 0xBF82_FA4E] },
    Code { len: 28608, fnv: 0xa2c9b892a387f84d, every_host: true, from: 0x5508, to: 0x5510, words: &[0xBF82_06A1] }, // PS_PBR_MATERIAL_HAZE_UNDERWATER_d91a9f83
    Code { len: 28608, fnv: 0xa2c9b892a387f84d, every_host: true, from: 0x6f90, to: 0x6fc0, words: &[0xD507_0063, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EC0_C025, 0x0EC4_C425, 0x0EC6_C625, 0xBF82_F954] },
    Code { len: 25792, fnv: 0x2c1ca0fa7235c9d4, every_host: true, from: 0x4de0, to: 0x4de8, words: &[0xBF82_05AB] }, // PS_PBR_MATERIAL_HAZE_WETNESS_eeda3dd7
    Code { len: 25792, fnv: 0x2c1ca0fa7235c9d4, every_host: true, from: 0x6490, to: 0x64c0, words: &[0xD507_0064, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC4_C411, 0x0EC6_C611, 0x0EC8_C811, 0xBF82_FA4A] },
    Code { len: 23488, fnv: 0x3049a7540aedeb37, every_host: true, from: 0x4988, to: 0x4990, words: &[0xBF82_0481] }, // PS_PBR_MATERIAL_IRIDESCENCE_42ad1e50
    Code { len: 23488, fnv: 0x3049a7540aedeb37, every_host: true, from: 0x5b90, to: 0x5bc0, words: &[0xD507_0066, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC0_C011, 0x0ECA_CA11, 0x0ECC_CC11, 0xBF82_FB74] },
    Code { len: 40000, fnv: 0x842b24147d469019, every_host: true, from: 0x7364, to: 0x736c, words: &[0xBF82_0A2A] }, // PS_PBR_MATERIAL_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 40000, fnv: 0x842b24147d469019, every_host: true, from: 0x9c10, to: 0x9c40, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF0_F011, 0x0EEE_EE11, 0x0EEC_EC11, 0xBF82_F5CB] },
    Code { len: 29888, fnv: 0x63c7671957ee7d48, every_host: true, from: 0x5ba4, to: 0x5bac, words: &[0xBF82_063A] }, // PS_PBR_MATERIAL_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 29888, fnv: 0x63c7671957ee7d48, every_host: true, from: 0x7490, to: 0x74c0, words: &[0xD507_006A, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ECE_CE2D, 0x0ED2_D22D, 0x0ED4_D42D, 0xBF82_F9BB] },
    Code { len: 28544, fnv: 0x383339d8c512e044, every_host: true, from: 0x5618, to: 0x5620, words: &[0xBF82_064D] }, // PS_PBR_MATERIAL_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 28544, fnv: 0x383339d8c512e044, every_host: true, from: 0x6f50, to: 0x6f80, words: &[0xD507_0078, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE4_E411, 0x0EEE_EE11, 0x0EF0_F011, 0xBF82_F9A8] },
    Code { len: 26432, fnv: 0x9431cc1cea695686, every_host: true, from: 0x5030, to: 0x5038, words: &[0xBF82_05B7] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_42ad1e50
    Code { len: 26432, fnv: 0x9431cc1cea695686, every_host: true, from: 0x6710, to: 0x6740, words: &[0xD507_0068, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECA_CA11, 0x0ECE_CE11, 0x0ED0_D011, 0xBF82_FA3E] },
    Code { len: 41344, fnv: 0x36b9e73c5195dc49, every_host: true, from: 0x77f4, to: 0x77fc, words: &[0xBF82_0A56] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 41344, fnv: 0x36b9e73c5195dc49, every_host: true, from: 0xa150, to: 0xa180, words: &[0xD507_0065, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC6_C611, 0x0EC8_C811, 0x0ECA_CA11, 0xBF82_F59F] },
    Code { len: 32640, fnv: 0x9ce088e47b3b07dc, every_host: true, from: 0x621c, to: 0x6224, words: &[0xBF82_074C] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 32640, fnv: 0x9ce088e47b3b07dc, every_host: true, from: 0x7f50, to: 0x7f80, words: &[0xD507_006A, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ECA_CA2D, 0x0ED2_D22D, 0x0ED4_D42D, 0xBF82_F8A9] },
    Code { len: 30016, fnv: 0x076555ec0e371d6d, every_host: true, from: 0x5af8, to: 0x5b00, words: &[0xBF82_0685] }, // PS_PBR_MATERIAL_RADIAL_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 30016, fnv: 0x076555ec0e371d6d, every_host: true, from: 0x7510, to: 0x7540, words: &[0xD507_007A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE8_E811, 0x0EF2_F211, 0x0EF4_F411, 0xBF82_F970] },
    Code { len: 23040, fnv: 0x25b4d4bfef4c8a0e, every_host: true, from: 0x48a8, to: 0x48b0, words: &[0xBF82_0449] }, // PS_PBR_MATERIAL_RETROREFLECTION_42ad1e50
    Code { len: 23040, fnv: 0x25b4d4bfef4c8a0e, every_host: true, from: 0x59d0, to: 0x5a00, words: &[0xD507_0067, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EC2_C211, 0x0EC6_C611, 0x0ECE_CE11, 0xBF82_FBAC] },
    Code { len: 28224, fnv: 0xd36d6594fa82659a, every_host: true, from: 0x5238, to: 0x5240, words: &[0xBF82_06F5] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_42ad1e50
    Code { len: 28224, fnv: 0xd36d6594fa82659a, every_host: true, from: 0x6e10, to: 0x6e40, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0ED0_D011, 0x0ED8_D811, 0xBF82_F900] },
    Code { len: 42048, fnv: 0xe448211352e9412f, every_host: true, from: 0x7840, to: 0x7848, words: &[0xBF82_0AF3] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_GLOBAL_GLINTS_27310b67
    Code { len: 42048, fnv: 0xe448211352e9412f, every_host: true, from: 0xa410, to: 0xa440, words: &[0xD507_006E, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECE_CE11, 0x0ED6_D611, 0x0EDC_DC11, 0xBF82_F502] },
    Code { len: 34176, fnv: 0x6a7b3e877eec9d51, every_host: true, from: 0x6350, to: 0x6358, words: &[0xBF82_087F] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_UNDERWATER_d91a9f83
    Code { len: 34176, fnv: 0x6a7b3e877eec9d51, every_host: true, from: 0x8550, to: 0x8580, words: &[0xD507_006B, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0ED2_D225, 0x0ED4_D425, 0x0ED6_D625, 0xBF82_F776] },
    Code { len: 31872, fnv: 0xbf9bb20fee2ad7ca, every_host: true, from: 0x5d34, to: 0x5d3c, words: &[0xBF82_07C6] }, // PS_PBR_MATERIAL_RETROREFLECTION_DIFFRACTION_WETNESS_eeda3dd7
    Code { len: 31872, fnv: 0xbf9bb20fee2ad7ca, every_host: true, from: 0x7c50, to: 0x7c80, words: &[0xD507_0073, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECC_CC11, 0x0EE6_E611, 0x0EE2_E211, 0xBF82_F82F] },
    Code { len: 37184, fnv: 0x760f35d42299455c, every_host: true, from: 0x6f88, to: 0x6f90, words: &[0xBF82_0861] }, // PS_PBR_MATERIAL_RETROREFLECTION_GLOBAL_GLINTS_27310b67
    Code { len: 37184, fnv: 0x760f35d42299455c, every_host: true, from: 0x9110, to: 0x9140, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0EE2_E211, 0x0EE8_E811, 0xBF82_F794] },
    Code { len: 29312, fnv: 0xd9b89a60cc19cb48, every_host: true, from: 0x5a80, to: 0x5a88, words: &[0xBF82_05F3] }, // PS_PBR_MATERIAL_RETROREFLECTION_UNDERWATER_d91a9f83
    Code { len: 29312, fnv: 0xd9b89a60cc19cb48, every_host: true, from: 0x7250, to: 0x7280, words: &[0xD507_0066, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EC8_C825, 0x0ECA_CA25, 0x0ECC_CC25, 0xBF82_FA02] },
    Code { len: 26752, fnv: 0xfacd893c75a68203, every_host: true, from: 0x53c0, to: 0x53c8, words: &[0xBF82_0523] }, // PS_PBR_MATERIAL_RETROREFLECTION_WETNESS_eeda3dd7
    Code { len: 26752, fnv: 0xfacd893c75a68203, every_host: true, from: 0x6850, to: 0x6880, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EE6_E611, 0x0EEA_EA11, 0x0EEC_EC11, 0xBF82_FAD2] },
    Code { len: 24384, fnv: 0xc395ce5008da32d6, every_host: true, from: 0x4e08, to: 0x4e10, words: &[0xBF82_0441] }, // PS_PBR_MATERIAL_SHEEN_42ad1e50
    Code { len: 24384, fnv: 0xc395ce5008da32d6, every_host: true, from: 0x5f10, to: 0x5f40, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FBB4] },
    Code { len: 25792, fnv: 0xbbafe403b0f50e4e, every_host: true, from: 0x532c, to: 0x5334, words: &[0xBF82_0458] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_42ad1e50
    Code { len: 25792, fnv: 0xbbafe403b0f50e4e, every_host: true, from: 0x6490, to: 0x64c0, words: &[0xD507_0073, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE6_E611, 0x0EE4_E411, 0xBF82_FB9D] },
    Code { len: 40896, fnv: 0x5341b49c2ce0b7f0, every_host: true, from: 0x7b54, to: 0x7b5c, words: &[0xBF82_090E] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_GLOBAL_GLINTS_27310b67
    Code { len: 40896, fnv: 0x5341b49c2ce0b7f0, every_host: true, from: 0x9f90, to: 0x9fc0, words: &[0xD507_0091, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F27_2611, 0x0F25_2411, 0x0F23_2211, 0xBF82_F6E7] },
    Code { len: 26240, fnv: 0x80a11fa7ebf4deb9, every_host: true, from: 0x5498, to: 0x54a0, words: &[0xBF82_046D] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_42ad1e50
    Code { len: 26240, fnv: 0x80a11fa7ebf4deb9, every_host: true, from: 0x6650, to: 0x6680, words: &[0xD507_0083, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EFA_FA11, 0x0F05_0411, 0x0F07_0611, 0xBF82_FB88] },
    Code { len: 41728, fnv: 0xf81fde28b58871d9, every_host: true, from: 0x7e34, to: 0x7e3c, words: &[0xBF82_0926] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_GLOBAL_GLINTS_27310b67
    Code { len: 41728, fnv: 0xf81fde28b58871d9, every_host: true, from: 0xa2d0, to: 0xa300, words: &[0xD507_0097, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F35_3411, 0x0F33_3211, 0x0F2F_2E11, 0xBF82_F6CF] },
    Code { len: 32512, fnv: 0xbd98ba446515eff4, every_host: true, from: 0x667c, to: 0x6684, words: &[0xBF82_0614] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_UNDERWATER_d91a9f83
    Code { len: 32512, fnv: 0xbd98ba446515eff4, every_host: true, from: 0x7ed0, to: 0x7f00, words: &[0xD507_0089, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0F0D_0C2D, 0x0F11_102D, 0x0F13_122D, 0xBF82_F9E1] },
    Code { len: 29824, fnv: 0x6950430733a5c6ec, every_host: true, from: 0x5f50, to: 0x5f58, words: &[0xBF82_053F] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_SSS_WETNESS_eeda3dd7
    Code { len: 29824, fnv: 0x6950430733a5c6ec, every_host: true, from: 0x7450, to: 0x7480, words: &[0xD507_0096, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F21_2011, 0x0F2B_2A11, 0x0F2D_2C11, 0xBF82_FAB6] },
    Code { len: 31808, fnv: 0xe62539a71d1ba490, every_host: true, from: 0x63fc, to: 0x6404, words: &[0xBF82_0604] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_UNDERWATER_d91a9f83
    Code { len: 31808, fnv: 0xe62539a71d1ba490, every_host: true, from: 0x7c10, to: 0x7c40, words: &[0xD507_0082, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0EFE_FE2D, 0x0F03_022D, 0x0F05_042D, 0xBF82_F9F1] },
    Code { len: 29504, fnv: 0x2fb25a01775b7455, every_host: true, from: 0x5df4, to: 0x5dfc, words: &[0xBF82_0546] }, // PS_PBR_MATERIAL_SHEEN_ANISOTROPY_WETNESS_eeda3dd7
    Code { len: 29504, fnv: 0x2fb25a01775b7455, every_host: true, from: 0x7310, to: 0x7340, words: &[0xD507_0085, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EFE_FE11, 0x0F0B_0A11, 0x0F01_0011, 0xBF82_FAAF] },
    Code { len: 39424, fnv: 0xca464f69d88383f2, every_host: true, from: 0x7624, to: 0x762c, words: &[0xBF82_08EA] }, // PS_PBR_MATERIAL_SHEEN_GLOBAL_GLINTS_27310b67
    Code { len: 39424, fnv: 0xca464f69d88383f2, every_host: true, from: 0x99d0, to: 0x9a00, words: &[0xD507_0079, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED6_D611, 0x0EF2_F211, 0xBF82_F70B] },
    Code { len: 26048, fnv: 0x4e81b3035e5970d6, every_host: true, from: 0x5080, to: 0x5088, words: &[0xBF82_0543] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_42ad1e50
    Code { len: 26048, fnv: 0x4e81b3035e5970d6, every_host: true, from: 0x6590, to: 0x65c0, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ECE_CE11, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FAB2] },
    Code { len: 41152, fnv: 0xe948b799550ff7f2, every_host: true, from: 0x78cc, to: 0x78d4, words: &[0xBF82_09F0] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_GLOBAL_GLINTS_27310b67
    Code { len: 41152, fnv: 0xe948b799550ff7f2, every_host: true, from: 0xa090, to: 0xa0c0, words: &[0xD507_007C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED4_D411, 0x0EF8_F811, 0xBF82_F605] },
    Code { len: 32256, fnv: 0x80be1bff5c1fd7a4, every_host: true, from: 0x61bc, to: 0x61c4, words: &[0xBF82_0704] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_UNDERWATER_d91a9f83
    Code { len: 32256, fnv: 0x80be1bff5c1fd7a4, every_host: true, from: 0x7dd0, to: 0x7e00, words: &[0xD507_006E, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ED2_D22D, 0x0EDA_DA2D, 0x0EDC_DC2D, 0xBF82_F8F1] },
    Code { len: 29696, fnv: 0xac7cb81a1c3a3948, every_host: true, from: 0x5b28, to: 0x5b30, words: &[0xBF82_0629] }, // PS_PBR_MATERIAL_SHEEN_IRIDESCENCE_WETNESS_eeda3dd7
    Code { len: 29696, fnv: 0xac7cb81a1c3a3948, every_host: true, from: 0x73d0, to: 0x7400, words: &[0xD507_007F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EEC_EC11, 0x0EFC_FC11, 0x0EFE_FE11, 0xBF82_F9CC] },
    Code { len: 30464, fnv: 0x1270e7fbfe5c3e29, every_host: true, from: 0x5f34, to: 0x5f3c, words: &[0xBF82_05E6] }, // PS_PBR_MATERIAL_SHEEN_UNDERWATER_d91a9f83
    Code { len: 30464, fnv: 0x1270e7fbfe5c3e29, every_host: true, from: 0x76d0, to: 0x7700, words: &[0xD507_006F, 0x0000_5E2E, 0x84AD_2E2D, 0x802D_FF2D, 0x0100_0000, 0xBF08_2D2C, 0x852D_F2FF, 0x3ECC_CCCD, 0x0ED4_D42D, 0x0EDC_DC2D, 0x0EDE_DE2D, 0xBF82_FA0F] },
    Code { len: 28160, fnv: 0x47bcf1a10696291f, every_host: true, from: 0x590c, to: 0x5914, words: &[0xBF82_0530] }, // PS_PBR_MATERIAL_SHEEN_WETNESS_eeda3dd7
    Code { len: 28160, fnv: 0x47bcf1a10696291f, every_host: true, from: 0x6dd0, to: 0x6e00, words: &[0xD507_0074, 0x0000_2611, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE8_E811, 0x0EDE_DE11, 0xBF82_FAC5] },
    Code { len: 25408, fnv: 0x94d28a6754ef08c3, every_host: true, from: 0x5348, to: 0x5350, words: &[0xBF82_03F1] }, // PS_PBR_MATERIAL_SKIN_42ad1e50
    Code { len: 25408, fnv: 0x94d28a6754ef08c3, every_host: true, from: 0x6310, to: 0x6340, words: &[0xD507_0077, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EEC_EC11, 0x0EEE_EE11, 0xBF82_FC04] },
    Code { len: 28864, fnv: 0xd9aa69a4c8ab8898, every_host: true, from: 0x5d60, to: 0x5d68, words: &[0xBF82_04CB] }, // PS_PBR_MATERIAL_SKIN_GLOBAL_GLINTS_27310b67
    Code { len: 28864, fnv: 0xd9aa69a4c8ab8898, every_host: true, from: 0x7090, to: 0x70c0, words: &[0xD507_0086, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0F01_0011, 0x0F0B_0A11, 0x0F0D_0C11, 0xBF82_FB2A] },
    Code { len: 31744, fnv: 0x64091e46379b2f7d, every_host: true, from: 0x6548, to: 0x6550, words: &[0xBF82_05A1] }, // PS_PBR_MATERIAL_SKIN_UNDERWATER_d91a9f83
    Code { len: 31744, fnv: 0x64091e46379b2f7d, every_host: true, from: 0x7bd0, to: 0x7c00, words: &[0xD507_0077, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EEA_EA29, 0x0EEC_EC29, 0x0EEE_EE29, 0xBF82_FA54] },
    Code { len: 28992, fnv: 0x7d192e0836f775fc, every_host: true, from: 0x5df4, to: 0x5dfc, words: &[0xBF82_04C6] }, // PS_PBR_MATERIAL_SKIN_WETNESS_eeda3dd7
    Code { len: 28992, fnv: 0x7d192e0836f775fc, every_host: true, from: 0x7110, to: 0x7140, words: &[0xD507_0087, 0x0000_0E06, 0x8485_0605, 0x8005_FF05, 0x0100_0000, 0xBF08_0504, 0x8505_F2FF, 0x3ECC_CCCD, 0x0F09_0805, 0x0F0D_0C05, 0x0F0F_0E05, 0xBF82_FB2F] },
    Code { len: 20352, fnv: 0x4d0e7a7b58eb2120, every_host: true, from: 0x4208, to: 0x4210, words: &[0xBF82_0351] }, // PS_PBR_MATERIAL_STANDARD_42ad1e50
    Code { len: 20352, fnv: 0x4d0e7a7b58eb2120, every_host: true, from: 0x4f50, to: 0x4f80, words: &[0xD507_005A, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EA8_A811, 0x0EAC_AC11, 0x0EB4_B411, 0xBF82_FCA4] },
    Code { len: 34560, fnv: 0xe05a45d589190e1e, every_host: true, from: 0x6928, to: 0x6930, words: &[0xBF82_0769] }, // PS_PBR_MATERIAL_STANDARD_GLOBAL_GLINTS_27310b67
    Code { len: 34560, fnv: 0xe05a45d589190e1e, every_host: true, from: 0x86d0, to: 0x8700, words: &[0xD507_0074, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED6_D611, 0x0EE6_E611, 0x0EE8_E811, 0xBF82_F88C] },
    Code { len: 26560, fnv: 0x92c158a0fee62cab, every_host: true, from: 0x5388, to: 0x5390, words: &[0xBF82_0501] }, // PS_PBR_MATERIAL_STANDARD_UNDERWATER_d91a9f83
    Code { len: 26560, fnv: 0x92c158a0fee62cab, every_host: true, from: 0x6790, to: 0x67c0, words: &[0xD507_005D, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EB0_B025, 0x0EB2_B225, 0x0EBA_BA25, 0xBF82_FAF4] },
    Code { len: 24064, fnv: 0xa2f5f45ce2adbbc4, every_host: true, from: 0x4d48, to: 0x4d50, words: &[0xBF82_0421] }, // PS_PBR_MATERIAL_STANDARD_WETNESS_eeda3dd7
    Code { len: 24064, fnv: 0xa2f5f45ce2adbbc4, every_host: true, from: 0x5dd0, to: 0x5e00, words: &[0xD507_006D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0ED0_D011, 0x0ED8_D811, 0x0EDA_DA11, 0xBF82_FBD4] },
    Code { len: 41024, fnv: 0xc069974734bcd39e, every_host: true, from: 0x75c4, to: 0x75cc, words: &[0xBF82_0A92] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_42ad1e50
    Code { len: 41024, fnv: 0xc069974734bcd39e, every_host: true, from: 0xa010, to: 0xa040, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EDA_DA11, 0x0ED8_D811, 0xBF82_F563] },
    Code { len: 41152, fnv: 0xc937aaa4c09c1df7, every_host: true, from: 0x7664, to: 0x766c, words: &[0xBF82_0A8A] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_GLOBAL_GLINTS_27310b67
    Code { len: 41152, fnv: 0xc937aaa4c09c1df7, every_host: true, from: 0xa090, to: 0xa0c0, words: &[0xD507_006C, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EDA_DA11, 0x0ED8_D811, 0xBF82_F56B] },
    Code { len: 42240, fnv: 0x9c1f18a2ff497871, every_host: true, from: 0x79fc, to: 0x7a04, words: &[0xBF82_0AB4] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_42ad1e50
    Code { len: 42240, fnv: 0x9c1f18a2ff497871, every_host: true, from: 0xa4d0, to: 0xa500, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0ED6_D611, 0xBF82_F541] },
    Code { len: 42432, fnv: 0x78dc7c55094bee9b, every_host: true, from: 0x7a8c, to: 0x7a94, words: &[0xBF82_0AC0] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 42432, fnv: 0x78dc7c55094bee9b, every_host: true, from: 0xa590, to: 0xa5c0, words: &[0xD507_006B, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EB6_B611, 0x0ED6_D611, 0xBF82_F535] },
    Code { len: 48704, fnv: 0xbd0bc797af83bed1, every_host: true, from: 0x8c14, to: 0x8c1c, words: &[0xBF82_0C7E] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 48704, fnv: 0xbd0bc797af83bed1, every_host: true, from: 0xbe10, to: 0xbe40, words: &[0xD507_0074, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EFC_FC29, 0x0EFA_FA29, 0x0EE8_E829, 0xBF82_F377] },
    Code { len: 42752, fnv: 0xc73b201c68f07d6f, every_host: true, from: 0x7b9c, to: 0x7ba4, words: &[0xBF82_0ACC] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 42752, fnv: 0xc73b201c68f07d6f, every_host: true, from: 0xa6d0, to: 0xa700, words: &[0xD507_0076, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EF4_F411, 0x0EF2_F211, 0x0EEC_EC11, 0xBF82_F529] },
    Code { len: 47104, fnv: 0xbacee20fdde43bb1, every_host: true, from: 0x86dc, to: 0x86e4, words: &[0xBF82_0C3C] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_UNDERWATER_d91a9f83
    Code { len: 47104, fnv: 0xbacee20fdde43bb1, every_host: true, from: 0xb7d0, to: 0xb800, words: &[0xD507_005C, 0x0000_4E26, 0x84A5_2625, 0x8025_FF25, 0x0100_0000, 0xBF08_2524, 0x8525_F2FF, 0x3ECC_CCCD, 0x0EB4_B425, 0x0EB6_B625, 0x0EB8_B825, 0xBF82_F3B9] },
    Code { len: 41280, fnv: 0xd70ab536454d5225, every_host: true, from: 0x76cc, to: 0x76d4, words: &[0xBF82_0A90] }, // PS_PBR_MATERIAL_TERRAIN_GLINTS_WETNESS_eeda3dd7
    Code { len: 41280, fnv: 0xd70ab536454d5225, every_host: true, from: 0xa110, to: 0xa140, words: &[0xD507_005D, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB8_B811, 0x0EBC_BC11, 0x0EBA_BA11, 0xBF82_F565] },
    Code { len: 21632, fnv: 0xd3b5b8bdc288ebaa, every_host: true, from: 0x4640, to: 0x4648, words: &[0xBF82_0383] }, // PS_PBR_MATERIAL_TRANSLUCENCY_42ad1e50
    Code { len: 21632, fnv: 0xd3b5b8bdc288ebaa, every_host: true, from: 0x5450, to: 0x5480, words: &[0xD507_005F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB8_B811, 0x0EBC_BC11, 0x0EBE_BE11, 0xBF82_FC72] },
    Code { len: 35840, fnv: 0x03af72de8495ec5d, every_host: true, from: 0x6d48, to: 0x6d50, words: &[0xBF82_07A1] }, // PS_PBR_MATERIAL_TRANSLUCENCY_GLOBAL_GLINTS_27310b67
    Code { len: 35840, fnv: 0x03af72de8495ec5d, every_host: true, from: 0x8bd0, to: 0x8c00, words: &[0xD507_006F, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EB4_B411, 0x0EC6_C611, 0x0EDE_DE11, 0xBF82_F854] },
    Code { len: 27904, fnv: 0xe1e5b920576d194a, every_host: true, from: 0x5800, to: 0x5808, words: &[0xBF82_0533] }, // PS_PBR_MATERIAL_TRANSLUCENCY_UNDERWATER_d91a9f83
    Code { len: 27904, fnv: 0xe1e5b920576d194a, every_host: true, from: 0x6cd0, to: 0x6d00, words: &[0xD507_0068, 0x0000_562A, 0x84A9_2A29, 0x8029_FF29, 0x0100_0000, 0xBF08_2928, 0x8529_F2FF, 0x3ECC_CCCD, 0x0EC4_C429, 0x0ECE_CE29, 0x0ED0_D029, 0xBF82_FAC2] },
    Code { len: 25344, fnv: 0x4fb7e79d190ba555, every_host: true, from: 0x5140, to: 0x5148, words: &[0xBF82_0463] }, // PS_PBR_MATERIAL_TRANSLUCENCY_WETNESS_eeda3dd7
    Code { len: 25344, fnv: 0x4fb7e79d190ba555, every_host: true, from: 0x62d0, to: 0x6300, words: &[0xD507_0071, 0x0000_2612, 0x8491_1211, 0x8011_FF11, 0x0100_0000, 0xBF08_1110, 0x8511_F2FF, 0x3ECC_CCCD, 0x0EDC_DC11, 0x0EE0_E011, 0x0EE2_E211, 0xBF82_FB92] },
    // PS_CalculateExposure: its bound on brightening (the larger of s24, s25, in EV) up by its
    // span, at most half an EV (1 EV opened so far that a lit door turned to was white, and the
    // picture pumped). Out of the sun into a covered lane or garage the picture was black
    // while the title's exposure sat at that bound; without rays there is less light in the
    // shade to open on. A span of none (an exposure held, as in cutscenes) stays held, and
    // the bound on darkening is the title's, so the sun is as it was.
    Code { len: 1088, fnv: 0xe73514550bed8f45, every_host: true, from: 0x1cc, to: 0x1d4, words: &[0xBF82_0078, 0xBF80_0000] }, // s_branch to the padding
    Code { len: 1088, fnv: 0xe73514550bed8f45, every_host: true, from: 0x3b0, to: 0x3d8, words: &[0xD510_0007, 0x0000_3218, 0xD50F_0008, 0x0000_3218, 0x0812_1107, 0x1E12_12F0, 0x060E_1307, 0xD557_0006, 0x041E_1103, 0xBF82_FF7F] }, // v_max_f32 v7, s24, s25; v_min_f32 v8, s24, s25; v9 = min(v7 - v8, 1.0); v7 += v9; v_med3_f32 v6, v3, v8, v7; s_branch back
    Code { len: 1088, fnv: 0xe73514550bed8f45, every_host: true, from: 0x204, to: 0x20c, words: &[0xD557_0000, 0x041E_1100] }, // v_med3_f32 v0, v0, v8, v7
    Code { len: 1088, fnv: 0xe73514550bed8f45, every_host: true, from: 0x298, to: 0x2a0, words: &[0xD557_000A, 0x041E_1104] }, // v_med3_f32 v10, v4, v8, v7
    // CS_Sharpen, PS_Sharpen: the title's sharpening, the picture plus a multiple of
    // (4 x the pixel - its four neighbours), with no bound but 0. Where a dark figure stands
    // before a bright wall its edge pixel came out black, a line FSR then doubled: the dark
    // outline round Jason. Each channel is now held between the least and the most of the five
    // (as AMD's RCAS holds it), so a texture is as sharp and a silhouette has no ring.
    // Per channel: T = fma(c, 4, -l) - u - r - d; mn, mx of the five; out = med3(fma(s, T, c), mn, mx).
    Code { len: 576, fnv: 0xdd3edbb2d2dd42cc, every_host: true, from: 0x12c, to: 0x184, words: &[0xBF8C_C07F, 0xD54B_0005, 0x843D_ED15, 0x080A_2105, 0x080A_0105, 0x080A_0305, 0xD551_0007, 0x0402_210F, 0xD551_0007, 0x0456_0307, 0xD554_0008, 0x0402_210F, 0xD554_0008, 0x0456_0308, 0xD54B_0005, 0x0456_0A08, 0xD557_0000, 0x0422_0F05, 0xBF82_0009, 0xBF80_0000, 0xBF80_0000, 0xBF80_0000] }, // CS_Sharpen
    Code { len: 576, fnv: 0xdd3edbb2d2dd42cc, every_host: true, from: 0x19c, to: 0x228, words: &[0xD54B_0005, 0x8439_ED14, 0x080A_2505, 0x080A_1305, 0x080A_1505, 0xD551_0007, 0x0426_250E, 0xD551_0007, 0x0452_1507, 0xD554_0008, 0x0426_250E, 0xD554_0008, 0x0452_1508, 0xD54B_0005, 0x0452_0A08, 0xD557_0001, 0x0422_0F05, 0xD54B_0005, 0x8435_ED13, 0x080A_2305, 0x080A_1705, 0x080A_1905, 0xD551_0007, 0x042E_230D, 0xD551_0007, 0x044E_1907, 0xD554_0008, 0x042E_230D, 0xD554_0008, 0x044E_1908, 0xD54B_0005, 0x044E_0A08, 0xD557_0004, 0x0422_0F05, 0xBF82_FFD7] }, // CS_Sharpen
    Code { len: 512, fnv: 0xf85a8f086b5db826, every_host: true, from: 0xdc, to: 0x128, words: &[0xBF8C_3F70, 0xD54B_0010, 0x8421_ED02, 0x0820_1710, 0x0820_0B10, 0x0820_1D10, 0xD551_0011, 0x0416_1708, 0xD551_0011, 0x040A_1D11, 0xD554_0012, 0x0416_1708, 0xD554_0012, 0x040A_1D12, 0xD54B_0010, 0x040A_210F, 0xD557_0002, 0x044A_2310, 0xBF82_000B] }, // PS_Sharpen
    Code { len: 512, fnv: 0xf85a8f086b5db826, every_host: true, from: 0x154, to: 0x1e0, words: &[0xD54B_0010, 0x841D_ED01, 0x0820_1510, 0x0820_0910, 0x0820_1B10, 0xD551_0011, 0x0412_1507, 0xD551_0011, 0x0406_1B11, 0xD554_0012, 0x0412_1507, 0xD554_0012, 0x0406_1B12, 0xD54B_0010, 0x0406_210F, 0xD557_0001, 0x044A_2310, 0xD54B_0010, 0x8419_ED00, 0x0820_1310, 0x0820_0710, 0x0820_1910, 0xD551_0011, 0x040E_1306, 0xD551_0011, 0x0402_1911, 0xD554_0012, 0x040E_1306, 0xD554_0012, 0x0402_1912, 0xD54B_0010, 0x0402_210F, 0xD557_0000, 0x044A_2310, 0xBF82_FFD2] }, // PS_Sharpen
]
}
