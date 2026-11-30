#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 3 member(s).
class CTelemetryHelper {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogDllAttachEvent@CTelemetryHelper@@QEAAXXZ
    void LogDllAttachEvent();
    // Category: Method | Source: PDB Internal
    // Symbol: ?NotifyPerformanceMonitor@CTelemetryHelper@@QEAAXIU_LUID@@@Z
    void NotifyPerformanceMonitor(unsigned int, _LUID);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Register@CTelemetryHelper@@UEAAJXZ
    virtual long Register();
};
