# Release artifacts

This directory holds locally built, unsigned desktop bundles. Binaries are not
committed; they are produced on the target machine and shared out-of-band.

## Built (macOS arm64, debug)

- `JointStaff-0.1.0-macos-arm64.zip` — zipped `JointStaff.app`
- `JointStaff-0.1.0-macos-arm64.zip.sha256` — SHA-256 checksum

Checksum:

```
903244ed0673d65acc1b3c60234a855729b6dc77095bd9fa6ce24e10fa9bda3b  JointStaff-0.1.0-macos-arm64.zip
```

The app is unsigned (no Apple Developer ID), so on another machine macOS may
require right-click → Open, or `xattr -dr com.apple.quarantine JointStaff.app`.

## Rebuild

```bash
cd apps/desktop
npm install
npm run tauri build -- --bundles app
```

Output: `apps/desktop/src-tauri/target/release/bundle/macos/JointStaff.app`.
