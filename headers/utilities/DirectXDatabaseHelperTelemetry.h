#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 7 member(s).
class DirectXDatabaseHelperTelemetry {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogDListsQueryResults@DirectXDatabaseHelperTelemetry@@SAXPEBGW4GENERAL_GPU_PREFERENCE@@AEBU_LUID@@AEB_KHIHH@Z
    static void LogDListsQueryResults(unsigned short const *, int, _LUID const &, uint64_t const &, int, unsigned int, int, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogDuplicateAppEntryInDatabase@DirectXDatabaseHelperTelemetry@@SAXPEBGIIPEAU_GUID@@0I@Z
    static void LogDuplicateAppEntryInDatabase(unsigned short const *, unsigned int, unsigned int, _GUID *, unsigned short const *, unsigned int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?SanitizeProcessName@DirectXDatabaseHelperTelemetry@@SAPEBGPEBG@Z
    static unsigned short const * SanitizeProcessName(unsigned short const *);
};
