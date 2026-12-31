
## [0.5.4](https://github.com/pkgforge/squishy/compare/v0.5.3...v0.5.4) - 2026-12-31

### 🐛 Bug Fixes

- Handle malformed images without crashing - ([fb03f6e](https://github.com/pkgforge/squishy/commit/fb03f6e04ab4876dccdbf018157ea88146f936a8))
- Keep image extraction inside the destination - ([edc11ab](https://github.com/pkgforge/squishy/commit/edc11ab3c52daefbf03821716777abbf3fd29f45))

## [0.5.3](https://github.com/pkgforge/squishy/compare/v0.5.2...v0.5.3) - 2026-09-28

### ⛰️  Features

- Add `SquashFS::extract`, which preserves symlink targets - ([4972ad7](https://github.com/pkgforge/squishy/commit/4972ad7254d98aac2783e5d6c1e9a8664d671e1c))

## [0.5.2](https://github.com/pkgforge/squishy/compare/v0.5.1...v0.5.2) - 2026-07-19

### 🐛 Bug Fixes

- *(appimage)* Rank root desktop file first when searching - ([982399c](https://github.com/pkgforge/squishy/commit/982399c0c014876124b3a1a69118c695d051aa27))

## [0.5.1](https://github.com/pkgforge/squishy/compare/v0.5.0...v0.5.1) - 2026-06-25

### 🐛 Bug Fixes

- *(appimage)* [**breaking**] Check the contents of desktop files instead of trusting their names - ([d2a8549](https://github.com/pkgforge/squishy/commit/d2a85493f7b001853d58411ca75d5f4514f5a2a8))

### 📚 Documentation

- Mention DwarFS support - ([a71accb](https://github.com/pkgforge/squishy/commit/a71accb16ca5508a41fb91469fbdb0f3f34ec139))

## [0.5.0](https://github.com/pkgforge/squishy/compare/v0.4.0...v0.5.0) - 2026-03-31

### 🚜 Refactor

- Inline the dwarfs library to replace the external dependency - ([98830ea](https://github.com/pkgforge/squishy/commit/98830ead5f2e4a2a3e03f37ee3c49143d0cf7313))

## [0.4.0](https://github.com/pkgforge/squishy/compare/81ba98e7d44768a79e9866f35619997252b92ba2...v0.4.0) - 2025-12-28

### ⛰️  Features

- [**breaking**] Add DwarFS support - ([260679c](https://github.com/pkgforge/squishy/commit/260679c4bf4de534ae189b0b89aff7ffad656d3b))

## [0.3.2](https://github.com/pkgforge/squishy/compare/v0.3.1...81ba98e7d44768a79e9866f35619997252b92ba2) - 2025-01-14

### 🚜 Refactor

- *(cli)* Use the library to find the AppImage offset - ([81ba98e](https://github.com/pkgforge/squishy/commit/81ba98e7d44768a79e9866f35619997252b92ba2))

### ◀️ Revert

- [**breaking**] Remove the check for static AppImages, which was flawed - ([bbbd201](https://github.com/pkgforge/squishy/commit/bbbd201de18f404ed211435c25421c45f16f85c4))

## [0.3.1](https://github.com/pkgforge/squishy/compare/v0.3.0...v0.3.1) - 2025-01-10

### ⛰️  Features

- Add function to check if an AppImage is static - ([a726e1a](https://github.com/pkgforge/squishy/commit/a726e1ad88aefbf2392edcc5460ffc3fabf50e2c))

## [0.3.0](https://github.com/pkgforge/squishy/compare/v0.2.2...v0.3.0) - 2024-12-01

### ⛰️  Features

- Add AppImage support in the library - ([5e2a0ed](https://github.com/pkgforge/squishy/commit/5e2a0ed0007154bcd39af77fdf0f4790739257d0))

## [0.2.2](https://github.com/pkgforge/squishy/compare/v0.2.1...v0.2.2) - 2024-11-16

### 🐛 Bug Fixes

- *(cli)* Fix metainfo extraction - ([cc0b272](https://github.com/pkgforge/squishy/commit/cc0b27280531a53b035c7dc1ddb9df9fd8a500fd))

### 📚 Documentation

- Update readme - ([c3327fe](https://github.com/pkgforge/squishy/commit/c3327fe5062664a52746816a1fa9affdcb5232b3))

## [0.2.1](https://github.com/pkgforge/squishy/compare/v0.2.0...v0.2.1) - 2024-11-15

### ⛰️  Features

- Add a parallel iterator over entries - ([d84e33a](https://github.com/pkgforge/squishy/commit/d84e33a84ed23d275789674067edec947793bb37))

## [0.2.0](https://github.com/pkgforge/squishy/compare/v0.1.2...v0.2.0) - 2024-11-15

### ⛰️  Features

- *(cli)* Add the `unsquashfs` command - ([e4e87ba](https://github.com/pkgforge/squishy/commit/e4e87ba6d52d79614ac6860b5217f69edc0a45e1))

### ⚡ Performance

- [**breaking**] Improve write performance - ([6cb4d94](https://github.com/pkgforge/squishy/commit/6cb4d940304ec8aac9be4b46f7a8a75da5924e0d))

## [0.1.2](https://github.com/pkgforge/squishy/compare/v0.1.1...v0.1.2) - 2024-11-14

### ⛰️  Features

- *(cli)* Name extracted files after the AppImage by default - ([bcafa52](https://github.com/pkgforge/squishy/commit/bcafa52710696b3caf7a15e0a0f1cfdf251ee26b))

## [0.1.1](https://github.com/pkgforge/squishy/compare/3357d8ebff23abbb517ca6a2a67e022ba88f65cf...v0.1.1) - 2024-11-10

### ⛰️  Features

- [**breaking**] Allow a custom offset - ([e4b1ae8](https://github.com/pkgforge/squishy/commit/e4b1ae8e8eb69b16c516bfe550fcaaeaeed8af44))
- *(cli)* [**breaking**] Make the filter optional and improve offset detection - ([a154ec4](https://github.com/pkgforge/squishy/commit/a154ec4da785611101ff20d73d2e23816136d5a3))

## [0.1.0] - 2024-11-08

### ⛰️  Features

- Read files from SquashFS images - ([b4be4d6](https://github.com/pkgforge/squishy/commit/b4be4d603c02c37c8de8128f5ba1a07fcce18fc1))
- *(cli)* Add the `squishy` binary - ([2882d14](https://github.com/pkgforge/squishy/commit/2882d147c345c786aea8f8dbc6c6ce4e0ffe1657))

### 📚 Documentation

- Add readme - ([bb0ae92](https://github.com/pkgforge/squishy/commit/bb0ae9228cd639eb488bab06c3a731dbd88a2907))
