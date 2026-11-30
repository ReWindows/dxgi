#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 2 member(s).
class CDXGKernelEnumeration {
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?D3DKMTEscape@CDXGKernelEnumeration@@EEAAJPEBU_D3DKMT_ESCAPE@@@Z
    virtual long D3DKMTEscape(_D3DKMT_ESCAPE const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DisplayConfigGetDeviceInfo@CDXGKernelEnumeration@@EEAAJPEAUDISPLAYCONFIG_DEVICE_INFO_HEADER@@@Z
    virtual long DisplayConfigGetDeviceInfo(DISPLAYCONFIG_DEVICE_INFO_HEADER *);
};
