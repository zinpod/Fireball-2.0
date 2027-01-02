//! The world is cleared after the people of a frame are placed in it, not meanwhile (`larp_game::places::WorldClear`,
//! `FIREBALL_WORLD_CLEAR`).
//!
//! The title makes the steps of a frame's simulation into a graph once: each step names those it waits for. One places
//! people in the world, one clears the world where a teleport or a script asked for that, and two later ones wait for both.
//! But neither of the two waits for the other, so they run at once on two threads. The clearing then gives back entries of
//! a pool that the other is filling, and meets some that are half made. This keeps the
//! two apart.
//!
//! The clearing now waits for the placing: the graph gets that one line more as it is made, by the title's own function.
//! It goes where the title, with the clearing's step just made and on top of its stack, asks for the step on top; the
//! placing's step lies in the frame of the function that makes the graph.
//!
//! On by default: both steps run in every frame as they did, in the order the later ones take them to have. `FIREBALL_WORLD_CLEAR=0`
//! (or `off`) leaves the title's graph. Nothing is placed unless all the code the table names is there.

use larp_game::places::{Places, WorldClear};

/// Bytes between the frame of the function that makes the graph and the stub's: its return address, and room for a call.
const DEEPER: u32 = 8 + 0x28;

/// What stands for the call of `current`, "the step on top": `waits_for(the step at [frame + kept], 1)` for that step first.
fn stub(kept: u32, waits_for: usize, current: usize) -> Vec<u8> {
    let mut code = vec![0x48, 0x83, 0xEC, 0x28]; // sub rsp, 28h
    code.extend([0x48, 0x8B, 0x8C, 0x24]); // mov rcx, [rsp + kept + DEEPER]
    code.extend((kept + DEEPER).to_le_bytes());
    code.extend([0xBA, 1, 0, 0, 0]); // mov edx, 1
    for of in [waits_for, current] {
        code.extend([0x48, 0xB8]); // mov rax, of
        code.extend((of as u64).to_le_bytes());
        code.extend([0xFF, 0xD0]); // call rax
    }
    code.extend([0x48, 0x83, 0xC4, 0x28, 0xC3]); // add rsp, 28h; ret (the answer is that of the last call)
    code
}

/// # Safety
/// `base` is where the image the table is for is mapped, and no title code runs yet.
unsafe fn place(table: &WorldClear, base: usize) -> Result<(), String> {
    for f in [&table.placing, &table.clearing, &table.waits_for, &table.current] {
        // SAFETY: the caller's; mapped code of this image.
        if unsafe { f.entry.read(base + f.rva) }.is_none() {
            return Err(format!("the title's code at +{:#x} is not the one the table names", f.rva));
        }
    }
    let stub = stub(table.kept, base + table.waits_for.rva, base + table.current.rva);
    // SAFETY: a direct call of this exact image, compared first; what stands for it does the same after a call of the title's
    // that the same function makes in the same way elsewhere; both leave the registers a call must leave.
    unsafe { larp_loader::call_stub(base + table.asks.rva, &table.asks.bytes(), &stub) }.map_err(|e| e.to_string())
}

/// Changes the title in the image at `base`, unless the switch has turned it off.
///
/// # Safety
/// `base` is the mapped title image `places` are of, and no title code runs yet.
pub unsafe fn install(places: &Places, base: usize) {
    if !larp_core::switch::on_by_default("LARP_WORLD_CLEAR") {
        tracing::info!("world clear: at any time, as the title has it (FIREBALL_WORLD_CLEAR=0)");
        return;
    }
    let table = places.world_clear;
    // SAFETY: the caller's promise.
    match unsafe { place(&table, base) } {
        Ok(()) => tracing::info!("hook: the world is cleared after people are placed in it, not meanwhile (FIREBALL_WORLD_CLEAR)"),
        Err(e) => tracing::warn!("world clear: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stub, called as the title calls: the step kept in the caller's frame is named first, then the step on top is asked for.
    #[test]
    #[cfg(windows)]
    fn the_kept_step_is_waited_for_and_the_answer_is_the_step_on_top() {
        use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
        static NAMED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
        extern "system" fn waits_for(step: u64, how: u32) {
            NAMED[0].store(step, Relaxed);
            NAMED[1].store(u64::from(how), Relaxed);
        }
        extern "system" fn current() -> u64 {
            assert_eq!(NAMED[0].load(Relaxed), 0x1234, "asked for behind it");
            0x5678
        }
        const KEPT: u32 = 0x50;
        let code = stub(KEPT, waits_for as *const () as usize, current as *const () as usize);
        use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree};
        // SAFETY: a page of our own, freed below.
        let page = unsafe { VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) };
        assert!(!page.is_null());
        // SAFETY: as above, and it is larger than the stub.
        unsafe { std::ptr::copy_nonoverlapping(code.as_ptr(), page.cast(), code.len()) };
        let answer: u64;
        // SAFETY: the stub, with a frame of ours that has the step where the title's has it; aligned as a caller's is.
        unsafe {
            std::arch::asm!(
                "push rbx",
                "mov rbx, rsp",
                "sub rsp, 0x80",
                "and rsp, -16",
                "mov qword ptr [rsp + 0x50], 0x1234",
                "call r11",
                "mov rsp, rbx",
                "pop rbx",
                in("r11") page,
                out("rax") answer,
                clobber_abi("system"),
            );
            VirtualFree(page, 0, MEM_RELEASE);
        }
        assert_eq!((answer, NAMED[1].load(Relaxed)), (0x5678, 1));
    }
}
