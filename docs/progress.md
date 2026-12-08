# 实验进度

更新时间：2026-11-29（Asia/Shanghai）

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

## 2026-11-19：SM2 匿名凭证论文复现

- 完成论文 §8.2 的独立 Go 实现，在当前 Windows 主机的 WSL2 Ubuntu 22.04 中通过正确性和篡改测试。环成员证明、凭证生成、展示与验证都在原生 SM2 曲线上运行。
- 正式测试覆盖环成员数、属性数、顺序处理证明的数量三组扫描。输出 45 组汇总及 3,820 条原始样本；结果在 `results/sm2-paper-20261119-005007-TT18F7/`。可用该结果的 `SHA256SUMS` 核查原始证据。
- 10 个属性、11 个成员、披露 2 项时，`Prove / Verify / MintCred / Show / ShowVfy` 的均值为 `2.43 / 1.87 / 0.76 / 2.75 / 2.34 ms`；展示证明 1,476 B（只统计本实现的证明载荷）。在测试范围内随输入规模近似线性增长。
- 对照条件、计时边界、曲线及重跑命令见 [`sm2-paper-reproduction.md`](sm2-paper-reproduction.md)。图 5 尚无对照方案的复测，当前结果也没有覆盖链上及 MCU 运行。

## 2026-11-29：SM2 展示验证分模块基准

- 在 WSL2 Ubuntu 22.04 上完成五组参数、60 项测量，保存 6,000 条单次计时、300 条 Go 子基准记录及分配剖析。已有正确性与篡改测试通过。正式证据和完整表格见 [分模块报告](../results/sm2-paper-modules-20261129-000213-uyrUn2/report.md)。
- 基线 `l=10,n=11,t=2` 的 `ShowVfy` 中位数 2.374 ms，P95 2.502 ms，累计分配 78,354 B/op、1,130 allocs/op。最大单模块开销是环挑战链，中位数 1.036 ms、累计分配 33,876 B/op。剖析的三个最大直接分配点是曲线点创建、`math/big` 大整数底层分配和仿射点转换，共约占所剖析环链分配字节的 75%。
- 环成员从 5 增至 35 时，环链中位数从 0.468 ms 增至 3.430 ms，累计分配从 15,457 增至 107,901 B/op。固定 11 个成员、属性从 5 增至 35 时，线性子证明从 0.356 增至 1.714 ms，假名绑定从 0.482 增至 1.860 ms，环链约 1.02 ms。

## 2026-11-29 环挑战链联合点乘对照

- 固定 10 个属性、披露 2 项，对 5、11、35 个环成员比较 A 版的两次库内标量乘与 B 版经仿射接口实现的二进制双标量乘。每档把同一份有效证明交给两版，先核对逐轮曲线点和挑战，再计量。有效、边界与篡改测试通过。
- 基线 11 成员时，环链中位耗时从 1.173 ms 增至 20.812 ms，累计堆分配从 33,872 B/op 增至约 2,208,218 B/op。完整 `ShowVfy` 中位数从 2.340 ms 增至 19.849 ms。分段与整段各有独立采样，以各自的 A/B 比较为准。
- 当前 B 版通过公开仿射接口做每步点加和倍点，反复在库内部点表示和仿射坐标之间转换。A 版的标量乘只在调用边界转换。这为本次回退提供了实现层面的解释。保留 A 版作为默认路径。下一轮适合先单独比较保留曲线内部坐标表示的实现，再评估共享倍点是否有收益。
- [完整 A/B 数据](../results/sm2-paper-ring-ab-20261129-074335-0WylQr/report.md)和原始记录附有校验和。复跑与测量方法见 [复现报告](sm2-paper-reproduction.md)。

## 2026-11-29 固定策略的 SM2 签名名册原型

