#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 5 member(s).
class _com_error {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0_com_error@@QEAA@JPEAUIErrorInfo@@_N@Z
    _com_error(long, IErrorInfo *, bool);
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0_com_error@@QEAA@AEBV0@@Z
    _com_error(_com_error const &);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1_com_error@@UEAA@XZ
    virtual ~_com_error();
};
