# Daily Hero 🛡️

A simple, easy, native macOS todo list application built with Rust.

![Icon](assets/icon.png)

## Features
- **Daily Notes**: Tasks are saved to markdown files in a `daily notes/` subdirectory, organized by date.
- **Native Performance**: Built with Rust and `eframe` (egui) for a lightweight, snappy experience.
- **Inline Editing**: Click any task to edit, press Enter to add, click 'X' to delete.
- **Persistent**: Progress is saved automatically.

## Prerequisites
To build and run this project from source, you need **Rust** installed.

1.  **Install Rust**:
    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```

## Installation & Running

1.  **Clone the repository**:
    ```bash
    git clone https://github.com/your-username/daily-hero.git
    cd daily-hero
    ```

2.  **Run in Dev Mode**:
    ```bash
    cargo run
    ```

3.  **Build macOS App**:
    To create a standalone `.app` bundle (like you would download from the App Store):
    
    ```bash
    # Make the build script executable (first time only)
    chmod +x build_mac_app.sh
    
    # Run the build script
    ./build_mac_app.sh
    ```
    
    This will create **`Daily Hero.app`** in the project directory.

4.  **Install**:
    Drag `Daily Hero.app` to your **Applications** folder.

## Troubleshooting

### Icon not showing?
If the Dock icon shows a generic executable icon:
1.  Try launching the app bundle directly (`open "Daily Hero.app"`).
2.  Move the app to the Applications folder; this often triggers a cache refresh.
3.  Restart Finder: `killall Finder`.

## Tech Stack
- **Language**: Rust
- **GUI**: [eframe / egui](https://github.com/emilk/egui)
- **Image Processing**: Python (PIL) for icon generation
