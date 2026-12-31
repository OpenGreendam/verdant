# verdant-release(1)

## 构建

编辑器、CLI、worker、声库安装器和打包器共用 [Cargo 工作区版本](frontend/Cargo.toml)。在目标系统的开发环境构建。Linux 使用 [开发容器](frontend/Dockerfile)，Windows x64 使用 MSVC 和 Windows SDK，Apple Silicon 使用带 Metal 工具链的 Xcode。

```sh
cd frontend
cargo fetch --locked
cargo build --offline --locked --release \
  -p verdant-app -p verdant-cli -p verdant-worker -p verdant-plughost \
  -p verdant-voice -p verdant-release
cd ..
```

设置 `CARGO_TARGET_DIR` 时，选择其中的 `release/`。构建环境的 Rust 版本见 [rust-toolchain.toml](frontend/rust-toolchain.toml)。随包声库构建使用下文的声库摘要环境变量，并重新构建同一组程序，使 CLI、GUI 的进程内合成与独立 worker 使用同一准入身份。

## 用法

`verdant-release runtime-inputs --target TARGET` 输出 ONNX Runtime 1.23.2 CPU 输入的 URL、文件和 SHA-256。打包器把 wheel 当作 ZIP 读取，只提取原生库和许可文件。也可提供预先解包的目录。打包命令在目标平台运行，输入可事先下载，组装可离线完成。

```sh
release=frontend/target/release/verdant-release
selection_sha=$("$release" select-source --repo . --output build/source.json | jq -er .sha256)
"$release" package --repo . --binaries frontend/target/release --output dist \
  --source-selection build/source.json --source-selection-sha256 "$selection_sha" \
  --onnxruntime-wheel /path/to/pinned-runtime.whl
"$release" check --check dist --require-package --expected-source-commit "$(git rev-parse HEAD)" \
  --expected-source-selection-sha256 "$selection_sha"
```

`--onnxruntime-dir DIR` 接受同一版本的原生库、`LICENSE` 与 `ThirdPartyNotices.txt`。Windows 输出 ZIP，Linux 和 Apple Silicon 输出 tar.gz。macOS 产物包含临时签名的应用，分发签名和公证按渠道办理。

