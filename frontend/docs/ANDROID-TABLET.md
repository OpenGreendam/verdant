# Android 平板适配准备

本文记录 Verdant 在 Android 平板上运行前已经具备的条件、仍然缺少的部分，以及建议的实施顺序。结论基于 2026-11-26 的 main 和工作区固定的 GPUI 修订 `28f0728`。

## 已经具备

| 方面 | 现状 |
| --- | --- |
| 响应式布局 | `WidthClass`（Phone < 760 px、Compact < 1100 px、Medium、Wide）决定侧栏是停靠还是以抽屉弹出；窄屏把视图切换收进主菜单。 |
| 触控布局 | `touch_ui` 在首次触摸时自动开启，也可在「显示 → 触控布局（平板）」手动开关并持久保存，或用 `VERDANT_TOUCH=1` 强制开启。开启后顶栏加高，rem 从 16 px 增至 18 px，所有按 rem 计尺寸的控件随之放大，向 44 px 触控目标靠拢；按 px 绘制的乐谱和曲线画布保持原有音乐几何。 |
| 触控手势 | 卷帘、曲线、旋钮和效果器图形使用 GPUI 的 touch arena，不冒充鼠标捕获（见 `devices.rs` 的触控测试）；拖动越过控件仍由各自的 move lease 管理。 |
| 音频输出 | `verdant-audio` 通过 cpal 0.18 输出；cpal 在 Android 上走 AAudio。 |
| 声音处理 | 内置效果器和合成器是纯 Rust（`verdant-plugins::builtin_dsp`），不依赖桌面插件格式。 |
| 字体 | Inter 和 Noto Sans CJK SC 子集随应用嵌入，不依赖系统字体。 |

## 仍然阻塞

1. **GPUI 平台后端（初版已完成，尚未上真机）。** 固定的 GPUI fork 没有 Android 平台层，而且 fork 仓库已归档，所以后端放在 Verdant 自己的 `crates/gpui_android` 里，不修改 GPUI 本体：
   - 平台层：用 `android-activity`（NativeActivity）驱动事件循环，处理窗口创建与销毁、旋转、尺寸和配置变化、系统栏安全区、前后台和内存告警；
   - 窗口层：通过 `gpui_wgpu`（Vulkan，退回 GLES）渲染，进入后台时只卸下绘图表面，保留设备和图集；
   - 调度器：主线程任务在 looper 线程执行，后台任务走线程池，定时器使用独立线程；
   - 输入：多指 MotionEvent 转为 `PlatformInput::Touch`，由 GPUI 的通用手势识别出点击、平移、长按和捏合；返回键接到 `set_back_handler`。

   `examples/android.rs` 和 `script/build-apk.sh` 可以打出 arm64 调试 APK。尚未实现：输入法与软键盘文本输入、返回键以外的硬件键、剪贴板、文件选择（SAF）、打开链接、保持亮屏。
2. **后端进程模型。** 桌面版把合成 worker（`verdant-worker`）和插件宿主（`verdant-plughost`）作为独立进程启动。Android 应用不能可靠地执行随包附带的可执行文件，需要让 worker 以库的形式在应用进程内运行，或者放进一个独立的 Android Service 进程，通过现有的消息协议通信。
3. **ONNX Runtime。** 桌面包从 PyPI wheel 中提取原生库。Android 需要改用官方 `onnxruntime-android` AAR 中的 `libonnxruntime.so`，按 ABI（`arm64-v8a` 为主）放进 APK，并由 `verdant-synthesis` 通过 `libloading` 从应用的 native 库目录加载。
4. **第三方插件。** VST3 和 CLAP 只面向桌面系统。Android 构建应关闭 `verdant-plughost` 的 `vst3`/`clap` 特性，只提供内置效果器和内置合成器；浏览插件的入口在该平台隐藏。
5. **声库安装。** 当前 GUI 的导入流程要求先选目录再选来源文件。Android 上应改用 SAF 选取单个声库 ZIP，复制到应用私有目录后安装，等价于 `verdant-voice install ZIP --set-default`。

## 建议顺序

1. 在真机上验证 `gpui_android` 示例 APK（渲染、点按、旋转、切后台再回来），再补输入法和剪贴板。
2. Verdant 增加 `target_os = "android"` 构建：关闭桌面插件特性，worker 改为进程内运行，接入 Android 版 ONNX Runtime。
3. 仿照 `crates/gpui_android/script/build-apk.sh` 打出 Verdant 的调试 APK，在 Android 平板（横屏，约 1280×800 dp 以上）上验证：
   - 卷帘编辑、曲线绘制和旋钮拖动；
   - 播放与渲染；
   - 声库安装。
4. 在平板上调整触控布局：横屏宽度通常落在 Medium，两侧面板同时停靠时卷帘偏窄，可考虑在触控布局下把右侧检查器默认收成抽屉。

## 构建示例 APK

```sh
export ANDROID_NDK_HOME=/path/to/android-ndk-r27c
export ANDROID_BUILD_TOOLS=/path/to/sdk/build-tools/35.0.0
export ANDROID_JAR=/path/to/sdk/platforms/android-35/android.jar
rustup target add aarch64-linux-android
crates/gpui_android/script/build-apk.sh
adb install target/gpui-android-apk/gpui-android-example.apk
adb logcat -s gpui
```

## 发布前在模拟器里运行

能编译不等于能运行：rc.11 的安装包一启动就退出，因为系统禁止应用创建硬链接。发布前至少在模拟器里走一遍。

```sh
# x86_64 安装包，供模拟器使用；声库由 tools/prepare-release-voice.sh 准备
ANDROID_ABI=x86_64 ANDROID_VOICE=/path/to/voice ONNXRUNTIME_ANDROID_SO=/path/to/jni/x86_64/libonnxruntime.so \
  scripts/build-android-apk.sh
# 机器没有 KVM 时
ANDROID_I_WANT_MY_TCG=yes emulator -avd NAME -accel off -gpu swiftshader_indirect -no-window
adb install -r target/verdant-android-apk/verdant-android.apk
adb logcat | grep -E 'verdant|RustStdoutStderr|avc: denied'
```

没有 KVM 的模拟器很慢，先用 root 执行 `setprop ro.hw_timeout_multiplier 20; stop; start`，否则系统会杀掉自己的进程。要看到：

- 应用打开；强行停止后再次打开，乐句仍能渲染到「就绪」；
- 菜单或面板打开时，返回键只关闭它；
- 横屏时导航在右侧，竖屏时在下方；
- 播放时播放头移动。

## 桌面上预览平板布局

```sh
VERDANT_TOUCH=1 target/debug/verdant-gui
```

把窗口调到 1280×800（横屏平板）或 800×1280（竖屏，走 Compact 抽屉布局）即可检查触控尺寸和面板行为。

## GPUI 来源

`crates/gpui_android` 与桌面端使用同一个官方 GPUI `=0.3.0`（[Cargo.toml](../Cargo.toml)）。官方 0.3.0 自带 Linux、Windows、macOS、iOS 和 Web 后端，没有 Android 后端，所以这个 crate 继续留在 Verdant。2026-12-30 用 `cargo check --target aarch64-linux-android -p gpui_android --examples` 核对过接口；没有构建 APK，也没有在设备上运行。

升级 GPUI 时先跑上面的检查，再构建 APK。

这个 crate 只依赖 `gpui`、`gpui_wgpu` 和 Android 相关的 crate，不引用 Verdant 代码，可以整体贡献到官方仓库。它目前沿用 Verdant 的 AGPL-3.0-or-later，GPUI 是 Apache-2.0，提交前需要权利人决定是否以 Apache-2.0 授权。
