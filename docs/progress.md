# 实验进度

更新时间：2026-11-13（Asia/Shanghai）

## 当前结论

- 正式实验目录：`D:\2026\2026秋\轻量级匿名凭证`。
- Windows 主机约 16GB RAM，硬件虚拟化/Hyper-V 已启用。
- WSL 版本 2.3.17.0；已安装 `Ubuntu-22.04` 与 `kali-linux`，两者均为 WSL2。本项目固定使用 Ubuntu 22.04。
- Ubuntu 22.04 能正常启动；WSL 可见内存约 7.4GiB。
- Ubuntu 已有可用的 Rust/Cargo 1.95.0、Git 2.34.1、CMake 4.4.4、Ninja；QEMU ARM 6.2.0 已安装。
- Windows 已有 Git 2.46.0 与 Python 3.11.9；未发现 Windows 侧 Rust/QEMU，且本项目不要求在 Windows 原生侧构建。
- 工作区初检为空；用户随后已建立 Git 仓库并配置私有远程 `master`。当前实验改动尚未由本助手提交或推送。
- 用户提供的 ChatGPT 分享链接当前无法由自动读取器取回；已确认的需求以用户消息和 `AGENTS.md` 为准，不阻塞实验。

## 已完成

- [x] 明确唯一正式环境与第一阶段边界。
- [x] 检查 Windows、WSL2 发行版、虚拟化、内存和现有工具。
- [x] 固化长期约定和第一阶段验收口径。
- [x] 检查 Ubuntu 包管理权限并安装 QEMU ARM system emulator（用户完成 sudo 安装）。
- [x] 为 Rust 1.95.0 安装目标 `thumbv7em-none-eabi`。
- [x] 精确确认 `zkmcu-verifier 0.1.0` API、wire format 与 Cortex-M4 编译兼容性。
- [x] 建立 arkworks 主机生成器、Cortex-M4 固件和可重放脚本。

## 第一阶段验收清单

- [x] 主机为 `x=3, y=9` 生成证明并由 arkworks 原生验证。
- [x] QEMU `mps2-an386` 上正确证明通过。
- [x] 同一证明的公开值改为 `10` 后被拒绝。
- [x] 非法编码返回 `Err(InvalidFq)` 且不 panic。
- [x] 256 KiB 配置连续运行三次，保存原始日志和环境版本。
- [x] 分别记录静态区、heap 容量/峰值、stack 高水位，避免重复计数。
- [x] 128 KiB 连续运行三次通过，并继续下探至 108 KiB。

## 正式结果（最终计数固件）

所有档位均使用同一组确定性向量；每档连续运行三次，三份 QEMU 日志的
SHA-256 在档位内完全相同。三项用例均得到：

- `x=3, y=9`：`Ok(true)`；
- 保持证明不变、公开值改为 `10`：`Ok(false)`；
- 将 proof 的首个 Fq 编码改为全 `0xff`：`Err(InvalidFq)`。

| 总 RAM | heap arena | 静态 RAM（不含 heap） | TLSF arena 峰值 | 活跃请求峰值 | 栈高水位 | 结果目录 |
|---:|---:|---:|---:|---:|---:|---|
| 256 KiB | 131,072 B | 4,268 B | 80,728 B | 80,544 B | 16,260 B | `results/20261113-170404-256k-heap128k` |
| 128 KiB | 98,304 B | 4,268 B | 80,728 B | 80,544 B | 16,260 B | `results/20261113-170455-128k-heap96k` |
| 108 KiB | 86,016 B | 4,268 B | 80,728 B | 80,544 B | 16,260 B | `results/20261113-170526-108k-heap84k` |

内存口径：静态 RAM 来自 ELF 的 `.data + .bss + .uninit`，明确排除
`.heap`；heap 容量来自独立 `.heap` section；TLSF arena 峰值使用
`heap_capacity - allocator.free()`，包含 allocator 元数据、对齐与碎片影响；
活跃请求峰值是按 `GlobalAlloc` 的 `Layout::size()` 计数的交叉核对下界；
栈使用 0xA5 canary 扫描并保留 512 B 测量保护区。因此不得再次把 heap
arena 加进静态 RAM。

108 KiB 是本轮“已验证档位”，不是已证明的绝对最小值。按最终观测值，
104 KiB / 84 KiB heap 会使静态区、heap arena 与栈高水位的和超过总预算，
故未将该理论重叠配置作为安全验收运行。

## 证据与输入

- 确定性向量清单：`vectors/square/manifest.txt`。
- VK 580 B，proof 256 B，public input 36 B；文件 SHA-256 均写入清单。
- 每个正式结果目录包含 `environment.txt`、`vector-generation.log`、
  `vector-manifest.txt`、`build.log`、`memory-report.txt`、三份 QEMU 原始日志
  和 `SHA256SUMS.txt`。ELF 仅作为本地可重建产物保存，不纳入 Git。
- 256 KiB 最终固件 SHA-256：
  `2ab5161bc22e6ad1568a7568b4a5d60342fe7f0fbdf8db413d779ed331416ad5`。
- 128 KiB 最终固件 SHA-256：
  `98020c3455c21506d884408d21895887963bffb6058833a8ad235a9a0de99a48`。
- 108 KiB 最终固件 SHA-256：
  `6754be76838a3ff9e417b8ea62c250e4e8d21a933192d59409dc98d9aa9838e2`。

## 风险与记录

- QEMU 仿真时间不能作为真实 MCU 时间；这里只记录其功能结果和宿主侧运行时间（若记录，须明确标注为非 MCU 性能）。
- `zkmcu-verifier 0.1.0` 官方示例主要面向 Cortex-M33/RP2350；本项目的 Cortex-M4/QEMU 适配需单独验证。
- 当前 WSL 从 Windows 受限进程内枚举发行版曾返回 `E_ACCESSDENIED`，在获准的主机检查中已确认 WSL2 正常，属于会话权限差异而非 WSL 故障。
- 默认 `stable` 工具链在 2026-11-13 的首次 rustup 更新中曾出现部分安装；已通过镜像完整恢复为 Rust/Cargo 1.100.0。项目仍固定使用独立的精确工具链 1.95.0（高于 zkmcu 要求的 1.82），并已安装 `thumbv7em-none-eabi`，避免后续 stable 更新改变实验构建。
- `embedded-alloc 0.7.0` 的 `TlsfHeap::used()` 在本环境会因内部重复借用 `RefCell` 而 panic；最终固件使用语义等价的 `heap_capacity - free()`。该诊断失败日志保存在 `results/20261113-165908-256k-heap128k`，不作为通过结果。
- 更早的 `16:54` 至 `16:57` 结果使用仅统计活跃请求载荷的旧计数固件，已由 `17:00` 之后包含 TLSF arena 峰值的正式结果取代，保留用于审计过程。

