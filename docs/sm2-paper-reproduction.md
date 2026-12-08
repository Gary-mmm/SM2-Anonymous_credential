# SM2 匿名凭证论文复现实验

依据：赵陆天禹、王化群，《基于 SM2 的去中心化匿名凭证方案》，《计算机研究与发展》2025，62(12)，DOI `10.7544/issn1000-1239.202440756`。使用所附 PDF 的 §2.2、§5、§6、§8.2 和图 3–5；PDF SHA-256 为 `182776cd438f77c7ce83561b116191338c51d5cbf26a41df3c04889d36127927`。

本实验按论文公式独立实现并复测 §8.2 的本地计算开销。曲线为 SM2，协议使用椭圆曲线点运算、Pedersen 承诺、环挑战链和非交互式知识证明；这条路径独立于第一阶段的 Groth16、BN254 和 `zkmcu-verifier`。第 8.2 节未说明所用的具体 Go 曲线库、披露属性数或采样方法，所以本报告只比较参数相当时的时间量级和变化趋势。

## 基线数据

正式运行：[原始样本](../results/sm2-paper-20261119-005007-TT18F7/samples.jsonl)、[汇总](../results/sm2-paper-20261119-005007-TT18F7/summary.json)、[环境与源码哈希](../results/sm2-paper-20261119-005007-TT18F7/environment.txt)、[测试日志](../results/sm2-paper-20261119-005007-TT18F7/tests.log)、[曲线 SVG](../results/sm2-paper-20261119-005007-TT18F7/curves.svg)。共 45 组计时、3,820 条有效样本，已从原始时间重新核对统计与校验和。先行的 20 次试跑另存于 `results/sm2-paper-20261119-004921-qx7KjK`，不并入正式统计。

基线 `l=10`（属性数）、`n=11`（环成员数）、`t=2`（披露属性数）。下表每项 100 次，单位 ms；论文列为原文报告的时间值。

| 操作 | 论文 | 本次均值 | 中位数 | P95 |
|---|---:|---:|---:|---:|
| `Prove` 集合成员证明生成 | 3.71 | 2.43 | 2.24 | 3.39 |
| `Verify` 集合成员证明验证 | 2.95 | 1.87 | 1.70 | 2.72 |
| `MintCred` 凭证生成 | 1.38 | 0.76 | 0.73 | 0.97 |
| `Show` 凭证展示证明生成 | 5.13 | 2.75 | 2.71 | 2.87 |
| `ShowVfy` 凭证展示验证 | 4.42 | 2.34 | 2.33 | 2.41 |

