# BabyDraDE

BabyDraDE is the desktop environment application crate. It is the independent
home for the former `crates/desktop-environment` code: the desktop shell, the
top bar, the lock screen and the shared GTK bootstrap. There is no dependency on
the removed `desktop-environment` package.

The package is named `babydra` and installs the binary
`babydra-desktop-environment`, so existing autostart entries and scripts keep
working.

## Layers

```text
src/
├── domain/                    # Pure rules, no GTK and no I/O
│   ├── desktop/               # Grid geometry and wallpaper decisions
│   ├── island/                # Dynamic-island queue and arbitration
│   ├── lock/                  # LockSession aggregate and LockError
│   └── ports/                 # PasswordVerifier outbound port
├── application/               # Use cases and orchestration
│   ├── commands/lock/         # Request, show, take-request and authenticate
│   └── ports/                 # LockScreenPresenter outbound port
├── adapters/
│   ├── inbound/gtk/           # Desktop, top bar and lock GTK surfaces
│   └── outbound/
│       ├── pam/               # PAM password verifier
│       ├── preload/           # Background preload worker
│       └── protocol/          # Protocol bus connection
├── bootstrap/
│   ├── app.rs                 # GTK application composition root
│   └── lock.rs                # Lock composition root and facade
└── main.rs                    # Binary entry point
```

The dependency rule is enforced by module boundaries: `domain` only imports
`common`, `application` imports `domain`, and GTK, PAM, the protocol bus and
background workers live in `adapters`.

## Migrated slices

- Lock screen: lifecycle state, password authentication, GTK surfaces,
  multi-monitor fallback, wallpaper blur transitions and PAM verification.
- Desktop: wallpaper loading/reveal, desktop grid geometry, desktop entries and
  the context menu.
- Top bar: control/status panels, tray, dynamic-island engine and all island
  features.
- Shared infrastructure: protocol bus drain, preload worker, startup and the
  single `gtk4::Application` bootstrap.
- Removed `crates/desktop-environment`; the binary now runs from this crate.

The application entry point is:

```rust
babydra::run();
```

The lock facade remains available for internal use and tests:

```rust
babydra::bootstrap::lock::request();
babydra::bootstrap::lock::take_request();
babydra::bootstrap::lock::show(&app);
```

## Remaining refactor work

1. Move desktop use cases into `application` and keep only rendering in
   `adapters/inbound/gtk/desktop`.
2. Move top-bar control/status orchestration behind outbound ports.
3. Move island feature lifecycles into `application`, leaving widget
   construction in the GTK adapter.
4. Add outbound ports for startup preload and protocol events.

## Verification

```sh
cargo fmt --all -- --check
cargo test -p babydra
cargo clippy -p babydra --all-targets -- -D warnings
cargo check --workspace --all-targets
```
