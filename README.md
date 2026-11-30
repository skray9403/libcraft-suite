# LibCraft Suite (Fedora + Android)

Unified multi-platform workspace targeting **only Fedora Linux (GTK 4.14+ / libadwaita 1.5+)** and **Android (Jetpack Compose / Material 3 Expressive, `compileSdk = 37`)**, powered by a shared pure-Rust core (`crates/libcraft-core`).

## Targets
1. **Fedora Desktop (`crates/libcraft-gtk` + `apps/libcraft-demo`):** Single CSD `AdwHeaderBar`, `org.gtk.Menus` D-Bus menubar export, `AdwOverlaySplitView`, `gdk::MemoryTexture` canvas, built in `.github/workflows/fedora-build.yml` on `fedora:latest`.
2. **Android (`android/` + `crates/libcraft-core` JNI):** Pure Jetpack Compose (`viewBinding = false`), persistent floating morphing bottom dock with `PredictiveBackHandler`, `ModalBottomSheet` command search, and `cargo-ndk` arm64 `.so` build in `.github/workflows/android-apk.yml`.
