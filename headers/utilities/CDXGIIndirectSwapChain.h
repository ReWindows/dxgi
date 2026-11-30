#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 22 member(s).
class CDXGIIndirectSwapChain {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AcquireBuffer@CDXGIIndirectSwapChain@@UEAAJPEAIPEAPEAUIDXGIResource@@@Z
    virtual long AcquireBuffer(unsigned int *, IDXGIResource * *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CDXGIIndirectSwapChain@@QEAA@AEBUTConstructorArgs@0@PEAUILockOwner@@@Z
    CDXGIIndirectSwapChain(WindissectOpaque const &, ILockOwner *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FinalConstruct@CDXGIIndirectSwapChain@@QEAAXAEBUTConstructorArgs@1@@Z
    void FinalConstruct(WindissectOpaque const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FinalRelease@CDXGIIndirectSwapChain@@QEAAXXZ
    void FinalRelease();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
    virtual long GetGlobalMetaData(unsigned int, void *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAI@Z
    virtual long GetMetaData(unsigned int, void *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseAndAcquireBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAXPEAIPEAPEAUIDXGIResource@@@Z
    virtual long ReleaseAndAcquireBuffer(unsigned int, void *, unsigned int *, IDXGIResource * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseBuffer@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
    virtual long ReleaseBuffer(unsigned int, void *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetForOutput@CDXGIIndirectSwapChain@@QEAAJPEAUIDXGIOutput@@PEAUIUnknown@@@Z
    long SetForOutput(IDXGIOutput *, IUnknown *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetGlobalMetaData@CDXGIIndirectSwapChain@@UEAAJIPEAX@Z
    virtual long SetGlobalMetaData(unsigned int, void *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetMetaData@CDXGIIndirectSwapChain@@QEAAJIPEAX_N@Z
    long SetMetaData(unsigned int, void *, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?StopIndirectDisplaySession@CDXGIIndirectSwapChain@@QEAAXPEAUIDXGIOutput@@PEAUIUnknown@@@Z
    void StopIndirectDisplaySession(IDXGIOutput *, IUnknown *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?UCBreakCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
    virtual void UCBreakCyclicReferences();
    // Category: Method | Source: PDB Internal
    // Symbol: ?UCEstablishCyclicReferences@CDXGIIndirectSwapChain@@UEAAXXZ
    virtual void UCEstablishCyclicReferences();
    // Category: Method | Source: PDB Internal
    // Symbol: ?UCQueryInterface@CDXGIIndirectSwapChain@@UEAAJKAEBU_GUID@@PEAPEAX@Z
    virtual long UCQueryInterface(unsigned long, _GUID const &, void * *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CDXGIIndirectSwapChain@@QEAA@XZ
    ~CDXGIIndirectSwapChain();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?Create@CDXGIIndirectSwapChain@@AEAAXPEBU_SECURITY_ATTRIBUTES@@KPEBGKPEAPEAUIDXGIResource@@PEAX@Z
    void Create(_SECURITY_ATTRIBUTES const *, unsigned long, unsigned short const *, unsigned long, IDXGIResource * *, void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?FlushDevice@CDXGIIndirectSwapChain@@AEAAXXZ
    void FlushDevice();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetMetaDataInternal@CDXGIIndirectSwapChain@@AEAAJIPEAXPEAI_N@Z
    long GetMetaDataInternal(unsigned int, void *, unsigned int *, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?HResultFromNT@CDXGIIndirectSwapChain@@CAJJ@Z
    static long HResultFromNT(long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitThunks@CDXGIIndirectSwapChain@@AEAAJXZ
    long InitThunks();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Open@CDXGIIndirectSwapChain@@AEAAXPEAXKHPEBG0K@Z
    void Open(void *, unsigned long, int, unsigned short const *, void *, unsigned long);
};
