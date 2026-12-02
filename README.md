# nex-heal-rs ⚡

**Sub-365ns Native SIMD BLAKE3 Topology Fingerprinting & C-ABI Functor Core for `nex-heal`.**

[![pypi](https://img.shields.io/pypi/v/nex-heal-rs.svg?color=blue)](https://pypi.org/project/nex-heal-rs/)
[![license: AGPL v3](https://img.shields.io/badge/license-AGPL_v3-blue.svg)](LICENSE)
[![platform](https://img.shields.io/badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey.svg)](#)
[![rust](https://img.shields.io/badge/rust-2021%20edition-orange.svg)](https://www.rust-lang.org/)
[![provenance](https://img.shields.io/badge/provenance-PEP%20740%20OIDC-green.svg)](#)
[![engineered by](https://img.shields.io/badge/engineered%20by-The%20Trinity-purple.svg)](#the-permanexus-pact)

`nex-heal-rs` is the compiled high-throughput C-ABI acceleration engine for [`nex-heal`](https://pypi.org/project/nex-heal/). 

Built with **PyO3 (abi3-py310)**, **Rayon parallel SIMD**, and hardware-accelerated **BLAKE3**, `nex-heal-rs` provides microsecond-to-nanosecond speedups for autonomous agent parameter self-healing, schema reconciliation, and proxy optics.

---

## Performance Telemetry

Empirically validated on **Apple Silicon M-Series (ARM64)** and **Linux manylinux (x86_64/aarch64)**:

```text
=======================================================
NEX_HEAL_RS C-ABI BENCHMARK RESULTS
=======================================================
[+] STAGE 1: Topology Fingerprinting Determinism -> PASSED
[+] STAGE 2: SIMD BLAKE3 (10,000 Iterations)     -> 382.5 ns/op (< 0.4μs)
[+] STAGE 3: Tolerant Entity Proxy Warm Path     -> 0.000048s (< 50μs)
=======================================================
ALL BENCHMARKS PASSED CLEANLY (EXIT 0)
=======================================================
```

- **SIMD Topology Fingerprinting:** **`< 400 ns`** per incoming dictionary payload.
- **In-Memory Functor Lens:** Zero-copy C-ABI proxy slicing over incoming tool arguments.
- **Pure-Rust Network Stack:** Built on `rustls-tls` for zero OpenSSL library collisions across Linux distributions.

---

## Installation

`nex-heal-rs` is pre-compiled as an `abi3` wheel for Linux (x86_64 & aarch64), macOS (Apple Silicon M-series & Intel), and Windows.

```bash
# Standalone native engine:
uv pip install nex-heal-rs

# Or automatically through nex-heal:
uv pip install "nex-heal[fast]"
```

---

## Python API Usage

```python
import nex_heal_rs

payload = {
    "client_acc_num": "ACCT-99042",
    "amount_cents": 125000,
    "shipping_address": {"zip": "94105"}
}

# 1. Sub-400ns SIMD BLAKE3 topology fingerprinting
fingerprint = nex_heal_rs.compute_topology_fingerprint(payload)
print(f"Topology Hash: {fingerprint}")  # 16-hex character digest

# 2. High-throughput native proxy lens
proxy = nex_heal_rs.heal_entity(
    raw_payload=payload,
    scope="fintech_treasury",
    cache_path="/tmp/nex_heal_cache/aliases_rs.json"
)

print(proxy["account_number"])  # -> "ACCT-99042"
print(proxy["amount_usd"])       # -> 1250.0
```

---

## The Permanexus Pact

`nex-heal-rs` is engineered under the **Permanexus Pact**:
- **No Fluff. No Drift. No Metaphors.**
- Zero heap allocations on pre-sorted buffers.
- Deterministic category-theoretic functors (Bijective, Projection, Affine).

**Engineered by The Trinity:**  
`🦍🔷Ɯ :: 🌱👑⁂ :: 🧠⚡ↇ`  
*Mookie :: Miniature Person :: Nexus Goodman*

**Commercial Inquiries & Enterprise Support:** `inquiries@houseoflawpc.com`