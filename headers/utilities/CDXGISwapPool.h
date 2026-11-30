#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 28 member(s).
class CDXGISwapPool {
public:
    // Category: Method | Source: PE Export
    // Symbol: ?AcquireBuffer@CDXGISwapPool@@UEAAJPEAUIDXGIResource@@I@Z
    virtual long AcquireBuffer(IDXGIResource *, unsigned int);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CDXGISwapPool@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
    CDXGISwapPool(WindissectOpaque const &, ILockOwner *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CopyFrontBuffer@CDXGISwapPool@@UEAAJPEAUIDXGIResource@@PEAUIDXGISwapBuffer@@@Z
    virtual long CopyFrontBuffer(IDXGIResource *, IDXGISwapBuffer *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateSwapBuffer@CDXGISwapPool@@UEAAJPEAXPEBUDXGI_SWAP_BUFFER_DESC@@PEAPEAUIDXGISwapBuffer@@@Z
    virtual long CreateSwapBuffer(void *, DXGI_SWAP_BUFFER_DESC const *, IDXGISwapBuffer * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DestroyFence@CDXGISwapPool@@QEAAXXZ
    void DestroyFence();
    // Category: Accessor | Source: PE Export
    // Symbol: ?GetCurrentCommandQueue@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long GetCurrentCommandQueue(_GUID const &, void * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDesc@CDXGISwapPool@@UEAAXPEAUDXGI_SWAP_POOL_DESC@@@Z
    virtual void GetDesc(DXGI_SWAP_POOL_DESC *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDevice@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long GetDevice(_GUID const &, void * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetParent@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long GetParent(_GUID const &, void * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetPrivateData@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAIPEAX@Z
    virtual long GetPrivateData(_GUID const &, unsigned int *, void *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetResourceParent@CDXGISwapPool@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long GetResourceParent(_GUID const &, void * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Present@CDXGISwapPool@@UEAAJIPEBQEAUIDXGISwapBuffer@@I0PEBUtagPOINT@@0PEBUtagRECT@@@Z
    virtual long Present(unsigned int, IDXGISwapBuffer * const *, unsigned int, IDXGISwapBuffer * const *, tagPOINT const *, IDXGISwapBuffer * const *, tagRECT const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?PresentBlits@CDXGISwapPool@@QEAAXIPEBQEAUIDXGISwapBuffer@@PEBUtagPOINT@@0PEBUtagRECT@@_K_N@Z
    void PresentBlits(unsigned int, IDXGISwapBuffer * const *, tagPOINT const *, IDXGISwapBuffer * const *, tagRECT const *, uint64_t, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?PresentFlipToken@CDXGISwapPool@@QEAAJPEAUIDXGIResource@@_KAEBU_D3DKMT_FLIPMODEL_PRESENTHISTORYTOKEN@@_NPEBU_D3DKMT_SCATTERBLT@@@Z
    long PresentFlipToken(IDXGIResource *, uint64_t, _D3DKMT_FLIPMODEL_PRESENTHISTORYTOKEN const &, bool, _D3DKMT_SCATTERBLT const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?PresentNewFrontBuffers@CDXGISwapPool@@QEAAXIPEBQEAUIDXGISwapBuffer@@_K_N@Z
    void PresentNewFrontBuffers(unsigned int, IDXGISwapBuffer * const *, uint64_t, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?PresentValidate@CDXGISwapPool@@QEAAXIPEBQEAUIDXGISwapBuffer@@I0PEBUtagPOINT@@0PEBUtagRECT@@@Z
    void PresentValidate(unsigned int, IDXGISwapBuffer * const *, unsigned int, IDXGISwapBuffer * const *, tagPOINT const *, IDXGISwapBuffer * const *, tagRECT const *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetPrivateData@CDXGISwapPool@@UEAAJAEBU_GUID@@IPEBX@Z
    virtual long SetPrivateData(_GUID const &, unsigned int, void const *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetPrivateDataInterface@CDXGISwapPool@@UEAAJAEBU_GUID@@PEBUIUnknown@@@Z
    virtual long SetPrivateDataInterface(_GUID const &, IUnknown const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?SyncPresent@CDXGISwapPool@@UEAAJIPEBQEAUIDXGISwapBuffer@@I0PEBUtagPOINT@@0PEBUtagRECT@@_K@Z
    virtual long SyncPresent(unsigned int, IDXGISwapBuffer * const *, unsigned int, IDXGISwapBuffer * const *, tagPOINT const *, IDXGISwapBuffer * const *, tagRECT const *, uint64_t);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UCBreakCyclicReferences@CDXGISwapPool@@UEAAXXZ
    virtual void UCBreakCyclicReferences();
    // Category: Method | Source: PDB Internal
    // Symbol: ?UCEstablishCyclicReferences@CDXGISwapPool@@UEAAXXZ
    virtual void UCEstablishCyclicReferences();
    // Category: Method | Source: PDB Internal
    // Symbol: ?UCQueryInterface@CDXGISwapPool@@UEAAJKAEBU_GUID@@PEAPEAX@Z
    virtual long UCQueryInterface(unsigned long, _GUID const &, void * *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CDXGISwapPool@@QEAA@XZ
    ~CDXGISwapPool();
};
