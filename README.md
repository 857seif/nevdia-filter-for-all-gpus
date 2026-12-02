# 🎮 Game Filter
### Universal GPU Color Enhancement for Windows

<p align="center">
  <strong>One Game Filter. Every GPU. Unlimited Visual Possibilities.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust" />
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6?style=for-the-badge&logo=windows" />
  <img src="https://img.shields.io/badge/GPU-NVIDIA%20%7C%20AMD%20%7C%20Intel-76B900?style=for-the-badge" />
</p>

<p align="center">
  <strong>Take control of how your games look.</strong><br/>
  A native Windows application designed to bring advanced display color grading, visual enhancement, and customizable game-specific profiles to virtually any GPU.
</p>

---

## ✨ Overview

**Game Filter** is a native Windows color-enhancement application written in Rust. It gives you control over your display's visual appearance through a collection of real-time color adjustments, GPU-specific enhancement paths, and customizable visual profiles.

Traditionally, advanced GPU color controls are tied to specific graphics card vendors or their proprietary software. Game Filter aims to make these capabilities accessible across NVIDIA, AMD, and Intel graphics hardware.

Instead of relying on third-party drivers, system-wide hooks, or DLL injection, Game Filter combines native GPU capabilities with Windows display APIs and software-based processing paths.

Whether you're looking for more vibrant colors in competitive games, atmospheric visuals in horror games, cinematic color grading, or a more comfortable display at night, Game Filter provides a unified environment to customize your experience.

### Core Philosophy

- **Universal GPU Support:** Designed for NVIDIA, AMD, and Intel graphics hardware.
- **Native Windows Integration:** Uses Windows APIs and GPU-specific capabilities.
- **No Driver Modifications:** Does not require replacing or modifying graphics drivers.
- **No DLL Injection:** Does not inject code into game processes.
- **Game-Specific Profiles:** Different visual configurations for different games.
- **Customizable Everything:** Fine-tune your display instead of relying on fixed presets.

---

## 🚀 Features

### 🎨 Advanced Color Engine

Game Filter provides an extensive collection of color-grading controls.

| Feature | Description |
|---|---|
| Vibrance | Adjust color intensity and saturation. |
| Contrast | Control the difference between bright and dark areas. |
| Gamma | Adjust midtone brightness. |
| Brightness | Fine-tune overall image brightness. |
| Color Temperature | Shift the image toward warmer or cooler tones. |
| Hue Shift | Modify the overall color hue. |
| RGB Gain | Independently adjust red, green, and blue channels. |
| Chroma Boost | Enhance color intensity. |
| Black Lift | Adjust shadow visibility and black levels. |
| Highlight Roll-off | Control bright-area transitions. |
| Shadow Tint | Apply color adjustments to darker areas. |
| Highlight Tint | Apply color adjustments to brighter areas. |

Additional visual effects include:

- Sharpening
- Clarity enhancement
- Vignette
- Film grain
- Split toning
- Spatial image enhancement

### 🖥️ Universal GPU Architecture

Game Filter is designed to work across different graphics vendors.

Supported GPU families:

- NVIDIA GeForce
- AMD Radeon
- Intel Graphics

The application uses multiple display-processing paths:

1. Native GPU vibrance where supported.
2. Windows Gamma Ramp for display-level adjustments.
3. Windows color matrix processing.
4. Software-based color processing as a fallback.

The actual processing path depends on the detected hardware and available system capabilities.

**Important:** Universal compatibility does not mean every GPU exposes identical hardware controls. Some effects may use different processing paths depending on the graphics hardware.

### 🎮 Game-Specific Profiles

Configure different visual experiences for individual games.

Features include:

- Add games using their executable files.
- Associate visual profiles with individual games.
- Enable or disable individual game profiles.
- Automatically detect the foreground game process.
- Apply the corresponding profile when a configured game becomes active.
- Configure desktop-level visual settings.
- Enable game-only behavior.

This means you can maintain different visual configurations without manually changing your settings every time you launch another game.

### 🎭 Visual Preset Library

Game Filter includes approximately 100 built-in visual presets organized into 10 categories.

| Category | Purpose |
|---|---|
| Shooter | Competitive and tactical visual adjustments. |
| Racing | Vibrant environments and driving visuals. |
| Horror | Darker and atmospheric color grading. |
| Anime | Bright and stylized colors. |
| Retro | Classic gaming-inspired appearances. |
| Film | Cinematic color grading. |
| Mood | Different visual atmospheres. |
| Eyes | Eye-comfort-oriented configurations. |
| Colour-blind | Color adjustment profiles. |
| Creative | Experimental visual effects. |

Preset management features include:

- Search presets.
- Browse by category.
- Save favorite looks.
- Create custom presets.
- Random preset selection.
- A/B preset comparison and blending.
- Scheduled visual profiles.
- Quick visual switching.

