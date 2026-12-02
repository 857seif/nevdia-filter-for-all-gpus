# Game Filter

Screen filter for games: vibrance, contrast, gamma, colour temperature, split toning and more, using native GPU vibrance (NVIDIA / AMD / Intel), the Windows gamma ramp and the Windows colour matrix.

No drivers, no hooks, no injection.

Build: `cargo build --release` (Windows 10/11). Binary: `target/release/game-filter.exe`.

Use: Games > Add game EXE > Play. Use Borderless / Windowed Fullscreen.

Ctrl+Alt+A on/off, Ctrl+Alt+Up/Down strength, Ctrl+Alt+F12 filtered screenshot (enable in Settings).

If colours look wrong after a crash: `game-filter.exe --restore-display`.

Looks: about 100 presets in 10 categories, search, favorites (right-click a look), surprise me, A/B blend, scheduled looks.
Ctrl+Alt+Right/Left next/previous look, Ctrl+Alt+R random, Ctrl+Alt+0 back to your look.
