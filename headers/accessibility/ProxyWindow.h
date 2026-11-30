#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 6 member(s).
class ProxyWindow {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateProxyWindow@ProxyWindow@@QEAAXPEAUHWND__@@AEBUtagRECT@@@Z
    void CreateProxyWindow(HWND__*, tagRECT const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ProcessCommand@ProxyWindow@@UEAAJW4ProxyWindowCommands@@@Z
    virtual long ProcessCommand(int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ShouldExitThread@ProxyWindow@@UEAA_NXZ
    virtual bool ShouldExitThread();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1ProxyWindow@@QEAA@XZ
    ~ProxyWindow();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateProxyWindowImpl@ProxyWindow@@AEAAXAEBUCreationParams@1@@Z
    void CreateProxyWindowImpl(WindissectOpaque const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?DestroyProxyWindowImpl@ProxyWindow@@AEAAXXZ
    void DestroyProxyWindowImpl();
};
