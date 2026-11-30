#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 2 member(s).
class CDXGISwapChainWrapper {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Blt@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIDeviceInternal3@@PEAUIDXGIResource@@1K@Z
    void Blt(IDXGIDeviceInternal3*, IDXGIResource *, IDXGIResource *, unsigned long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Convert@CDXGISwapChainWrapper@@QEAAXPEAUIDXGIResource@@0PEAUISwapChainBufferConverter@@@Z
    void Convert(IDXGIResource *, IDXGIResource *, ISwapChainBufferConverter *);
};
