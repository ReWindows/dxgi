#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 9 member(s).
class SdbHelper {
public:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSourceType@SdbHelper@@QEBA?AW4DX_DB_SOURCE@@XZ
    int GetSourceType() const;
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitDatabase@SdbHelper@@QEAAJPEBGP6AXJPEBD1H@Z@Z
    long InitDatabase(unsigned short const *, void ( *)(long, char const *, char const *, int));
    // Category: Method | Source: PDB Internal
    // Symbol: ?InitDatabase@SdbHelper@@QEAAJW4DX_DB_SOURCE@@P6AXJPEBD1H@Z@Z
    long InitDatabase(int, void ( *)(long, char const *, char const *, int));
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryDirectXDatabaseForAppDataImpl@SdbHelper@@QEAAJW4DX_DATABASE_QUERY_TYPE@@PEAXPEAIPEBG_NP6AXJPEBD5H@Z@Z
    long QueryDirectXDatabaseForAppDataImpl(int, void *, unsigned int *, unsigned short const *, bool, void ( *)(long, char const *, char const *, int));
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryDirectXDatabaseForConfigImpl@SdbHelper@@QEAAJW4DX_DATABASE_CONFIG_QUERY_TYPE@@PEAXPEAIP6AXJPEBD3H@Z@Z
    long QueryDirectXDatabaseForConfigImpl(int, void *, unsigned int *, void ( *)(long, char const *, char const *, int));
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseDatabase@SdbHelper@@QEAAXXZ
    void ReleaseDatabase();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0SdbHelper@@QEAA@XZ
    SdbHelper();
private:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDirectXDatabaseFullPath@SdbHelper@@AEAAJW4DX_DB_SOURCE@@PEAGIP6AXJPEBD2H@Z@Z
    long GetDirectXDatabaseFullPath(int, unsigned short *, unsigned int, void ( *)(long, char const *, char const *, int));
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryDirectXDatabaseImpl@SdbHelper@@AEAAJPEBGKPEAXPEAI0_NP6AXJPEBD4H@Z@Z
    long QueryDirectXDatabaseImpl(unsigned short const *, unsigned long, void *, unsigned int *, unsigned short const *, bool, void ( *)(long, char const *, char const *, int));
};
