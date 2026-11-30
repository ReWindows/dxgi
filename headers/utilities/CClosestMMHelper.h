#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 2 member(s).
class CClosestMMHelper {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CClosestMMHelper@@QEAA@AEBUDXGI_MODE_DESC1@@AEBVCDXGIModeDesc@@@Z
    CClosestMMHelper(DXGI_MODE_DESC1const &, CDXGIModeDesc const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Refine@CClosestMMHelper@@QEAAXW4EDispModeField@@AEBUCDXGIEnumeratedMode@@@Z
    void Refine(int, CDXGIEnumeratedMode const &);
};
