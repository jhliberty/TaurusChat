# Taurus

A cross-platform desktop chat application built with Tauri v2, SvelteKit, Flowbite Svelte, and SpacetimeDB.

## Features

- Real-time chat with SpacetimeDB backend
- User presence (online/offline status)
- Display name customization
- Dark mode toggle with system preference detection
- Auto-scroll to latest messages
- Responsive UI with Flowbite Svelte components

## Tech Stack

### Frontend
- **Framework**: SvelteKit 2.9+ with Svelte 5 (runes: `$state`, `$effect`, `$derived`)
- **UI Library**: Flowbite Svelte 1.31+ with Flowbite Svelte Icons
- **Styling**: Tailwind CSS 4 with dark mode support
- **Language**: TypeScript 5.6
- **Build Tool**: Vite 6
- **Package Manager**: Bun
- **Adapter**: `@sveltejs/adapter-static` (SPA mode, no SSR)

### Backend
- **Framework**: Tauri 2
- **Language**: Rust (Edition 2021)
- **Database**: SpacetimeDB 2.0 (real-time sync)
- **Serialization**: Serde + serde_json

## Architecture

```
taurus/
├── src/                          # SvelteKit frontend
│   ├── lib/
│   │   └── spacetimedb/          # SpacetimeDB client layer
│   │       ├── types.ts          # TypeScript interfaces
│   │       ├── client.ts         # Tauri invoke wrappers
│   │       └── store.svelte.ts   # Reactive Svelte 5 store
│   └── routes/
│       ├── +page.svelte          # Chat UI
│       ├── +layout.svelte        # Root layout
│       └── layout.css            # Tailwind + Flowbite config
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs               # Entry point
│   │   ├── lib.rs                # Tauri commands
│   │   ├── spacetimedb_client.rs # SpacetimeDB SDK client
│   │   └── module_bindings/      # Generated SpacetimeDB bindings
│   └── tauri.conf.json           # Tauri configuration
├── spacetimedb/                  # SpacetimeDB module (Rust/WASM)
│   └── src/lib.rs                # Tables & reducers
└── static/                       # Static assets
```

## Quick Start

### Prerequisites
- [Bun](https://bun.sh/)
- [Rust](https://rustup.rs/)
- [Tauri CLI](https://tauri.app/)
- [SpacetimeDB CLI](https://spacetimedb.com/install)

### Setup

```bash
# Install dependencies
bun install

# Start SpacetimeDB server (in separate terminal)
spacetime start

# Publish the database module
spacetime publish --server http://127.0.0.1:3000 taurus

# Run the app
bun run tauri dev
```

## Commands

### Development
```bash
bun run dev          # Frontend dev server only (port 1420)
bun run tauri dev    # Full Tauri development (frontend + native app)
bun run check        # Type checking
bun run check:watch  # Type checking (watch mode)
```

### Build
```bash
bun run build        # Build frontend only
bun run tauri build  # Build native application
```

### SpacetimeDB
```bash
spacetime start                                    # Start local server
spacetime build                                    # Build module
spacetime publish --server http://127.0.0.1:3000 taurus  # Publish module
spacetime logs taurus                              # View logs

# Regenerate client bindings after schema changes
spacetime generate --lang rust --out-dir src-tauri/src/module_bindings --module-path spacetimedb
```

## SpacetimeDB Integration

### Version
**SpacetimeDB 2.0** - This project uses 2.0 API syntax (NOT 1.x).

### Data Flow
```
┌─────────────────────────────────────┐
│  Svelte Frontend (TypeScript)       │
│  - Calls Tauri commands via invoke()│
└──────────────────┬──────────────────┘
                   │
┌──────────────────▼──────────────────┐
│  Tauri Rust Backend                 │
│  - spacetimedb-sdk client           │
│  - Local cache for offline          │
└──────────────────┬──────────────────┘
                   │ WebSocket
┌──────────────────▼──────────────────┐
│  SpacetimeDB Server                 │
│  - spacetimedb/ module (Rust/WASM)  │
└─────────────────────────────────────┘
```

### Available Tauri Commands

Call from frontend via `invoke()`:

| Command | Description |
|---------|-------------|
| `stdb_connect(host, db_name)` | Connect to SpacetimeDB |
| `stdb_disconnect()` | Disconnect |
| `stdb_is_connected()` | Check connection status |
| `stdb_get_identity()` | Get current user identity |
| `stdb_get_users()` | Get all users from cache |
| `stdb_get_online_users()` | Get online users only |
| `stdb_get_messages()` | Get all messages |
| `stdb_set_name(name)` | Set display name |
| `stdb_send_message(content)` | Send a message |

### SpacetimeDB 2.0 API Notes

Key differences from 1.x:

| 1.x Syntax | 2.0 Syntax |
|------------|------------|
| `#[table(name = foo)]` | `#[table(accessor = foo)]` |
| `with_module_name()` | `with_database_name()` |
| `ctx.sender` (field) | `ctx.sender()` (method) |
| `id.to_hex()` | `id.to_hex().to_string()` |
| `ts.micros_since_epoch()` | `ts.to_micros_since_unix_epoch()` |

## Flowbite Svelte Setup

The UI uses [Flowbite Svelte](https://flowbite-svelte.com/) components with Tailwind CSS 4.

### Configuration

Tailwind and Flowbite are configured in `src/routes/layout.css`:

```css
@import 'tailwindcss';
@plugin 'flowbite/plugin';
@custom-variant dark (&:where(.dark, .dark *));
@source "../../node_modules/flowbite-svelte/dist";
@source "../../node_modules/flowbite-svelte-icons/dist";
```

### Usage Example

```svelte
<script>
  import { Button, Input, Card } from 'flowbite-svelte';
  import { PaperPlaneSolid } from 'flowbite-svelte-icons';
</script>

<Card>
  <Input placeholder="Type a message..." />
  <Button><PaperPlaneSolid class="w-5 h-5" /></Button>
</Card>
```

## Development Guidelines

### Vite HMR
Vite handles hot module reloading automatically. Do NOT manually restart the dev server after making frontend changes.

### Svelte 5 Runes
```typescript
let count = $state(0);           // Reactive state
let doubled = $derived(count * 2); // Computed value
$effect(() => { /* side effect */ }); // Effect
```

### Adding Tauri Commands

1. Define in `src-tauri/src/lib.rs`:
```rust
#[tauri::command]
fn my_command(arg: &str) -> String {
    format!("Hello, {}!", arg)
}
```

2. Register in invoke handler:
```rust
.invoke_handler(tauri::generate_handler![my_command])
```

3. Call from frontend:
```typescript
import { invoke } from '@tauri-apps/api/core';
const result = await invoke('my_command', { arg: 'world' });
```

## Ports

- **Frontend Dev Server**: http://localhost:1420
- **SpacetimeDB Server**: http://127.0.0.1:3000

## Recommended IDE Setup

[VS Code](https://code.visualstudio.com/) with:
- [Svelte](https://marketplace.visualstudio.com/items?itemName=svelte.svelte-vscode)
- [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
- [Tailwind CSS IntelliSense](https://marketplace.visualstudio.com/items?itemName=bradlc.vscode-tailwindcss)

## License

MIT
