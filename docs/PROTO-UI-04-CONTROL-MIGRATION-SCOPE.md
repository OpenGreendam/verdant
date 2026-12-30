# Proto-UI 0.4 控件迁移范围（`verdant-app/src/ui/` 的 12 个控件模块）

状态：范围评估（2026-12-09）。
> 2026-12-30 更新：`compiler.pin.json` 升至 Proto-UI `428fa417`（上游 PR #3698 的分支，合并后改指合并提交；含宿主可拒绝的手势按下，以及已合并的 #3694、#3678、#3671、#3676），GPUI 升至官方 `0.3.0`，Rust 升至 1.100.0。support crate 是上游 `packages/compiler/support/gpui/src` 的逐字副本。`controls.rs` 的 `Action` 与 `action-control` 单元已删除：按钮来自 `adw-button` / `adw-toggle`，列表与菜单的行来自 `adw-row`，滑杆、推子、滚动条和分隔条来自 `adw-scale`，旋钮来自 `adw-dial`，标题栏按钮来自 `adw-caption`；色点来自 `adw-dot`，手机的面板、抽屉、参数托盘和页面来自 `adw-sheet`，标签的滑动底色来自 `adw-indicator`，菜单的浮层来自 `adw-popover`；滚动容器来自 `scroll-vertical` / `scroll-horizontal` / `scroll-both`（`def.view.scroll`）；文字框整体来自 `text-field`（`native.textControl`）；编辑区和演奏键的按下与拖动来自 `drag-region`，无人使用的 `gesture-surface` 单元已删除；电平表来自 `adw-meter`，标题栏的运行状态改为 `adw-button` 加 `adw-dot`，`runtime-status` 单元已删除；剩余的手写部分见 `ui/AUDIT-2026-12-30.md` 末节。下文提到它们之处是当时的记录。
>
> 2026-12-26 更新：`compiler.pin.json` 已升至 Proto-UI `65ecc10b`，`proto-ui-gpui-support` 同步到该版本（新增 focus / press / pointer / key / accessibility lowering），12 个生成物已重新编译；`runtime-status` 已重新由生成组件挂载。下文 §3–§4 的 `98184f2` 矩阵保留为历史基线。

Compiler 固定身份见 `frontend/proto-ui-04/compiler.pin.json`：`Proto-UI/Proto-UI` @ `98184f2a4a3f3e70cb9d101313a1fbcfe9458c5d`，Node 24.22.3，pnpm 10.32.1，target `gpui`。
对照文档：`docs/PROTO-UI-04-MIGRATION-SEAM.md` §2.3（`8d7039de` 时的 GPUI lowering 矩阵）与 §3（DAW 缺口）。

## 1. 结论

