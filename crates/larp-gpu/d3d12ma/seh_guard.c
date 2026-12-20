// AMD compiler guard adapted from iceboerg00/larp-amd fdfe2bd (GPL-3.0)
// via VGLALALA/vodka-rdna bbd26617. Keep the complete SEH frame in C:
// an exception must never unwind through a Rust callback.
#define COBJMACROS
#include <windows.h>
#include <d3d12.h>
#include <stdint.h>

typedef struct LarpCompilerFault {
    uintptr_t instruction;
    uintptr_t module_base;
    uintptr_t read_address;
} LarpCompilerFault;

// Also exercised with synthetic records by Rust tests. Only the known
// amdxc64 near-null read (e.g. 0x8) qualifies. Leave writes, execution,
// noncontinuable exceptions and faults in application code to Windows.
int larp_compiler_filter(const EXCEPTION_RECORD *record, HMODULE compiler, LarpCompilerFault *fault) {
    MEMORY_BASIC_INFORMATION region;
    if (!compiler || !record || record->ExceptionCode != EXCEPTION_ACCESS_VIOLATION ||
        record->ExceptionFlags != 0 || record->NumberParameters < 2 ||
        record->ExceptionInformation[0] != 0 || record->ExceptionInformation[1] >= 0x10000 ||
        !VirtualQuery(record->ExceptionAddress, &region, sizeof(region)) ||
        region.Type != MEM_IMAGE || region.AllocationBase != (void *)compiler) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    fault->instruction = (uintptr_t)record->ExceptionAddress;
    fault->module_base = (uintptr_t)compiler;
    fault->read_address = record->ExceptionInformation[1];
    return EXCEPTION_EXECUTE_HANDLER;
}

// Resolve the DLL only on a fault. The driver may load it lazily inside
// the first creation. Do not load a DLL or change its reference count.
static int filter(EXCEPTION_POINTERS *ep, LarpCompilerFault *fault) {
    if (ep->ExceptionRecord->ExceptionCode != EXCEPTION_ACCESS_VIOLATION)
        return EXCEPTION_CONTINUE_SEARCH;
    return larp_compiler_filter(ep->ExceptionRecord, GetModuleHandleW(L"amdxc64.dll"), fault);
}

// Only the COM call is protected. Descriptors, cache and error handling
// stay in the caller. A fault may leave a partially initialized output.
#define GUARDED_CREATE(name, device_type, desc_type, method)                     \
    HRESULT name(device_type *device, const desc_type *desc, REFIID iid,        \
                 void **out, LarpCompilerFault *fault) {                        \
        __try {                                                                \
            return method(device, desc, iid, out);                             \
        } __except (filter(GetExceptionInformation(), fault)) {               \
            *out = NULL;                                                       \
            return E_FAIL;                                                     \
        }                                                                      \
    }

GUARDED_CREATE(larp_guard_compute, ID3D12Device, D3D12_COMPUTE_PIPELINE_STATE_DESC,
               ID3D12Device_CreateComputePipelineState)
GUARDED_CREATE(larp_guard_graphics, ID3D12Device, D3D12_GRAPHICS_PIPELINE_STATE_DESC,
               ID3D12Device_CreateGraphicsPipelineState)
GUARDED_CREATE(larp_guard_stream, ID3D12Device2, D3D12_PIPELINE_STATE_STREAM_DESC,
               ID3D12Device2_CreatePipelineState)

// FidelityFX frame generation guard (Fireball 0.9.0). A tester's RX 7600
// crashed reading 0 inside amd_fidelityfx_framegeneration_dx12.dll+0x2995,
// called through the loader's ffxDispatch, at the moment the device was
// removed. Only a near-null read inside AMD's FidelityFX libraries is
// caught; the caller then never calls that context again and leaves the
// list it was recording unsubmitted. Writes, execution and faults anywhere
// else go to Windows as before.
typedef uint32_t (*LarpFfxCall)(void **context, const void *desc);

static int ffx_filter(EXCEPTION_POINTERS *ep, LarpCompilerFault *fault) {
    static const wchar_t *const names[] = {
        L"amd_fidelityfx_framegeneration_dx12.dll",
        L"amd_fidelityfx_loader_dx12.dll",
    };
    if (ep->ExceptionRecord->ExceptionCode != EXCEPTION_ACCESS_VIOLATION)
        return EXCEPTION_CONTINUE_SEARCH;
    for (int i = 0; i < 2; i++) {
        HMODULE module = GetModuleHandleW(names[i]);
        if (larp_compiler_filter(ep->ExceptionRecord, module, fault) == EXCEPTION_EXECUTE_HANDLER)
            return EXCEPTION_EXECUTE_HANDLER;
    }
    return EXCEPTION_CONTINUE_SEARCH;
}

#define LARP_FFX_FAULTED 0xFA170000u

uint32_t larp_guard_ffx(LarpFfxCall call, void **context, const void *desc, LarpCompilerFault *fault) {
    __try {
        return call(context, desc);
    } __except (ffx_filter(GetExceptionInformation(), fault)) {
        return LARP_FFX_FAULTED;
    }
}
