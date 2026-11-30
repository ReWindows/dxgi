#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 2 member(s).
class CommandListWrapper {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Reset@CommandListWrapper@@QEAAXPEAUID3D12Device@@PEAUID3D12CommandAllocator@@@Z
    void Reset(ID3D12Device *, ID3D12CommandAllocator *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CommandListWrapper@@QEAA@XZ
    ~CommandListWrapper();
};
