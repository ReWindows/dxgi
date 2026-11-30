#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 5 member(s).
class exception {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0exception@@QEAA@XZ
    exception();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0exception@@QEAA@AEBV0@@Z
    exception(exception const &);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0exception@@QEAA@AEBQEBD@Z
    exception(char const * const &);
    // Category: Method | Source: PDB Internal
    // Symbol: ?what@exception@@UEBAPEBDXZ
    virtual char const * what() const;
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1exception@@UEAA@XZ
    virtual ~exception();
};