1. `frontend/crates/verdant-app/src/ui/` 下除 `mod.rs`（接缝核心）外有 12 个控件模块。其中 `runtime_status.rs` 已经是 0.4 生成物的宿主；其余 11 个原生控件族，在固定 Compiler `98184f2` 下**没有一个能整体生成而不丢功能**。
2. 阻塞主要落在 GPUI target 的 `host-lowering`（退出码 2）：焦点与键盘输入连接、独立 `tabIndex`、button 元素以外的指针与按压连接、`asFocusable` / `asAccessible` / `asTrigger`、观察器、`onUnmounted`、动态 controlled 输入、`text-control`、`def.rule`，以及 presentation（overlay / focusScope / scroll / axis / geometry / window）。此外还有 number→text、`/`、`%` 等当前 lowering 不支持的表达式限制；这些也需要逐项保留或先扩展 compiler，不能只补齐 `host-lowering` 就宣称解锁全部控件。
3. 当前唯一已挂载且具备指针交互的生成控件形态是：`button` 元素 + `press.commit` + 静态 `tw()` token + 类型化 props / state + 单位结果的暴露 action（可再加 `disabled`、子组件组合、context、task）。它有 role、`aria_label` 与 tab stop；GPUI 会为 `tab_index(0)` 自动建 focus handle / tab stop，并在 focused 且带 `on_click` 的元素上于 Enter / Space keyup 合成 `ClickEvent::Keyboard`。它仍缺少自定义键盘处理和焦点管理。Compiler 支持可选的元素级 `disabled` / availability lowering：若绑定该选项，会在非 disabled 时设置 `tab_index(0)` 与 click listener，disabled 时二者都不设置，`button_availability` 只补 AccessKit disabled，不会恢复焦点或 tab stop。但这不是当前四个 button 生成物的事实：`runtime-status`、`action-control`、`drag-source`、`performance-key` 都无条件设置 `tab_index(0)` 与 `on_click`；后三者虽有普通 `disabled` prop，却未绑定到元素选项，`runtime-status` 则没有 `disabled` prop。因此不能把这种 Compiler 可选形态当作当前生成物已具备的行为。一旦加入 context / task / 子组件组合等使单元转为 scoped 的能力，公共 API 会切换为 `ContextScope` + `mount` + `set_appearance`，不能再按 unscoped 的 `new(...).with_appearance(...)` 调用。`runtime-status` chip 就是这个形态。另有 8 个非 button 静态元素 / 文本投影（7 个 `div`、1 个 `section`）也能编译，但不具备这套指针交互。
4. 所以「挑一个现在就能编译的控件族接入」不能从现有 11 个族里挑：任何替换都会去掉焦点、键盘、无障碍或拖拽、滚动、绘制，并会被 `native-input` 的 controls 套件或现有测试观察到。若确实要增加 0.4 生成物，沿用当前唯一已挂载且具备指针交互的形态只能新增一个与 `runtime-status` 同形态的指针标签型控件，那是新增功能而不是迁移；非 button 静态元素 / 文本投影形态虽可编译，但不能直接替代这些宿主控件。
5. 已合并的 PR #37（`2ed688c`）标题是「migrate all 12 controls to compiled Proto-UI 0.4 GPUI components」，与第 1–4 条不矛盾：它没有替换任何控件的 backing，而是给每个宿主控件旁加了一层编译出的类型化状态机。逐实体的实测范围见 §7。

## 2. 方法

- 用固定 Compiler 实际编译最小原型，不靠阅读源码推断：

  ```sh
  PROTO_UI_DIR=<98184f2 检出> PROTO_NODE=<Node 24> \
    frontend/scripts/compile-proto04.sh <源.proto.ts> <输出.rs> <Name>
  ```

  脚本在 `PROTO_UI_DIR` / 内置 generator 路径执行时会拒绝 Node < 24（退出码 65）；只有在 `PROTO_UI_DIR` 是 detached-HEAD checkout（`.git/HEAD` 为 40 位 SHA）且存在 `compiler.pin.json` 时才比对 pin，普通 clone / worktree 会跳过该比对；pin 不一致退出 66。这两个守卫由 PR #38 与 `--all` 批量模式合并后的脚本提供；`2ed688c` 上的脚本已被 PR #37 改写为 `--all` 批量模式，没有这两个守卫。
- 判定依据是退出码与诊断：0 = 生成；CLI 中 1 = 源无效或其他编译错误（混合诊断含 `source-invalid` 时优先返回 1），2 = unavailable compilation（适用于纯 `compiler-missing` / `backend-missing` / `extern-unbound`，或不含 `source-invalid` 的混合诊断），64 = 无效调用。`compile-proto04.sh` 的内置 generator 分支目前把 `unavailable` 统一 `exit 1`，不能直接套用 CLI 的退出码 2。
- 探针包括上游 `packages/compiler/test/fixtures/authoring-*` 的固定用例，以及针对 GPUI target 的最小自定义原型（每个能力一个）。
- 探针是最小用例，不是穷举：没有测到的组合记为「未验证」，不写成「支持」。
- **本次复查（2026-12-09）没有重跑 §3 的探针**：重跑需要 Node 24 与固定 Compiler 检出，本次只复核了仓库现状。§3.1 与 §7.1 的实测一致，但 12 个已合并的生成物还用了下面补充的字面量分支三元表达式；§3.2 与 §7.1 一致（11 个新单元避开了 §3.2 列出的能力）；§3.3 的结论按保留生成物与 main 的 `proto04` 编译比对结果更正，未重跑其余探针。

