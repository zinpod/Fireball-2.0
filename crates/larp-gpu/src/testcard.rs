//! The D3D12 device of the tests that run on a graphics card.

use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::{D3D12CreateDevice, ID3D12Device};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory4};
use windows::core::IUnknown;

/// A device on the default adapter; `None`, with a line that says why, where that is no graphics
/// card or gives no device.
///
/// Windows gives a PC without a card its software adapter (WARP) as the default one. Tests that
/// send work to it from several threads at once crash inside `d3d10warp.dll` (10.0.26100.10248: an
/// access violation in its own code as it compiles a shader; not seen with one thread).
///
/// A test that gives up here still counts as passed, so its line goes past the harness, which
/// hides what passed tests print. With `FIREBALL_TEST_CARD=1` it fails instead: for release
/// checks, on a PC with a card.
pub(crate) fn device() -> Option<ID3D12Device> {
    let why = match made_on(None) {
        Ok(device) if is_card(&device) => return Some(device),
        Ok(_) => "the default adapter is the software one".to_owned(),
        Err(error) => format!("no D3D12 device on the default adapter: {error}"),
    };
    without_card(&why, std::env::var_os("FIREBALL_TEST_CARD").is_some_and(|v| v == "1"));
    None
}

fn without_card(why: &str, needed: bool) {
    use std::io::Write as _;
    assert!(!needed, "no graphics card ({why}), and FIREBALL_TEST_CARD=1 asks for one");
    let thread = std::thread::current();
    let _ = writeln!(std::io::stderr(), "SKIPPED, no graphics card ({why}): {}", thread.name().unwrap_or("?"));
}

#[test]
#[should_panic(expected = "FIREBALL_TEST_CARD")]
fn a_missing_card_fails_where_one_is_needed() {
    without_card("as a test", false);
    without_card("as a test", true);
}

fn made_on(adapter: Option<&IUnknown>) -> windows::core::Result<ID3D12Device> {
    let mut device: Option<ID3D12Device> = None;
    // SAFETY: a plain creation with a live out pointer.
    unsafe { D3D12CreateDevice(adapter, D3D_FEATURE_LEVEL_12_0, &mut device) }?;
    device.ok_or_else(windows::core::Error::empty)
}

fn is_card(device: &ID3D12Device) -> bool {
    // SAFETY: plain queries of a live device and its adapter.
    let desc = unsafe {
        let factory: IDXGIFactory4 = CreateDXGIFactory1().expect("a DXGI factory");
        let adapter: IDXGIAdapter1 = factory.EnumAdapterByLuid(device.GetAdapterLuid()).expect("the device's adapter");
        adapter.GetDesc1().expect("the adapter's description")
    };
    crate::host::hardware_adapter(&desc)
}

#[test]
fn the_software_adapter_is_no_card() {
    // SAFETY: plain DXGI calls.
    let Ok(warp) = (unsafe { CreateDXGIFactory1::<IDXGIFactory4>().and_then(|f| f.EnumWarpAdapter::<IUnknown>()) }) else {
        eprintln!("no WARP adapter: skipped");
        return;
    };
    assert!(!is_card(&made_on(Some(&warp)).expect("a WARP device")));
}