### ⚡ Real-Time Controls

Game Filter provides global keyboard shortcuts so you can adjust your experience without constantly opening the application.

| Shortcut | Action |
|---|---|
| `Ctrl + Alt + A` | Toggle Game Filter on/off. |
| `Ctrl + Alt + ↑` | Increase filter strength. |
| `Ctrl + Alt + ↓` | Decrease filter strength. |
| `Ctrl + Alt + →` | Next visual preset. |
| `Ctrl + Alt + ←` | Previous visual preset. |
| `Ctrl + Alt + R` | Apply a random preset. |
| `Ctrl + Alt + 0` | Return to the default selected look. |
| `Ctrl + Alt + F12` | Capture a filtered screenshot (requires enabling the feature in Settings). |

Filter strength supports values between 0% and 150%.

### 🌙 Scheduled Looks & Night Mode

Automate your visual preferences with time-based configurations.

- Configure scheduled presets.
- Set custom activation times.
- Automatically switch between visual profiles.
- Configure night-mode activation hours.
- Apply warmer evening color settings.

The scheduling engine evaluates local system time and selects the appropriate visual configuration.

### 📸 Filtered Screenshots

Capture screenshots with visual enhancements applied.

When screenshot filtering is enabled:

1. Enable the screenshot option in Settings.
2. Press `Ctrl + Alt + F12`.
3. Game Filter captures the monitor containing the mouse cursor.
4. The image is processed using the selected color profile.
5. The resulting PNG is saved automatically.

Default output directory:

```text
%USERPROFILE%\Pictures\Game Filter
```

Supported processing includes color grading, sharpening, clarity, vignette, and grain.

Note: Filtered screenshot processing is separate from the live display pipeline.

### 💾 Persistent Configuration

Game Filter automatically saves its configuration.

Settings include:

- Application preferences.
- Filter strength.
- Game profiles.
- Custom presets.
- Favorites.
- Display configuration.
- Scheduled looks.
- Night-mode preferences.
- Screenshot preferences.
- Startup configuration.

Configuration is stored in JSON format, making it structured and portable.

The application also includes configuration-version handling for compatibility with older settings.

### 🔄 Display Recovery

Display color settings can occasionally remain altered if an application exits unexpectedly.

Game Filter includes a dedicated recovery command:

```powershell
game-filter.exe --restore-display
```

This resets the display color configuration through the application's GPU management layer.

---

## 🛠️ Installation

### Option 1 — Build from Source

#### Requirements

- Windows 10 or Windows 11.
- Rust toolchain.
- Cargo package manager.
- Visual Studio Build Tools with the MSVC C++ toolchain and Windows SDK.
- A supported Windows target.

#### Step 1 — Clone the Repository

```bash
git clone https://github.com/857seif/nevdia-filter-for-all-gpus.git
```

#### Step 2 — Enter the Project Directory

```bash
cd nevdia-filter-for-all-gpus
```

#### Step 3 — Build the Application

```bash
cargo build --release
```

#### Step 4 — Launch

```bash
target/release/game-filter.exe
```

Your compiled executable will be located at:

```text
target/
└── release/
    └── game-filter.exe
```

### Option 2 — Run the Recovery Command

If you only need to restore display settings:

```bash
game-filter.exe --restore-display
```

---

## 🎯 Getting Started

### 1. Launch Game Filter

Start `game-filter.exe`.

### 2. Add a Game

Navigate to the Games section and add the executable file of the game you want to configure.

### 3. Select a Visual Profile

Choose an existing preset or configure your own color adjustments.

### 4. Start Your Game

Launch the game and allow Game Filter to detect its foreground process.

### 5. Adjust Your Experience

Use the application controls or global keyboard shortcuts to modify your visual settings.

### Recommended Display Configuration

For the intended display-level filtering behavior, use:

- Borderless Windowed
- Windowed Fullscreen

Exclusive fullscreen behavior can vary depending on the game, graphics driver, and Windows display configuration.

---

## 🏗️ Technical Architecture

Game Filter is written in Rust and uses native Windows APIs alongside a modular application architecture.

### Technology Stack

| Technology | Purpose |
|---|---|
| Rust | Core application and processing logic. |
| Windows API | Native Windows system integration. |
| egui | Immediate-mode graphical interface. |
| eframe | Native application window and UI runtime. |
| Direct3D 11 | Graphics integration. |
| DXGI | Graphics infrastructure integration. |
| Serde | Configuration serialization. |
| JSON | Persistent settings storage. |
| libloading | Dynamic library loading. |
| screenshots | Monitor capture functionality. |
| env_logger | Application logging. |

### Project Structure

