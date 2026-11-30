#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 3 member(s).
class CDXGI2Factory {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateDisplayEnumeration@CDXGI2Factory@@UEAAJIPEAPEAUIDXGI2PreviewDisplayEnumeration@@@Z
    virtual long CreateDisplayEnumeration(unsigned int, IDXGI2PreviewDisplayEnumeration * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateDisplaySwapChain@CDXGI2Factory@@UEAAJPEAUIUnknown@@PEAUIDXGI2PreviewDisplay@@PEBUDXGI2_PREVIEW_SWAPCHAIN_DESC@@PEAPEAUIDXGISwapChain@@@Z
    virtual long CreateDisplaySwapChain(IUnknown *, IDXGI2PreviewDisplay *, DXGI2_PREVIEW_SWAPCHAIN_DESC const *, IDXGISwapChain * *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CDXGI2Factory@@QEAA@XZ
    ~CDXGI2Factory();
};