打包器检查受选源码与实际文件，附可重建的对应源码、上游许可、`RELEASE-ASSETS.json` 和 SHA-256。已有同名文件时拒绝覆盖。`check` 校验产物、嵌套源码归档和包成员。软件包由 [OpenGreendam/verdant](https://github.com/OpenGreendam/verdant/releases) 发行。

包名由工作区版本和目标平台确定，例如 `verdant-0.1.0-linux-x86_64.tar.gz`。内置声库由清单中的 `bundle` 和组装结果 `voice_bundled` 证明，文件名不追加 `-with-voice`；重命名归档会破坏包身份检查。候选发行序号放在 Git tag 和发行标题中，例如 `v0.1.0-rc.9`，应用与声库仍使用兼容的 `0.1.0` 版本。

### 公开工具源码

对应源码包含 Linux 原生输入、辅助功能、VEL 时序和 FFP corpus 的验证工具、内嵌中文字体的构建脚本，以及离线 Agent Skills 和 factory presets 的生成脚本。Python 分类仅接受下列具体路径，清单由 [source.rs](frontend/crates/verdant-release/src/source.rs) 执行；不按整个 `tools/`、`frontend/scripts/` 目录或所有 `.py` 文件放行。

| 目录 | 已分类的 Python 源码 |
|---|---|
| `tools/a11y/` | `observe-atspi.py`、`run-isolated.py` |
| `tools/fonts/` | `build-cjk.py` |
| `tools/native-input/` | `ci.py`、`probe.py`、`controls.py`、`run-linux-isolated.py`、`x11_screenshot.py`、`x11_keymap.py`、`test_ci.py`、`test_probe.py`、`test_x11_keymap.py` |
| `tools/consonant-velocity/` | `probe.py` |
| `frontend/scripts/` | `generate-agent-skills.py`、`generate-factory-presets.py`、`verify-ffp-corpus.py` |

这些工具目录中的 `README.md` 按既有 Markdown 文档规则纳入。公开的验证 Markdown/JSON 记录也必须先提交，再由 `select-source` 从实际 HEAD 选择；未跟踪文档、已选择文件的工作树改动，以及未分类的新增 Python 路径都会被拒绝。选择清单记录每个文件的 Git blob、SHA-256、大小和 mode，并由嵌套源码检查重新核对。运行日志、截图、依赖与缓存仍受既有排除规则约束。

这些脚本用于开发、CI 验证和离线技能／预设生成，只作为对应源码收录；它们不成为应用或 worker 的生产 Python 依赖，不改变 `production_python_required: false`。增加新工具脚本时应明确更新分类并通过源码选择和归档检查。

运行包使用 `verdant-voice` 所需的 ONNX Runtime。历史 OpenVPI 声码器通知随对应源码保存。[原文通知](docs/archive/research/licenses/vocoder/)

## 命令入口与离线技能

当前原生包清单为 `verdant-native-package/3`。`verdant` 和兼容别名 `verdant-cli` 是无 GUI 依赖的 CLI，默认显示帮助；`verdant gui` 解析同包 `verdant-gui` 并启动。Linux 使用 `bin/verdant gui`，Windows 可双击 `bin/verdant-gui.exe`，macOS 使用 `Verdant.app`；其主程序为 `verdant-gui`。

七个 native 程序（`verdant`、`verdant-cli`、`verdant-gui`、`verdant-worker`、`verdant-plughost`、`verdant-voice`、`verdant-release`）、Windows GUI/console 子系统和离线 `share/verdant/skills` 清单均由打包器检查。组装阶段在空格／Unicode 路径和不同 cwd 运行实际 CLI help、GUI 路径探测及隔离技能安装／幂等重装／卸载；这些命令不打开 GUI，不改当前用户技能目录。源码包同时包括 manifest、全部技能内容、生成脚本和安装器源码。[完整入口与安装说明](frontend/docs/AGENT-AUTOMATION.md)。

## 声库

正式发行默认随包交付 Verdant Voice 0.1.0 ONNX 基座。先按[发行清单](frontend/packaging/verdant-voice/POLICY.json)准备完整声库目录，再构建所有程序和组装软件包。清单使用已发布 rc.8 的 canonical 声库：根 `manifest.json`、合并 bank、三个 ONNX 图及五份许可／记录，共十个文件。验收在干净、断网环境中读取首次启动的 worker 能力，并用随附声库完成合成。源码构建可用[本地安装](docs/verdant-voice.md)指定用户已有的模型。

使用 `--voice-bundle` 组装声库时，传入 `--artifact-policy` 和其 SHA-256。策略绑定每项运行素材的角色、SHA-256、许可和再分发授权，记录权利人许可或发行方对该清单的授权声明。以相同摘要设置 `VERDANT_BUNDLED_VOICE_POLICY_SHA256`，并设置策略中已固定的 `VERDANT_VOICE_BANK_SHA256`，构建全部程序。检查时提供同一份外部策略并使用 `--require-voice`。本地使用声明只用于本地安装。

```sh
policy=frontend/packaging/verdant-voice/POLICY.json
policy_sha=$(sha256sum "$policy" | cut -d ' ' -f 1)
bank_sha=$(jq -er '.files[] | select(.role == "bank_tensors") | .sha256' "$policy")
VERDANT_BUNDLED_VOICE_POLICY_SHA256="$policy_sha" \
VERDANT_VOICE_BANK_SHA256="$bank_sha" \
  cargo build --manifest-path frontend/Cargo.toml --offline --locked --release \
  -p verdant-app -p verdant-cli -p verdant-worker -p verdant-plughost \
  -p verdant-voice -p verdant-release
"$release" package --repo . --binaries frontend/target/release --output dist \
  --source-selection build/source.json --source-selection-sha256 "$selection_sha" \
  --onnxruntime-wheel /path/to/pinned-runtime.whl --voice-bundle /path/to/voice-base \
  --artifact-policy "$policy" --artifact-policy-sha256 "$policy_sha"
"$release" check --check dist --require-package --require-voice \
  --expected-source-commit "$(git rev-parse HEAD)" --expected-source-selection-sha256 "$selection_sha" \
  --artifact-policy "$policy" --artifact-policy-sha256 "$policy_sha"
```

0.1.0 的分发依据为[发行方声明](frontend/packaging/verdant-voice/AUTHORIZATION.json)。基座内的 `SOURCE-USE-EVIDENCE.json` 保留本地使用的历史记录，`CONVERSION.txt` 记录 canonical 格式转换。原始安装器、单独的 `sn16k.bin` 和训练录音留在本地。源包、npm 包和工程交付包按各自清单组装。[归属](NOTICE.md) · [来源政策](https://github.com/OpenGreendam/docs/blob/main/MODEL-FORMAT-AND-RELEASE.md)

`frontend` CI 默认生成不含声库的软件包。手动触发 `frontend.yml` 并设置 `bundle_voice=true`，会用 [prepare-release-voice.sh](tools/prepare-release-voice.sh) 下载固定 SHA-256 的 rc.8 Linux 归档，只提取跨平台 canonical 声库与策略，逐项验 hash 并确认策略与仓库逐字节相同。Linux、Windows 和 macOS 随后以该策略重新构建全部依赖 worker 的程序，显式打包 bundle，并使用 `--require-voice` 校验。产物仍使用上述标准包名。

```sh
gh workflow run frontend.yml --ref COMMITTED_RELEASE_BRANCH -f bundle_voice=true
```

离线准备可运行 `sh tools/prepare-release-voice.sh /path/to/new-output /path/to/rc8-linux-archive.tar.gz`，使用同一套完整性检查；输出中的 `voice/` 可作为 `--voice-bundle`。`release-guard` 对正式发行和候选发行都提供已固定的外部策略，正式发行另外强制 `--require-voice`。

### Android

APK 单独构建，再与桌面包一起发行。先从同一提交的 Linux 包解出 `share/doc/verdant`，把其中的对应源码、许可和 ONNX Runtime 声明装进 APK；运行库取 Maven Central 的 `onnxruntime-android` 1.23.2。SDK 变量见[构建脚本](frontend/scripts/build-android-apk.sh)。

```sh
ANDROID_RELEASE_DOC=/path/to/verdant-0.1.0-linux-x86_64/share/doc/verdant \
ONNXRUNTIME_ANDROID_SO=/path/to/arm64-v8a/libonnxruntime.so \
DEBUG_KEYSTORE=/path/to/keystore \
  frontend/scripts/build-android-apk.sh
```

产物改名为 `verdant-0.1.0-android-aarch64.apk`，附同名 `.sha256`。`check` 逐个核对 APK 成员：运行库和声明必须与固定摘要一致，源码归档必须来自所选提交，多出的文件一律拒绝。APK 不含声库，因此 `--require-voice` 会拒绝它。升级安装要求签名不变，密钥须在仓库外保管。

## 验收

发布前在每个目标环境检查启动、版本、原生库、安装和回滚，并运行实际工程合成。Windows x64、Linux、Apple Silicon 的收据分别记载。CLI 与 DSH 以同工程、同有效输入核对产物。[平台验收](frontend/docs/PLATFORM-ACCEPTANCE.md) · [CLI／DSH](spec/CLI-DSH.md)