## 3. `98184f2` 的 GPUI lowering 实测

### 3.1 原生生成（退出码 0）

| 能力 | 生成结果 |
| --- | --- |
| 类型化 props（string / number / boolean / optional Presence）、state | `<Name>Props`、`<Name>Projection`、`differs` |
| 纯函数 derived：`+ - *`、一元 `-`、`===` / `!==`、`!`、`&&`、`\|\|`、字符串拼接、record 构造、返回 `tw(...)` 常量的 if 链 | 原生表达式 |
| 字面量分支的条件三元（如 `cond ? 'y' : 'x'`） | 原生分支表达式；`graph-point.proto.ts:20 / 109`、`continuous-control.proto.ts:66` 已成功生成 |
| `def.expose.state` / `event` / `action`（单位结果）、`run.emit` | `<Name>Signal`、`<Name>Command` |
| `def.event.on('press.commit', …)`，**仅限 `button` 元素** | `on_click` + `dispatch_action` / `publish_action` |
| `button` 的 `disabled` | `button_availability` |
| 静态 `tw()` token | `resolve_token` 宿主回调 |
| 文本子节点 | button 内 → `aria_label`；button 外 → `gpui::Text::new` |
| `view.child(Comp, {key, props})` 组合 | 子槽位是 `Option<(SharedString, Entity<Child>)>`，只能放已编译子组件 |
| context provide / consume、`def.lifecycle.onCreated`、`controlMode: 'fixed-instance'`、`equals` | `ContextScope` 等 |
| `def.task` 策略 + `--extern` / bindings | `declared_task` |
| 元素 `div` / `span` / `i` / `section` / `button` | 全部生成 `gpui::div`；`section` 得到 `Role::Section`；button 得到 `Role::Button`，默认设置 `tab_index(0)`，只有存在 `activate` / `press.commit` 时才生成 `on_click`。Compiler 还支持可选的元素级 `disabled` / availability lowering：绑定后会将 `tab_index` 与 `on_click` 一起包进 `if !disabled`，disabled 时二者都不设置；当前四个 button 生成物均未绑定该选项，仍无条件生成二者 |
| 宿主 API | unscoped：有样式时 `new(props, resolve_token)`，无样式时 `new(props)`，并可有 `with_appearance`；scoped：`mount(props, &ContextScope, app)`、`set_appearance(..., cx)`。`projection` / `set_props` 通用，`actions` 只在存在 exposed actions 时生成。多 body / context key / task / creation hook 会使单元转为 scoped，此时不再生成 unscoped 构造器（compiler `targets/gpui/src/component.rs:172-226`、`:403-427`、`logical.rs:145-148`、`check.rs:238-240`；`action-control/Component.rs:363` 与 `runtime-status/Component.rs:200-206` 分别对应两种 unscoped 构造器） |

### 3.2 `host-lowering`（退出码 2）

| 能力 | 说明 |
| --- | --- |
| `press.start` / `press.end` / `press.cancel`，以及非 button 元素上的 `press.commit` | 需要原生按压实现（§3.3 只把非 button 的 `button_availability` 列为硬错误） |
| `pointer.down` / `move` / `enter` / `leave` / `up` / `cancel` | `PointerFacts` 只有 `pointerType` / `pointerButtons`，没有坐标 |
| `key.down` / `key.up`（scoped 与 `onGlobal`） | 需要键盘连接 |
| `def.observe`、`def.lifecycle.onUnmounted` | 观察器与视图纪元清理 |
| 动态 controlled 输入、`type: 'enum'` 输入 | |
| `asFocusable`、`asAccessible`、`asTrigger`、`asControlLabel` | 可移植 trait |
| `tabIndex` | 独立 `host-lowering`，不等同于 `asFocusable`（compiler `producer/component-view.ts:291-300`、`targets/gpui/src/check.rs:717-720`）；button 默认设置 `tab_index(0)`。Compiler 另支持可选的元素级 `disabled` / availability lowering：绑定后会把 `tab_index` 与 `on_click` 一起包进 `if !disabled`，disabled 时二者都不设置，`proto-ui-gpui-support/src/disabled.rs:36-39` 只补 AccessKit disabled，不恢复焦点 / tab stop。当前四个 button 生成物均未绑定该选项，不能把这项可选能力当作它们现有的条件 tab-stop 行为；条件 tab stop 仍需宿主接线 |
| `def.rule`、anatomy role claim、`text.fold` / `text.contains` | |
| `text-control`、`image-view`、`file-picker` | 原生控件 |
| owned `delay`、单调时钟 `run.now()` | |
| presentation：geometry、scroll、axis、window、overlay、positioning、focusScope、boundary、presence、material | |
| `def.meta.preference`、SVG 几何、默认内容槽 | |

