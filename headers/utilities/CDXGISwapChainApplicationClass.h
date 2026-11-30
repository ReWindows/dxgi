#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 4 member(s).
class CDXGISwapChainApplicationClass {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?ApplySwapChainCreationStateFullScreen@CDXGISwapChainApplicationClass@@UEAAJPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@@Z
    virtual long ApplySwapChainCreationStateFullScreen(DXGI_SWAP_CHAIN_DESC_INTERNAL *);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CDXGISwapChainApplicationClass@@QEAA@AEBUTConstructorArgs@CDXGISwapChain@@PEAUILockOwner@@@Z
    CDXGISwapChainApplicationClass(WindissectOpaque const &, ILockOwner *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetControllingUnknown@CDXGISwapChainApplicationClass@@UEAAPEAUIUnknown@@XZ
    virtual IUnknown * GetControllingUnknown();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CDXGISwapChainApplicationClass@@QEAA@XZ
    ~CDXGISwapChainApplicationClass();
};
