# JointStaff Desktop

JointStaff 的桌面端原型：Tauri 2 + Rust 确定性裁决内核 + React/TypeScript 界面。

完整项目说明见仓库根目录 [README.md](../../README.md)，实现细节见 [docs/desktop-prototype.md](../../docs/desktop-prototype.md)，测试说明见 [docs/testing.md](../../docs/testing.md)。

## 运行

前置：Node.js 22+、Rust stable；macOS 需要 Xcode Command Line Tools。

```bash
npm install
npm run tauri dev
```

## 验证

```bash
# 纯内核测试（在仓库根目录）
cd ../../crates/engine && cargo test --offline

# 界面测试（Vitest + Testing Library）
npm test

# 前端类型检查与构建
npm run build
```

## 打包

```bash
npm run tauri build -- --bundles app
```

macOS 产物在 `src-tauri/target/release/bundle/macos/`。

## 结构

```
src/                     React 界面（地图、编制、清单、事件）
src-tauri/src/lib.rs     Tauri 命令：get/reset/step/verify
../../crates/engine/     纯 Rust 裁决内核（实体、RNG、想定、流水线、测试）
```

## 当前限制

单机演示；参谋模型方案生成/鲁棒评估/预览推演、计划编译、分支预案、接触迷雾、动态结束和红方规则行为已接入；局域网协作、情报融合、完整七模块、复盘时间轴尚未接入。
