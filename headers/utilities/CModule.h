#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 11 member(s).
class CModule {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AcquireExclusiveModeMutex@CModule@@QEAAJXZ
    long AcquireExclusiveModeMutex();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CModule@@QEAA@XZ
    CModule();
    // Category: Method | Source: PDB Internal
    // Symbol: ?DllMainInt@CModule@@QEAAHPEAUHINSTANCE__@@KPEAX@Z
    int DllMainInt(HINSTANCE__*, unsigned long, void *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?InsertFactory@CModule@@QEAAXPEAVCDXGIFactory@@@Z
    void InsertFactory(CDXGIFactory *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?MaximizedWindowedModeFullscreenEnabledForGameDVR@CModule@@QEBA_NPEAVCDXGIAdapter@@@Z
    bool MaximizedWindowedModeFullscreenEnabledForGameDVR(CDXGIAdapter *) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z
    void RecordJournalImpl(unsigned int, char const *, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z
    HINSTANCE__* SDKLoadLibraryW(unsigned short const *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CModule@@UEAA@XZ
    virtual ~CModule();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ
    void QueryMaximizedWindowedFullscreen();
};
