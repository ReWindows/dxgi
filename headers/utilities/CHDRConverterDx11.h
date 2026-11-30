#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 9 member(s).
class CHDRConverterDx11 {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CheckSupport@CHDRConverterDx11@@SAJPEAUIUnknown@@@Z
    static long CheckSupport(IUnknown *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Cleanup@CHDRConverterDx11@@UEAAX_N@Z
    virtual void Cleanup(bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Convert@CHDRConverterDx11@@UEAAJPEAUID3D12CommandQueue@@PEAUIDXGIResource@@II1@Z
    virtual long Convert(ID3D12CommandQueue *, IDXGIResource *, unsigned int, unsigned int, IDXGIResource *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Initialize@CHDRConverterDx11@@UEAAJ_NPEAUIUnknown@@PEAUID3D12CommandQueue@@AEBW4DXGI_FORMAT@@3I_KPEBE45@Z
    virtual long Initialize(bool, IUnknown *, ID3D12CommandQueue *, int const &, int const &, unsigned int, uint64_t, unsigned char const *, uint64_t, unsigned char const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UpdateHDRConvertCB@CHDRConverterDx11@@UEAAJ_NPEBUHDRConvertCb@@@Z
    virtual long UpdateHDRConvertCB(bool, HDRConvertCb const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WaitForAll@CHDRConverterDx11@@UEAAJXZ
    virtual long WaitForAll();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CHDRConverterDx11@@UEAA@XZ
    virtual ~CHDRConverterDx11();
};
