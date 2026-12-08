# 测试与验证（v0.1）

> 目标不是“跑一遍没报错”，而是证明三条底线：结果可复现、损伤是具体实体、界面和打包可用。

## 1. 分层

| 层 | 工具 | 覆盖什么 |
|---|---|---|
| 纯内核 | `cargo test` | 确定性、时间演化、种子差异、地形约束、事件与实体语义 |
| 静态检查 | `cargo fmt --check` / `cargo clippy -D warnings` | 格式与常见 Rust 问题 |
| 界面 | Vitest + Testing Library + jsdom | 载入想定、编制选择、清单展示、命令调用、确定性横幅、事件流 |
| 构建 | `tsc` / `vite build` / `tauri build` | 类型、前端产物、macOS app 打包 |
| 冒烟 | 启动 `.app` 进程 | 二进制可启动，Tauri/WebView 不立即崩溃 |

## 2. 命令

```bash
# 纯内核（仓库根目录）
cd crates/engine
cargo test --offline
cargo fmt --check
cargo clippy --all-targets --offline -- -D warnings

# 界面
cd apps/desktop
npm test
npm run build

# 桌面 app
npm run tauri build -- --bundles app
```

## 3. 内核测试（31 个）

| 测试 | 证明 |
|---|---|
| `two_independent_runs_reach_the_same_hash` | 两个独立世界各跑 60 步，哈希与事件数一致 |
| `multiple_horizons_are_reproducible` | 1/7/30/60/120 步都逐段一致，不是只在终点碰巧相同 |
| `different_seeds_produce_different_battles` | 种子 42 与 7 的最终状态不同，随机数确实参与裁决 |
| `full_run_produces_combat_events_and_finishes` | 120 步内产生损伤/伤亡/被毁事件，并进入结束状态 |
| `units_never_enter_water` | 每一步后所有单位都不在水域格 |
| `state_hash_changes_after_the_first_tick` | 哈希确实随状态变化，不是常量 |
| `every_damaged_element_is_still_a_concrete_entity` | 战损落到具体元素 ID，仍可枚举、可解释 |

结果：31 passed / 0 failed（`cargo test` 约 32s，含 36 局方案评估）。

## 4. 界面测试（13 个）

| 测试 | 证明 |
|---|---|
| 载入想定 | `get_world` 被调用，红蓝编制出现在列表 |
| 选择单位 | 显示“装备与人员清单”“无抽象生命值”、弹药与乘员岗位 |
| 单步 | 点击后以 `{ steps: 1 }` 调用 `step_world`，时钟变为 T+001 |
| 校验确定性 | 以 `{ steps: 60 }` 调用命令，显示“确定性校验通过” |
| 事件流 | 初始演习事件与“推演记录”标题渲染 |
| 计划页 | 编译计划、甘特、任务解释与假设正常显示 |
| 计划冲突 | 冲突数量、类型和“排不下”说明正常显示 |
| 导调注入 | 点“注入”以 `red_reserve` 调用命令并显示激活分支 |
| 激活分支 | 显示已激活预案、激活时刻与分支任务 |
| 视角切换 | 切到蓝方后隐藏未被报告的红军单位 |
| 动态结束 | 显示胜方、结束原因与结束时刻 |
| 方案预览 | 点候选方案“推演”会调用 load_coa |
| 方案按钮 | 方案评估列表中每个候选都有推演入口 |

Tauri `invoke` 在测试中被 mock；jsdom 里对 Canvas 和 `ResizeObserver` 做了最小 stub，避免测试依赖真实 WebView。

结果：13 passed / 0 failed（约 2.1s）。

## 5. 构建与打包

- `npm run build`：`tsc` 通过，Vite 产物约 235KB JS / 11KB CSS；
- `cargo clippy`：Tauri app 与引擎均通过；
- `npm run tauri build -- --debug --bundles app`：debug 构建成功（磁盘限制），`JointStaff.app` 约 22.46MB；
- 压缩包：`release/JointStaff-0.1.0-macos-arm64.zip`，`unzip -t` 无错误；
- 冒烟：`open JointStaff.app` 后进程存活，手动关闭。

当前包 **未签名**、仅 Apple Silicon；换机器可能需要在 Finder 里右键 → 打开。

## 6. 手动验收清单（GUI）

