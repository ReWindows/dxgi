#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 15 member(s).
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
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetUsersAppGPUPreference@CModule@@SA?AW4DXGI_GPU_PREFERENCE@@XZ
    static int GetUsersAppGPUPreference();
    // Category: Method | Source: PDB Internal
    // Symbol: ?MaximizedWindowedModeFullscreenEnabled@CModule@@QEBA_NAEBUSAdapterDesc@@_N@Z
    bool MaximizedWindowedModeFullscreenEnabled(SAdapterDesc const &, bool) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?MaximizedWindowedModeFullscreenEnabledForGameDVR@CModule@@QEBA_NAEBUSAdapterDesc@@_N@Z
    bool MaximizedWindowedModeFullscreenEnabledForGameDVR(SAdapterDesc const &, bool) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?MaximizedWindowedSwapEffectTransition@CModule@@QEBA_NAEBUSAdapterDesc@@_N@Z
    bool MaximizedWindowedSwapEffectTransition(SAdapterDesc const &, bool) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z
    void RecordJournalImpl(unsigned int, char const *, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?RemoveFactory@CModule@@QEAAXPEAVCDXGIFactory@@AEA_N@Z
    void RemoveFactory(CDXGIFactory *, bool &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReportJournal@CModule@@QEAAXXZ
    void ReportJournal();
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
