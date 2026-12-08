# 实验文件说明

各轮测量数字和结论集中在[实验结果汇总](experiment-summary.md)。

## ELF 分段和动态依赖在哪里

六后端基础运算报告中的 `elf-*.txt` 与该次运行的 `report.md` 在同一个目录，即 `results/sm2-paper-native-primitives-20261130-172215-5jve68zb/`。星号代表后端名。 [基础运算报告](../results/sm2-paper-native-primitives-20261130-172215-5jve68zb/report.md)

| 后端 | ELF 检查记录 |
|---|---|
| GMSM / Go | [elf-gmsm.txt](../results/sm2-paper-native-primitives-20261130-172215-5jve68zb/elf-gmsm.txt) |
| GmSSL | [elf-gmssl.txt](../results/sm2-paper-native-primitives-20261130-172215-5jve68zb/elf-gmssl.txt) |
| OpenSSL | [elf-openssl.txt](../results/sm2-paper-native-primitives-20261130-172215-5jve68zb/elf-openssl.txt) |
| Tongsuo | [elf-tongsuo.txt](../results/sm2-paper-native-primitives-20261130-172215-5jve68zb/elf-tongsuo.txt) |
| MIRACL Core | [elf-miracl.txt](../results/sm2-paper-native-primitives-20261130-172215-5jve68zb/elf-miracl.txt) |
| wolfSM | [elf-wolfsm.txt](../results/sm2-paper-native-primitives-20261130-172215-5jve68zb/elf-wolfsm.txt) |

每份记录的前半部来自 `size -A`，可以查 `.text`、`.rodata`、`.data` 和 `.bss` 等段的大小和地址。后半部来自 `readelf -d`，其中的 `NEEDED` 项是动态依赖。查看内存数据时，Linux 进程峰值 RSS 在同目录的 `samples-<后端>.rss-kib`，MCU 的 RAM 数据见固件归档。 [生成脚本](../experiments/sm2-paper/native/run.py)

## 各实验的代码入口和结果目录

| 实验 | 代码和运行入口 | 正式结果示例 |
|---|---|---|
| Groth16 / BN254 Cortex-M4 最小实验 | 主机生成证明 [host/src/main.rs](../host/src/main.rs)，固件验证 [firmware/src/main.rs](../firmware/src/main.rs)，完整运行 [scripts/experiment.sh](../scripts/experiment.sh) | [128 KiB 固件结果](../results/20261113-170455-128k-heap96k/) |
| SM2 论文 Go 基准 | 曲线封装 [group.go](../experiments/sm2-paper/group.go)，协议 [protocol.go](../experiments/sm2-paper/protocol.go)，基准入口 [run.sh](../experiments/sm2-paper/run.sh) | [论文基准](../results/sm2-paper-20261119-005007-TT18F7/) |
| SM2 Go 分模块基准 | [run-modules.sh](../experiments/sm2-paper/run-modules.sh) 调用 [modules_test.go](../experiments/sm2-paper/modules_test.go) | [分模块报告](../results/sm2-paper-modules-20261129-000213-uyrUn2/report.md) |
| SM2 环挑战链 A/B | [run-ring-ab.sh](../experiments/sm2-paper/run-ring-ab.sh) 调用 [ring_ab_test.go](../experiments/sm2-paper/ring_ab_test.go) | [环链对照报告](../results/sm2-paper-ring-ab-20261129-074335-0WylQr/report.md) |
| 六后端基础运算和协议 | [native/run.py](../experiments/sm2-paper/native/run.py) 以 `primitives` 或 `protocol` 启动。C 协议在 [native/protocol.c](../experiments/sm2-paper/native/protocol.c)，wolfSM 适配在 [curve-wolfsm.c](../experiments/sm2-paper/native/curve-wolfsm.c)，库版本在 [versions.tsv](../experiments/sm2-paper/native/versions.tsv) | [原语目录](../results/sm2-paper-native-primitives-20261130-172215-5jve68zb/) · [协议目录](../results/sm2-paper-native-protocol-20261130-172224-7fpuvske/) |
| wolfSM Cortex-M4 固件 | [mcu/build.sh](../experiments/sm2-paper/native/mcu/build.sh) 构建，[mcu/run.sh](../experiments/sm2-paper/native/mcu/run.sh) 执行 QEMU，[memory.ld](../experiments/sm2-paper/native/mcu/memory.ld) 规定内存边界，[vectors.py](../experiments/sm2-paper/native/mcu/vectors.py) 从协议归档提取公开输入 | [64 / 32 KiB 与 11 人环](../results/sm2-paper-mcu-20261203-102759-gVr3Gc/) · [128 / 64 KiB 与 35 人环](../results/sm2-paper-mcu-20261203-104249-DQePoj/) |
| Cortex-M4 四后端验证与虚拟计时 | [build.sh](../experiments/sm2-paper/native/mcu/build.sh) 构建 C，[build-gmsm.sh](../experiments/sm2-paper/native/mcu/build-gmsm.sh) 构建 [TinyGo 固件](../experiments/sm2-paper/native/mcu/gmsm/main.go)，[run-profile.py](../experiments/sm2-paper/native/mcu/run-profile.py) 运行和归档 | [11 人基线](../results/sm2-m4-profile-20261207-195459-virosx2r/report.md) · [35 人基线](../results/sm2-m4-profile-20261207-195617-nlck0784/report.md) · [C 16 KiB 裁剪](../results/sm2-m4-profile-20261208-014957-xuro_4wj/report.md) · [GMSM 32 KiB 裁剪](../results/sm2-m4-profile-20261208-015000-r7eue_fe/report.md) |
| SM2 固定策略签名名册 | 名册 [roster.go](../experiments/sm2-roster/roster.go)，展示与验证 [show.go](../experiments/sm2-roster/show.go)，运行入口 [run.sh](../experiments/sm2-roster/run.sh) | [名册报告](../results/sm2-roster-20261129-075208-P8nMMy/report.md) |
| SM2 两端计算与回环通信 | [run_exchange.py](../experiments/sm2-paper/native/run_exchange.py) 调用论文协议的 [C 基准](../experiments/sm2-paper/native/protocol.c)、[Go 基准](../experiments/sm2-paper/native_exchange_go.go) 和 [Go 名册基准](../experiments/sm2-roster/exchange_test.go) | [12 月 3 日基准](../results/sm2-exchange-20261203-112357-gyyjlv1a/report.md) · [12 月 7 日五后端补测](../results/sm2-exchange-20261207-192626-g023zfg0/report.md) |

