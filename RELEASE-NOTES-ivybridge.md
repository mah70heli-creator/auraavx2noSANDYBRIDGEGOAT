**Unofficial build of [VODKA](https://github.com/skuza-oss/vodka) v0.7.0 that runs on CPUs without AVX2** (Ivy Bridge, Sandy Bridge-E and similar). It is upstream VODKA plus one patch: a translator that rewrites the AVX2/FMA/BMI instructions of the game at load. See `IVYBRIDGE.md`.

Not supported by skuza. Needs an RTX card (upstream's GPU requirements are unchanged). GTX 10 cards need the Pascal build instead.

**Reported working** by one tester on an RTX 2060 6 GB with a CPU without AVX2: no bugs, about 30 fps but a bit unstable (6 GB of VRAM is tight). Please report your hardware and result, with the newest file in `logs\` if something fails.

### Install
1. Check the zip against `SHA256-ivybridge.txt` (`Get-FileHash -Algorithm SHA256 <zip>`).
2. Unzip it somewhere outside the game folder.
3. In PowerShell, in that folder: `.\scripts\get-runtimes.ps1` (downloads D3D12, DLSS, FSR and the other runtimes).
4. Run: `.\vodka.exe run "F:\path\to\game_scarlett_master.exe" --execute --console series-s`

The first start compiles pipelines and takes a long time. With 6 GB of VRAM, lower the texture quality if it stutters.

You supply your own copy of the game. GPL-3.0.
