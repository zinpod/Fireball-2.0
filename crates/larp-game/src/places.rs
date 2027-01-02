//! Places in the title's code that are changed or asked at a few of its own points (`apps/larp`
//! `title_fixes`), by build. Offsets are for one exact executable. The title's code is named by its
//! length and hash ([`Code`]): none of its bytes are here.

use larp_core::title_code::{Code, call_bytes};

/// A function of the title, or a piece of one.
#[derive(Debug, Clone, Copy)]
pub struct Function {
    /// Its offset in the image.
    pub rva: usize,
    /// Its first whole instructions. Where it is detoured: five bytes or more, none of them a
    /// relative branch, a branch's target or relative to the instruction's place.
    pub entry: Code,
}

impl Function {
    /// The bytes at its place in the image mapped at `base`, if they are the ones expected.
    ///
    /// # Safety
    /// The image is mapped at `base` and the function lies inside it.
    pub unsafe fn read(&self, base: usize) -> Option<Vec<u8>> {
        // SAFETY: this function's contract.
        unsafe { self.entry.read(base + self.rva) }
    }

    /// Whether the code at its place in the image mapped at `base` is the one expected.
    ///
    /// # Safety
    /// As [`Function::read`].
    pub unsafe fn stands(&self, base: usize) -> bool {
        // SAFETY: this function's contract.
        unsafe { self.read(base) }.is_some()
    }
}

/// An instruction or a few rewritten in place: the code there (`old`), the bytes written over it
/// (`to`, from its byte `at` on) and what it then is (`new`, the same length).
#[derive(Debug, Clone, Copy)]
pub struct Load {
    pub rva: usize,
    pub old: Code,
    pub at: usize,
    pub to: &'static [u8],
    pub new: Code,
}

/// A direct call, by where it is and what it calls.
#[derive(Debug, Clone, Copy)]
pub struct CallSite {
    pub rva: usize,
    pub target: usize,
}

impl CallSite {
    /// Its five bytes.
    pub const fn bytes(&self) -> [u8; 5] {
        call_bytes(self.rva, self.target)
    }

    /// Whether that call is at its place in the image mapped at `base`.
    ///
    /// # Safety
    /// The image is mapped at `base` and the call lies inside it.
    pub unsafe fn stands(&self, base: usize) -> bool {
        // SAFETY: this function's contract.
        unsafe { std::slice::from_raw_parts((base + self.rva) as *const u8, 5) == self.bytes() }
    }
}

/// What the title does for its rays alone, in parts that can each be left to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RayWork {
    /// The light kept in the world's probes.
    World,
    /// The probes of the picture.
    Picture,
    /// The lamps by tile.
    Lamps,
    /// The traced shadows of the sun.
    Sun,
    /// The reflections' dispatches for each material.
    Reflections,
}

impl RayWork {
    pub const ALL: [RayWork; 5] =
        [RayWork::World, RayWork::Picture, RayWork::Lamps, RayWork::Sun, RayWork::Reflections];

    /// Its word in the settings and the log.
    pub const fn word(self) -> &'static str {
        match self {
            RayWork::World => "world",
            RayWork::Picture => "picture",
            RayWork::Lamps => "lamps",
            RayWork::Sun => "sun",
            RayWork::Reflections => "reflections",
        }
    }
}

/// Where the title asks itself whether it traces rays, for what is of no use where they find
/// nothing (`no_rays.rs`). It has a way of its own for "no" at each of them: it takes it while
/// there is nothing to trace, in its menus and as a world loads.
#[derive(Debug, Clone, Copy)]
pub struct NoRays {
    /// The question: `(scene)`, whether that scene has a structure to trace in `al`.
    pub asked: Function,
    /// Its calls that get "no", five bytes each.
    pub calls: &'static [(RayWork, &'static [usize])],
    /// The branches that go around a dispatch for every material the title has: the way they take
    /// where it has none.
    pub around: &'static [(RayWork, Load)],
}

