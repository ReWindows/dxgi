#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 4 member(s).
namespace SREffectRenderPassDx12 {
class CDSRProvider {
public:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDSRDevice@CDSRProvider@SREffectRenderPassDx12@@QEAAJAEBU_LUID@@PEAUID3D12Device@@PEAPEAUIDSRDevice@@@Z
    long GetDSRDevice(_LUID const &, ID3D12Device *, IDSRDevice * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSRDesc@CDSRProvider@SREffectRenderPassDx12@@QEAAJPEAUIDSRDevice@@PEAUDSR_SUPERRES_VARIANT_DESC_INTERNAL@@@Z
    long GetSRDesc(IDSRDevice *, DSR_SUPERRES_VARIANT_DESC_INTERNAL *);
protected:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CDSRProvider@SREffectRenderPassDx12@@IEAA@XZ
    CDSRProvider();
    // Category: Method | Source: PDB Internal
    // Symbol: ?CacheExtensionDllPath@CDSRProvider@SREffectRenderPassDx12@@IEAAXXZ
    void CacheExtensionDllPath();
};
} // namespace SREffectRenderPassDx12