### 3.3 当前不能生成的能力（退出码 1 或 2；调用错误见 §2）

这些能力当前不能生成，但原因不只是「等待上游」：源无效或其他编译错误对应退出码 1；`compiler-missing`、`backend-missing` / `host-lowering`、`extern-unbound` 等对应退出码 2。无效调用返回 64，见 §2 的判定依据。迁移时必须逐项保留这些宿主职责，或先扩展 compiler / lowering，不能把它们都当成同一类阻塞。

- 数字子键；`div` / `span` / `i` / `section` / `button` 以外的标签。
- 条件元素子节点（元素的三元表达式）、`.map`、字符串列表索引、`??`。
- number → text：`String()`、模板字符串、`toString`、`toFixed`。
- `/`、`%`、`<` `>` `<=` `>=`、动态 `tw()`。
- 非 button 元素上的 `button_availability`（press 的 lowering 见 §3.2）。
- 非单位结果的暴露 action（`action-result`）；`number[]` 等数组 state。`string[]` 会降为受支持的 `text-list`，不属于这一类缺失能力。

### 3.4 与 §2.3（`8d7039de`）对照

实测与 `docs/PROTO-UI-04-MIGRATION-SEAM.md` §2.3 的表一致：早先记录 `8d7039de` 与 `98184f2` 对同一 `runtime-status.proto.ts` 生成字节相同的 Rust，但本次复查**未验证**这一字节一致结论（见 §7.3）；`host-lowering` 的集合没有缩小。

## 4. 逐控件判定

「需要的 0.4 能力」来自各模块源码；「阻塞项」是 §3.2 中实测为 `host-lowering` 的能力，或 §3.3 的硬错误，或 0.4 范围之外的宿主职责。