```text
nevdia-filter-for-all-gpus/
│
├── assets/
│   ├── Application icons
│   └── Windows resources
│
├── bridge/
│   └── GPU integration components
│
├── src/
│   ├── main.rs
│   ├── effects.rs
│   ├── engine.rs
│   ├── gpu.rs
│   ├── hotkeys.rs
│   ├── presets.rs
│   ├── settings.rs
│   ├── screenshot.rs
│   └── ui.rs
│
├── Cargo.toml
├── Cargo.lock
├── build.rs
└── README.md
```

### Core Modules

**`main.rs` — Application Entry Point**

Responsible for:

- Initializing logging.
- Loading application settings.
- Initializing GPU management.
- Starting background workers.
- Starting the filter engine.
- Creating the native application window.
- Handling display recovery mode.

**`effects.rs` — Color Processing**

Contains the visual effect profiles and color-processing functionality.

This is the foundation of the application's color grading system.

**`engine.rs` — Filter Engine**

Responsible for:

- Selecting the active visual profile.
- Detecting the foreground process.
- Matching running games against configured profiles.
- Applying filter-strength scaling.
- Evaluating scheduled looks.
- Managing night-mode behavior.
- Updating the GPU processing layer.

The engine continuously evaluates the desired visual configuration.

**`gpu.rs` — GPU Management**

Responsible for hardware detection, graphics-related capabilities, display color operations, and integration with available processing paths.

**`hotkeys.rs` — Global Keyboard Controls**

Monitors keyboard combinations and updates application settings in response to user input.

**`presets.rs` — Preset Database**

Contains built-in visual profiles and preset categories, as well as preset lookup and cycling functionality.

**`settings.rs` — Configuration Management**

Handles:

- Loading and saving JSON settings.
- Configuration defaults.
- Configuration version migration.
- Game entries.
- Startup configuration.
- Custom presets.

**`screenshot.rs` — Screenshot Processing**

Handles screenshot capture, pixel-level image processing, and PNG output.

**`ui.rs` — User Interface**

Provides the native graphical interface and application interactions.

---

## 🔐 Privacy & Security

Game Filter is designed around direct Windows integration rather than modifying game executables.

Its stated design principles include:

- No graphics driver replacement.
- No game DLL injection.
- No requirement for Windhawk.
- No modification of game executable files.
- No need to install a separate graphics driver.

The application uses Windows APIs to interact with display and graphics functionality.

Some functionality, such as automatic startup, requires writing an application entry to the current user's Windows Run registry key.

---

## ⚠️ Important Notes & Limitations

Before using Game Filter, keep the following in mind:

1. **GPU Differences:** Not every graphics card exposes the same native color controls.
2. **Display Compatibility:** Some display configurations and fullscreen modes may behave differently.
3. **Game Compatibility:** Certain games may use exclusive fullscreen or rendering configurations that limit display-level filtering.
4. **Performance:** Software image processing and filtered screenshots can introduce additional processing overhead.
5. **Screenshot Behavior:** Filtered screenshot processing is separate from live display processing.
6. **Display Recovery:** If display colors remain incorrect after an unexpected exit, use the recovery command.
7. **Visual Results:** Presets are starting points, not guaranteed optimal configurations for every monitor.

Game Filter is not designed to modify game rendering engines or provide a universal performance boost.

---

## 🧪 Development

To work on the project:

```bash
git clone https://github.com/857seif/nevdia-filter-for-all-gpus.git
cd nevdia-filter-for-all-gpus
```

Build:

```bash
cargo build
```

Release build:

```bash
cargo build --release
```

Run:

```bash
cargo run
```

Run the release executable:

```bash
cargo run --release
```

---

## 🤝 Contributing

Contributions, suggestions, and bug reports are welcome.

If you want to contribute:

1. Fork the repository.
2. Create a feature branch.
3. Implement your changes.
4. Test your changes on Windows.
5. Submit a Pull Request.

For bug reports, include:

- Windows version.
- GPU manufacturer and model.
- Game name (if applicable).
- Steps to reproduce.
- Relevant application logs.
- Screenshots when useful.

---

## 🗺️ Roadmap

Potential future improvements:

- Expanded GPU compatibility testing.
- Additional visual presets.
- More advanced color-grading controls.
- Improved profile management.
- Expanded multi-monitor support.
- Additional screenshot customization.
- Further performance optimization.
- More extensive documentation.

This roadmap represents potential development directions, not a list of already implemented features.

---

## 👨‍💻 Author

**Seif Afandi**

GitHub: [@857seif](https://github.com/857seif)

Project: [Game Filter — Universal GPU Color Enhancement](https://github.com/857seif/nevdia-filter-for-all-gpus)

---

<p align="center">
  <strong>GAME FILTER</strong><br/>
  Your GPU. Your Colors. Your Experience.
  <br/><br/>
  <sub>Built with Rust. Designed for Every GPU.</sub>
</p>
