# Implementation Plan - Daily Hero (Refinements)

Updates to Daily Hero to improve usability and system integration on macOS.

## Goal Description
1.  **Storage Location**: Move markdown files to a `daily notes` subfolder.
2.  **App Lifecycle**: Ensure the app terminates completely when the window is closed.
3.  **Desktop Integration**: Create a macOS `.app` bundle with a custom icon so it can be dragged to the Desktop or Applications folder and launched like a native app.

## Proposed Changes

### Storage Logic
#### [MODIFY] [src/storage.rs](file:///Users/nick/scratch_stuff/python_practice/antigravity/src/storage.rs)
- Update `get_daily_file_path` to look in a `daily notes` subdirectory.
- Ensure the directory is created if it doesn't exist (`fs::create_dir_all`).

### App Lifecycle
#### [MODIFY] [src/main.rs](file:///Users/nick/scratch_stuff/python_practice/antigravity/src/main.rs)
- Confirm `eframe` options. By default, `run_native` should exit the process when the last viewport closes. We will double-check no background threads keep it alive.

### App Bundle & Icon
#### [NEW] [assets/icon.png](file:///Users/nick/scratch_stuff/python_practice/antigravity/assets/icon.png)
- A new generated icon for the app.

#### [NEW] [build_mac_app.sh](file:///Users/nick/scratch_stuff/python_practice/antigravity/build_mac_app.sh)
- A script to automate bundling:
    1.  Runs `cargo build --release`.
    2.  Creates `Daily Hero.app` directory structure.
    3.  Copies binary to `Content/MacOS`.
    4.  Generates `Info.plist`.
    5.  Converts `icon.png` to `AppIcon.icns` using `iconutil`.

## Verification Plan

### Automated
- Run `cargo test` to verify the new storage path logic works (and creates the directory).

### Manual
- Run `./build_mac_app.sh`.
- Double-click `Daily Hero.app` from Finder.
- Verify it opens.
- Verify it creates/reads files in `daily notes/`.
- Verify closing the window removes the dot from the dock (quits the app).
