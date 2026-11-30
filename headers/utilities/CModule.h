#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 20 member(s).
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
    // Symbol: ?EvaluateBufferUpgradeEligibility@CModule@@QEAA_N_N@Z
    bool EvaluateBufferUpgradeEligibility(bool);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetUsersAppGPUPreference@CModule@@SA?AW4DXGI_GPU_PREFERENCE@@XZ
    static int GetUsersAppGPUPreference();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?HasAnyHdrOutput@CModule@@QEAA_NXZ
    bool HasAnyHdrOutput();
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitBufferUpgradeEligibility@CModule@@QEAAXXZ
    void InitBufferUpgradeEligibility();
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitWindowedSwapEffectUpgrade@CModule@@QEAAXXZ
    void InitWindowedSwapEffectUpgrade();
    // Category: Method | Source: PDB Internal
    // Symbol: ?MaximizedWindowedModeFullscreenEnabled@CModule@@QEBA_NAEBUSAdapterDesc@@_N@Z
    bool MaximizedWindowedModeFullscreenEnabled(SAdapterDesc const &, bool) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?MaximizedWindowedModeFullscreenEnabledForGameDVR@CModule@@QEBA_NAEBUSAdapterDesc@@_N@Z
    bool MaximizedWindowedModeFullscreenEnabledForGameDVR(SAdapterDesc const &, bool) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?MaximizedWindowedSwapEffectTransition@CModule@@QEBA_NAEBUSAdapterDesc@@@Z
    bool MaximizedWindowedSwapEffectTransition(SAdapterDesc const &) const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?RecordJournalImpl@CModule@@QEAAXIPEBD_N@Z
    void RecordJournalImpl(unsigned int, char const *, bool);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReportJournal@CModule@@QEAAXXZ
    void ReportJournal();
    // Category: Method | Source: PDB Internal
    // Symbol: ?SDKLoadLibraryW@CModule@@QEAAPEAUHINSTANCE__@@PEBG@Z
    HINSTANCE__* SDKLoadLibraryW(unsigned short const *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?WindowedSwapEffectUpgradePerAppDisabled@CModule@@QEBA_NXZ
    bool WindowedSwapEffectUpgradePerAppDisabled() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?WindowedSwapEffectUpgradeWriteApplicableFlag@CModule@@QEAAXXZ
    void WindowedSwapEffectUpgradeWriteApplicableFlag();
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1CModule@@UEAA@XZ
    virtual ~CModule();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryMaximizedWindowedFullscreen@CModule@@AEAAXXZ
    void QueryMaximizedWindowedFullscreen();
};
