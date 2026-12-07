# JointStaff Desktop

JointStaff 的桌面端原型：Tauri 2 + Rust 确定性裁决内核 + React/TypeScript 界面。

完整项目说明见仓库根目录 [README.md](../../README.md)，实现细节见 [docs/desktop-prototype.md](../../docs/desktop-prototype.md)。

## 运行

前置：Node.js 22+、Rust stable；macOS 需要 Xcode Command Line Tools。

```bash
npm install
npm run tauri dev
```

## 打包

```bash
npm run tauri build
```

macOS 产物在 `src-tauri/target/release/bundle/macos/`。

## 结构

```
src/                React 界面（地图、编制、清单、事件）
src-tauri/src/      Rust 侧：Tauri 命令 + engine/
src-tauri/src/engine/
  model.rs          实体与状态、视图、状态哈希
  rng.rs            xoshiro256** 确定性随机数
  scenario.rs       演示想定
  tick.rs           裁决流水线与确定性测试
```

## 当前限制

单机演示；计划编译、局域网协作、完整七模块、复盘时间轴尚未接入。
