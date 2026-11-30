#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 6 member(s).
class SdbHelper {
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitDatabase@SdbHelper@@QEAAJPEBGP6AXJPEBD1H@Z@Z
    long InitDatabase(unsigned short const *, void ( *)(long, char const *, char const *, int));
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryDirectXDatabaseForAppDataImpl@SdbHelper@@QEAAJW4DX_DATABASE_QUERY_TYPE@@PEAXPEAIPEBG_NP6AXJPEBD5H@Z@Z
    long QueryDirectXDatabaseForAppDataImpl(int, void *, unsigned int *, unsigned short const *, bool, void ( *)(long, char const *, char const *, int));
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryDirectXDatabaseForConfigImpl@SdbHelper@@QEAAJW4DX_DATABASE_CONFIG_QUERY_TYPE@@PEAXPEAIP6AXJPEBD3H@Z@Z
    long QueryDirectXDatabaseForConfigImpl(int, void *, unsigned int *, void ( *)(long, char const *, char const *, int));
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseDatabase@SdbHelper@@QEAAXXZ
    void ReleaseDatabase();
private:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDirectXDatabaseFullPath@SdbHelper@@AEAAPEBGPEAGIP6AXJPEBD1H@Z@Z
    unsigned short const * GetDirectXDatabaseFullPath(unsigned short *, unsigned int, void ( *)(long, char const *, char const *, int));
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryDirectXDatabaseImpl@SdbHelper@@AEAAJPEBGKPEAXPEAI0_NP6AXJPEBD4H@Z@Z
    long QueryDirectXDatabaseImpl(unsigned short const *, unsigned long, void *, unsigned int *, unsigned short const *, bool, void ( *)(long, char const *, char const *, int));
};
