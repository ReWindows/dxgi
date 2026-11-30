#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 15 member(s).
namespace winrt::impl {
class error_info_fallback {
public:
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?AddRef@error_info_fallback@impl@winrt@@UEAAIXZ
    virtual unsigned int AddRef();
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDescription@error_info_fallback@impl@winrt@@UEAAHPEAPEAG@Z
    virtual int GetDescription(unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetErrorDetails@error_info_fallback@impl@winrt@@UEAAHPEAPEAGPEAH00@Z
    virtual int GetErrorDetails(unsigned short * *, int *, unsigned short * *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetGUID@error_info_fallback@impl@winrt@@UEAAHPEAUguid@3@@Z
    virtual int GetGUID(::winrt::guid *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetHelpContext@error_info_fallback@impl@winrt@@UEAAHPEAI@Z
    virtual int GetHelpContext(unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetHelpFile@error_info_fallback@impl@winrt@@UEAAHPEAPEAG@Z
    virtual int GetHelpFile(unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetReference@error_info_fallback@impl@winrt@@UEAAHPEAPEAG@Z
    virtual int GetReference(unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetSource@error_info_fallback@impl@winrt@@UEAAHPEAPEAG@Z
    virtual int GetSource(unsigned short * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?QueryInterface@error_info_fallback@impl@winrt@@UEAAHAEBUguid@3@PEAPEAX@Z
    virtual int QueryInterface(::winrt::guid const &, void * *);
    // Category: Refcount | Source: PDB Internal
    // Symbol: ?Release@error_info_fallback@impl@winrt@@UEAAIXZ
    virtual unsigned int Release();
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0error_info_fallback@impl@winrt@@QEAA@HPEAX@Z
    error_info_fallback(int, void *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1error_info_fallback@impl@winrt@@QEAA@XZ
    ~error_info_fallback();
};
} // namespace winrt::impl
