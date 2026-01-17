# Daily Hero - Project Overview

**Daily Hero** is a lightweight, native macOS application designed for friction-free daily task management. Built with Rust, it prioritizes performance, simplicity, and ownership of your data.

## Core Philosophy
1.  **Ownership**: Your data lives in plain Markdown files on your disk. No databases, no clouds, no lock-in.
2.  **Speed**: Native compilation means instant startup and zero lag.
3.  **Focus**: A distracting-free interface that does one thing well: managing today's tasks.

## Technical Architecture

### Stack
-   **Language**: Rust (2021 Edition)
-   **GUI Framework**: `eframe` (powered by `egui`), an immediate mode GUI library that renders at 60fps.
-   **Storage**: Local filesystem text processing.
-   **Build Tools**: Custom Python scripts for asset generation and Shell scripts for macOS bundling.

### Key Components
-   **`daily_hero` (Binary)**: The compiled application.
-   **`storage` Module**: Handles the logic of finding the correct `daily notes` folder relative to the executable (making the app portable) and parsing/serializing Markdown.
-   **`DailyHeroApp` Struct**: Manages the UI state, handling the immediate mode update loop, input focus, and task list rendering.

## User Experience
-   **Dock Integration**: A custom-designed, macOS-native "squircle" icon that sits proudly in your Dock.
-   **Input Flow**: Optimized for keyboard users. Open app -> Type task -> Enter -> Repeat.
-   **Peace of Mind**: Closing the window quits the app, but your data is already saved to disk the moment you typed it.

## Future Roadmap (Potential)
-   [ ] Dark Mode toggle (currently follows system/default theme context).
-   [ ] History view to browse previous days.
-   [ ] keybindings for task reordering.