| 模块 | 职责 | 需要的 0.4 能力 | 现在能否生成 | 阻塞项 |
| --- | --- | --- | --- | --- |
| `controls.rs` | `Action`：button / toggle / switch / checkbox / radio / tab / combobox / menu item；焦点跟踪、tab stop、aria role / selected / expanded / position-in-set / description、右键菜单、键盘导航、辅助激活、bounds 捕获 | `asFocusable`、`tabIndex`、`asAccessible`、`asTrigger`、非 button 的 `press.*`、`key.down`、动态 controlled `selected`、`pointer.down`（右键）、geometry（bounds） | 否 | 焦点、键盘、无障碍与独立 `tabIndex` 均为 `host-lowering`；宿主按 `tab_stop` / `disabled` 条件切换 tab stop / tab index；当前 `action-control` 生成物无条件设置 `tab_index(0)` 与 `on_click`，其普通 `disabled` prop 未绑定到元素选项。Compiler 可选的元素级 `disabled` / availability lowering 虽能在绑定时让 disabled 形态去掉二者，但 `button_availability` 只补 AccessKit disabled，不恢复焦点 / tab stop，且当前生成物没有采用该形态；键盘导航还用了当前不支持的 `%`。可生成子集只有指针点击的 button；`ui/` 之外有 29 个文件、45 处引用 `ui::controls`（其中 15 处直接构造 `action(...)`），替换会回退 |
| `collection.rs` | 菜单、listbox、虚拟化表格；`ScrollHandle`、`UniformListScrollHandle`、`Role::Table` / `Menu` / `ListBox`、`on_key_down`、canvas | scroll / window presentation、`asFocusable`、`asAccessible`、`key.down` | 否 | 虚拟化滚动与表格角色 `host-lowering`；虚拟化本身是宿主职责 |
| `drag.rs` | 调制源拖拽：`DragSourceProps<P>`、`DragLease`、键盘选择器 | 指针连接、`key.down`、`tabIndex`、拖拽传输 | 否 | 0.4 没有拖拽传输；租约校验是宿主职责，且宿主按 `disabled` 条件添加 `tab_index(0)` 并处理 Enter / Space |
| `gesture_surface.rs` | 编辑表面：`TouchId`、`Hitbox`、滚轮／双指缩放、延迟取消；手势规划由 `verdant-session/src/gesture.rs:116` 的 `NoteGesturePlanner` 承担 | 无（0.4 范围外） | 否 | 命中测试、触控竞技场、手势规划属宿主职责（见 `PROTO-UI-04-MIGRATION-SEAM.md` §3 的 DAW 缺口清单） |
| `graph_point.rs` | 双轴控制点；`MoveGestureLease`、canvas | `pointer.down` / `move` / `up` / `cancel`、geometry、`tabIndex`、canvas 绘制 | 否 | 指针连接与 geometry `host-lowering`；宿主按 `disabled` 条件添加 `tab_index(0)` / `tab_stop(true)`；拖拽计算还用了当前不支持的 `/`；canvas 绘制不在 0.4 内 |
| `knob.rs` | 连续控件：`ContinuousProps` / `Projection` / `Event`、`ControlGesturePlanner`、`MoveGestureLease`、canvas quad / polyline、`Role::Slider` | 指针连接、`asFocusable`、`tabIndex`、`asAccessible`、axis | 否 | 指针连接、焦点、无障碍、axis 与独立 `tabIndex` 均为 `host-lowering`；宿主按 `disabled` 条件添加 `tab_index(0)`；步进与绘制计算还用了当前不支持的 `/`；曲线绘制不在 0.4 内 |
| `overlay.rs` | 浮层：焦点陷阱、Escape／外部点击关闭、`Role::Dialog`、modal；宿主在卸载期 retire 生成实体并恢复焦点 | overlay / positioning / focusScope / boundary / presence、`key.down`、`pointer.down`、`tabIndex` | 否 | 浮层与焦点域 `host-lowering`；宿主显式使用 `tab_index(0)` + `tab_stop(false)` 把浮层排除在顺序 tab order 之外。`overlay-control` 只有普通 retire action，不是 `onUnmounted` lowering；卸载期 retire 由宿主 `OverlayState::drop` 触发，并在窗口无焦点时恢复 `previous_focus`（`overlay.rs:199-221`），这是必须保留的宿主生命周期职责，而非 overlay 的 0.4 前置能力 |
| `performance_key.rs` | 复音琴键：`TouchId`、鼠标／触摸／键盘重叠、卸载时 note-off | 指针与键盘连接、`tabIndex`、`onUnmounted` | 否 | 输入连接、独立 `tabIndex` 与 `onUnmounted` 为 `host-lowering`；宿主按 `disabled` 条件添加 `tab_index(0)` / `tab_stop(true)`；复音与触控竞技场属宿主职责 |
| `runtime_status.rs` | 已编译的 0.4 chip 宿主（`VerdantRuntimeStatus`），`view.rs` 状态栏调用 | 已满足 | **已生成** | 无；作为其余控件的接入模板 |
| `scalar.rs` | 推子、声像、分隔条；`ControlGesturePlanner`、`MoveGestureLease` | 同 `knob.rs`（含独立 `tabIndex`） | 否 | 指针连接、焦点、无障碍、axis 与独立 `tabIndex` 均为 `host-lowering`；宿主按 `disabled` 条件添加 `tab_index(0)`；步进与绘制计算还用了当前不支持的 `/`；视觉由宿主 `visual` 回调绘制 |
| `scroll.rs` | `ScrollHandle` / `UniformListScrollHandle` 绑定、`ScrollAxis` | scroll / window / axis / `tabIndex` presentation | 否 | 滚动与轴 `host-lowering`；宿主按 `tab_stop` 条件添加 `tab_index(0)` 并接 `on_key_down` |
| `text_field.rs` | `EntityInputHandler`、IME、UTF-16 选区、剪贴板、数值步进、`Role::TextInput` | `text-control`、`asFocusable`、`tabIndex`、`key.down` / `key.up`、动态 controlled 输入 | 否 | 原生文本控件、键盘连接与独立 `tabIndex` 为 `host-lowering`；宿主显式 `tab_index(0)`；数值格式化还用了当前不支持的 number→text |

