# VEL 与严格元音对拍：真实音频探针

`probe.py` 通过正式 CLI 协议创建工程，调用新编译的 worker 与已准入的 ONNX 声库，逐次合成、验证产物并检查 WAV。只需 Python 标准库。

先按正常声库安装流程准备 registry、声库安装记录及匹配的 ONNX Runtime；构建时使用发行流程对应的 `VERDANT_VOICE_BANK_SHA256`。本探针不会更改安装政策或绕过文件校验。

```sh
python3 tools/consonant-velocity/probe.py \
  --cli frontend/target/debug/verdant \
  --worker frontend/target/debug/verdant-worker \
  --voice-registry /absolute/path/to/voices.json \
  --onnxruntime-library /absolute/path/to/libonnxruntime.so \
  --output /absolute/path/to/new-output-directory
```

输出目录必须不存在。所有临时状态都置于该目录，声音安装目录只读。输出保留每次请求、响应、工程、WAV、渲染报告和 job 校验记录。

## 检查内容

- 三种场景各合成未设置、32、64、96 四组 VEL，共十二次独立合成：正常拍前空间、首元音位于谱面零点、前一短元音与下一字头必须重叠。
- 首元音始终在原音符拍点，`nucleus_delay_seconds` 为零；VEL 从低到高时辅音逐渐缩短，元音预算和音符末端保持。
- 完整导出保留负时刻辅音，`score_zero_frame` 与文件总帧数一致；不能把整段负起点音频平移至谱面零点。
- 未设置与 64 的实际 PCM 完全一致；每组都使用独立缓存，避免把缓存命中当成重复合成验证。
- 额外导出一个从谱面零点开始的选区，验证它逐样本等于完整 WAV 去掉预滚后的部分。
- `summary.json` 记录输入策略、声库身份、输出 SHA-256、帧数与幅度统计；`VEL_32_64_96.wav` 按 32、64、96 顺序排列正常场景，每组间隔两秒。

声学帧量化到输出采样位置的精确边界另由 `verdant-service` 的 PCM marker 测试验证，覆盖 44.1/48 kHz、负起点、采样率转换、零帧间隙与 DYN。探针里的元音位置取自已物化的音素计划，不以听感猜测音素分界；本探针不构成音色或自然度验收。