/// Two steps of the title's graph of a frame's simulation that do not wait for each other: one places people in the world,
/// one clears it (`world_clear.rs`). (Only `asks` is changed; the rest is compared.)
#[derive(Debug, Clone, Copy)]
pub struct WorldClear {
    /// Where the function that makes the graph puts the placing's step in its frame, and the call behind it.
    pub placing: Function,
    /// How far up its frame that is.
    pub kept: u32,
    /// The making of the clearing's step, up to the load behind [`Self::asks`].
    pub clearing: Function,
    /// The call that asks for the step just made: of `current`.
    pub asks: CallSite,
    /// `(step, 1)`: the step on top of the stack waits for this one too.
    pub waits_for: Function,
    /// `() -> step`: the one on top of the stack.
    pub current: Function,
}

/// The pool of what the title's streaming knows of each texture, made once, of a fixed count (`texture_room.rs`). The title stops itself where a take finds it empty (`+0x3E425DA`).
#[derive(Debug, Clone, Copy)]
pub struct TexturePool {
    /// The one call of what makes it: `(pool, count, bytes of a record)`.
    pub made: CallSite,
    /// The records the title asks for, and the most there can be: an index is 16 bits, the highest few are marks, and the
    /// table made after it from the same count is `table_more` longer.
    pub stock: u32,
    pub most: u32,
    pub table_more: u32,
    /// Where that table's length is worked out: `table_more`, then the pool's own count added to it.
    pub table_made: usize,
}

/// The title's request to clear its light cache (`light_cache.rs`).
#[derive(Debug, Clone, Copy)]
pub struct LightCache {
    /// `mov byte [flag], 1`, the request: it writes the byte behind the flag instead, which says that the last frame had a
    /// loading screen.
    pub asks: Load,
    /// `cmp [that byte], bl`, by which each frame's preparation decides whether the cache is cleared. It is only compared.
    pub decides: Function,
}

/// A global of the title that holds a pointer, and an instruction that loads it: a `mov` of seven bytes, the distance to the
/// global from its fourth on. It is compared before the global is read.
#[derive(Debug, Clone, Copy)]
pub struct Loaded {
    pub at: usize,
    pub by: usize,
}

impl Loaded {
    /// Where the distance is in the image, and what it is.
    pub const fn distance(&self) -> (usize, [u8; 4]) {
        (self.by + 3, (self.at.wrapping_sub(self.by + 7) as u32).to_le_bytes())
    }
}

/// Two questions of the title as what was fixed to an object that broke goes over to its other half (`broken_halves.rs`).
#[derive(Debug, Clone, Copy)]
pub struct BrokenHalves {
    /// `(skeleton, number, out) -> record` of the first half: the bone a thing is fixed to. The one call of it.
    pub bone: CallSite,
    /// The function, whole.
    pub bone_code: Function,
    /// `(skeleton, out, name)` of the other half: the bone of that name.
    pub named: CallSite,
    pub named_code: Function,
    /// `(part, object, number, kind) -> made`: what moves one part of an object, by the bone of the same number. The one
    /// call of it; its caller takes "not made" for an answer.
    pub part: CallSite,
    pub part_code: Function,
    /// `(the object's, its own) -> skeleton`, as `part` asks for it.
    pub skeleton: Function,
    /// Other calls of `bone` with a number nobody compared with how many there are, whose callers have no word for "none".
    pub unsure: &'static [usize],
    /// Those whose callers have one: a bone without a name, or with nothing below it.
    pub unsure_or_none: &'static [usize],
    /// `(skeleton, number)`, no result: something is noted for a bone of the other half, by the number its name has in the
    /// first one.
    pub noted: CallSite,
    /// `(skeleton, 1, (table, its length), who has the list, 0)`: the places of all bones go into a table on the stack, one for
    /// each. The caller then reads it by the numbers in the list, which nobody compared with the length.
    pub places: CallSite,
}

/// A hit nobody survives, and the part of an object it needs without a look at whether it is there (`missing_part.rs`).
#[derive(Debug, Clone, Copy)]
pub struct MissingPart {
    /// `(object, flag, hit)`, no result.
    pub hit: Function,
    /// `(what was kept for it)`, no result: work put off, which looks for the part itself and then calls `hit`.
    pub put_off: Function,
    /// `(number) -> part`, or null; whole.
    pub part: Function,
    /// Asks for a part to be made: `(maker, object, kind, part, 1, 1, 1, 1, 5)`, no result.
    pub ask: Function,
    /// The pointer to the maker, as `hit` loads it.
    pub maker: Loaded,
}

