#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 16 member(s).
class CHDRConverter {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@CHDRConverter@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CHDRConverter@@QEAA@XZ
    CHDRConverter();
    // Category: Method | Source: PDB Internal
    // Symbol: ?CheckSupport@CHDRConverter@@UEAAJAEAU_LUID@@IPEAUIUnknown@@AEBW4DXGI_FORMAT@@AEBW4DXGI_COLOR_SPACE_TYPE@@AEAW44@AEAW45@@Z
    virtual long CheckSupport(_LUID &, unsigned int, IUnknown *, int const &, int const &, int &, int &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Convert@CHDRConverter@@UEAAJPEAUIUnknown@@PEAUID3D12CommandQueue@@PEAUIDXGIResource@@II2@Z
    virtual long Convert(IUnknown *, ID3D12CommandQueue *, IDXGIResource *, unsigned int, unsigned int, IDXGIResource *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Flush@CHDRConverter@@UEAAJXZ
    virtual long Flush();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Initialize@CHDRConverter@@UEAAJPEAUIUnknown@@PEAUID3D12CommandQueue@@AEBW4DXGI_FORMAT@@2I@Z
    virtual long Initialize(IUnknown *, ID3D12CommandQueue *, int const &, int const &, unsigned int);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CHDRConverter@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CHDRConverter@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Reset@CHDRConverter@@UEAAXXZ
    virtual void Reset();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CHDRConverter@@QEAA@XZ
    ~CHDRConverter();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Cleanup@CHDRConverter@@AEAAX_N@Z
    void Cleanup(bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DeterminePaperWhiteNits@CHDRConverter@@AEAAJAEAM@Z
    long DeterminePaperWhiteNits(float &);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCompensatedMaxLuminance@CHDRConverter@@AEAAJAEAM@Z
    long GetCompensatedMaxLuminance(float &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?OnPaperWhiteBrightnessChange@CHDRConverter@@AEAAJXZ
    long OnPaperWhiteBrightnessChange();
    // Category: Method | Source: PDB Internal
    // Symbol: ?OnStrengthChange@CHDRConverter@@AEAAJI@Z
    long OnStrengthChange(unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReadAutoHDRRegConfig@CHDRConverter@@AEAAXPEA_NPEAW4MAXTVNITS@@PEAUSCREEN_SPLIT_MODES_VALUE@@@Z
    void ReadAutoHDRRegConfig(bool *, int *, SCREEN_SPLIT_MODES_VALUE *);
};