## 5. 接入建议

1. 上游 GPUI target 补齐 lowering 之前，不替换任何现有控件的 backing。需要跟踪的最小集合：`asFocusable` / `tabIndex` / `asAccessible`、`key.down` / `key.up`、非 button 的指针与按压连接、`text-control`、`onUnmounted` / view-epoch cleanup、scroll / axis presentation、overlay / focusScope。
2. 补齐顺序建议按可回退的粒度：先 `asFocusable` + `tabIndex` + `key.down` + `asAccessible`，并同时补齐 `asTrigger`、非 button 的 `press.*`、动态 controlled `selected`、`pointer.down` 与 geometry；还要保留或扩展 `controls.rs` 的 `%`、`graph_point.rs` / `knob.rs` / `scalar.rs` 的 `/`、`text_field.rs` 的 number→text 等非 `host-lowering` 限制，才可能部分解锁 `controls.rs`。`tabIndex` 是独立 lowering；只补 `asFocusable` 会让 `tab_stop=false` 的控件仍进入 tab order，因此迁移时必须保留宿主的条件 tab-stop / tab-index 接线，或单独扩展 generator。随后补 scroll / axis / window / focus / accessibility / keyboard（部分解锁 `collection.rs`），再补 `text-control` + `key.up` + 动态 controlled 输入 + number→text（部分解锁 `text_field.rs`），最后补 overlay / focusScope / positioning / boundary / presence（部分解锁 `overlay.rs`）；卸载期 retire 生成实体及窗口无焦点时恢复 `previous_focus` 仍由宿主 `OverlayState::drop` 负责，不要求 `onUnmounted` lowering，迁移时不得丢失这部分宿主生命周期职责。
3. `gesture_surface.rs`、`performance_key.rs`、`drag.rs`、`graph_point.rs`、`knob.rs`、`scalar.rs` 的手势租约、命中测试与 canvas 绘制按 seam §3 留在 Rust 宿主，不作为迁移目标。
4. 如果需要立刻增加 0.4 生成物：沿用当前唯一已挂载且具备指针交互的形态，新增与 `runtime-status` 同形态的指针标签型控件（`button` + `press.commit` + 静态 token），放在 `frontend/proto-ui-04/src/` 与 `generated/` 下，在 `compiler.pin.json` 的 `units` 与 `frontend/scripts/compile-proto04.sh` 的 `ALL_CONTROLS` 中登记，并补 generated crate 的 `Cargo.toml` 与 `verdant-app` 的 dependency；不要改动现有 11 个族的实现。8 个非 button 静态元素 / 文本投影（7 个 `div`、1 个 `section`）也能编译，但不具备这套指针交互，不能直接替代现有控件。

## 6. 复现

```sh
# 固定 Compiler 的重新生成与字节比对（CI 的 proto04 job 做同一件事）
cd frontend
PROTO_UI_DIR=<98184f2 检出> PROTO_NODE=<Node 24> \
  ./scripts/compile-proto04.sh proto-ui-04/src/runtime-status.proto.ts \
  /tmp/fresh.rs VerdantRuntimeStatus
cmp /tmp/fresh.rs proto-ui-04/generated/runtime-status/Component.rs
```

探针用同一脚本编译最小原型；退出码 2 的诊断文本给出 `requires a native realization for X` 中的 X。

## 7. PR #37 的实际范围：12 个编译实体与宿主职责

§1 的结论是「没有一个原生控件族能整体生成而不丢功能」；已合并的 PR #37（`2ed688c`）的标题是「migrate all 12 controls to compiled Proto-UI 0.4 GPUI components」。两者说的不是同一件事：PR #37 没有替换任何控件的 backing，而是在每个宿主控件旁增加了一层编译出的类型化状态机。本节的所有结论都来自仓库现状（`2ed345a8`）的实测，行号可用 `grep -n` 复核。

