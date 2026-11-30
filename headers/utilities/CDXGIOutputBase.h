#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 2 member(s).
class CDXGIOutputBase {
protected:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDescImpl@CDXGIOutputBase@@KAJAEAY0CA@$$CBGPEAUDXGI_OUTPUT_DESC@@@Z
    static long GetDescImpl(unsigned short const (&)[32], DXGI_OUTPUT_DESC *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?MonitorEnumProc@CDXGIOutputBase@@KAHPEAUHMONITOR__@@PEAUHDC__@@PEAUtagRECT@@_J@Z
    static int MonitorEnumProc(HMONITOR__*, HDC__*, tagRECT *, int64_t);
};
