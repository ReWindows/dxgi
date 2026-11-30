#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 11 member(s).
class CHDRConverterDx12 {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CheckSupport@CHDRConverterDx12@@SAJPEAUIUnknown@@@Z
    static long CheckSupport(IUnknown *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Cleanup@CHDRConverterDx12@@UEAAXXZ
    virtual void Cleanup();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Convert@CHDRConverterDx12@@UEAAJPEAUID3D12CommandQueue@@PEAUIDXGIResource@@II1@Z
    virtual long Convert(ID3D12CommandQueue *, IDXGIResource *, unsigned int, unsigned int, IDXGIResource *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Initialize@CHDRConverterDx12@@UEAAJ_NPEAUIUnknown@@PEAUID3D12CommandQueue@@AEBW4DXGI_FORMAT@@3I_KPEBE45@Z
    virtual long Initialize(bool, IUnknown *, ID3D12CommandQueue *, int const &, int const &, unsigned int, uint64_t, unsigned char const *, uint64_t, unsigned char const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateHDRConvertCB@CHDRConverterDx12@@UEAAJ_NPEBUHDRConvertCb@@@Z
    virtual long UpdateHDRConvertCB(bool, HDRConvertCb const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WaitForAll@CHDRConverterDx12@@UEAAJXZ
    virtual long WaitForAll();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CHDRConverterDx12@@UEAA@XZ
    virtual ~CHDRConverterDx12();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create3DLutResource@CHDRConverterDx12@@AEAAJXZ
    long Create3DLutResource();
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateConstantBuffer@CHDRConverterDx12@@AEAAJXZ
    long CreateConstantBuffer();
};