/// The far corners of the view from which the title finds the area it keeps objects in full detail in
/// (`near_detail.rs`).
#[derive(Debug, Clone, Copy)]
pub struct ViewCorners {
    /// `(view, x, y, near, far)`: where a point of the screen, in pixels, lies in the world on the view's near
    /// and far planes, a point of four `f32` each. The whole function, a leaf; compared, not changed.
    pub corner: Function,
    /// The calls for that area: four of a view with a lens, then four of one without.
    pub calls: [CallSite; 8],
}

impl ViewCorners {
    /// In a view, three matrices of 16 `f32`, for points written as rows: the world as the camera sees it, the lens,
    /// and the picture's place in pixels.
    pub const CAMERA: usize = 0x40;
    pub const LENS: usize = 0x80;
    pub const SCREEN: usize = 0x200;
}

/// What lets go of what a vehicle's wheels touch (`wheel_contacts.rs`).
#[derive(Debug, Clone, Copy)]
pub struct WheelContacts {
    /// `(wheels)`, no result.
    pub let_go: Function,
    /// What follows its entry: the object is read at 0xC0 of the wheels, and "none" written there.
    pub reads: Function,
    /// How the object is ended: `(object, 1)` of the second function in its table.
    pub ends: Function,
}

/// The steps by which the title moves its view in a pixel from frame to frame (`jitter_steps.rs`).
#[derive(Debug, Clone, Copy)]
pub struct JitterSteps {
    /// Across, then down: two `f32`, which others may read too. Compared, not changed.
    pub steps: Function,
    /// The loads of each where the move is worked out. Their last four bytes are the distance to it.
    pub loads: [Function; 2],
}

/// Where the title works out how far a drawable moved since the last frame (`drawn_beside.rs`).
#[derive(Debug, Clone, Copy)]
pub struct DrawnBeside {
    /// `vmovdqa xmm0, [rbx+70h]`: the object's place now. (`rdi`: the drawable.)
    pub place: Function,
    /// What follows: it writes `rax`, `rcx` and the flags before anything reads them.
    pub behind: Function,
    /// `call [rax+0B8h]`: the drawable's matrix in the last frame.
    pub asks: Function,
    /// What answers that for the kind with a matrix of its own: the last frame's from +1E0h on. (This frame's is from +160h
    /// on, its place at +190h.)
    pub own: Function,
}

/// The places of one build.
#[derive(Debug, Clone, Copy)]
pub struct Places {
    /// BLAKE3 of the original executable, hex.
    pub blake3: &'static str,
    pub no_rays: NoRays,
    pub light_cache: LightCache,
    pub texture_pool: TexturePool,
    /// The store of how far a thing moved since the last frame, `mov [rdi+0F4h], eax` (`first_move.rs`).
    pub way_stored: Function,
    pub view_corners: ViewCorners,
    pub jitter_steps: JitterSteps,
    pub drawn_beside: DrawnBeside,
    /// The jump past the limit of the console's profile on the layers of the sun's shadows (`sun_shadow_far.rs`).
    pub sun_shadow_layers: Load,
    pub world_clear: WorldClear,
    pub broken_halves: BrokenHalves,
    pub wheel_contacts: WheelContacts,
    pub missing_part: MissingPart,
}

