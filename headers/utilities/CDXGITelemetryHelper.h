#pragma once
#include "../windissect_forwards.h"

// Reconstructed from dxgi.dll by Windissect. 12 member(s).
class CDXGITelemetryHelper {
public:
    // Category: Ctor | Source: PDB Internal
    // Symbol: ??0CDXGITelemetryHelper@@QEAA@XZ
    CDXGITelemetryHelper();
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateSwapChainDDAEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChainDWM1@@J@Z
    void LogCreateSwapChainDDAEvent(DXGI_SWAP_CHAIN_DESC1const *, IDXGISwapChainDWM1* *, long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateSwapChainDWMEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z
    void LogCreateSwapChainDWMEvent(DXGI_SWAP_CHAIN_DESC1const *, DXGI_SWAP_CHAIN_FULLSCREEN_DESC const *, IDXGISwapChainDWM * *, long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChainDWM@@J@Z
    void LogCreateSwapChainEvent(DXGI_SWAP_CHAIN_DESC const *, IDXGISwapChainDWM * *, long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateSwapChainEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC@@PEAPEAUIDXGISwapChain@@J@Z
    void LogCreateSwapChainEvent(DXGI_SWAP_CHAIN_DESC const *, IDXGISwapChain * *, long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateSwapChainForCompositionEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
    void LogCreateSwapChainForCompositionEvent(DXGI_SWAP_CHAIN_DESC1const *, IDXGISwapChain1* *, long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateSwapChainForCompositionSurfaceHandleEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
    void LogCreateSwapChainForCompositionSurfaceHandleEvent(DXGI_SWAP_CHAIN_DESC1const *, IDXGISwapChain1* *, long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateSwapChainForCoreWindowEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEAPEAUIDXGISwapChain1@@J@Z
    void LogCreateSwapChainForCoreWindowEvent(DXGI_SWAP_CHAIN_DESC1const *, IDXGISwapChain1* *, long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateSwapChainForHwndEvent@CDXGITelemetryHelper@@QEAAXPEBUDXGI_SWAP_CHAIN_DESC1@@PEBUDXGI_SWAP_CHAIN_FULLSCREEN_DESC@@PEAPEAUIDXGISwapChain1@@J@Z
    void LogCreateSwapChainForHwndEvent(DXGI_SWAP_CHAIN_DESC1const *, DXGI_SWAP_CHAIN_FULLSCREEN_DESC const *, IDXGISwapChain1* *, long);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogResizeBuffersFullscreenProxyModeEvent@CDXGITelemetryHelper@@QEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@PEAUIDXGIResource@@@Z
    void LogResizeBuffersFullscreenProxyModeEvent(DXGI_SWAP_CHAIN_DESC_INTERNAL *, IDXGIResource *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogSetRotationEvent@CDXGITelemetryHelper@@QEAAXW4DXGI_MODE_ROTATION@@@Z
    void LogSetRotationEvent(int);
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?LogCreateSwapChainEvent_Worker@CDXGITelemetryHelper@@AEAAXPEAUDXGI_SWAP_CHAIN_DESC_INTERNAL@@_NJW4DXGI_TLM_CREATE_SWAP_CHAIN_API@@@Z
    void LogCreateSwapChainEvent_Worker(DXGI_SWAP_CHAIN_DESC_INTERNAL *, bool, long, int);
};
