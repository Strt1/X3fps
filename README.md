# X3fps

Android native CPU and memory stress application written in Rust.

## Behavior

On supported devices, the app starts a foreground service after boot or package replacement. Android does not allow a sideloaded app to execute as soon as its APK is installed without a first launch or a system-level privileged integration.

The app requires explicit installation and, on Android 13+, notification permission for the foreground service.

## Build

The Rust shared library targets Android ARM and x86 architectures. GitHub Actions creates an unsigned release APK and an installable test-signed APK.

```sh
./gradlew assembleRelease
```