- 发行方预审接入资格并签署周期名册，持有者提交绑定名册摘要、节点、操作及一次性挑战的曲线环证明。节点离线验证，展示不发送成员公钥、索引、属性或稳定假名。原型限定同一固定策略，撤销通过周期切换生效。 [协议、编码与重跑命令](sm2-roster-protocol.md)
- 正式 WSL2 实验在相同向量上比较缓存解码点、逐点解压和每次重载，覆盖 5、11、35、64 人，保存 1,200 条计时。11 人档的三种模式中位数分别为 0.587、0.681、0.753 ms；挑战 112 B、证明 384 B、该次签名名册 480 B。 [对照报告](../results/sm2-roster-20261129-075208-P8nMMy/report.md)
- 有效证明、错误作用域、非规范编码、过期及并发重放测试通过，四份公开向量均用两种存储方式回放。下一阶段可用已存向量验证固件移植的字节一致性，并实际测量静态 RAM、栈高水位和逐点解压工作内存。 [向量及证据校验和](../results/sm2-roster-20261129-075208-P8nMMy/SHA256SUMS)

## 2026-11-30 五库原语与匿名凭证协议

- WSL2 Ubuntu 22.04 正式运行 GMSM、GmSSL、OpenSSL、Tongsuo 和 MIRACL Core，保存 5,000 条基础运算计时和 10,500 条协议计时。MIRACL Core 的协议构建链接 GmSSL SM3。四个环规模共有 100 组生成者到验证者的组合，全部通过。14 类无效输入在五个后端共得到 70 次明确拒绝。 [基础运算](../results/sm2-paper-native-primitives-20261130-132211-vj9pd200/report.md) · [协议与测试证据](../results/sm2-paper-native-protocol-20261130-132259-0ut0wt3x/report.md)
- 11 人环 `ShowVfy` 中位数分别为 GMSM 2.38 ms、GmSSL 19.85 ms、OpenSSL 13.45 ms、Tongsuo 13.25 ms、MIRACL Core + GmSSL SM3 10.61 ms。MIRACL 组合的裁剪后实验 ELF 为 141,520 B，本档协议进程峰值 RSS 为 1,864 KiB。构建选项与计时边界见 [复现说明](sm2-paper-reproduction.md#国密原语与共享-c-协议)。

## 2026-11-30 wolfSM 增补

- 在同一 WSL2 环境中加入 wolfSM 与 wolfSSL 的固定组合，启用 64 位 C SP 点运算。SM3、点乘与承诺输出同 Go 一致，标准 SM2 签名通过双向互验，双点组合覆盖零标量、两项相等和两项抵消。wolfSM 的 SM2 签名和验签中位数为 93.86 µs 和 257.55 µs，裁剪后实验 ELF 为 653,680 B。 [六后端原语报告](../results/sm2-paper-native-primitives-20261130-172215-5jve68zb/report.md)
- 共享 C 层已通过 wolfSM 的集合成员证明和匿名凭证完整流程。六后端在 1、5、11、35 人环共通过 144 组互验和逐轮轨迹比对，在 11 人环共通过 84 次拒绝检查。wolfSM 的 11 人环 `ShowVfy` 中位数为 12.20 ms，P95 为 12.76 ms。 [协议报告](../results/sm2-paper-native-protocol-20261130-172224-7fpuvske/report.md)

## 2026-12-03 wolfSM 128 KiB 固件验证

- 在 WSL2 用锁定的 ARM GCC 10.3 和 wolfSM 32 位 C SP 编译共享 `ShowVfy` 路径。在 QEMU `mps2-an386` 依次运行 256 KiB、128 KiB，各档使用同一 ELF 连续运行三次。11 人环的有效证明通过，改动披露值被拒绝，非规范标量和截断证明返回编码错误。 [原始 UART 记录](../results/sm2-paper-mcu-20261203-101827-cSynFT/uart-128-1.log)
- 两档静态 RAM 均为 28,600 B，堆容量和峰值均为 0 B，栈高水位均为 15,984 B。128 KiB 档观测占用 44,584 B，距预算 86,488 B。静态区包含固定曲线点池，输入和代码位于 ELF 只读区。 [内存表与重放说明](../results/sm2-paper-mcu-20261203-101827-cSynFT/report.md)

## 2026-12-03 wolfSM 64 KiB 与 32 KiB 档

- 两档复用同一份 11 人环证明，每档在 QEMU Cortex-M4 运行三次并通过四种用例。64 KiB 档保留 35 人环容量和 64 个点槽位，静态 RAM 28,600 B，栈高水位 15,984 B，观测余量 20,952 B。
- 32 KiB 构建将环容量限定为 11，点池从 64 个槽位减到 36 个，实测同时使用最多 33 个。静态 RAM 16,280 B，栈高水位 13,560 B，总计 29,840 B，余量 2,928 B。两档堆容量和峰值均为 0 B。 [正式结果和原始日志](../results/sm2-paper-mcu-20261203-102759-gVr3Gc/report.md)
- 用同一套 64 槽固件配置回放 35 人环证明，在 128 KiB 和 64 KiB 各运行三次，四种用例均通过。点池峰值 **57/64 槽**，静态 RAM 和栈高水位仍为 28,600 B 和 15,984 B。观测总量 **44,584 B**，64 KiB 档余 20,952 B。 [35 人环结果](../results/sm2-paper-mcu-20261203-104249-DQePoj/report.md)

## 2026-12-03 SM2 协议两端计时和报文长度

- 在 WSL2 Ubuntu 22.04 补测 11、35 人，使用持续连接的 TCP 回环传递实际报文字节。论文协议每次用刚登记的凭证出示，分别计量生成、编码、传输、解码、验证和回传。wolfSM 的 11 / 35 人本地 Mint 加 Show 中位数为 36.428 / 58.403 ms，MIRACL Core + GmSSL SM3 为 33.795 / 49.507 ms。Show 请求为 2,332 / 4,660 B。
- 签名名册单列发行方签名、接入端载入验签、持证方证明和接入端验证。11 / 35 人缓存名册的接入中位数为 1.077 / 3.483 ms，协议双向合计 505 / 1,273 B。归档两类协议的原始样本、公开报文、回放日志和校验和。
- 实体链路和真实 Cortex-M4 的计时待测。串口列是按应用层字节和 115200 baud、8N1 推算的串行化时间。 [本轮结果](../results/sm2-exchange-20261203-112357-gyyjlv1a/report.md) · [历轮数据与分析](experiment-summary.md)
- 添加主机计时入口后复编 32 KiB wolfSM 固件。QEMU 连续三次通过四种用例，RAM 观测值仍为 29,840 B，点池峰值 33/36。 [固件回归归档](../results/sm2-paper-mcu-20261203-113009-JUnAVW/report.md)

## 2026-12-07 论文协议五后端回环补测

- Go 和 C 后端沿用同一 Mint 与 Show 帧格式、公开参数和初始登记。以 10 属性、披露 2 项、11 / 35 人环复测 GMSM、GmSSL、OpenSSL、Tongsuo、MIRACL Core + GmSSL SM3。每档预热 10 次并记录 100 次，10 组共 1,000 次完整计时。归档十份展示证明，各通过五个后端的回放。
- 两档的全流程中位数最低的是 GMSM，为 7.305 / 12.326 ms；四个 C 后端中最低的是 MIRACL 组合，为 35.309 / 51.901 ms。各后端的请求字节数与 12 月 3 日一致。wolfSM 的参考值沿用 12 月 3 日结果。 [新测分段与 P95](../results/sm2-exchange-20261207-192626-g023zfg0/report.md) · [历次实验汇总](experiment-summary.md)

## 2026-12-07 Cortex-M4 多后端验证与虚拟计时

- WSL2 下用 QEMU `mps2-an386` 运行 wolfSM、GmSSL、MIRACL Core + GmSSL SM3 和 TinyGo GMSM。相同环规模复用同一份归档证明。计时范围为接入端从内置字节解码到 ShowVfy 判定，UART 打印在计时外。用固定 `icount` 和虚拟 APB 计时器做重复对照，真机时延另外测量。
- 11 人档四个后端均通过 256 / 128 KiB 构建的三次冷启动验收。128 KiB 档，四个后端按 wolfSM、GmSSL、MIRACL、GMSM 顺序的虚拟总时间为 333.661、725.009、338.441、516.417 ms。GMSM 裸机构建走 `purego`，其堆容量为 104,828 B，分配器峰值为 104,813 B。 [11 人仿真归档](../results/sm2-m4-profile-20261207-195459-virosx2r/report.md)
- 35 人档四个后端也通过两种 RAM 配置的三次冷启动验收。128 KiB 档，四个后端按同一顺序为 636.343、1,429.979、584.468、1,051.404 虚拟 ms。16 个构建各自的三次正例虚拟计数一致；C 固件堆容量为零。 [35 人仿真归档](../results/sm2-m4-profile-20261207-195617-nlck0784/report.md)

## 2026-12-08 验证终端的 32 / 64 KiB RAM 对照

- GmSSL、MIRACL Core + GmSSL SM3 在 32 KiB 的 11 / 35 人环均三次通过。35 人档静态区加栈高水位分别是 15,156 B 和 17,732 B，余量 17,612 B 和 15,036 B。两者 35 人档的点池分别使用最多 56 和 55 个槽位，容量为 64。wolfSM 11 人 32 KiB 和 35 人 64 KiB 构建也各三次通过。 [C 固件小内存归档](../results/sm2-m4-profile-20261208-013032-d_5yriod/report.md)
- Cortex-M4 的 C 验证入口以编译期点池和栈承载工作对象，公开参数和测试向量在只读映像。链接器的堆起点与终点相同，分配函数被替换为报错退出。此结论适用于验证固件所选的 C 后端及构建配置。
- GMSM 24 KiB 栈预留的 64 KiB 构建通过 11 人档。正例解码累计分配 21,212 B，验证累计分配 4,469,102 B。缩减为 8 KiB 栈预留后，原验证入口在 11 人 32 KiB、35 人 32/64 KiB 档均三次耗尽堆。ELF 地址解析把 11 人 32 KiB 和 35 人 64 KiB 的失败定位到环的重新编码，把 35 人 32 KiB 的失败定位到登记映射分配。 [初次 64 KiB 对照](../results/sm2-m4-profile-20261208-013140-eybd99mh/report.md) · [堆耗尽 UART](../results/sm2-m4-profile-20261208-013701-fmh59oqt/uart-gmsm-n35-ram64-1.log)
- 复用规范环字节，并用登记表原始字节检查成员资格及去重后，GMSM 35 人 64 KiB 构建三次通过。堆容量 55,684 B，堆峰值 55,641 B，栈预留 8,192 B，栈高水位 1,460 B。35 人 64 KiB 的原版同配置复测仍在重新编码环时耗尽堆。复用版的两个 32 KiB 档都在后续切片扩容时耗尽堆。 [64 KiB 复用版](../results/sm2-m4-profile-20261208-014014-jnww202m/report.md) · [64 KiB 原版复核](../results/sm2-m4-profile-20261208-014148-l_jm4h4v/report.md)
- C 固件在验证期间直接从同一份输入读取环字节，35 人档省下 2,272 B 栈高水位。GmSSL 和 MIRACL Core + GmSSL SM3 的 11 / 35 人 16 KiB 构建各三轮通过。35 人静态区加栈分别为 12,884 B 和 15,460 B，模拟验证用时与各自的 32 KiB 对照基本相同。 [C 零拷贝环](../results/sm2-m4-profile-20261208-014957-xuro_4wj/report.md)
- GMSM 保留库内投影点，重用原标量乘窗口表的固定工作区。11 人 32 KiB 三轮通过，静态 RAM 3,420 B、堆容量 21,156 B、堆峰值 21,126 B、栈高水位 1,292 B，Flash 映像 51,876 B。35 人 32 KiB 仍在切片增长处耗尽堆。两档均通过主机逐轮点与挑战对照及登记、点编码测试。 [11 人实测](../results/sm2-m4-profile-20261208-015000-r7eue_fe/report.md) · [35 人失败诊断](../results/sm2-m4-profile-20261208-015028-jzwps3b2/boots.csv)
- GMSM 35 人的同一裁剪版在 64 KiB 三次通过，堆容量 53,924 B，峰值 53,886 B，栈高水位 1,324 B，Flash 映像 58,328 B，合计 1,005.719 虚拟 ms。相比只复用环字节的同档，虚拟时间少约 11.4%。 [35 人 64 KiB 工作区结果](../results/sm2-m4-profile-20261208-015221-hvr_dxbe/report.md)