/// Series X 1.0.2.1.
const PLACES: &[Places] = &[Places {
    blake3: "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93",
    no_rays: NoRays {
        // mov edx, ecx; mov rcx, [the scenes]: up to that place.
        asked: Function { rva: 0x4FD_8550, entry: Code::new(7, 0x3099_e630_ecc5_f211) },
        // Not 0x358_4193, that of the light measured at a few places: nobody writes it with "no", and
        // it is read all the same (a phone's screen has its brightness from there).
        calls: &[
            (
                RayWork::World,
                &[
                    0x0AD_5717, 0x202_FA3F, 0x27F_D0C, 0x357_4686, 0x357_502F, 0x357_5D36, 0x357_995D, 0x357_9CCD,
                    0x357_A9A8, 0x357_AF80, 0x357_B9B2, 0x358_0E33, 0x358_192E, 0x358_20E7, 0x358_2BD0, 0x358_320F,
                ],
            ),
            (RayWork::Picture, &[0x356_7DD6, 0x356_8393, 0x356_B770, 0x356_B8D3, 0x356_C0C4, 0x356_F381]),
            (RayWork::Lamps, &[0x16C_9518]),
            (RayWork::Sun, &[0x06B_6EC3, 0x06B_6ED0, 0x537_5000]),
        ],
        around: &[
            // jne [each material] at the probes of the picture: never taken.
            (
                RayWork::Picture,
                Load {
                    rva: 0x356_C296,
                    old: Code::new(6, 0x4028_dddb_cd5e_092f),
                    at: 0,
                    to: &[0x66, 0x0F, 0x1F, 0x44, 0x00, 0x00],
                    new: Code::new(6, 0x72a1_0a54_d20f_0021),
                },
            ),
            // je [past them] at the reflections: always taken.
            (
                RayWork::Reflections,
                Load {
                    rva: 0x359_4F13,
                    old: Code::new(6, 0xbb77_b299_4365_a8fc),
                    at: 0,
                    to: &[0x90, 0xE9],
                    new: Code::new(6, 0x5492_4f9a_ffce_d398),
                },
            ),
        ],
    },
    light_cache: LightCache {
        asks: Load { rva: 0x570_97D1, old: Code::new(7, 0x2c37_9464_c069_6781), at: 2, to: &[0x01], new: Code::new(7, 0x7bb7_3532_1d9d_e0ea) },
        decides: Function { rva: 0x22_CCDE, entry: Code::new(6, 0x889c_87ab_40a7_9a60) },
    },
    texture_pool: TexturePool {
        made: CallSite { rva: 0x5DC_1061, target: 0x5B5_5A90 },
        stock: 40_000,
        most: 60_000,
        table_more: 4_096,
        table_made: 0x1D4_B850,
    },
    way_stored: Function { rva: 0x8_FBD8, entry: Code::new(6, 0xf436_f8a6_1824_9ffd) },
    view_corners: ViewCorners {
        corner: Function { rva: 0x55C_A220, entry: Code::new(964, 0x50f0_f85c_1e64_7a6c) },
        calls: [
            CallSite { rva: 0xA1_C6C9, target: 0x55C_A220 },
            CallSite { rva: 0xA1_C6E6, target: 0x55C_A220 },
            CallSite { rva: 0xA1_C703, target: 0x55C_A220 },
            CallSite { rva: 0xA1_C720, target: 0x55C_A220 },
            CallSite { rva: 0xA1_C8AB, target: 0x55C_A220 },
            CallSite { rva: 0xA1_C8CD, target: 0x55C_A220 },
            CallSite { rva: 0xA1_C8EF, target: 0x55C_A220 },
            CallSite { rva: 0xA1_C914, target: 0x55C_A220 },
        ],
    },
    jitter_steps: JitterSteps {
        steps: Function { rva: 0x616_3760, entry: Code::new(8, 0xc085_05e6_181c_d79b) },
        loads: [
            Function { rva: 0x28E_F59B, entry: Code::new(8, 0x6d83_7238_aae4_18bd) },
            Function { rva: 0x28E_F5A8, entry: Code::new(9, 0xc0ae_9e01_02bd_8ce2) },
        ],
    },
    drawn_beside: DrawnBeside {
        place: Function { rva: 0x8_FAA3, entry: Code::new(5, 0xa367_2e93_40b0_8aa7) },
        behind: Function { rva: 0x8_FAA8, entry: Code::new(22, 0x60bf_3c9b_7f6e_e6b1) },
        asks: Function { rva: 0x8_FAD5, entry: Code::new(6, 0xf318_f8fa_790a_0b42) },
        own: Function { rva: 0x55B_F750, entry: Code::new(16, 0xf914_c6d5_a3b4_105c) },
    },
    // jne +1Eh becomes jmp +1Eh.
    sun_shadow_layers: Load {
        rva: 0x98_0666,
        old: Code::new(2, 0x08c4_a807_b567_946a),
        at: 0,
        to: &[0xEB],
        new: Code::new(2, 0x0a70_e807_b6d3_76fc),
    },
    world_clear: WorldClear {
        placing: Function { rva: 0x2E1_DB5F, entry: Code::new(10, 0x20c4_c967_7540_d595) },
        kept: 0x50,
        clearing: Function { rva: 0x2E1_DCFB, entry: Code::new(69, 0x6369_89af_8d60_ba6a) },
        asks: CallSite { rva: 0x2E1_DD38, target: 0x12E_C1F0 },
        waits_for: Function { rva: 0x190_2FD0, entry: Code::new(16, 0xe5bc_0d28_c2ff_5132) },
        current: Function { rva: 0x12E_C1F0, entry: Code::new(16, 0x689c_b5fb_2b8c_34b9) },
    },
    wheel_contacts: WheelContacts {
        // push rsi; push rdi; push rbx; sub rsp, 20h.
        let_go: Function { rva: 0x518_D310, entry: Code::new(7, 0xe38b_79e4_3fe6_f432) },
        reads: Function { rva: 0x518_D317, entry: Code::new(23, 0x9568_a1fd_ac4b_fd7a) },
        ends: Function { rva: 0x518_D378, entry: Code::new(18, 0xa9c9_4846_6dfb_6446) },
    },
    missing_part: MissingPart {
        // push r15; push r14; push r12.
        hit: Function { rva: 0x2B8_31E0, entry: Code::new(6, 0xfe94_e844_7ef0_8eb7) },
        // push r15; push r14; push rsi.
        put_off: Function { rva: 0x3BB_31A0, entry: Code::new(5, 0x32e7_a4b4_3d7f_319c) },
        part: Function { rva: 0x504_9640, entry: Code::new(101, 0x7095_d7ef_7fa0_c13e) },
        ask: Function { rva: 0x52_A0C0, entry: Code::new(19, 0x6b6b_f828_8b85_4d55) },
        maker: Loaded { at: 0xAB5_6E30, by: 0x2B8_364F },
    },
    broken_halves: BrokenHalves {
        bone: CallSite { rva: 0x131_A8FA, target: 0x4DA_1090 },
        bone_code: Function { rva: 0x4DA_1090, entry: Code::new(81, 0xee8f_c7b7_89ac_dbc1) },
        named: CallSite { rva: 0x131_A940, target: 0x6_E840 },
        named_code: Function { rva: 0x6_E840, entry: Code::new(52, 0xb33b_ace0_9aa2_bb8f) },
        part: CallSite { rva: 0x269_1D0D, target: 0x269_1D80 },
        part_code: Function { rva: 0x269_1D80, entry: Code::new(189, 0x41d5_0c05_82bf_0f84) },
        skeleton: Function { rva: 0x4E2_5940, entry: Code::new(70, 0xc652_f846_fd31_598a) },
        unsure: &[
            0x6_E9B0, 0x6_EB00, 0x10_A8B3, 0x17_1691, 0x19_3BB7, 0x19_FF44, 0x1A_0030, 0x1A_03BA, 0x1A_04A5,
            0x37_2679, 0x9D_6E10, 0xA8_AF92, 0xC3_2CC9, 0xC3_3833, 0xC3_3954, 0xE4_3205, 0xFB_0351, 0x143_A528,
            0x152_737A, 0x167_9098, 0x16D_0AD1, 0x17A_6B5E, 0x17A_6B6F, 0x19D_03E0, 0x1C3_1866, 0x1C3_1942,
            0x1C3_1DBF, 0x1C3_2300, 0x1C3_2637, 0x1C3_281D, 0x245_4140, 0x245_43D8, 0x250_6DF5, 0x250_6F26,
            0x250_7208, 0x2C8_704D, 0x300_B09C, 0x30D_E410, 0x31B_6D5A, 0x33F_9E34, 0x350_D3A9, 0x3A0_69FD,
            0x3A0_6DB6, 0x3D0_2694, 0x3D0_2BBA, 0x40A_8FD2, 0x40A_92DF, 0x42E_2626, 0x436_FD24, 0x4E3_5039,
            0x4E3_519C, 0x4F5_2893, 0x506_6282, 0x512_6362, 0x518_EB7D, 0x518_F931, 0x528_AB64, 0x532_C6DC,
            0x532_F385, 0x532_F66A, 0x542_B9F3, 0x5BE_7405, 0x5D8_9B1D,
        ],
        unsure_or_none: &[0x40A_EDF2, 0x43C_02BF, 0x43C_034D, 0x522_919C, 0x528_A96E],
        noted: CallSite { rva: 0x208_E91D, target: 0x6_E9F0 },
        places: CallSite { rva: 0x50B_7751, target: 0x3_4860 },
    },
}];