1. 双击 app，窗口标题为“JointStaff 联合参谋工作台”；
2. 顶部显示“待开始”、`T+000/120` 和状态哈希；
3. 点“单步 +1”，时钟到 `T+001`，状态变“推演中”；
4. 点地图上的蓝方单位或右侧列表，出现车辆/部件/乘员/弹油清单；
5. 点“连续推演”，单位向高地机动，事件流出现机动/命中/损伤/压制；
6. 点“校验确定性”，横幅显示两局哈希一致；
7. 点“重置想定”，回到 `T+000`；
8. 推到 120 分钟，状态变“已结束”，按钮禁用。

## 6.1 计划编译测试（6 个）


| 测试 | 证明 |
|---|---|
| `demo_plan_compiles_without_conflicts` | 10 个任务全部排程，无冲突 |
| `compilation_is_deterministic` | 同一计划编译两次哈希一致 |
| `late_task_is_reported_with_binding_constraint` | 时间窗压死时产生 `late` 冲突并说明卡点 |
| `cyclic_dependencies_are_reported` | 依赖环被拒绝 |
| `routes_avoid_water_and_reject_water_targets` | A* 不穿水域，水域目标不可达 |
| `scheduled_plan_commands_drive_units` | 命令表在 tick 上驱动单位并写“受领任务”事件 |
| `red_signal_activates_blue_branch_and_cancels_future_commands` | 红方信号激活分支并取消主计划未来命令 |
| `injected_event_activates_branch_before_its_time` | 导调事件可在时间条件前提前激活 |
| `branch_activation_is_deterministic` | 两局的分支激活结果与哈希一致 |

## 6.2 红方行为测试（新增 3 个）

| 测试 | 证明 |
|---|---|
| `red_holds_while_blue_is_far_away` | 蓝方远时保持防御，不投入预备队 |
| `red_commits_reserve_when_blue_approaches_the_objective` | 蓝方接近时转入反冲击、发 `red_reserve` 信号、预备队前出 |
| `red_withdraws_after_heavy_losses` | 红方损失过大时退守 |

## 6.3 侦察接触测试（4 个）

| 测试 | 证明 |
|---|---|
| `units_detect_enemies_in_sensor_range` | 范围内且通视时建立接触 |
| `contacts_expire_after_ttl` | 15 分钟无更新后接触过期 |
| `detecting_the_red_reserve_emits_the_contingency_signal` | 发现红方预备队时发出分支信号 |
| `units_do_not_engage_without_contacts` | 无传感器/无接触时不会发生战斗 |

## 6.4 动态结束测试（新增 3 个）

| 测试 | 证明 |
|---|---|
| `annihilation_ends_the_run` | 一方全灭时立即结束 |
| `holding_the_objective_ends_with_reinforcements` | 控制 30 分钟后生成增援，增援到达高地后结束 |
| `reinforcements_spawn_only_once` | 增援只生成一次 |
| `a_quiet_scenario_does_not_end_at_120_minutes` | 没有战斗和控制时不会在 120 分钟自动结束 |

## 6.5 参谋模型测试（新增 3 个）

| 测试 | 证明 |
|---|---|
| `staff_generates_robust_evaluations_and_selects_one` | 6 个轴线组合 × 3 红方 × 2 种子，选中稳健分最高 |
| `staff_selection_is_deterministic` | 同一想定两次生成选择一致 |
| `generated_plan_is_applied_and_has_no_conflicts` | 选中方案进入世界、无冲突 |
| `framework_evaluates_any_generator_without_domain_templates` | 换一个只实现 trait 的生成器，框架仍可评估 |

## 7. 尚未覆盖

- 真实 WKWebView 的像素级/点击自动化（当前环境无屏幕录制权限）；
- 局域网多节点、主机退出/重连；
- 通信共享/情报融合、真正的增援部队与阶段目标；
- 长时间/大规模性能基准（目前 6 个单位、120 步）；
- 属性测试随机生成想定（后续用 `proptest`/`fast-check`）。

## 8. CI 计划

- Linux/macOS/Windows 三平台跑引擎测试与哈希金值；
- 前端 `npm test` + `npm run build`；
- Tauri 打包只做 macOS/Windows 各一份，产物不入库；
- 任何哈希测试失败直接阻断合并。