### 7.1 12 个编译实体各自承担什么

`frontend/proto-ui-04/src/*.proto.ts` 经固定 Compiler 生成 `frontend/proto-ui-04/generated/*/Component.rs`。12 个生成物都是 §1 第 3 条形态的子集：类型化 props、纯函数 derived、`def.expose.state / event / action`（单位结果）；其中 `runtime-status` 没有 `def.state.define` state 单元，只通过 `def.expose.state` 暴露 props。按 §1 第 3 条的形态分成两类（按生成物实测，不是按源码推断）：

| 形态 | 单元 | 生成物证据 |
| --- | --- | --- |
| `button` + `press.commit`：生成 `Role::Button`，并无条件生成 `tab_index(0)` 与 `on_click` | `runtime-status`、`action-control`、`drag-source`、`performance-key` | `runtime-status/Component.rs:321-345`、`action-control/Component.rs:762-771`、`drag-source/Component.rs:857-866`、`performance-key/Component.rs:1192-1201` |
| 非 button 元素 + 文本子节点：没有 `Role::Button` / `tab_index` / `on_click`；8 个静态元素 / 文本投影为 7 个 `div` + 1 个 `section`，`overlay-control` 的根元素有 `Role::Section` | 其余 8 个：`collection-control`、`continuous-control`、`gesture-surface`、`graph-point`、`normalized-knob`、`overlay-control`、`scroll-region`、`text-field` | `text-field/Component.rs:1012-1040`、`overlay-control/Component.rs:844-846` |

每个实体实际承担的是「类型化状态 + 派生投影 + 由宿主调用的动作」三件事：

- **props 同步**：多数宿主把自己的 props 转成实体的类型化 props 再 `set_props`。定义与调用证据：`collection.rs:111 / 973`、`graph_point.rs:122 / 790`、`overlay.rs:74 / 307`、`scalar.rs:393 / 985`（前者为 `to_proto_props` 定义，后者为 `set_props` 调用）；`controls.rs:436-447` 同时包含转换与调用。`text_field` 是例外：它在构造期传入 props，后续主要通过 `syncValue` / `setSelection` / `editText` 等 action 驱动，而不是逐次 `set_props`。
- **动作派发**：宿主把输入事件派发成实体的暴露 action。证据：`controls.rs:451 / 553 / 562 / 587 / 618 / 658 / 668 / 699 / 737 / 761`（依次为 `setFocused(focused)`、`pointerDown()`、`pointerUp()`、`activate(origin_name(origin))`、`contextActivate("pointer")`、`submit()`、`activate("keyboard")`、`contextActivate("keyboard")`、`navigate(idx as f64)`、`activate("assistive")`）；`text_field.rs:288 / 341 / 357 / 364 / 372 / 379 / 799 / 841`（`setSelection`、`syncValue`、`setSelection`、`submit`、`cancel`、`advance`、`endComposition`、`editText`）。
- **投影回读**：宿主读回派生投影来驱动自己的外观。证据：`controls.rs:425-459` 读 `projection()` 的 `visualPressed` / `selected` / `disabled` / `effectiveTabStop` / `authority`。

只有 `runtime-status` 的实体被真正挂进视图树：`view.rs:498` 调用 `crate::ui::runtime_status::chip(...)`。其余 11 个实体的 `Render` 输出（一个 `gpui::div()` 加文本子节点）在 `ui/*.rs` 里没有被当作子元素挂载——`grep -n -E 'child\((self\.)?proto' crates/verdant-app/src/ui/*.rs` 无匹配。8 个模块共有 45 处 `proto.clone()`，多用于从 `update` 闭包取出实体后存入局部变量、元组或字段（如 `collection.rs:163-167`、`scalar.rs:963-968`、`overlay.rs:277-289`）；这些 clone 本身不构成 `Render` 输出挂载。也就是说，11 个新实体的渲染输出当前不参与界面。

### 7.2 宿主 `ui/*.rs` 仍然承担什么

11 个原生控件族的自定义焦点管理、键盘处理、无障碍语义、拖拽、滚动与绘制仍留在宿主；生成物 `runtime-status` 已具备 role / `aria_label` / tab stop，并依赖 GPUI 的自动 Enter / Space 激活。实测（`grep -l` 逐模块核对）：

