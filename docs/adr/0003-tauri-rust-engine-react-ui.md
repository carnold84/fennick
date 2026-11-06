# Tauri v2: a Rust sync engine with a React UI

The app is a Tauri v2 desktop app. Rust owns everything that touches the file system: watching folders, Sync Passes, guards and the state store. React and TypeScript are only the UI, which talks to Rust through Tauri commands and events. Tauri gives a much smaller app than Electron, Rust's file-watching libraries are mature, and the toolchain was already installed. The sync engine is a Rust module with no Tauri code in it, so it can be tested on its own against temporary folders.

## Considered Options

- **Electron with a Node engine**: rejected. It would keep everything in TypeScript, but the app would be much larger and file-system work would happen in Node.
- **Native Swift/SwiftUI**: rejected because the user prefers React and TypeScript for the UI, and it would need a full Xcode install.

## Consequences

The app is built locally, signed with a self-signed code-signing certificate and never notarized. A stable signing identity stops macOS from forgetting its permission to access other apps' Provider Folders after each rebuild.
