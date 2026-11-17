# zkmcu Cortex-M4 最小实验

本仓库实现第一阶段闭环：在 WSL2 Ubuntu 22.04 上用 arkworks 为关系
`x * x = y` 生成 BN254 Groth16 证明（`x=3, y=9`），再由 QEMU
`mps2-an386` 上的 Cortex-M4 固件使用 `zkmcu-verifier = 0.1.0` 验证。

正式环境、验收口径和内存统计规则见 `AGENTS.md`。当前进度见
`docs/progress.md`。

## 快速运行

从 WSL 中进入仓库根目录后：

```bash
bash scripts/generate-vectors.sh
bash scripts/build-firmware.sh 256 128
bash scripts/run-qemu.sh target/firmware-256k-heap128k.elf
```

完整的三次运行及证据采集：

```bash
bash scripts/experiment.sh 256 128
```

参数分别是总 RAM 预算（KiB）和 heap arena 容量（KiB）。完成 256 KiB
实验后可尝试：

```bash
bash scripts/experiment.sh 128 96
```

QEMU 输出同时覆盖正确证明、错误公开值和非法编码。QEMU 时间仅用于宿主
执行记录，不能解释为真实 MCU 性能。

