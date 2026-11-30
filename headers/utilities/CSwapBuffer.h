#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 8 member(s).
class CSwapBuffer {
public:
    // Category: Refcount | Source: PE Export
    // Symbol: ?AddRef@CSwapBuffer@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CSwapBuffer@@QEAA@PEAVCDXGISwapPool@@PEBUDXGI_SWAP_BUFFER_DESC@@@Z
    CSwapBuffer(CDXGISwapPool *, DXGI_SWAP_BUFFER_DESC const *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetBindId@CSwapBuffer@@UEAA_KXZ
    virtual uint64_t GetBindId();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetCompositionSurface@CSwapBuffer@@UEAAPEAXXZ
    virtual void * GetCompositionSurface();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDesc@CSwapBuffer@@UEAAXPEAUDXGI_SWAP_BUFFER_DESC@@@Z
    virtual void GetDesc(DXGI_SWAP_BUFFER_DESC *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@CSwapBuffer@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@CSwapBuffer@@UEAAKXZ
    virtual unsigned long Release();
};
