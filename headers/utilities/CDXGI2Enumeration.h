#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 4 member(s).
class CDXGI2Enumeration {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?FinalConstruct@CDXGI2Enumeration@@QEAAJXZ
    long FinalConstruct();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCount@CDXGI2Enumeration@@UEAAIXZ
    virtual unsigned int GetCount();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetItem@CDXGI2Enumeration@@UEAAJIPEAPEAUIDXGI2PreviewDisplay@@@Z
    virtual long GetItem(unsigned int, IDXGI2PreviewDisplay * *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CDXGI2Enumeration@@QEAA@XZ
    ~CDXGI2Enumeration();
};
