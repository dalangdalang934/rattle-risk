# Rattle Risk

An offline fixed-point library and CLI for [Anthropic Rattle](https://github.com/anthropics/rattle) covering stop-based position sizing, R-multiple expectancy and capped fractional Kelly. The stop-loss rounding kernel specifies an equity bound for formal verification with AnTT.

用 8 位定点数计算止损仓位、以 R 为单位的收益期望和带上限的分数凯利比例。止损金额向上取整，内核给出不超过账户权益的 AnTT 形式化验证契约。

## Quick start · 运行

```sh
./risk --local size 10000 100 100 95
./risk --local expectancy 4000 3 1
./risk --local kelly 5500 2 5000 1000
./risk --local test
```

## API · 参数与结果

The CLI accepts decimals with up to eight places. The library takes integer ticks. Rates and probabilities are integer basis points in [0, 10000].

| Command / 参数 | Model / 计算 | Example stdout / 示例输出 |
| --- | --- | --- |
| `size EQUITY RISK_BPS ENTRY STOP` | Divide the risk budget by the absolute stop distance | `budget=100.00000000 distance=5.00000000 quantity=20.00000000 notional_risk=100.00000000 notional=2000.00000000` |
| `expectancy WIN_BPS WIN_R LOSS_R` | p × win − (1 − p) × loss; supply both as positive magnitudes or zero | `expectancy_r=0.60000000` |
| `kelly WIN_BPS PAYOFF FRACTION_BPS CAP_BPS` | min(cap, fraction × max(0, p − (1 − p) / payoff)) | `kelly_bps=1000` |

- **Sizing:** Equity and prices must be positive, with entry different from stop. Budget, quantity and entry notional round down. A zero budget or sub-tick position produces zero quantity. Given `quantity × distance ≤ budget × SCALE`, the kernel rounds the modelled loss **up** and requires it to fit within equity. Overflow returns an error.
- **Expectancy:** 1R is a chosen unit of risk. Round once to the nearest tick, ties away from zero.
- **Kelly:** Binary outcomes only: a win earns a positive net payoff per unit staked, a loss costs one unit. Apply the fraction before flooring to basis points. The example caps a half-Kelly value of 1,625 bps at 1,000 bps.

仓位模型假设线性盈亏、按止损价成交，不包括手续费、跳空和滑点。风险预算不限制名义本金，也不保证实际损失上限。凯利计算依赖输入的胜率与赔率，不预测回报。

For background, see CME’s examples of [position sizing](https://www.cmegroup.com/education/courses/trade-and-risk-management/proper-position-size) and [mathematical expectancy](https://www.cmegroup.com/education/courses/trading-psychology/the-mathematics-of-trading-success).

## Rattle & AnTT · 构建与契约

Prices and quantities use integer ticks, `SCALE = 100_000_000`; rates use integer basis points, `BPS = 10_000`. The [native kernel](src/sizing.rt) uses `#[total]`, `requires` and `ensures`. [AnTT configuration](proofs/Lib.antt) selects the default proof tactic. These contracts concern the kernel, not the entire financial model.

- `./risk --local test`: Rust 2024 preview (rustc 1.85+, no Cargo). The [preview shim](compat/lib.rs) substitutes the kernel and reuses the domain code. No proof checking.
- `./risk --native test`: use Bazel with the [upstream Rattle toolchain](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) at `../anthropics-rattle/rattle` on x86-64 Linux with AVX2. Reference: [3237c14](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56).
- 运行 `./risk --help` 查看参数。Linux x86-64 默认原生构建；其他平台默认本地试算。显式指定 `--native` 不会降级为兼容版。

## Interactive Web Counterparts · 在线交互工具

Related browser workflows by [HoldWins Quant Engineering](https://holdwins.com). These references do not imply identical implementation or rounding.

- [Futures calculator](https://holdwins.com/en/futures-calculator/) · [合约计算器](https://holdwins.com/futures-calculator/)
- [Forex position calculator](https://holdwins.com/en/forex-calculator/) · [外汇仓位计算器](https://holdwins.com/forex-calculator/)

## Status & License · 验证与许可

Only the local rustc preview was tested. Native x86-64 Linux AVX2 Rattle compilation and AnTT proof checking have not been run. Experimental formal-methods reference, not exchange settlement advice.

仅验证了本地兼容版，尚未执行原生 Rattle 构建及 AnTT 证明检查。本项目用于研究，不作为交易所结算依据。

[MIT License](LICENSE) — Copyright (c) 2026 HoldWins Quant Engineering
