#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 1 member(s).
class PerAppUserSettingsHelper {
public:
    class AutoString;
public:
    // Category: Method | Source: PDB Internal
    // Symbol: ?QueryUserSettings@PerAppUserSettingsHelper@@QEAAJW4DX_DATABASE_QUERY_TYPE@@PEAGIPEBGP6AXJPEBD3H@Z@Z
    long QueryUserSettings(int, unsigned short *, unsigned int, unsigned short const *, void ( *)(long, char const *, char const *, int));
};
