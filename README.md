# dxgi

What `dxgi` looks like in every Windows build since Windows 10: its classes,
functions, types and vtables, recovered by [Windissect](https://github.com/razecrs/windissect).

35 distinct binaries so far. Each is one commit, tagged `bin-<key>`.
Which Windows builds shipped which binary is in
[ReWindows/index](https://github.com/ReWindows/index).

## Read it

- `headers/`: recovered C++ class headers.
- `rust/`: generated Rust bindings.
- `structure/`: everything Windissect knows, without addresses, one record per line.
  This is the part to diff.
- `layout/`: the addresses, by record.

## Compare two binaries

```sh
git diff bin-<old key> bin-<new key> -- structure headers
```

The full IR of each binary, with the evidence behind every claim, is attached to the
release of the same name. Without it, rebuild everything but the evidence from the repo:

```sh
windissect rewindows join . --without-build --out ir.json
windissect diff old.json ir.json --markdown-out changes.md
```

Binaries and PDBs come from Microsoft's symbol server, found through
[Winbindex](https://winbindex.m417z.com) by m417z.

## Binaries

| binary | first shipped in | analysis |
| --- | --- | ---: |
| `1436498218-A8C103F9D20940F9A390E2A087612E61-1` | Windows 10.0.10240.0 | 3 |
| `1438227450-65D9A92462E9457491A477AFE6AD2D1E-1` | Windows 10.0.10240.17071 | 3 |
| `1473221678-B82B6FF4ED4546599F38742C61D4A0BF-1` | Windows 10.0.10240.17113 | 3 |
| `1519884106-E6BDC66CB88B491E83680996AECF99C0-1` | Windows 10.0.10240.17797 | 3 |
| `1556864920-1E2F670B32964A74BC5CA9D6212F9216-1` | Windows 10.0.10240.18215 | 3 |
| `1646198324-0B5903991FB3461FAFAFDF245364A073-1` | Windows 10.0.10240.19235 | 3 |
| `1719470478-C3182D551D7D4530BE58AE9B5AA537EC-1` | Windows 10.0.10240.20710 | 3 |
| `1722582757-F1558F3C35B3441F8125DD1BD9605637-1` | Windows 10.0.10240.20751 | 3 |
| `1751349907-08C5F4C786A1405D8F16D4BBCF51F3FA-1` | Windows 10.0.10240.21073 | 3 |
| `1446172182-90120F0EB14440528FCE375C34DBC40D-1` | Windows 10.0.10586.0 | 3 |
| `1467344628-6652F487CFB84170BA2B82D1B12C3C75-1` | Windows 10.0.10586.494 | 3 |
| `1468635461-A6BD567C144A4706BF23548807E4B934-1` | Windows 10.0.14393.0 | 3 |
| `1478855909-99702DBC986546378BCF2F8CA3A36B41-1` | Windows 10.0.14393.479 | 3 |
| `1484282616-3A66BE1554CC41A7A1C1A9A4ED346EBD-1` | Windows 10.0.14393.726 | 3 |
| `1488608687-F079A6DF6EB74CF68999622C9092989D-1` | Windows 10.0.14393.953 | 3 |
| `1534995396-C3EEAD168CF5492CA8119089A6749850-1` | Windows 10.0.14393.2457 | 3 |
| `1652584854-083A0000548544D8903DF174A87DB9FB-1` | Windows 10.0.14393.5127 | 3 |
| `2661252058-8E116E63BF2A2F66EAAAD5583AC9E3E9-1` | Windows 10.0.15063.0 | 3 |
| `3574237653-A01C75A75F36885E45FAAAC699C8472F-1` | Windows 10.0.15063.502 | 3 |
| `929006428-EECB311881FD5D607F602E8F077A9953-1` | Windows 10.0.15063.966 | 3 |
| `2037151716-0A72E42F280688563469D3EF31922708-1` | Windows 10.0.16299.0 | 3 |
| `3265264586-300A8761B7BF9A1248DCE812057790CA-1` | Windows 10.0.16299.98 | 3 |
| `1993235514-D466FF4C3E99414AC6963B69DF0F7592-1` | Windows 10.0.17134.0 | 3 |
| `3369783641-F54EFCB8FAB24E281D54F11A261BF68A-1` | Windows 10.0.17134.81 | 3 |
| `3416812680-E6581162D2C54D453D61C2165A1AEE8C-1` | Windows 10.0.17134.112 | 3 |
| `763289880-7FAC75D54A6A7EFF963984B6DF9CAABC-1` | Windows 10.0.17134.1967 | 3 |
| `1799234580-69B73207C47BDA48871EF73259FCD7FA-1` | Windows 10.0.17763.0 | 3 |
| `2344292458-ECF2289168BC2A73E05E8144A9EB94B9-1` | Windows 10.0.17763.774 | 3 |
| `1400692032-78B388E24F7A0054BFD7DF41E946FF96-1` | Windows 10.0.17763.1075 | 3 |
| `624149507-88A9BEFB5259F9FA12E5AC8F18884D76-1` | Windows 10.0.17763.1697 | 3 |
| `1583569777-DDEB81579B1877CFF3B12049D708D5FA-1` | Windows 10.0.17763.2989 | 3 |
| `1511252964-5E9CC76A64EB6CDF7952BE1BB0664944-1` | Windows 10.0.18362.0 | 3 |
| `4159616479-49C68CED9B9D7E9B4DF81534C906B5DC-1` | Windows 10.0.18362.145 | 3 |
| `1285471031-F997B73329EBECCD519FF88606E22DF6-1` | Windows 10.0.18362.267 | 3 |
| `3872240036-7C5033FBFF7F468BFD29DEF2025C4042-1` | Windows 10.0.18362.329 | 3 |
