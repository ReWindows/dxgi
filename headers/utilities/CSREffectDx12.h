#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 14 member(s).
class CSREffectDx12 {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CSREffectDx12@@QEAA@_N@Z
    CSREffectDx12(bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CheckSupport@CSREffectDx12@@SAJW4DXGI_EFFECT_TYPE@@QEAX_KPEAX2@Z
    static long CheckSupport(int, void * const, uint64_t, void *, uint64_t);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Cleanup@CSREffectDx12@@UEAAX_N@Z
    virtual void Cleanup(bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Execute@CSREffectDx12@@UEAAJPEBUDXGI_EFFECT_EXECUTE_PARAMS@@@Z
    virtual long Execute(DXGI_EFFECT_EXECUTE_PARAMS const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_COMMON_IN@@AEAUDXGI_EFFECT_DATA_COMMON_OUT@@@Z
    virtual long Initialize(DXGI_EFFECT_DATA_COMMON_IN const &, DXGI_EFFECT_DATA_COMMON_OUT &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Initialize@CSREffectDx12@@UEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@@Z
    virtual long Initialize(DXGI_EFFECT_DATA_UPSCALER_IN const &, DXGI_EFFECT_DATA_UPSCALER_OUT &);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?IsPassthrough@CSREffectDx12@@UEBA_NXZ
    virtual bool IsPassthrough() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateConstantBuffer@CSREffectDx12@@UEAAJPEBUSRConstantBuffer@@@Z
    virtual long UpdateConstantBuffer(SRConstantBuffer const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WaitForAll@CSREffectDx12@@UEAAJXZ
    virtual long WaitForAll();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CSREffectDx12@@UEAA@XZ
    virtual ~CSREffectDx12();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitializeCommon@CSREffectDx12@@AEAAJUDSR_SIZE@@@Z
    long InitializeCommon(DSR_SIZE);
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitializeSREngine@CSREffectDx12@@AEAAJAEBUDXGI_EFFECT_DATA_UPSCALER_IN@@AEAUDXGI_EFFECT_DATA_UPSCALER_OUT@@PEAPEAUIDSRSuperResEngine@@PEAPEAUIDSRSuperResUpscaler@@@Z
    long InitializeSREngine(DXGI_EFFECT_DATA_UPSCALER_IN const &, DXGI_EFFECT_DATA_UPSCALER_OUT &, IDSRSuperResEngine * *, IDSRSuperResUpscaler * *);
};
