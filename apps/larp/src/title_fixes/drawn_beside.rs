//! A thing drawn beside its object's place is not taken for one that moves (`FIREBALL_DRAWN_BESIDE`).
//!
//! As the title hands an object's state to its drawable it stores how far the drawable came since the last frame (what `first_move.rs` is about, a little
//! further on in the same function): the object's place now, less the drawable's place in the last frame, which each kind of drawable gives itself. One kind
//! has a matrix of its own, the object's times an offset, as caps and bags on a shop's shelves have. For it the difference was that offset, up to a metre, in
//! every frame, with nothing moving. The probes that gather the light from walls and floors forget what they have where a ray hits something that moves, so
//! around such a shelf the light began anew in each frame, and flickered.
//!
//! For that kind the drawable's own place now is taken, which the title has written before it comes here. Every other kind goes by its object as before.
//!
//! On by default. `FIREBALL_DRAWN_BESIDE=0` (or `off`) leaves the title's code.

use larp_game::places::{DrawnBeside, Places};

/// What stands in for the load of the object's place, called in its place, where `own` is the address of [`DrawnBeside::own`].
#[rustfmt::skip]
fn stub(own: usize) -> Vec<u8> {
    [
        &[0xC5, 0xF9, 0x6F, 0x43, 0x70][..],                 // vmovdqa xmm0, [rbx+70h]
        &[0x48, 0x8B, 0x07],                                 // mov rax, [rdi]
        &[0x48, 0xB9], &own.to_le_bytes(),                   // mov rcx, own
        &[0x48, 0x39, 0x88, 0xB8, 0x00, 0x00, 0x00],         // cmp [rax+0B8h], rcx
        &[0x75, 0x08],                                       // jne its object's
        &[0xC5, 0xF9, 0x6F, 0x87, 0x90, 0x01, 0x00, 0x00],   // vmovdqa xmm0, [rdi+190h]
        &[0xC3],                                             // its object's: ret
    ].concat()
}

/// # Safety
/// `base` is where the image the table is for is mapped, and no title code runs yet.
unsafe fn place(table: &DrawnBeside, base: usize) -> Result<(), String> {
    for code in [table.behind, table.asks, table.own] {
        // SAFETY: the function's contract, here and below.
        if !unsafe { code.stands(base) } {
            return Err(super::other_code(code.rva));
        }
    }
    let Some(old) = (unsafe { table.place.read(base) }) else {
        return Err(super::other_code(table.place.rva));
    };
    // SAFETY: one whole instruction, compared, which no branch enters but at its first byte; the stub does what it did but
    // for the one kind, and what it changes besides is written before it is read.
    unsafe { larp_loader::call_stub(base + table.place.rva, &old, &stub(base + table.own.rva)) }.map_err(|e| e.to_string())
}

/// Changes the title in the image at `base`, unless the switch has turned it off.
///
/// # Safety
/// `base` is the mapped title image `places` are of, and no title code runs yet.
pub unsafe fn install(places: &Places, base: usize) {
    if !larp_core::switch::on_by_default("LARP_DRAWN_BESIDE") {
        tracing::info!("drawn beside: things beside their object's place count as moving, as the title has it (FIREBALL_DRAWN_BESIDE)");
        return;
    }
    // SAFETY: the caller's promise.
    match unsafe { place(&places.drawn_beside, base) } {
        Ok(()) => tracing::info!("hook: a thing drawn beside its object's place no longer counts as moving (FIREBALL_DRAWN_BESIDE)"),
        Err(why) => tracing::warn!("drawn beside: left as the title has it: {why}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C, align(16))]
    struct Object([u8; 0x200]);

    /// Whose place the title goes on with, by the first byte of it: 1 the drawable's own, 2 its object's. `answers`: what gives the drawable's last matrix.
    fn taken(own: usize, answers: usize) -> u8 {
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};
        #[rustfmt::skip]
        let caller = [
            0x57, 0x53,                         // push rdi; push rbx
            0x48, 0x89, 0xCF,                   // mov rdi, rcx
            0x48, 0x89, 0xD3,                   // mov rbx, rdx
            0xE8, 0x07, 0x00, 0x00, 0x00,       // call the stub
            0x66, 0x0F, 0x7E, 0xC0,             // movd eax, xmm0
            0x5B, 0x5F, 0xC3,                   // pop rbx; pop rdi; ret
        ];
        let code = [&caller[..], &stub(own)].concat();
        let mut table = [0usize; 0x20];
        table[0xB8 / 8] = answers;
        let (mut drawable, mut object) = (Object([0; 0x200]), Object([0; 0x200]));
        drawable.0[..8].copy_from_slice(&(table.as_ptr() as usize).to_le_bytes());
        (drawable.0[0x190], object.0[0x70]) = (1, 2);
        // SAFETY: a page of the test's own, never freed, longer than the code, which reads the two objects and the table and returns.
        unsafe {
            let page = VirtualAlloc(std::ptr::null(), 0x1000, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
            assert!(!page.is_null());
            std::ptr::copy_nonoverlapping(code.as_ptr(), page.cast(), code.len());
            let run: extern "system" fn(*const Object, *const Object) -> u32 = std::mem::transmute(page);
            run(&drawable, &object) as u8
        }
    }

    #[test]
    fn a_drawable_with_a_matrix_of_its_own_goes_by_its_own_place() {
        let own = 0x1_455B_F750;
        assert_eq!([taken(own, own), taken(own, own + 0x10), taken(own, 0)], [1, 2, 2]);
    }
}
