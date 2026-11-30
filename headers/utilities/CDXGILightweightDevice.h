#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 6 member(s).
class CDXGILightweightDevice {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateForAdapter@CDXGILightweightDevice@@SAXPEAUIDXGIAdapter@@PEAPEAUIDXGILightweightDevice@@@Z
    static void CreateForAdapter(IDXGIAdapter *, IDXGILightweightDevice * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDeviceRemovedReason@CDXGILightweightDevice@@UEAAJXZ
    virtual long GetDeviceRemovedReason();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetKernelContextHandle@CDXGILightweightDevice@@UEAAPEAXXZ
    virtual void * GetKernelContextHandle();
protected:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CDXGILightweightDevice@@IEAA@XZ
    CDXGILightweightDevice();
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateInternalDevice@CDXGILightweightDevice@@IEAAXU_LUID@@@Z
    void CreateInternalDevice(_LUID);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CDXGILightweightDevice@@IEAA@XZ
    ~CDXGILightweightDevice();
};