| 宿主职责 | 证据 |
| --- | --- |
| 焦点句柄 | 11 个模块都 import `FocusHandle`（如 `controls.rs:8`）；只有 `runtime_status.rs` 没有 |
| 键盘 | 11 个模块都有 `on_key_down`（如 `controls.rs:251`、`overlay.rs:362`） |
| 无障碍角色 | 10 个模块 import `Role`（如 `controls.rs:188` 的 `role: Role::Button`）；`gesture_surface.rs:1363` 不 import，直接用 `gpui::Role::Group` |
| 文本输入／IME | `text_field.rs:1`（`EntityInputHandler`） |
| 滚动 | `collection.rs:11`、`scroll.rs`（`ScrollHandle`、`UniformListScrollHandle`） |
| canvas 绘制与指针接线 | 实际 canvas paint：`knob.rs:1034`（`:1080 / :1093` 的 `window.paint_quad`）、`text_field.rs:1113`（`:1136 / :1152 / :1165` 的 `window.paint_quad`、`:1146` 的 `shaped.paint`，以及 IME 下划线）；`scalar.rs` 的 canvas 只做 hitbox、租约与指针接线，视觉来自 `scalar.rs:1022` 的 `visual` 回调；`graph_point.rs` 的 canvas 同样只做接线，视觉来自 `graph_point.rs:512` 的 `draw` 回调；`controls.rs:519-534` 的 canvas 只捕获 bounds（`:522`），paint 闭包为空（`:534`）；hitbox / 指针接线：`scalar.rs`、`graph_point.rs`、`controls.rs:547-560`；`collection.rs:1037`、`drag.rs:291` 的 paint 闭包为空 |
| 拖拽与手势租约 | `drag.rs:1`（`DragLease`）、`mod.rs:204`（`MoveGestureLease`） |
| 命中测试 | `mod.rs`、`graph_point.rs`、`knob.rs`、`scalar.rs`、`gesture_surface.rs`（`Hitbox`） |

所以 §1 的「整体生成会丢功能」判定的是「把控件的渲染与输入连接整体换成 0.4 生成物」，PR #37 接入的是「每个控件的类型化状态层」。§4 的逐控件判定因此不变：11 个族的 backing 仍然全部是宿主 Rust。

### 7.3 §3.4 的「字节相同」本次未复核

§3.4 原先写「`8d7039de` 与 `98184f2` 对同一 `runtime-status.proto.ts` 生成字节相同的 Rust（已核对）」，现已改为「但本次复查未验证这一字节一致结论（见 §7.3）」。本次复查没有重跑这两个 revision（需要 Node 24 与两个 Compiler 检出），因此这句记为**未验证**，本节不把它当作结论。

仓库现状可以确认的是：同一份 `proto-ui-04/src/runtime-status.proto.ts`（与 `af08cb4` 的版本逐字节相同，`git show af08cb4:frontend/proto-ui-04/src/runtime-status.proto.ts | diff - frontend/proto-ui-04/src/runtime-status.proto.ts` 无输出）在固定 Compiler `98184f2` 下重新生成后，保留的 `generated/runtime-status/Component.rs` 与 `af08cb4` 的版本相差 370 行（`git show af08cb4:frontend/proto-ui-04/generated/runtime-status/Component.rs | diff - frontend/proto-ui-04/generated/runtime-status/Component.rs | grep -c '^[<>]'` = 370）。也就是说 `af08cb4` 保留的 Rust 不是 `98184f2` 的输出；PR #38 的正文记录了同一观察（「两者都与旧的保留产物不同」）。

### 7.4 12/12 字节一致由谁保证

PR #37 正文写 `scripts/compile-proto04.sh --all` 12/12 字节一致。合并后的 frontend workflow 的 `proto04` job 会按 `compiler.pin.json` 的 `units` 逐个用固定 Compiler 重新编译并 `cmp` 保留的 Rust；`units` 登记全部 12 个单元后，这句由 CI 强制，而不是由一次性本地运行保证。
