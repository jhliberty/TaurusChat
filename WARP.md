# Taurus

A cross-platform desktop chat application built with Tauri v2, SvelteKit, Flowbite Svelte, and SpacetimeDB.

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
- **Plugins**: `tauri-plugin-opener`

### Architecture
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
│   ├── capabilities/             # Tauri permission capabilities
│   └── tauri.conf.json           # Tauri configuration
├── spacetimedb/                  # SpacetimeDB module (Rust/WASM)
│   └── src/lib.rs                # Tables & reducers
└── static/                       # Static assets
```

## Commands

### Development
```bash
# Start frontend dev server only (HMR on port 1420)
bun run dev

# Start full Tauri development (frontend + native app)
bun run tauri dev

# Type checking
bun run check
bun run check:watch
```

### Build
```bash
# Build frontend only
bun run build

# Build native application
bun run tauri build
```

### Preview
```bash
bun run preview
```

## Development Guidelines

### Vite HMR
Vite handles hot module reloading automatically. Do NOT manually restart the dev server after making frontend changes.

### Tauri Commands
Define Rust commands in `src-tauri/src/lib.rs` using the `#[tauri::command]` attribute:

```rust
#[tauri::command]
fn my_command(arg: &str) -> String {
    // implementation
}
```

Register commands in the invoke handler:
```rust
.invoke_handler(tauri::generate_handler![greet, my_command])
```

Call from frontend:
```typescript
import { invoke } from "@tauri-apps/api/core";
const result = await invoke("my_command", { arg: "value" });
```

### Svelte 5 Runes
This project uses Svelte 5 with runes syntax:
- Use `$state()` for reactive state
- Use `$derived()` for computed values
- Use `$effect()` for side effects

### SPA Mode
SSR is disabled (`export const ssr = false` in `+layout.ts`). The app runs as a single-page application with `adapter-static`.

## Capabilities & Permissions
Tauri 2 uses a capabilities system for permissions. Edit `src-tauri/capabilities/default.json` to add permissions:
- `core:default` - Basic Tauri functionality
- `opener:default` - Open URLs/files with system default apps

See [Tauri Capabilities Docs](https://v2.tauri.app/security/capabilities/) for available permissions.

## Ports
- **Frontend Dev Server**: `http://localhost:1420`
- **HMR WebSocket**: Port `1421` (when using custom host)

## File Conventions
- Frontend routes: `src/routes/+page.svelte`, `+layout.svelte`, `+layout.ts`
- SpacetimeDB client layer: `src/lib/spacetimedb/`
- Tailwind + Flowbite config: `src/routes/layout.css`
- Rust commands: `src-tauri/src/lib.rs`
- SpacetimeDB SDK client: `src-tauri/src/spacetimedb_client.rs`
- Tauri config: `src-tauri/tauri.conf.json`
- App icons: `src-tauri/icons/`
- SpacetimeDB module: `spacetimedb/src/lib.rs`
- SpacetimeDB client bindings: `src-tauri/src/module_bindings/`

## Flowbite Svelte

UI components from [Flowbite Svelte](https://flowbite-svelte.com/) with Tailwind CSS 4.

### Configuration (`src/routes/layout.css`)
```css
@import 'tailwindcss';
@plugin 'flowbite/plugin';
@custom-variant dark (&:where(.dark, .dark *));
@source "../../node_modules/flowbite-svelte/dist";
@source "../../node_modules/flowbite-svelte-icons/dist";
```

### Usage
```svelte
<script>
  import { Button, Input, Card, Badge } from 'flowbite-svelte';
  import { PaperPlaneSolid } from 'flowbite-svelte-icons';
</script>

<Card>
  <Input placeholder="Message..." />
  <Button><PaperPlaneSolid class="w-5 h-5" /></Button>
</Card>
```

### Dark Mode
Toggle dark mode by adding/removing `dark` class on `document.documentElement`.

## SpacetimeDB Integration

### Version
**SpacetimeDB 2.0** - Uses 2.0 API syntax (NOT 1.x syntax).

### Architecture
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

### SpacetimeDB 2.0 API Notes
**IMPORTANT:** This project uses SpacetimeDB 2.0 syntax. Key differences from 1.x:

| 1.x Syntax | 2.0 Syntax |
|------------|------------|
| `#[table(name = foo)]` | `#[table(accessor = foo)]` |
| `with_module_name()` | `with_database_name()` |
| `ctx.sender` (field) | `ctx.sender()` (method) |
| `ctx.timestamp` (field) | `ctx.timestamp` (field) |
| `.update(pk, \|row\| ...)` | Find-modify-update pattern |
| `id.to_hex()` returns String | `id.to_hex().to_string()` |
| `ts.micros_since_epoch()` | `ts.to_micros_since_unix_epoch()` |

### SpacetimeDB Commands
```bash
# Start local SpacetimeDB server
spacetime start

# Build module
spacetime build

# Publish module to local server
spacetime publish --server http://127.0.0.1:3000 taurus

# Generate client bindings after module changes
spacetime generate --lang rust --out-dir src-tauri/src/module_bindings --module-path spacetimedb

# View logs
spacetime logs taurus
```

### Tauri Commands for SpacetimeDB
Available via `invoke()` from frontend:
- `stdb_connect(host, db_name)` - Connect to SpacetimeDB
- `stdb_disconnect()` - Disconnect
- `stdb_is_connected()` - Check connection status
- `stdb_get_identity()` - Get current user identity
- `stdb_get_users()` - Get all users from local cache
- `stdb_get_online_users()` - Get online users
- `stdb_get_messages()` - Get all messages
- `stdb_set_name(name)` - Set user display name
- `stdb_send_message(content)` - Send a message
