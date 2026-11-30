#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 8 member(s).
class CDXGI2Display {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Disable@CDXGI2Display@@QEAAXXZ
    void Disable();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Enable@CDXGI2Display@@QEAAXXZ
    void Enable();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDesc@CDXGI2Display@@UEAAJPEAUDXGI2_PREVIEW_DISPLAY_DESC@@@Z
    virtual long GetDesc(DXGI2_PREVIEW_DISPLAY_DESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetPowerState@CDXGI2Display@@UEAAHXZ
    virtual int GetPowerState();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@CDXGI2Display@@QEAAXPEAVCDXGI2Enumeration@@IUSOutputDesc@@@Z
    void Init(CDXGI2Enumeration *, unsigned int, SOutputDesc);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateModeAndSource@CDXGI2Display@@QEAAXXZ
    void UpdateModeAndSource();
    // Category: Method | Source: PDB Internal
    // Symbol: ?WaitForVBlank@CDXGI2Display@@UEAAJXZ
    virtual long WaitForVBlank();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CDXGI2Display@@QEAA@XZ
    ~CDXGI2Display();
};
