#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 4 member(s).
class CDXGIMutexInSeparateThread {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AcquireMutex@CDXGIMutexInSeparateThread@@QEAAJXZ
    long AcquireMutex();
    // Category: Method | Source: PDB Internal
    // Symbol: ?DestroyMutex@CDXGIMutexInSeparateThread@@QEAAXXZ
    void DestroyMutex();
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitMutex@CDXGIMutexInSeparateThread@@QEAAJPEBG@Z
    long InitMutex(unsigned short const *);
protected:
    // Category: Method | Source: PDB Internal
    // Symbol: ?WorkerThread@CDXGIMutexInSeparateThread@@KAKPEAX@Z
    static unsigned long WorkerThread(void *);
};
