#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 7 member(s).
class InterfaceAndModuleRef {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@InterfaceAndModuleRef@@UEAAKXZ
    virtual unsigned long AddRef();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0InterfaceAndModuleRef@@QEAA@PEAUIUnknown@@PEAUHINSTANCE__@@@Z
    InterfaceAndModuleRef(IUnknown *, HINSTANCE__*);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@InterfaceAndModuleRef@@UEAAJAEBU_GUID@@PEAPEAX@Z
    virtual long QueryInterface(_GUID const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@InterfaceAndModuleRef@@UEAAKXZ
    virtual unsigned long Release();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1InterfaceAndModuleRef@@UEAA@XZ
    virtual ~InterfaceAndModuleRef();
};
