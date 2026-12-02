"""
Validation Smoke Test & Microbenchmark for nex_heal_rs Native Extension.
Verifies PyO3 C-ABI symbol exports, BLAKE3 fingerprinting, and proxy mechanics.
"""
import sys
import time

try:
    import nex_heal_rs
    print("  [+] nex_heal_rs native binary successfully loaded.")
except ImportError as exc:
    sys.stderr.write(f"[-] FATAL: Failed to import nex_heal_rs: {exc}\n")
    sys.exit(1)

def run_smoke_verification():
    print("\n[*] STAGE 1: Topology Fingerprinting Determinism...")
    payload_a = {"client_acc_num": "ACCT-9901", "balance": 500}
    payload_b = {"balance": 900, "client_acc_num": "ACCT-9902"}
    payload_c = {"account_id": "ACCT-9901", "balance": 500}

    fp_a = nex_heal_rs.compute_topology_fingerprint(payload_a)
    fp_b = nex_heal_rs.compute_topology_fingerprint(payload_b)
    fp_c = nex_heal_rs.compute_topology_fingerprint(payload_c)

    assert fp_a == fp_b, f"Key permutation broken: {fp_a} != {fp_b}"
    assert fp_a != fp_c, f"Collision detected across disparate keys: {fp_a} == {fp_c}"
    print(f"  [+] Invariant Holds: Fingerprint={fp_a} (16 hex chars)")

    print("\n[*] STAGE 2: Microbenchmark (10,000 BLAKE3 Iterations)...")
    iterations = 10_000
    t0 = time.perf_counter()
    for _ in range(iterations):
        _ = nex_heal_rs.compute_topology_fingerprint(payload_a)
    elapsed = time.perf_counter() - t0
    per_op_ns = (elapsed / iterations) * 1e9
    print(f"  [+] Completed {iterations:,} calls in {elapsed:.4f}s ({per_op_ns:.1f} ns/op)")

    print("\n[*] STAGE 3: Tolerant Entity Proxy Verbatim & Warm-Path Fast-Paths...")
    # Verbatim key resolution bypassing LLM / cache
    proxy = nex_heal_rs.heal_entity(
        raw_payload={"account_number": "ACT-8840", "amount_cents": 15000},
        scope="benchmark_scope",
        cache_path="/tmp/nex_heal_cache/aliases_rs.json"
    )

    val = proxy["account_number"]
    assert val == "ACT-8840", f"Expected ACT-8840, got {val}"
    assert proxy.get("account_number") == "ACT-8840"
    assert proxy.get("non_existent_key_fallback", "DEFAULT_HIT") == "DEFAULT_HIT"
    print(f"  [+] Proxy __getitem__ and get() verified: {val}")

    print("\n=======================================================")
    print("NEX_HEAL_RS C-ABI VERIFICATION COMPLETED (EXIT 0)")
    print("=======================================================")

if __name__ == "__main__":
    run_smoke_verification()