按运行日期查其他档位可从[实验结果索引](../results/README.md)进入。构建和重跑命令见[仓库首页](../README.md)、[SM2 论文复现](sm2-paper-reproduction.md)和[SM2 签名名册](sm2-roster-protocol.md)。

## 各实验归档的文件用途

| 实验 | 输入与证明 | 原始记录和汇总 |
|---|---|---|
| Groth16 / BN254 | [vectors/square/](../vectors/square/) 保存验证密钥 `vk.bin`、正常和非法编码证明、两个公开输入，以及 `manifest.txt`。归档中的 `vector-manifest.txt` 保存当次向量清单 | `vector-generation.log`、`build.log` 记录生成和构建过程，`qemu-run-*.log` 保存每次 QEMU 输出，`memory-report.txt` 汇总固件内存 |
| SM2 论文 Go 基准 | 基准程序在运行中生成凭证和证明 | `samples.jsonl` 是逐条计时，`summary.json` 是统计汇总，`curves.png` 和 `curves.svg` 是绘图输出，`tests.log` 和 `run.log` 保存测试和运行记录 |
| SM2 Go 分模块 | `inputs.json` 记录输入字段的长度与 SHA-256 | `samples.jsonl` 记录分段计时，`allocations.json` 保存累计分配统计，`alloc.pprof` 和 `alloc-top.txt` 用于定位分配热点，`report.md` 汇总结果 |
| SM2 环挑战链 A/B | `inputs.json` 记录同次输入摘要 | `samples.jsonl` 保存配对计时和分配样本，`tests.log` 保存正确性检查，`report.md` 汇总两版对照 |
| 六后端基础运算 | `inputs/primitive.bin` 保存公共实验向量，`inputs/signatures/` 保存各后端生成的测试签名，`inputs/signature.der` 是统一验签输入 | `vectors-<后端>.txt` 保存原语输出，`tests.txt` 保存一致性和互验结果，`samples-<后端>.csv` 保存计时，`samples-<后端>.rss-kib` 保存峰值 RSS |
| 六后端协议 | `inputs/<环人数>/statement.bin` 和 `registry.bin` 保存公开陈述和登记表。 `proofs/<环人数>/<生成后端>/` 保存 `membership.bin`（集合成员证明）、`mint.bin`（凭证点及生成证明）、`show.bin`（展示证明）和 `trace.bin`（逐轮点与挑战） | `tests.txt` 保存跨库互验和拒绝检查，`samples-<环人数>-<后端>.csv` 及同名的 `.rss-kib` 文件分别保存计时和峰值 RSS |
| wolfSM Cortex-M4 | 构建脚本复用六后端协议归档的公开输入，并生成本地构建用的 `vectors.h` | `uart-<RAM KiB>-<次序>.log` 是原始串口日志，`qemu-<RAM KiB>-<次序>.log` 保存 QEMU 标准错误，`sections-<RAM KiB>.txt` 记录 ELF 段大小，`boundaries-<RAM KiB>.txt` 记录静态区、堆和栈的链接边界，`report.md` 汇总 RAM 和点池高水位 |
| Cortex-M4 四后端验证与虚拟计时 | 各后端内置同一份归档 Show 证明及公开参数。GMSM 投影版本用归档环链轨迹作逐轮核对 | `samples.csv` 保存虚拟计时，`uart-*.log` 保存原始串口记录，`elf-*.txt` 和 `symbols-*.txt` 记录 ARM 架构、段大小与链接边界。小内存试验还保存 `boots.csv`、`allocations.csv` 和适用的等价性测试日志 `checks-*.log` |
| SM2 固定策略签名名册 | `vector-n<环人数>.json` 是可重放的公开名册、挑战和证明 | `samples.jsonl` 保存计时，`timing.log`、`alloc.log`、`replay.log` 和 `tests.log` 保存各项运行记录，`report.md` 汇总三种存储方式的结果 |
| SM2 两端计算与回环通信 | 论文协议各后端和人数子目录中的 `mint.frame`、`show.frame` 保存带长度头的报文，`registry.bin` 保存接受 Mint 后的登记状态。签名名册使用 `vector-n11.json`、`vector-n35.json` | `paper-*.csv` 和 `roster-*.csv` 保存逐样本耗时及报文字节，负样本编号表示预热。 `paper-replay.log`、`roster-tests.log` 保存回放与测试，`report.md` 汇总中位数、P95 和链路预算 |

结果目录中的 `environment.txt` 记录该轮环境与构建信息，`SHA256SUMS` 或 `SHA256SUMS.txt` 用于核对归档文件。可重建的可执行文件主要位于 `target/`，其中六后端主机程序在 `target/sm2-paper-native/bin/`，wolfSM 固件 ELF 和链接映射在 `target/sm2-paper-mcu/`。第一阶段的部分结果目录也可在本地保留 `firmware.elf`。
