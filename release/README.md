# Release artifacts

This directory holds locally built, unsigned desktop bundles. Binaries are not
committed; they are produced on the target machine and shared out-of-band.

## Built (macOS arm64, debug)

- `JointStaff-0.1.0-macos-arm64.zip` — zipped `JointStaff.app`
- `JointStaff-0.1.0-macos-arm64.zip.sha256` — SHA-256 checksum

Checksum:

```
d32a6927661b58c6bd4d6eb177eb1598a31250178096e135b4ef0353de007aaa  JointStaff-0.1.0-macos-arm64.zip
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
