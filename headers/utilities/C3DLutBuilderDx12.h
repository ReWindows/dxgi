#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 4 member(s).
namespace RenderPassDx12 {
class C3DLutBuilderDx12 {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Cleanup@C3DLutBuilderDx12@RenderPassDx12@@QEAAXXZ
    void Cleanup();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Initialize@C3DLutBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12Device4@@PEAUID3D12CommandQueue@@@Z
    long Initialize(ID3D12Device4*, ID3D12CommandQueue *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Update3DLutResource@C3DLutBuilderDx12@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@_KPEAUID3D12Resource@@2@Z
    long Update3DLutResource(ID3D12CommandQueue *, uint64_t, ID3D12Resource *, ID3D12Resource *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1C3DLutBuilderDx12@RenderPassDx12@@QEAA@XZ
    ~C3DLutBuilderDx12();
};
} // namespace RenderPassDx12