原文在 i5-10210U、4 GB RAM、Ubuntu 20.04 LTS 上测试。本次在 Ryzen 7 7735H 的 WSL2 Ubuntu 22.04.3 上执行，Go 1.21.0，`GOMAXPROCS=1`，曲线和 SM3 使用 [`emmansun/gmsm v0.29.8`](https://github.com/emmansun/gmsm/tree/v0.29.8)。硬件、库和计时细节都可能影响绝对值，不能据此归因出加速比，也不能当作 Cortex-M4 时延。

三组扫描均呈现论文报告的变化趋势。在本次范围内，耗时与规模近似线性，单次线性拟合的 R² 为 0.98–1.00（这不是渐近复杂度结论）：

| 对应论文 | 参数变化 | 本次端点均值（ms） |
|---|---|---|
| 图 3 | `l=10`，`n=5,10,11,15,20,25,30,35` | `Prove` 1.58 → 4.88；`Verify` 1.09 → 4.31 |
| 图 4 | `n=11`，`l=5,10,15,20,25,30,35` | `MintCred` 0.54 → 1.88；`Show` 2.22 → 6.44；`ShowVfy` 2.05 → 4.78 |
| 图 5，本文方案 | `l=10, n=11`，顺序处理 50、100、150、200 份证明 | `Show` 合计 141.39 → 561.49；`ShowVfy` 合计 119.96 → 479.13 |

图 5 的复测只覆盖 SM2 方案自身的两组数据。每批逐一处理独立的证明，耗时是整批的总和；未使用并行或密码学上的批量验证，也未重测文献 [6] 的对照协议。基线下，本实现的集合证明编码为 930 B、展示证明为 1,476 B，按 65 B 未压缩曲线点和 32 B 标量编码，与论文表 1 中证明载荷的项数一致（`m=l+1`）。这里的字节数不含环成员、公示属性、假名或传输封装。

## 计时与实现边界

- 每个单次操作组预热 10 次、记录 100 次；每个批量组预热 2 次、记录 15 次。采用 Go 单调时钟，保留所有计时样本；P95 使用最接近秩法，小样本批量组的 P95 即样本最大值。
- `Prove/Verify` 接收提前构造的 `R,h,y`。`MintCred` 接收已准备好的假名和辅助断言；`MintVfy` 在计时外核验每份生成结果。`Show/ShowVfy` 计入披露权重与属性关系计算、成员证明及假名绑定检查；`ShowVfy` 还计入在内存登记表中检查整个环。各次生成使用新随机数，展示使用在计时外准备的新假名。
- 公共参数、实验凭证、环成员选择和假名生成在计时外。验证输入是内存中的类型化结构，证明字节编码也在计时外。没有区块链 RPC、共识、TPM、外部断言认证、传输或字节解析时延。断言使用本地测试值，登记表使用预先通过 `MintVfy` 的凭证。
- 论文未指定的实现细节：SM3 摘要约化到标量域且把零映射为 1；Fiat–Shamir 子证明的输入绑定公开语句和承诺，用域标签和长度区分字段；环成员按顺序拼接点编码；公开参数基点由带域标签的 SM3 输出尝试提升为曲线点。没有声称与作者的字节格式互通；这是性能实验代码，未做生产级安全审计。
- 自动测试覆盖环上每个签名位置和单成员环、变化的公开关系与环顺序、非法响应标量、生成时的辅助断言绑定，以及展示时的披露篡改、重复披露索引、假名替换、混合证明和未登记成员。基准也对每份生成的有效证明做验证。

## 重跑

在仓库根目录的 Windows PowerShell 执行（正式运行使用已有 Go 1.21.0，不需要在 Ubuntu 内另装 Go）：

```powershell
& ./experiments/sm2-paper/build.ps1
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/run.sh
```

Windows 上的 Go 生成纯 Go `linux/amd64` ELF，测试和所有性能计时都在 WSL2 的 Linux 进程中执行。首次构建在模块缓存为空时需要访问 Go 模块源，并按 `go.sum` 校验。`run.sh` 创建一个新结果目录并保存测试与运行日志、每次计时、环境、哈希。进入该目录后可在 WSL 内执行 `sha256sum -c SHA256SUMS`。前述正式运行是在源码尚未提交时完成的，`environment.txt` 同时记录了基准所用源码和二进制的哈希。

仅跑基线、或把披露属性从 2 改为 5：

```powershell
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/run.sh -baseline-only
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/run.sh -baseline-only -disclosed 5
```

已有汇总可直接绘图（Python 3.11、Matplotlib 3.9.2 用于本轮绘图）：

```powershell
python experiments/sm2-paper/plot.py results/sm2-paper-20261119-005007-TT18F7/summary.json
```

实现入口：[`group.go`](../experiments/sm2-paper/group.go) 是曲线与标量运算；[`protocol.go`](../experiments/sm2-paper/protocol.go) 是协议；[`benchmark.go`](../experiments/sm2-paper/benchmark.go) 配置扫描和计时；[`protocol_test.go`](../experiments/sm2-paper/protocol_test.go) 是正确性与拒绝路径测试。若继续做接入节点实验，优先以 `ShowVfy` 为移植目标，统一序列化输入，并将 SM2 曲线运算、证明解析和登记查询分开计量。

## 分模块基准

在 Windows PowerShell 的仓库根目录使用 Go 1.21.0 构建，然后在 WSL2 Ubuntu 22.04 中运行：

```powershell
& ./experiments/sm2-paper/build.ps1
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/run-modules.sh
```

脚本先运行既有正确性与篡改测试，再以同一进程内准备好的有效输入测量五组参数。披露数固定为 2，基线 `(l,n)=(10,11)`，扩展组为 `(10,5)`、`(10,35)`、`(5,11)`、`(35,11)`。各组保留六个展示验证模块、整个 `Verify` 和 `ShowVfy`，以及 `MintVfy`、`Prove`、`MintCred`、`Show`。登记模块含本地查询、去重及曲线点检查。集合输入模块包含原有的二次环点检查。环链模块包含环编码、点运算、哈希和闭环比较。生成操作复用准备好的公开参数和凭证材料，各次生成依然使用新随机数。生成计时包含随机数和证明构造。

单次计时预热 10 次、采集 100 次。另用 Go 子基准重复 5 组，保留 `ns/op`、`B/op` 和 `allocs/op`。有效验证输入在采集前就已确认，输入编码和摘要计算均在计时外。整个 `ShowVfy` 的独立实测值用于报告整段耗时。各模块的独立计时受调度、GC 和缓存影响，适用于定位开销。新运行会生成不同的随机凭证，`inputs.json` 记录本次输入字段的 SHA-256 与编码长度。

脚本在独立进程中对基线累计分配最多的验证模块重复运行 2,000 次，保存 Go 的 `alloc_space` 剖析及调用栈归因。没有 Linux Go 时，脚本默认通过 WSL 调用 `/mnt/c/Go/bin/go.exe` 读取剖析，可用环境变量 `SM2_PPROF_GO_EXE` 指定 Windows Go 的 WSL 路径。编码大小描述协议载荷，`B/op` 描述累计堆分配，MCU 峰值 RAM 需由固件测量。登记键大小仅统计编码，不含 Go 哈希表的运行时开销。仍从类型化输入开始，外部认证、链访问、传输和字节解析在实验范围之外。

每次运行会创建带时间戳的结果目录，其中 `report.md` 为五组开销表，`samples.jsonl`、`bench.log`、`alloc.pprof` 保存原始证据。进入该目录执行 `sha256sum -c SHA256SUMS` 核对文件。

正式运行：[五组开销表](../results/sm2-paper-modules-20261129-000213-uyrUn2/report.md)、[环挑战分配剖析](../results/sm2-paper-modules-20261129-000213-uyrUn2/alloc-top.txt)、[趋势与阶段结论](progress.md#2026-11-29sm2-展示验证分模块基准)。

## 环挑战链同输入对照

在 Windows PowerShell 的仓库根目录运行：

```powershell
& ./experiments/sm2-paper/build.ps1
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/run-ring-ab.sh
```

A 调用 gmsm 的两次标量乘，B 在相同曲线上使用二进制双标量乘（Shamir trick），让两项标量乘共用一轮倍点循环。B 只使用验证时的公开标量，放在实验测试文件中。两版共用哈希、证明、披露规则和输入检查。每档只生成一份有效输入，记录公开字段的编码长度和 SHA-256。不同归档运行会生成新输入。环境固定 Go 1.21.0、gmsm v0.29.8、WSL2 Ubuntu 22.04、`GOMAXPROCS=1`、`GOGC=100`。

固定 10 个属性、披露 2 项，扫描 5、11、35 个成员。环链与完整 `ShowVfy` 分别预热 10 对、记录 100 对单次耗时，交替执行 A→B 和 B→A。分配独立测 5 对，每组执行 10 次。前后读取 Go 进程的 `TotalAlloc` 和 `Mallocs`，报告每操作差值的中位数。采样包含 Go 运行时噪声，累计分配用于本轮相对比较。

[正式结果](../results/sm2-paper-ring-ab-20261129-074335-0WylQr/report.md)显示三个规模均回退。基线环链耗时为 A 版的 17.74 倍，累计分配为 65.19 倍。环链与整段是在两个采样组测得的，各组内比较两版。固定库版本的公开 `Add`、`Double` 每次从仿射坐标转换入内部表示再转换回去，而 `ScalarMult` 在库内部保留点表示直到调用返回。这个差异解释了为什么当前 B 版即使共用倍点，仍出现大量额外对象和转换。结果仅覆盖此实现，下一步应在保留内部坐标表示的条件下评估点运算。正式结果目录保存输入摘要、原始样本、测试日志、环境、报告与校验和。

## 国密原语与共享 C 协议

从 Windows PowerShell 的仓库根目录运行。首次需要 WSL 内可访问依赖源，并安装 GCC、Make、CMake、Perl、Python 3 与 GNU time。

```powershell
& ./experiments/sm2-paper/native/build-go.ps1
wsl -d Ubuntu-22.04 -- bash -l experiments/sm2-paper/native/build-deps.sh all
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/native/build.sh
wsl -d Ubuntu-22.04 -- python3 experiments/sm2-paper/native/run.py primitives
wsl -d Ubuntu-22.04 -- python3 experiments/sm2-paper/native/run.py protocol
```

- 原语基准复用固定消息、用户 ID、SM2 测试密钥、标量与独立基点。GMSM 和各原生 SM2 后端交叉验证 DER 签名。MIRACL Core 的双点组合使用 `ECP_SM2_mul2`，wolfSM 使用投影点乘后接点乘加法，其他后端使用两次点乘与一次点加。固定基点分别测标准生成元 `G` 和论文公共基点 `H`，本轮 `H` 使用各库任意基点乘法。
- Tongsuo 8.4.0 的 `BP_WITNESS_commit` 处理单个消息标量，在函数内采样盲因子，并使用群生成元和 witness 保存的 `H`。同输入承诺及论文向量承诺通过共享 C 层的点运算构造。MIRACL Core 的原语表保留 SM3 和标准 SM2 签名的缺项，协议使用 GmSSL 的 SM3。
- 五个 C 后端复用同一份协议实现，Go 使用原有协议。基点由 Go 导出，成员与本地断言是可重建的合成输入。每个后端独立生成证明，所有后端验证每份证明，并核对每轮的点编码与挑战。六个后端都运行集合成员证明验证、凭证知识证明验证、登记查询和展示验证。披露、环顺序、假名、登记、截断、非规范点与标量等拒绝测试逐个执行。
- wolfSM 固定为 `a7650b11d30eb0e69e218ffc6fc8767cee3e6d1b`，按上游安装脚本将 SM 源码加入固定的 wolfSSL `v5.9.4-stable`。本轮启用 64 位 C SP 运算。双点组合内保留投影坐标，普通点运算通过仿射坐标衔接。新增零标量、两项相等及两项抵消的逐字节对照。
- C 路径预解码点并复用环编码，Go 路径沿用已有仿射表示和验证入口。计时比较各实现的本地处理耗时，库内算法、点表示、输入检查位置和登记实现均可能影响差异。宿主峰值 RSS 包括运行时、库与基准程序，MCU RAM 需另行实测。当前 GmSSL 构建的 `ENABLE_SM2_AMD64` 和 `ENABLE_SM3_SSE` 为 `OFF`。

每份结果保存 `inputs/`、原始计时、测试日志、工具链与源码记录及 `SHA256SUMS`。协议目录的 `proofs/<环大小>/<生成后端>/` 保存三份证明和展示环逐轮记录。可以回放指定归档中的证明：

```bash
result=results/sm2-paper-native-protocol-20261130-172224-7fpuvske
target/sm2-paper-native/bin/wolfsm verify "$result/inputs" 11 - "$result/proofs/11/gmsm"
(cd "$result" && sha256sum -c SHA256SUMS)
```

## 两端计算与回环通信

2026-12-03 在 11、35 人档对 wolfSM 和 MIRACL Core + GmSSL SM3 补测 Mint 到 Show 的主机闭环，分别计量生成、编码、实际回环发送与接收、解码、验证和回传。 [两端计时明细](../results/sm2-exchange-20261203-112357-gyyjlv1a/report.md) · [解释与重跑入口](experiment-summary.md)

2026-12-07 同配置实测 GMSM、GmSSL、OpenSSL、Tongsuo 和 MIRACL Core + GmSSL SM3。两档 Show 请求长度均与前次一致，新增十份公开展示向量通过五个后端的回放。 [五后端补测](../results/sm2-exchange-20261207-192626-g023zfg0/report.md)

## wolfSM Cortex-M4 验证

固件通过共享 C 入口解析归档格式并执行 `ShowVfy`。基线为 11 个环成员、10 个属性、披露 2 项。ARM GCC 生成 Cortex-M4 Thumb 固件，wolfSM 使用固定版本的 32 位 C SP 和 SM3。曲线点工作区使用 64 个静态槽位，堆容量为 0。链接脚本按两档分别限制 `0x20000000` 起的 RAM 区域，启动时在 `__stack_limit` 到 `__stack_top` 填充栈哨兵。ELF 只读区包含公共参数、环、登记表和证明。

从 Windows PowerShell 的仓库根目录构建和运行。工具链解包到 WSL 临时目录，构建产物保存在 `target/sm2-paper-mcu/`。

```powershell
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/native/mcu/toolchain.sh
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/native/mcu/build.sh
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/native/mcu/run.sh
```

每档同一构建运行三次，记录通过、证明拒绝和编码错误，以及固件 ELF 的段大小和边界。结果中的栈高水位覆盖启动后的验证流程，以发送内存报告前的扫描值为准。板级验证和时延可在真实 Cortex-M4 单独测量。 [本轮结果](../results/sm2-paper-mcu-20261203-101827-cSynFT/report.md)

## Cortex-M4 多后端回放

wolfSM、GmSSL、MIRACL Core + GmSSL SM3 三个 C 后端共享固件验证入口。GMSM 用固定的 Go 1.21.0 和 TinyGo 0.34.0 编译成裸机固件，沿用主机复现的曲线和协议计算代码，并以 `purego` 编译。使用同一归档的 11 / 35 人环公开证明、10 属性和 2 项披露。三种 C 固件用零堆，GMSM 使用 TinyGo 的保守 GC，记录分配块最高占用和堆内元数据。

固件由 25 MHz 虚拟 APB 计时器分别记录解码和验证。固定 `icount shift=0`，每计时器 tick 对应 40 ns 的虚拟时间。这可用于同一 QEMU 构建配置的重复对照，实体 Cortex-M4 的周期、板卡时延和串行通信需另测。 [QEMU 指令计数口径](https://www.qemu.org/docs/master/devel/tcg-icount.html) · [QEMU 6.2.0 板型 SYSCLK](https://raw.githubusercontent.com/qemu/qemu/v6.2.0/hw/arm/mps2.c)

从 WSL2 Ubuntu 22.04 的仓库根目录执行。C 库源码和 ARM GCC 使用现有锁定版本。首次构建 GMSM 时，脚本把校验后的工具链放到 `target/`。

```bash
for ring in 11 35; do
  for backend in wolfsm gmssl miracl; do
    SM2_MCU_RING="$ring" SM2_MCU_PROFILE=1 SM2_MCU_BACKEND="$backend" \
      bash experiments/sm2-paper/native/mcu/build.sh 256 128 || exit 1
  done
  for ram in 256 128; do
    SM2_MCU_RING="$ring" bash experiments/sm2-paper/native/mcu/build-gmsm.sh "$ram" || exit 1
  done
done
python3 -B experiments/sm2-paper/native/mcu/run-profile.py --ram 256 128
```

### 小内存配置

GmSSL 和 MIRACL 可在 32 KiB 下使用 35 人环。下面的命令重放 C 固件的小内存档。

```bash
for ring in 11 35; do
  for backend in gmssl miracl; do
    SM2_MCU_RING="$ring" SM2_MCU_PROFILE=1 SM2_MCU_BACKEND="$backend" \
      bash experiments/sm2-paper/native/mcu/build.sh 32 || exit 1
  done
done
SM2_MCU_PROFILE=1 bash experiments/sm2-paper/native/mcu/build.sh 32
SM2_MCU_PROFILE=1 SM2_MCU_RING=35 bash experiments/sm2-paper/native/mcu/build.sh 64
python3 -B experiments/sm2-paper/native/mcu/run-profile.py \
  --config gmssl 11 32 --config miracl 11 32 --config wolfsm 11 32 \
  --config gmssl 35 32 --config miracl 35 32 --config wolfsm 35 64
```

GMSM 可以用 `SM2_MCU_GO_STACK_KIB=8` 将预留栈从 24 KiB 调到 8 KiB。启用 `SM2_MCU_GO_REUSE_RING=true` 后，接入端用已解码校验的原始编码做登记检查、披露权重和环挑战计算。两种实现共用曲线函数、挑战哈希规则和协议关系。固件输出有效证明的解码和验证累计分配，运行时日志还会记下内存耗尽。用下列命令对照同档两种实现。

```bash
for pair in '11 32' '35 32' '35 64'; do
  read -r ring ram <<< "$pair"
  SM2_MCU_RING="$ring" SM2_MCU_GO_STACK_KIB=8 \
    bash experiments/sm2-paper/native/mcu/build-gmsm.sh "$ram" || exit 1
  SM2_MCU_RING="$ring" SM2_MCU_GO_STACK_KIB=8 SM2_MCU_GO_REUSE_RING=true \
    bash experiments/sm2-paper/native/mcu/build-gmsm.sh "$ram" || exit 1
done
python3 -B experiments/sm2-paper/native/mcu/run-profile.py --go-stack 8 \
  --config gmsm 11 32 --config gmsm 35 32 --config gmsm 35 64 --record-failures
python3 -B experiments/sm2-paper/native/mcu/run-profile.py --go-stack 8 --go-reuse-ring \
  --config gmsm 11 32 --config gmsm 35 32 --config gmsm 35 64 --record-failures
```

### 验证实现裁剪

C 的 `SM2_MCU_BORROW_RING=1` 省去环的临时副本。固件调用方在整个验证过程中持有输入，登记检查、曲线点解析和哈希仍使用原输入字段。以下命令重跑 35 人的 32 / 16 KiB 配对。

```bash
for backend in gmssl miracl; do
  SM2_MCU_RING=35 SM2_MCU_PROFILE=1 SM2_MCU_BORROW_RING=1 SM2_MCU_BACKEND="$backend" \
    bash experiments/sm2-paper/native/mcu/build.sh 32 16 || exit 1
done
python3 -B experiments/sm2-paper/native/mcu/run-profile.py --c-borrow-ring \
  --rings 35 --ram 32 16 --backends gmssl miracl
```

GMSM 的 `SM2_MCU_GO_WORKSPACE=true` 同时启用环字节复用、库内投影点、固定点乘工作区。脚本验证锁定的 Go 模块，将依赖放入构建暂存目录，再在本地副本中为同一个乘法实现传入调用方工作区。宿主机实现继续用仿射接口。固件验证为单线程顺序运行。构建阶段用 Go 的 `purego` 对照逐轮点与挑战、登记拒绝、点编码和点运算边界，再生成 ELF。

```bash
for pair in '11 32' '35 32' '35 64'; do
  read -r ring ram <<< "$pair"
  SM2_MCU_RING="$ring" SM2_MCU_GO_STACK_KIB=8 SM2_MCU_GO_WORKSPACE=true \
    bash experiments/sm2-paper/native/mcu/build-gmsm.sh "$ram" || exit 1
done
python3 -B experiments/sm2-paper/native/mcu/run-profile.py --go-stack 8 --go-workspace \
  --config gmsm 11 32 --config gmsm 35 32 --config gmsm 35 64 --record-failures
```

同一套脚本可以继续跑 64 KiB 和 32 KiB。64 KiB 沿用 64 槽点池，32 KiB 把最大环规模设为 11 并预留 36 槽。两档均回放同一份证明并记录点槽位高水位。 [小内存档结果](../results/sm2-paper-mcu-20261203-102759-gVr3Gc/report.md)

```powershell
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/native/mcu/build.sh 64 32
wsl -d Ubuntu-22.04 -- bash experiments/sm2-paper/native/mcu/run.sh 64 32
```

设定 `SM2_MCU_RING=35` 可回放 35 人环公开证明，构建产物保存在 `target/sm2-paper-mcu/ring-35/`。35 人环使用 64 槽点池，128 KiB 和 64 KiB 档均已实跑。 [35 人环结果](../results/sm2-paper-mcu-20261203-104249-DQePoj/report.md)

```powershell
wsl -d Ubuntu-22.04 -- env SM2_MCU_RING=35 bash experiments/sm2-paper/native/mcu/build.sh 128 64
wsl -d Ubuntu-22.04 -- env SM2_MCU_RING=35 bash experiments/sm2-paper/native/mcu/run.sh 128 64
```
