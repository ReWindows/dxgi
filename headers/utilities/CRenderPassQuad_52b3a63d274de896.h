#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 6 member(s).
namespace RenderPassDx12 {
class CRenderPassQuad {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Cleanup@CRenderPassQuad@RenderPassDx12@@QEAAXXZ
    void Cleanup();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Initialize@CRenderPassQuad@RenderPassDx12@@QEAAJW4DXGI_FORMAT@@0PEAUID3D12Device4@@PEAUID3D12CommandQueue@@AEAVCGrfxPipelineState@2@_KPEAUID3D12Resource@@5@Z
    long Initialize(int, int, ID3D12Device4*, ID3D12CommandQueue *, ::RenderPassDx12::CGrfxPipelineState &, uint64_t, ID3D12Resource *, ID3D12Resource *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Render@CRenderPassQuad@RenderPassDx12@@QEAAJPEAUID3D12CommandQueue@@PEAUID3D12Resource@@II1@Z
    long Render(ID3D12CommandQueue *, ID3D12Resource *, unsigned int, unsigned int, ID3D12Resource *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CRenderPassQuad@RenderPassDx12@@QEAA@XZ
    ~CRenderPassQuad();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateCBSRDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ
    long CreateCBSRDescriptor();
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateRenderTargetDescriptor@CRenderPassQuad@RenderPassDx12@@AEAAJXZ
    long CreateRenderTargetDescriptor();
};
} // namespace RenderPassDx12