/// The places of the build whose original executable has this hash.
pub fn places(blake3_hex: &str) -> Option<&'static Places> {
    PLACES.iter().find(|p| p.blake3.eq_ignore_ascii_case(blake3_hex))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_places_are_of_the_build_the_hooks_are_of() {
        for p in PLACES {
            assert!(crate::hooks::hooks(p.blake3).is_some());
            assert!(places(&p.blake3.to_ascii_uppercase()).is_some());
        }
        assert!(places("").is_none());
    }

    #[test]
    fn a_rewritten_branch_is_one_of_ours_where_all_of_it_is() {
        // (The other keeps its distance, which is the title's.)
        let (_, load) = PLACES[0].no_rays.around[0];
        assert!(load.to.len() == load.new.length() && load.new.is(load.to));
    }

    /// With the player's own copy (`FIREBALL_TEST_GAME`), which is only read: all code named here is there.
    #[test]
    fn the_code_is_the_titles() {
        let Some(file) = larp_core::title_code::player_copy() else { return };
        let bytes = |rva, len| larp_core::title_code::in_file(&file, rva, len).expect("in the file");
        let p = &PLACES[0];
        let functions = [
            p.no_rays.asked, p.light_cache.decides, p.way_stored, p.view_corners.corner, p.world_clear.placing,
            p.world_clear.clearing, p.world_clear.waits_for, p.world_clear.current, p.broken_halves.bone_code,
            p.broken_halves.named_code, p.broken_halves.part_code, p.broken_halves.skeleton, p.wheel_contacts.let_go,
            p.wheel_contacts.reads, p.wheel_contacts.ends, p.missing_part.hit, p.missing_part.put_off,
            p.missing_part.part, p.missing_part.ask, p.jitter_steps.steps, p.jitter_steps.loads[0],
            p.jitter_steps.loads[1], p.drawn_beside.place, p.drawn_beside.behind, p.drawn_beside.asks, p.drawn_beside.own,
        ];
        for f in functions {
            assert!(f.entry.is(bytes(f.rva, f.entry.length())), "title+{:#x}", f.rva);
        }
        let b = &p.broken_halves;
        let mut calls = vec![p.texture_pool.made, p.world_clear.asks, b.bone, b.named, b.part, b.noted, b.places];
        calls.extend(p.view_corners.calls);
        calls.extend(b.unsure.iter().chain(b.unsure_or_none).map(|&rva| CallSite { rva, target: b.bone.target }));
        for (_, at) in p.no_rays.calls {
            calls.extend(at.iter().map(|&rva| CallSite { rva, target: p.no_rays.asked.rva }));
        }
        for call in calls {
            assert_eq!(bytes(call.rva, 5), call.bytes(), "title+{:#x}", call.rva);
        }
        for load in p.no_rays.around.iter().map(|(_, load)| load).chain([&p.light_cache.asks, &p.sun_shadow_layers]) {
            let mut code = bytes(load.rva, load.old.length()).to_vec();
            assert!(load.old.is(&code), "title+{:#x}", load.rva);
            code[load.at..load.at + load.to.len()].copy_from_slice(load.to);
            assert!(load.new.is(&code), "title+{:#x}", load.rva);
        }
        let (at, distance) = p.missing_part.maker.distance();
        assert_eq!(bytes(at, 4), distance);
    }
}
