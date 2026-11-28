# Corex Aria

**Corex Aria** is an application that provides access to artificial intelligence through a dedicated interface, without constantly having to use a web browser.

The project uses [Perchance](https://perchance.org/corex-aria) as its AI platform.

## Features

- Dedicated interface for Corex Aria.
- Access to Perchance AI.
- Standalone desktop application.
- External links open outside the application.
- Automatic cleanup of certain unnecessary elements from the Perchance interface.
- Support for managing multiple application instances.

## Available Versions

### Windows — Tauri 2

The Windows version is developed using **Rust and Tauri 2**.

Technologies used:
- Rust
- Tauri 2
- HTML
- CSS
- JavaScript
- WebView2

The application is designed to remain lightweight without bundling a complete Chromium browser.

### Android

The repository also contains an `android/` directory, which holds the Android version of the project.

## Repository Structure

```text
Corex-Aria/
│
├── android/          # Android version
│
└── windows-tauri/    # Windows application
    ├── src-tauri/    # Rust source code and Tauri configuration
    ├── web/          # Web interface
    ├── package.json
    └── README.md
```

## Installation and Building — Windows

**Requirements:**
- Windows 10 or Windows 11
- Node.js
- Rust
- Microsoft C++ Build Tools
- WebView2 Runtime

**Install dependencies:**

```bash
npm install
```

**Run in development mode:**

```bash
npm run dev
```

**Build the application:**

```bash
npm run build
```

The Windows installer is generated in:

```text
src-tauri/target/release/bundle/nsis/
```

## AI Platform

Corex Aria uses Perchance as its AI service:

https://perchance.org/corex-aria

The application does not provide its own AI model. AI processing is handled by the remote platform.

## License

See the `Licence` file in the root directory for the terms and conditions regarding the use and distribution of this project.

---

**Corex Aria — A dedicated interface for accessing artificial intelligence.**
